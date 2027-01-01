mod sessions;

use std::collections::BTreeSet;

use super::*;

fn make_room() -> Room {
    let mut room = Room::new(" a123b4 ", "host", " An ", 123).unwrap();
    room.join("p", "Bình", Role::Player, 0).unwrap();
    room
}

fn select_first(room: &mut Room, id: &str, now_ms: u64) -> String {
    let ticket_id = room
        .get_private_state(id)
        .unwrap()
        .ticket_selection
        .unwrap()
        .offers()[0]
        .ticket_id
        .clone();
    room.select_tickets(id, std::slice::from_ref(&ticket_id), now_ms)
        .unwrap();
    ticket_id
}

fn start_room(room: &mut Room, config: RoundConfig) {
    room.set_round_config("host", config, 0).unwrap();
    select_first(room, "host", 0);
    select_first(room, "p", 0);
    room.start_round("host", "r", 456, 0).unwrap();
}

#[test]
fn ten_thousand_seeded_tickets_are_valid() {
    let bounds = [
        (1, 9),
        (10, 19),
        (20, 29),
        (30, 39),
        (40, 49),
        (50, 59),
        (60, 69),
        (70, 79),
        (80, 90),
    ];
    let mut previous = None;
    let mut differed = false;
    for seed in 0..10_000 {
        let ticket = Ticket::generate(format!("t{seed}"), seed);
        let mut numbers = BTreeSet::new();

        for row in &ticket.cells {
            assert_eq!(row.iter().flatten().count(), 5, "seed {seed}");
            for (cell, (min, max)) in row.iter().zip(bounds) {
                if let Some(number) = cell {
                    assert!((min..=max).contains(number), "seed {seed}");
                    assert!(numbers.insert(*number), "seed {seed}, repeated {number}");
                }
            }
        }
        assert_eq!(numbers.len(), 45);
        differed |= previous.is_some_and(|previous| previous != ticket.cells);
        previous = Some(ticket.cells);
    }
    assert!(differed);
    assert_eq!(
        Ticket::generate("same".into(), 17),
        Ticket::generate("same".into(), 17)
    );
}

#[test]
fn lobby_validates_config_selection_permissions_and_readiness() {
    let mut room = make_room();
    assert_eq!(room.get_room_code(), "A123B4");
    assert_eq!(room.get_participants().next().unwrap().name, "An");
    assert_eq!(
        room.start_round("host", "r", 1, 0),
        Err(GameError::NotReady)
    );
    assert_eq!(
        room.set_round_config("p", RoundConfig::default(), 0),
        Err(GameError::Forbidden)
    );
    for interval in [4_999, 10_001] {
        assert_eq!(
            room.set_round_config(
                "host",
                RoundConfig {
                    normal_draw_interval_ms: interval,
                    ..RoundConfig::default()
                },
                0
            ),
            Err(GameError::InvalidInput)
        );
    }
    for interval in [5_000, 10_000] {
        assert!(room
            .set_round_config(
                "host",
                RoundConfig {
                    normal_draw_interval_ms: interval,
                    ..RoundConfig::default()
                },
                0
            )
            .is_ok());
    }
    assert_eq!(
        room.select_tickets("host", &[], 0),
        Err(GameError::InvalidTicketSelection)
    );
    let host_ticket = select_first(&mut room, "host", 0);
    assert_eq!(
        room.select_tickets("host", &[host_ticket.clone(), host_ticket.clone()], 0),
        Err(GameError::InvalidTicketSelection)
    );
    assert_eq!(
        room.select_tickets("p", &[host_ticket], 0),
        Err(GameError::InvalidTicketSelection)
    );
    let ids: Vec<_> = room
        .get_private_state("p")
        .unwrap()
        .ticket_selection
        .unwrap()
        .offers()
        .iter()
        .map(|ticket| ticket.ticket_id.clone())
        .collect();
    assert_eq!(
        room.select_tickets("p", &ids[..4], 0),
        Err(GameError::InvalidTicketSelection)
    );
    assert!(room.select_tickets("p", &ids[..3], 0).is_ok());
    room.set_waiting("p", true, 0).unwrap();
    let revision = room.get_revision();
    room.set_waiting("p", true, 0).unwrap();
    assert_eq!(room.get_revision(), revision);
    assert_eq!(
        room.start_round("host", "r", 1, 0),
        Err(GameError::NotReady)
    );
    room.set_waiting("p", false, 0).unwrap();
    assert!(room.start_round("host", "r", 1, 0).is_ok());
    assert_eq!(room.get_next_draw_at_ms(), Some(10_000));
}

