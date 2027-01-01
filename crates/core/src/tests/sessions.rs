use super::*;

#[test]
fn host_pause_uses_remaining_delay_and_handoff_uses_join_order() {
    let mut room = make_room();
    room.join("viewer", "Người xem", Role::Viewer, 0).unwrap();
    room.join("waiting", "Người chờ", Role::Player, 0).unwrap();
    room.set_waiting("waiting", true, 0).unwrap();
    start_room(&mut room, RoundConfig::default());
    room.disconnect("host", 2_000).unwrap();
    assert!(room.is_paused_for_host());
    assert_eq!(room.get_next_draw_at_ms(), None);
    room.reconnect("host", 3_000).unwrap();
    assert_eq!(room.get_next_draw_at_ms(), Some(8_000));
    room.disconnect("host", 4_000).unwrap();
    assert_eq!(room.get_host_transfer_at_ms(), Some(64_000));
    room.advance(63_999);
    assert!(room.get_draws().is_empty());
    room.reconnect("host", 64_000).unwrap();
    let roles: Vec<_> = room
        .get_participants()
        .map(|p| (p.participant_id.as_str(), p.role))
        .collect();
    assert_eq!(
        roles,
        [
            ("host", Role::Player),
            ("p", Role::Host),
            ("viewer", Role::Viewer),
            ("waiting", Role::Player)
        ]
    );
    assert_eq!(room.get_next_draw_at_ms(), Some(68_000));
    assert_eq!(
        room.get_active_player_ids().collect::<Vec<_>>(),
        ["host", "p"]
    );
    assert_eq!(
        room.transfer_host("p", "viewer", 65_000),
        Err(GameError::InvalidHostTarget)
    );
    room.transfer_host("p", "waiting", 65_000).unwrap();
    assert_eq!(
        room.get_active_player_ids().collect::<Vec<_>>(),
        ["host", "p"]
    );
}

#[test]
fn viewer_and_player_limits_expiry_and_reaction_cooldown() {
    let mut room = make_room();
    for id in ["v1", "v2", "v3"] {
        room.join(id, id, Role::Viewer, 0).unwrap();
    }
    assert!(room.get_private_state("v1").is_none());
    assert_eq!(
        room.send_reaction("v1", Reaction::Clap, 0),
        Err(GameError::Forbidden)
    );
    room.disconnect("v1", 0).unwrap();
    assert_eq!(
        room.join("v4", "X", Role::Viewer, 0),
        Err(GameError::RoomFull)
    );
    room.send_reaction("p", Reaction::Clap, 0).unwrap();
    assert_eq!(
        room.send_reaction("p", Reaction::Heart, 1_999),
        Err(GameError::RateLimited)
    );
    room.send_reaction("p", Reaction::Heart, 2_000).unwrap();
    for index in 0..48 {
        let id = format!("player{index}");
        room.join(&id, &id, Role::Player, 2_000).unwrap();
    }
    assert_eq!(
        room.join("extra", "X", Role::Player, 2_000),
        Err(GameError::RoomFull)
    );
    assert_eq!(
        room.reconnect("v1", 1_800_000),
        Err(GameError::InvalidSessionToken)
    );
    room.join("v4", "X", Role::Viewer, 1_800_000).unwrap();
}

#[test]
fn host_expiry_waits_for_eligible_player_and_all_expired_room_can_drop() {
    let mut room = Room::new("123456", "h", "Host", 123).unwrap();
    room.disconnect("h", 0).unwrap();
    room.advance(60_000);
    assert_eq!(room.get_host_transfer_at_ms(), Some(60_000));
    assert!(!room.can_drop(1_799_999));
    assert!(room.can_drop(1_800_000));
    room.join("new", "Mới", Role::Player, 1_800_000).unwrap();
    assert_eq!(
        room.get_participants()
            .find(|p| p.participant_id == "new")
            .unwrap()
            .role,
        Role::Host
    );
    assert_eq!(
        room.reconnect("h", 1_800_001),
        Err(GameError::InvalidSessionToken)
    );
}

#[test]
fn full_ticket_scores_once_and_awards_session_titles() {
    let mut room = make_room();
    start_room(
        &mut room,
        RoundConfig {
            mode: Mode::FullTicket,
            ..RoundConfig::default()
        },
    );
    let ticket = room
        .get_private_state("host")
        .unwrap()
        .ticket_selection
        .unwrap()
        .offers()[0]
        .clone();
    let mut numbers: BTreeSet<_> = ticket.cells.iter().flatten().flatten().copied().collect();
    let (now_ms, draw_index) = (1..=90)
        .find_map(|index| {
            let now_ms = index * 7_000;
            room.advance(now_ms);
            let draw = room.get_draws().last().unwrap();
            numbers.remove(&draw.number);
            numbers.is_empty().then_some((now_ms, draw.draw_index))
        })
        .unwrap();
    let ids = [ticket.ticket_id];
    assert_eq!(
        room.claim("host", "r", draw_index, &ids, now_ms),
        Ok(ClaimOutcome::Accepted)
    );
    room.disconnect("host", now_ms + 1).unwrap();
    assert_eq!(room.get_phase(), Phase::Claiming);
    room.advance(now_ms + 5_000);
    assert_eq!(
        room.claim("p", "r", draw_index, &ids, now_ms + 5_000),
        Err(GameError::StaleDraw)
    );
    room.reconnect("host", now_ms + 5_001).unwrap();
    let host = room.get_participants().next().unwrap();
    assert_eq!(
        (host.score_points, host.wins, host.full_ticket_wins),
        (120, 1, 1)
    );
    assert_eq!(room.get_pot_points(), 0);
    room.end_session("host", now_ms + 5_001).unwrap();
    let awards = room.get_awards().unwrap();
    assert_eq!(awards.len(), 3);
    assert!(awards.iter().all(|award| award.participant_ids == ["host"]));
    assert_eq!(
        room.return_to_lobby("host", now_ms + 5_002),
        Err(GameError::SessionEnded)
    );
    assert_eq!(
        room.join("late", "Muộn", Role::Player, now_ms + 5_002),
        Err(GameError::SessionEnded)
    );
    assert!(room
        .join("watch", "Xem", Role::Viewer, now_ms + 5_002)
        .is_ok());
}

#[test]
fn late_player_waits_without_offers_until_lobby_and_viewer_never_gets_private_state() {
    let mut room = make_room();
    start_room(&mut room, RoundConfig::default());
    room.join("late", "Đến muộn", Role::Player, 0).unwrap();
    room.join("screen", "Màn hình chung", Role::Viewer, 0)
        .unwrap();
    assert!(room
        .get_private_state("late")
        .unwrap()
        .ticket_selection
        .is_none());
    assert!(room.get_private_state("screen").is_none());
    assert_eq!(
        room.claim("late", "r", 1, &["foreign".into()], 7_000),
        Err(GameError::NotActivePlayer)
    );
    for index in 2..=91 {
        room.advance(index * 7_000);
    }
    room.return_to_lobby("host", 637_000).unwrap();
    let late = room
        .get_participants()
        .find(|member| member.participant_id == "late")
        .unwrap();
    assert!(late.is_waiting);
    let selection = room
        .get_private_state("late")
        .unwrap()
        .ticket_selection
        .unwrap();
    assert_eq!(selection.offers().len(), 6);
    assert!(selection.selected_ticket_ids().is_empty());
    assert!(room.get_private_state("screen").is_none());
}
