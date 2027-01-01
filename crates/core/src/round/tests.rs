use super::*;

fn make_tickets() -> Vec<Ticket> {
    (1..=2)
        .map(|index| Ticket::generate(format!("t{index}"), 123))
        .collect()
}

fn make_round(mode: Mode, is_golden: bool) -> Round {
    let players = ["a", "b", "c"]
        .into_iter()
        .map(|id| {
            let mut tickets = make_tickets();
            // Unequal ticket contents make mixed valid and invalid claims testable.
            if id == "b" {
                tickets[1] = Ticket::generate("t2".into(), 456);
            }
            (
                id.into(),
                RoundPlayer {
                    tickets,
                    ..RoundPlayer::default()
                },
            )
        })
        .collect();
    Round::new(
        "round".into(),
        RoundConfig {
            mode,
            is_golden_goat_enabled: is_golden,
            ..RoundConfig::default()
        },
        players,
        4,
        0,
    )
}

fn set_draw_at_threshold(round: &mut Round, row_count: usize) -> u8 {
    let ticket = &round.players["a"].tickets[0];
    let numbers: Vec<_> = ticket.cells[..row_count]
        .iter()
        .flatten()
        .flatten()
        .copied()
        .collect();
    let number = *numbers.last().unwrap();
    round.drawn = numbers
        .iter()
        .fold(0, |mask, &value| mask | number_bit(value));
    round.draws = numbers
        .iter()
        .enumerate()
        .map(|(index, &number)| Draw {
            draw_index: index as u8 + 1,
            number,
            drawn_at_ms: 0,
            is_golden: Some(number) == round.golden_number,
        })
        .collect();
    assert_eq!(round.draws.last().unwrap().number, number);
    numbers.len() as u8
}

#[test]
fn modes_require_one_two_or_nine_rows_on_current_draw() {
    for (mode, rows) in [
        (Mode::Traditional, 1),
        (Mode::DoubleKinh, 2),
        (Mode::FullTicket, 9),
    ] {
        let mut round = make_round(mode, false);
        let draw_index = set_draw_at_threshold(&mut round, rows);
        let id = "t1".to_owned();
        assert_eq!(
            round.claim("a", "old", draw_index, std::slice::from_ref(&id), 10),
            Err(GameError::StaleDraw)
        );
        assert_eq!(
            round.claim("a", "round", draw_index - 1, std::slice::from_ref(&id), 10),
            Err(GameError::StaleDraw)
        );
        assert_eq!(
            round.claim("a", "round", draw_index, &[id], 10),
            Ok((ClaimOutcome::Accepted, true))
        );
    }
}

#[test]
fn old_kinh_cannot_be_claimed_on_new_draw() {
    let mut round = make_round(Mode::Traditional, false);
    let index = set_draw_at_threshold(&mut round, 1) + 1;
    let number = (1..=90)
        .find(|&number| round.drawn & number_bit(number) == 0)
        .unwrap();
    round.drawn |= number_bit(number);
    round.draws.push(Draw {
        draw_index: index,
        number,
        drawn_at_ms: 3,
        is_golden: false,
    });
    assert!(matches!(
        round.claim("a", "round", index, &["t1".into()], 3),
        Ok((ClaimOutcome::FalseClaim { .. }, true))
    ));
}

#[test]
fn three_winners_share_integer_points_and_count_each_player_once() {
    let mut round = make_round(Mode::Traditional, false);
    let index = set_draw_at_threshold(&mut round, 1);
    assert_eq!(
        round.claim("a", "round", index, &["t1".into()], 1),
        Ok((ClaimOutcome::Accepted, true))
    );
    assert_eq!(
        round.claim("a", "round", index, &["t1".into()], 2),
        Ok((ClaimOutcome::Accepted, false))
    );
    assert_eq!(
        round.claim("a", "round", index, &["t2".into()], 3),
        Ok((ClaimOutcome::Accepted, true))
    );
    assert_eq!(
        round.claim("b", "round", index, &["t1".into(), "t2".into()], 5_000),
        Ok((ClaimOutcome::Accepted, true))
    );
    assert_eq!(
        round.claim("c", "round", index, &["t1".into()], 5_000),
        Ok((ClaimOutcome::Accepted, true))
    );
    let mut pot = 20;
    assert!(!round.advance(5_000, &mut pot));
    assert!(round.advance(5_001, &mut pot));
    assert!(!round.advance(5_002, &mut pot));
    let winners = &round.result.as_ref().unwrap().winners;
    assert_eq!(winners.len(), 3);
    assert_eq!(winners[0].ticket_ids.len(), 2);
    assert_eq!(winners[1].ticket_ids, BTreeSet::from(["t1".into()]));
    assert!(winners.iter().all(|winner| winner.awarded_points == 33));
    assert_eq!(pot, 21);
    assert_eq!(
        round.claim("a", "round", index, &["t1".into()], 5_001),
        Err(GameError::StaleDraw)
    );
}