#[test]
fn seeded_draws_are_permutations_and_exhaustion_waits_one_interval() {
    for mode in [Mode::Traditional, Mode::DoubleKinh, Mode::FullTicket] {
        let mut room = make_room();
        let mut identical = make_room();
        let config = RoundConfig {
            mode,
            is_speed_enabled: true,
            is_golden_goat_enabled: true,
            ..RoundConfig::default()
        };
        start_room(&mut room, config);
        start_room(&mut identical, config);
        assert_eq!(room.get_revealed_golden_number(), None);
        assert_eq!(room.get_next_draw_at_ms(), Some(3_000));
        room.advance(2_999);
        assert!(room.get_draws().is_empty());
        for index in 1..=90 {
            room.advance(index * 3_000);
            identical.advance(index * 3_000);
        }
        assert_eq!(room.get_draws(), identical.get_draws());
        assert_eq!(
            room.get_draws()
                .iter()
                .map(|draw| draw.number)
                .collect::<BTreeSet<_>>(),
            (1..=90).collect()
        );
        assert_eq!(
            room.get_draws()
                .iter()
                .filter(|draw| draw.is_golden)
                .count(),
            1
        );
        assert!(room.get_revealed_golden_number().is_some());
        room.advance(272_999);
        assert_eq!(room.get_phase(), Phase::Playing);
        room.advance(273_000);
        assert_eq!(
            room.get_round_result().unwrap().reason,
            FinishReason::NumbersExhausted
        );
        assert_eq!(room.get_pot_points(), 20);
        room.return_to_lobby("host", 273_000).unwrap();
        assert_eq!(room.get_phase(), Phase::Lobby);
        assert_eq!(room.get_pot_points(), 20);
        assert!(room.get_draws().is_empty());
        assert!(room
            .get_private_state("p")
            .unwrap()
            .ticket_selection
            .unwrap()
            .selected_ticket_ids()
            .is_empty());
    }
}

#[test]
fn markers_use_owned_selected_tickets_actual_draws_and_survive_session_resume() {
    let mut room = make_room();
    start_room(&mut room, RoundConfig::default());
    let own = room
        .get_private_state("p")
        .unwrap()
        .ticket_selection
        .unwrap()
        .offers()[0]
        .clone();
    let foreign = room
        .get_private_state("host")
        .unwrap()
        .ticket_selection
        .unwrap()
        .offers()[0]
        .ticket_id
        .clone();
    let number = own
        .cells
        .iter()
        .flatten()
        .flatten()
        .copied()
        .next()
        .unwrap();
    assert_eq!(
        room.set_number_marker("p", "r", (&own.ticket_id, number), true, 0),
        Err(GameError::InvalidMarker)
    );
    let now_ms = (1..=90)
        .map(|index| index * 7_000)
        .find(|&now_ms| {
            room.advance(now_ms);
            room.get_draws().last().unwrap().number == number
        })
        .unwrap();
    assert_eq!(
        room.set_number_marker("p", "r", (&foreign, number), true, now_ms),
        Err(GameError::InvalidMarker)
    );
    room.set_number_marker("p", "r", (&own.ticket_id, number), true, now_ms)
        .unwrap();
    let revision = room.get_revision();
    room.set_number_marker("p", "r", (&own.ticket_id, number), true, now_ms)
        .unwrap();
    assert_eq!(room.get_revision(), revision);
    room.disconnect("p", now_ms).unwrap();
    room.reconnect("p", now_ms + 1).unwrap();
    let private = room.get_private_state("p").unwrap();
    assert_eq!(
        private.markers,
        vec![NumberMarker {
            participant_id: "p",
            ticket_id: &own.ticket_id,
            number
        }]
    );
    assert!(room.get_private_state("host").unwrap().markers.is_empty());
}
