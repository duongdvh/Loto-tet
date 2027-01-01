mod boundaries;
mod claims;
mod client;

use std::{
    net::SocketAddr,
    sync::{atomic::Ordering, Arc},
    time::Duration,
};

use serde_json::{json, Value};
use tokio::{net::TcpListener, task::JoinHandle};

use super::Game;
use client::Client;

struct Server {
    address: SocketAddr,
    game: Game,
    server: JoinHandle<()>,
}

impl Server {
    async fn start() -> Self {
        Self::start_with_heartbeat(super::HEARTBEAT_INTERVAL).await
    }

    async fn start_with_heartbeat(heartbeat_interval: Duration) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let mut game = Game::new().unwrap();
        Arc::get_mut(&mut game.inner).unwrap().heartbeat_interval = heartbeat_interval;
        game.inner.clock.now_ms.store(1, Ordering::SeqCst);
        let app = crate::build_router(std::path::PathBuf::new(), game.clone());
        let server = tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
        Self {
            address,
            game,
            server,
        }
    }

    fn connect(&self) -> Client {
        Client::connect(self.address)
    }

    fn advance_to(&self, ms: u64) {
        self.game.inner.clock.now_ms.store(ms + 1, Ordering::SeqCst);
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        self.server.abort();
    }
}

fn create_room(client: &mut Client) -> (Value, Value) {
    let ready = client.request(json!({"type":"create_room","name":"An"}));
    assert_eq!(ready["type"], "session_ready", "{ready}");
    let state = client.read_state(|room| room["phase"] == "lobby");
    (ready, state)
}

fn join_room(client: &mut Client, room_code: &Value, role: &str) -> (Value, Value) {
    let ready =
        client.request(json!({"type":"join_room","name":"Bình","room_code":room_code,"role":role}));
    assert_eq!(ready["type"], "session_ready", "{ready}");
    let state = client.read_state(|_| true);
    (ready, state)
}

fn get_ticket_ids(state: &Value) -> Vec<Value> {
    state["private"]["ticket_selection"]["offers"]
        .as_array()
        .unwrap()
        .iter()
        .map(|ticket| ticket["ticket_id"].clone())
        .collect()
}