#[test]
fn golden_bonus_excludes_pot_and_full_ticket_keeps_pot_remainder() {
    let mut round = make_round(Mode::FullTicket, true);
    let number = round.players["a"].tickets[0].cells[8]
        .iter()
        .flatten()
        .last()
        .copied();
    round.golden_number = number;
    let index = set_draw_at_threshold(&mut round, 9);
    for id in ["a", "b", "c"] {
        assert_eq!(
            round.claim(id, "round", index, &["t1".into()], 0),
            Ok((ClaimOutcome::Accepted, true))
        );
    }
    let mut pot = 21;
    assert!(round.advance(5_000, &mut pot));
    let winners = &round.result.as_ref().unwrap().winners;
    assert!(winners.iter().all(|winner| winner.has_full_ticket
        && winner.base_points == 33
        && winner.golden_bonus_points == 33
        && winner.pot_points == 7
        && winner.awarded_points == 73));
    assert_eq!(pot, 1);
}

#[test]
fn false_claim_locks_until_next_draw_without_canceling_accepted_ticket() {
    let mut round = make_round(Mode::Traditional, false);
    let index = set_draw_at_threshold(&mut round, 1);
    assert_eq!(
        round.claim("b", "round", index, &["t1".into()], 0),
        Ok((ClaimOutcome::Accepted, true))
    );
    assert_eq!(
        round.claim("b", "round", index, &["t2".into()], 1),
        Ok((
            ClaimOutcome::FalseClaim {
                challenge: FALSE_CLAIM_CHALLENGE
            },
            true
        ))
    );
    assert_eq!(
        round.claim("b", "round", index, &["t1".into()], 2),
        Err(GameError::ClaimLocked)
    );
    round.advance(5_000, &mut 0);
    assert_eq!(round.result.unwrap().winners[0].participant_id, "b");

    let mut round = make_round(Mode::FullTicket, false);
    let mut pot = 0;
    round.advance(7_000, &mut pot);
    assert!(matches!(
        round.claim("a", "round", 1, &["t1".into()], 7_000),
        Ok((ClaimOutcome::FalseClaim { .. }, true))
    ));
    assert_eq!(round.players["a"].claim_locked_until_draw_index, Some(2));
    round.advance(14_000, &mut pot);
    assert_eq!(round.players["a"].claim_locked_until_draw_index, None);
}

#[test]
fn last_number_can_open_a_full_five_second_window() {
    let mut round = make_round(Mode::FullTicket, false);
    let last_number = round.players["a"].tickets[0]
        .cells
        .iter()
        .flatten()
        .flatten()
        .copied()
        .next()
        .unwrap();
    let last_position = round
        .draw_order
        .iter()
        .position(|&number| number == last_number)
        .unwrap();
    round.draw_order.swap(last_position, 89);
    let mut pot = 20;
    for index in 1..=90 {
        assert!(round.advance(7_000 * index, &mut pot));
    }
    assert!(round
        .claim("a", "round", 90, &["t1".into()], 636_999)
        .is_ok());
    assert!(!round.advance(641_998, &mut pot));
    assert!(round.advance(641_999, &mut pot));
    assert_eq!(round.result.unwrap().reason, FinishReason::Claimed);
}

#[test]
fn accepted_claim_pauses_draws_even_if_host_resumes() {
    let mut round = make_round(Mode::Traditional, false);
    let index = set_draw_at_threshold(&mut round, 1);
    round.pause_draws(1);
    assert!(round
        .claim("a", "round", index, &["t1".into()], 100)
        .is_ok());
    round.pause_draws(200);
    round.resume_draws(300);
    assert_eq!(round.next_draw_at_ms, None);
    assert!(round.advance(5_100, &mut 20));
}
