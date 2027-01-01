use std::collections::BTreeSet;

use super::*;

fn get_member<'a>(room: &'a Value, id: &Value) -> &'a Value {
    room["participants"]
        .as_array()
        .unwrap()
        .iter()
        .find(|member| &member["participant_id"] == id)
        .unwrap()
}

fn resume(client: &mut Client, room_code: &Value, token: &Value) -> Value {
    client.request(json!({
        "type":"resume_session", "room_code":room_code, "session_token":token
    }))
}

fn prepare_round(server: &Server) -> (Client, Client, Value, Value) {
    let mut host = server.connect();
    let mut player = server.connect();
    let (host_ready, host_state) = create_room(&mut host);
    let (player_ready, player_state) = join_room(&mut player, &host_ready["room_code"], "player");
    for (peer, snapshot) in [(&mut host, host_state), (&mut player, player_state)] {
        assert_eq!(
            peer.request(json!({
                "type":"select_tickets", "ticket_ids":[get_ticket_ids(&snapshot)[0]]
            }))["type"],
            "ack"
        );
    }
    assert_eq!(
        host.request(json!({
            "type":"start_round", "host_token":host_ready["host_token"]
        }))["type"],
        "ack"
    );
    (host, player, host_ready, player_ready)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn expiry_reserves_slots_until_boundary_and_rejects_tokens_at_boundary() {
    let server = Server::start().await;
    let mut host = server.connect();
    let (host_ready, _) = create_room(&mut host);
    let room_code = &host_ready["room_code"];
    let mut viewer = server.connect();
    let mut viewer2 = server.connect();
    let mut viewer3 = server.connect();
    let (first, _) = join_room(&mut viewer, room_code, "viewer");
    join_room(&mut viewer2, room_code, "viewer");
    join_room(&mut viewer3, room_code, "viewer");
    drop(viewer);
    host.read_state(|room| get_member(room, &first["participant_id"])["is_connected"] == false);

    server.advance_to(1_799_999);
    let mut extra = server.connect();
    let enter = json!({"type":"join_room","room_code":room_code,"name":"Xem nữa","role":"viewer"});
    assert_eq!(extra.request(enter.clone())["code"], "ROOM_FULL");
    let mut before = server.connect();
    assert_eq!(
        resume(&mut before, room_code, &first["session_token"])["participant_id"],
        first["participant_id"]
    );
    assert_eq!(before.read_state(|_| true)["private"], Value::Null);
    drop(before);
    host.read_state(|room| get_member(room, &first["participant_id"])["is_connected"] == false);

    server.advance_to(3_599_999);
    let mut at_deadline = server.connect();
    assert_eq!(
        resume(&mut at_deadline, room_code, &first["session_token"])["code"],
        "INVALID_SESSION_TOKEN"
    );
    assert_eq!(extra.request(enter)["type"], "session_ready");
    assert_eq!(extra.read_state(|_| true)["private"], Value::Null);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn expiry_drops_room_with_no_connected_sockets() {
    let server = Server::start().await;
    let mut host = server.connect();
    let (ready, _) = create_room(&mut host);
    let mailbox = server
        .game
        .find_room(ready["room_code"].as_str().unwrap())
        .ok()
        .unwrap();
    drop(host);
    // Observe the disconnect before moving the clock so expiry is anchored at zero.
    let mut viewer = server.connect();
    let (_, snapshot) = join_room(&mut viewer, &ready["room_code"], "viewer");
    if get_member(&snapshot["room"], &ready["participant_id"])["is_connected"] == true {
        viewer
            .read_state(|room| get_member(room, &ready["participant_id"])["is_connected"] == false);
    }
    viewer.close_and_wait();
    server.advance_to(1_799_999);
    assert!(server
        .game
        .find_room(ready["room_code"].as_str().unwrap())
        .is_ok());
    server.advance_to(1_800_000);
    let deadline = tokio::time::Instant::now() + Duration::from_secs(2);
    while server
        .game
        .find_room(ready["room_code"].as_str().unwrap())
        .is_ok()
    {
        assert!(
            tokio::time::Instant::now() < deadline,
            "Phòng chưa được dọn ở mốc hết hạn"
        );
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
    assert!(server
        .game
        .find_room(ready["room_code"].as_str().unwrap())
        .is_err());
    let mut returning = server.connect();
    assert_eq!(
        resume(&mut returning, &ready["room_code"], &ready["session_token"])["code"],
        "INVALID_SESSION_TOKEN"
    );
    // A handle retained by another task must not keep the room registered.
    drop(mailbox);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn capacity_limits_fifty_players_independently_of_three_viewers() {
    let server = Server::start().await;
    let mut host = server.connect();
    let (ready, _) = create_room(&mut host);
    let room = &ready["room_code"];
    let mut players = Vec::new();
    for count in 2..=50 {
        let mut player = server.connect();
        let (session, _) = join_room(&mut player, room, "player");
        host.read_state(|room| room["participants"].as_array().unwrap().len() == count);
        players.push((player, session));
    }
    let mut overflow = server.connect();
    let request = json!({"type":"join_room","room_code":room,"name":"Dư","role":"player"});
    assert_eq!(overflow.request(request.clone())["code"], "ROOM_FULL");

    let viewers: Vec<_> = (0..3)
        .map(|_| {
            let mut viewer = server.connect();
            join_room(&mut viewer, room, "viewer");
            viewer
        })
        .collect();
    assert_eq!(
        server.connect().request(json!({
            "type":"join_room","room_code":room,"name":"Dư","role":"viewer"
        }))["code"],
        "ROOM_FULL"
    );

    let (player, session) = players.pop().unwrap();
    drop(player);
    host.read_state(|room| get_member(room, &session["participant_id"])["is_connected"] == false);
    server.advance_to(1_799_999);
    assert_eq!(overflow.request(request.clone())["code"], "ROOM_FULL");
    server.advance_to(1_800_000);
    assert_eq!(overflow.request(request)["type"], "session_ready");
    assert_eq!(
        server.connect().request(json!({
            "type":"resume_session","room_code":room,"session_token":session["session_token"]
        }))["code"],
        "INVALID_SESSION_TOKEN"
    );
    assert_eq!(viewers.len(), 3);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn ninety_draws_are_unique_and_final_grace_is_exact() {
    let server = Server::start().await;
    let (mut host, mut player, ready, _) = prepare_round(&server);
    let mut drawn = BTreeSet::new();
    for index in 1..=90 {
        server.advance_to(index * 7_000);
        let snapshot =
            player.read_state(|room| room["draws"].as_array().unwrap().len() == index as usize);
        let draw = &snapshot["room"]["draws"][index as usize - 1];
        assert_eq!(draw["draw_index"], index);
        assert!(drawn.insert(draw["number"].as_u64().unwrap()));
        host.read_state(|room| room["draws"].as_array().unwrap().len() == index as usize);
    }
    assert_eq!(drawn, (1..=90).collect());
    server.advance_to(90 * 7_000 + 6_999);
    let return_to_lobby = json!({"type":"return_to_lobby","host_token":ready["host_token"]});
    assert_eq!(
        host.request(return_to_lobby.clone())["code"],
        "INVALID_PHASE"
    );
    server.advance_to(91 * 7_000);
    let finished = player.read_state(|room| room["phase"] == "finished");
    assert_eq!(
        finished["room"]["round_result"]["reason"],
        "numbers_exhausted"
    );
    assert_eq!(finished["room"]["draws"].as_array().unwrap().len(), 90);
    assert_eq!(finished["room"]["round_result"]["winners"], json!([]));
    assert_eq!(finished["room"]["next_draw_at_ms"], Value::Null);
    assert_eq!(finished["room"]["pot_points"], 20);
    assert_eq!(host.request(return_to_lobby)["type"], "ack");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn handoff_at_sixty_seconds_preserves_remaining_draw_time() {
    let server = Server::start().await;
    let (host, mut player, ready, player_ready) = prepare_round(&server);
    let mut viewer = server.connect();
    join_room(&mut viewer, &ready["room_code"], "viewer");

    server.advance_to(2_000);
    drop(host);
    let paused = player.read_state(|room| room["is_paused_for_host"] == true);
    assert_eq!(paused["room"]["next_draw_at_ms"], Value::Null);
    server.advance_to(61_999);
    assert_eq!(
        player.request(json!({
            "type":"start_round","host_token":ready["host_token"]
        }))["code"],
        "FORBIDDEN"
    );

    server.advance_to(62_000);
    let grant = player.read_until(|event| event["type"] == "host_granted");
    assert_ne!(grant["host_token"], ready["host_token"]);
    let active = viewer
        .read_state(|room| get_member(room, &player_ready["participant_id"])["role"] == "host");
    assert_eq!(
        active["room"]["next_draw_at_ms"].as_u64().unwrap(),
        paused["room"]["host_transfer_at_ms"].as_u64().unwrap() + 5_000
    );
    assert_no_token(&active, &grant["host_token"]);
    server.advance_to(66_999);
    assert_eq!(
        player.request(json!({"type":"send_reaction","reaction":"heart"}))["type"],
        "ack"
    );

    server.advance_to(67_000);
    let first = viewer.read_state(|room| room["draws"].as_array().unwrap().len() == 1);
    assert_eq!(first["room"]["draws"][0]["draw_index"], 1);
    let mut old = server.connect();
    let resumed = resume(&mut old, &ready["room_code"], &ready["session_token"]);
    assert_eq!(resumed["role"], "player");
    assert_eq!(resumed["host_token"], Value::Null);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn room_and_socket_binding_scope_session_and_host_tokens() {
    let server = Server::start().await;
    let mut one = server.connect();
    let mut two = server.connect();
    let (a, _) = create_room(&mut one);
    let (b, _) = create_room(&mut two);
    let mut outsider = server.connect();
    assert_eq!(
        resume(&mut outsider, &b["room_code"], &a["session_token"])["code"],
        "INVALID_SESSION_TOKEN"
    );
    assert_eq!(
        resume(&mut outsider, &a["room_code"], &a["host_token"])["code"],
        "INVALID_SESSION_TOKEN"
    );
    assert_eq!(
        two.request(json!({"type":"start_round","host_token":a["host_token"]}))["code"],
        "INVALID_HOST_TOKEN"
    );
    assert_eq!(
        resume(&mut one, &b["room_code"], &b["session_token"])["code"],
        "ALREADY_IN_ROOM"
    );

    let mut replacement = server.connect();
    let restored = resume(&mut replacement, &a["room_code"], &a["session_token"]);
    assert_ne!(restored["host_token"], a["host_token"]);
    assert_eq!(one.read_frame().unwrap().0, 8);
    drop(one);
    assert_eq!(
        replacement.request(json!({
            "type":"start_round","host_token":restored["host_token"]
        }))["code"],
        "NOT_READY"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn silent_websocket_expires_even_while_tcp_stays_open() {
    let server = Server::start_with_heartbeat(Duration::from_millis(250)).await;
    let mut host = server.connect();
    let (host_ready, _) = create_room(&mut host);
    let mut player = server.connect();
    join_room(&mut player, &host_ready["room_code"], "player");

    let offline = std::thread::scope(|scope| {
        let observer = scope.spawn(|| {
            player.read_state(|room| {
                get_member(room, &host_ready["participant_id"])["is_connected"] == false
            })
        });
        let read_ping = |client: &mut Client| loop {
            let (opcode, payload) = client.read_frame().unwrap();
            if opcode == 9 {
                break payload;
            }
            assert_eq!(opcode, 1);
        };
        let ping = read_ping(&mut host);
        host.send_pong(&ping);
        let next_ping = read_ping(&mut host);
        assert_ne!(next_ping, ping);
        // A delayed reply for the previous Ping cannot extend the session.
        host.send_pong(&ping);
        observer.join().unwrap()
    });
    assert!(offline["room"]["host_transfer_at_ms"].is_number());
    assert_eq!(host.read_frame().unwrap().0, 8);
    let mut reconnect = server.connect();
    let restored = resume(
        &mut reconnect,
        &host_ready["room_code"],
        &host_ready["session_token"],
    );
    assert_eq!(restored["role"], "host");
    assert_ne!(restored["host_token"], host_ready["host_token"]);
}