fn assert_no_token(state: &Value, token: &Value) {
    assert!(!state.to_string().contains(token.as_str().unwrap()));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn creates_room_and_keeps_viewer_and_player_data_private() {
    let server = Server::start().await;
    let mut host = server.connect();
    let mut player = server.connect();
    let mut viewer = server.connect();
    let (host_ready, host_state) = create_room(&mut host);
    let room_code = &host_ready["room_code"];
    assert_eq!(room_code.as_str().unwrap().len(), 6);
    assert_eq!(host_ready["host_token"].as_str().unwrap().len(), 32);
    assert_eq!(host_ready["session_token"].as_str().unwrap().len(), 32);
    assert_eq!(get_ticket_ids(&host_state).len(), 6);

    let (player_ready, player_state) = join_room(&mut player, room_code, "player");
    assert_eq!(player_ready["host_token"], Value::Null);
    let (viewer_ready, viewer_state) = join_room(&mut viewer, room_code, "viewer");
    assert_eq!(viewer_ready["role"], "viewer");
    assert_eq!(viewer_state["private"], Value::Null);
    for state in [&host_state, &player_state, &viewer_state] {
        assert_no_token(state, &host_ready["session_token"]);
        assert_no_token(state, &host_ready["host_token"]);
        assert_no_token(state, &player_ready["session_token"]);
    }
    assert_ne!(get_ticket_ids(&player_state), get_ticket_ids(&host_state));
    let result = viewer.request(json!({"type":"send_reaction","reaction":"heart"}));
    assert_eq!(result["code"], "FORBIDDEN");
    let result =
        player.request(json!({"type":"start_round","host_token":host_ready["host_token"]}));
    assert_eq!(result["code"], "FORBIDDEN");
    assert_eq!(
        player.request(json!({"type":"send_reaction","reaction":"heart"}))["type"],
        "ack"
    );
    assert_eq!(
        viewer.read_until(|value| value["type"] == "reaction")["reaction"],
        "heart"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn reconnect_restores_selection_and_replaces_old_socket() {
    let server = Server::start().await;
    let mut host = server.connect();
    let (ready, state) = create_room(&mut host);
    let selection = &get_ticket_ids(&state)[..2];
    assert_eq!(
        host.request(json!({"type":"select_tickets","ticket_ids":selection}))["type"],
        "ack"
    );
    drop(host);

    let mut restored = server.connect();
    let request = json!({"type":"resume_session","session_token":ready["session_token"],"room_code":ready["room_code"]});
    let resumed = restored.request(request.clone());
    assert_eq!(resumed["participant_id"], ready["participant_id"]);
    assert_ne!(resumed["host_token"], ready["host_token"]);
    let snapshot = restored.read_state(|room| room["phase"] == "lobby");
    assert_eq!(
        snapshot["private"]["ticket_selection"]["selected_ticket_ids"],
        json!(selection)
    );
    assert_eq!(
        restored.request(json!({"type":"start_round","host_token":ready["host_token"]}))["code"],
        "INVALID_HOST_TOKEN"
    );

    let mut replacement = server.connect();
    let again = replacement.request(request);
    assert_eq!(again["role"], "host");
    assert_ne!(again["host_token"], resumed["host_token"]);
    let (opcode, _) = restored.read_frame().unwrap();
    assert_eq!(opcode, 8);
    assert_eq!(
        replacement.request(json!({"type":"start_round","host_token":again["host_token"]}))["code"],
        "NOT_READY"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn host_handoff_is_private_and_stale_host_cannot_act() {
    let server = Server::start().await;
    let mut host = server.connect();
    let mut player = server.connect();
    let mut viewer = server.connect();
    let (ready, _) = create_room(&mut host);
    let (joined, _) = join_room(&mut player, &ready["room_code"], "player");
    join_room(&mut viewer, &ready["room_code"], "viewer");

    drop(host);
    let disconnected = player.read_state(|room| room["host_transfer_at_ms"].is_number());
    assert_eq!(
        disconnected["room"]["participants"][0]["is_connected"],
        false
    );
    server.advance_to(60_000);
    let grant = player.read_until(|value| value["type"] == "host_granted");
    assert_ne!(grant["host_token"], ready["host_token"]);
    let public = viewer.read_state(|room| {
        room["participants"]
            .as_array()
            .unwrap()
            .iter()
            .any(|member| {
                member["participant_id"] == joined["participant_id"] && member["role"] == "host"
            })
    });
    assert_no_token(&public, &grant["host_token"]);

    let mut old = server.connect();
    let resumed = old.request(json!({"type":"resume_session","session_token":ready["session_token"],"room_code":ready["room_code"]}));
    assert_eq!(resumed["role"], "player");
    assert_eq!(resumed["host_token"], Value::Null);
    assert_eq!(
        old.request(json!({"type":"end_session","host_token":ready["host_token"]}))["code"],
        "FORBIDDEN"
    );
    let response = player.request(
        json!({"type":"transfer_host","host_token":grant["host_token"],
        "participant_id":ready["participant_id"]}),
    );
    assert_eq!(response["type"], "ack");
    assert_ne!(
        old.read_until(|value| value["type"] == "host_granted")["host_token"],
        ready["host_token"]
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn rejects_binary_unknown_commands_rate_and_oversize() {
    let server = Server::start().await;
    let mut socket = server.connect();
    socket.send_binary(b"binary");
    assert_eq!(socket.read_until(|_| true)["code"], "INVALID_MESSAGE");
    assert_eq!(
        socket.request(json!({"type":"bogus"}))["code"],
        "UNKNOWN_TYPE"
    );
    for _ in 0..10 {
        assert_eq!(
            socket.request(json!({"type":"start_round","host_token":"absent"}))["code"],
            "NOT_IN_ROOM"
        );
    }
    assert_eq!(
        socket.request(json!({"type":"bogus"}))["code"],
        "RATE_LIMITED"
    );

    let mut other = server.connect();
    other.send_text(&" ".repeat(4_096 + 1));
    if let Ok((opcode, _)) = other.read_frame() {
        assert_eq!(opcode, 8);
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn rate_limited_reply_keeps_readable_request_id_for_invalid_command() {
    let server = Server::start().await;
    let mut socket = server.connect();

    let invalid = json!({"type":"create_room"});
    assert_eq!(socket.request(invalid.clone())["code"], "INVALID_MESSAGE");
    for _ in 1..12 {
        assert_eq!(
            socket.request(json!({"type":"bogus"}))["code"],
            "UNKNOWN_TYPE"
        );
    }

    socket.send_text(r#"{"type":"create_room","request_id":"missing-name"}"#);
    let response = socket.read_until(|message| message["type"] == "error");
    assert_eq!(response["code"], "RATE_LIMITED");
    assert_eq!(response["request_id"], "missing-name");

    server.advance_to(1_000);
    assert_eq!(socket.request(invalid)["code"], "INVALID_MESSAGE");
}

#[tokio::test(flavor = "multi_thread")]
async fn websocket_upgrade_allows_same_host_and_rejects_cross_origin() {
    use std::io::{BufRead, BufReader, Write};
    use std::net::TcpStream;

    let server = Server::start().await;
    let address = server.address;
    for (origin, status) in [
        (format!("http://{address}"), "101"),
        (format!("https://{address}"), "101"),
        ("https://other.example".to_owned(), "403"),
        ("null".to_owned(), "403"),
    ] {
        let mut socket = TcpStream::connect(address).unwrap();
        socket
            .set_read_timeout(Some(Duration::from_secs(3)))
            .unwrap();
        write!(
            socket,
            "GET /ws HTTP/1.1\r\nHost: {address}\r\nOrigin: {origin}\r\nConnection: Upgrade\r\nUpgrade: websocket\r\nSec-WebSocket-Version: 13\r\nSec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ==\r\n\r\n"
        )
        .unwrap();
        let mut line = String::new();
        BufReader::new(socket).read_line(&mut line).unwrap();
        assert!(
            line.starts_with(&format!("HTTP/1.1 {status} ")),
            "{origin}: {line}"
        );
    }
}
