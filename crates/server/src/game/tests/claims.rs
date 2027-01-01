use std::collections::BTreeSet;

use super::*;

fn get_numbers(row: &Value) -> impl Iterator<Item = u8> + '_ {
    row.as_array()
        .unwrap()
        .iter()
        .filter_map(Value::as_u64)
        .map(|number| number as u8)
}

// Tìm một lượt cùng hoàn tất hàng đầu tiên ở hai tờ với seed cố định của server test.
fn find_tie(offers_one: &Value, offers_two: &Value, seed: u64) -> Option<(usize, Value, Value)> {
    let mut core = loto_core::Room::new("ABC123", "h", "A", 123).unwrap();
    core.join("p", "B", loto_core::Role::Player, 0).unwrap();
    for id in ["h", "p"] {
        let ticket = core
            .get_private_state(id)
            .unwrap()
            .ticket_selection
            .unwrap()
            .offers()[0]
            .ticket_id
            .clone();
        core.select_tickets(id, &[ticket], 0).unwrap();
    }
    core.start_round("h", "r", seed, 0).unwrap();
    let mut draws = BTreeSet::new();
    for index in 1..=90 {
        let previous = draws.clone();
        core.advance(index * 7_000);
        draws.insert(core.get_draws().last().unwrap().number);
        let find = |offers: &Value| {
            offers
                .as_array()
                .unwrap()
                .iter()
                .find(|ticket| {
                    let threshold = |drawn: &BTreeSet<u8>| {
                        ticket["cells"]
                            .as_array()
                            .unwrap()
                            .iter()
                            .any(|row| get_numbers(row).all(|number| drawn.contains(&number)))
                    };
                    threshold(&draws) && !threshold(&previous)
                })
                .map(|ticket| ticket["ticket_id"].clone())
        };
        if let (Some(one), Some(two)) = (find(offers_one), find(offers_two)) {
            return Some((index as usize, one, two));
        }
    }
    None
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn false_claim_is_public_locks_then_allows_tied_win() {
    let server = Server::start().await;
    let mut host = server.connect();
    let mut player = server.connect();
    let mut viewer = server.connect();
    let (ready, host_state) = create_room(&mut host);
    let (_, player_state) = join_room(&mut player, &ready["room_code"], "player");
    join_room(&mut viewer, &ready["room_code"], "viewer");
    let (seed, (index, one, two)) = (0..100)
        .find_map(|seed| {
            find_tie(
                &host_state["private"]["ticket_selection"]["offers"],
                &player_state["private"]["ticket_selection"]["offers"],
                seed,
            )
            .map(|scenario| (seed, scenario))
        })
        .expect("Có seed tạo ra lượt đồng thắng");
    server.game.inner.seed.store(seed, Ordering::SeqCst);
    assert!(index > 1);
    assert_eq!(
        host.request(json!({"type":"select_tickets","ticket_ids":[one]}))["type"],
        "ack"
    );
    assert_eq!(
        player.request(json!({"type":"select_tickets","ticket_ids":[two]}))["type"],
        "ack"
    );
    assert_eq!(
        host.request(json!({"type":"start_round","host_token":ready["host_token"]}))["type"],
        "ack"
    );
    let playing = host.read_state(|room| room["phase"] == "playing");
    let round_id = &playing["room"]["round_id"];

    let submit = |draw_index, ticket: &Value| json!({"type":"claim","round_id":round_id,"draw_index":draw_index,"ticket_ids":[ticket]});
    server.advance_to(7_000);
    viewer.read_state(|room| room["draws"].as_array().unwrap().len() == 1);
    assert_eq!(
        host.request(submit(1, &two))["code"],
        "INVALID_TICKET_SELECTION"
    );
    assert_eq!(host.request(submit(1, &one))["code"], "FALSE_CLAIM");
    assert_eq!(
        viewer.read_until(|value| value["type"] == "claim_challenge")["participant_id"],
        ready["participant_id"]
    );
    assert_eq!(host.request(submit(1, &one))["code"], "CLAIM_LOCKED");

    for draw in 2..=index {
        server.advance_to(7_000 * draw as u64);
        // Drain each peer so the run also works when the qualifying draw is late.
        for client in [&mut host, &mut player, &mut viewer] {
            client.read_state(|room| room["draws"].as_array().unwrap().len() == draw);
        }
    }
    assert_eq!(host.request(submit(index, &one))["type"], "ack");
    let window = viewer.read_state(|room| room["phase"] == "claiming");
    assert_eq!(window["room"]["next_draw_at_ms"], Value::Null);
    server.advance_to(7_000 * index as u64 + 4_999);
    assert_eq!(player.request(submit(index, &two))["type"], "ack");
    server.advance_to(7_000 * index as u64 + 5_000);
    let result = viewer.read_state(|room| room["phase"] == "finished");
    let winners = result["room"]["round_result"]["winners"]
        .as_array()
        .unwrap();
    assert_eq!(winners.len(), 2);
    assert!(winners.iter().all(|winner| winner["awarded_points"] == 50));
    assert_eq!(result["room"]["pot_points"], 20);

    let end_ms = 7_000 * index as u64 + 5_000;
    assert_eq!(
        host.request(json!({"type":"return_to_lobby","host_token":ready["host_token"]}))["type"],
        "ack"
    );
    let host_lobby = host.read_state(|room| room["phase"] == "lobby" && room["round_id"].is_null());
    let player_lobby =
        player.read_state(|room| room["phase"] == "lobby" && room["round_id"].is_null());
    let new_host_id = get_ticket_ids(&host_lobby).remove(0);
    let new_player_id = get_ticket_ids(&player_lobby).remove(0);
    assert_eq!(
        host.request(json!({"type":"select_tickets","ticket_ids":[new_host_id]}))["type"],
        "ack"
    );
    assert_eq!(
        player.request(json!({"type":"select_tickets","ticket_ids":[new_player_id]}))["type"],
        "ack"
    );
    assert_eq!(
        host.request(json!({"type":"start_round","host_token":ready["host_token"]}))["type"],
        "ack"
    );
    let next =
        viewer.read_state(|room| room["phase"] == "playing" && &room["round_id"] != round_id);
    assert!(next["room"]["draws"].as_array().unwrap().is_empty());
    server.advance_to(end_ms + 6_999);
    assert_eq!(host.request(submit(index, &one))["code"], "STALE_DRAW");
    server.advance_to(end_ms + 7_000);
    let first = viewer.read_state(|room| {
        room["draws"].as_array().unwrap().len() == 1 && &room["round_id"] != round_id
    });
    assert_eq!(first["room"]["draws"][0]["draw_index"], 1);
}
