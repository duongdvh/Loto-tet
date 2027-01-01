use loto_core::{
    Award, AwardKind, Draw, FinishReason, Mode, Participant, Phase, PrivateState, Reaction, Role,
    Room, RoundResult, Ticket, Winner,
};
use serde_json::{json, Value};

use super::Clock;

pub(super) fn get_role_name(role: Role) -> &'static str {
    match role {
        Role::Host => "host",
        Role::Player => "player",
        Role::Viewer => "viewer",
    }
}

pub(super) fn get_reaction_name(reaction: Reaction) -> &'static str {
    match reaction {
        Reaction::Clap => "clap",
        Reaction::Laugh => "laugh",
        Reaction::Wow => "wow",
        Reaction::Heart => "heart",
    }
}

fn get_mode_name(mode: Mode) -> &'static str {
    match mode {
        Mode::Traditional => "traditional",
        Mode::DoubleKinh => "double_kinh",
        Mode::FullTicket => "full_ticket",
    }
}

fn get_phase_name(phase: Phase) -> &'static str {
    match phase {
        Phase::Lobby => "lobby",
        Phase::Playing => "playing",
        Phase::Claiming => "claiming",
        Phase::Finished => "finished",
    }
}

pub(super) fn build_public_state(room: &Room, clock: &Clock) -> Value {
    let cfg = room.get_round_config();
    let window = room.get_claim_window().map(|window| {
        json!({
            "draw_index":window.draw_index,"closes_at_ms":clock.to_unix_ms(window.closes_at_ms)
        })
    });
    json!({
        "room_code":room.get_room_code(),"revision":room.get_revision(),"phase":get_phase_name(room.get_phase()),
        "round_config":{"mode":get_mode_name(cfg.mode),"normal_draw_interval_ms":cfg.normal_draw_interval_ms,
            "is_speed_enabled":cfg.is_speed_enabled,"is_golden_goat_enabled":cfg.is_golden_goat_enabled},
        "round_id":room.get_round_id(),"participants":room.get_participants().map(build_participant).collect::<Vec<_>>(),
        "active_player_ids":room.get_active_player_ids().collect::<Vec<_>>(),
        "draw_interval_ms":cfg.get_draw_interval_ms(),
        "next_draw_at_ms":room.get_next_draw_at_ms().map(|ms|clock.to_unix_ms(ms)),
        "is_paused_for_host":room.is_paused_for_host(),
        "host_transfer_at_ms":room.get_host_transfer_at_ms().map(|ms|clock.to_unix_ms(ms)),
        "draws":room.get_draws().iter().map(|draw|build_draw(draw,clock)).collect::<Vec<_>>(),
        "golden_number":room.get_revealed_golden_number(),"claim_window":window,"pot_points":room.get_pot_points(),
        "round_result":room.get_round_result().map(build_result),
        "awards":room.get_awards().unwrap_or_default().iter().map(build_award).collect::<Vec<_>>(),
        "is_session_ended":room.get_awards().is_some()
    })
}

pub(super) fn build_private_state(state: PrivateState<'_>) -> Value {
    let tickets = state.ticket_selection.map(|selection| {
        json!({
            "offers":selection.offers().iter().map(build_ticket).collect::<Vec<_>>(),
            "selected_ticket_ids":selection.selected_ticket_ids(),
        })
    });
    let markers: Vec<_> = state.markers.iter().map(|marker| json!({
        "participant_id":marker.participant_id,"ticket_id":marker.ticket_id,"number":marker.number
    })).collect();
    json!({"ticket_selection":tickets,"markers":markers,
           "claim_locked_until_draw_index":state.claim_locked_until_draw_index,"challenge":state.challenge})
}

fn build_participant(p: &Participant) -> Value {
    json!({"participant_id":p.participant_id,"name":p.name,"role":get_role_name(p.role),
           "is_connected":p.is_connected,"is_waiting":p.is_waiting,"score_points":p.score_points,
           "wins":p.wins,"full_ticket_wins":p.full_ticket_wins})
}

fn build_draw(draw: &Draw, clock: &Clock) -> Value {
    json!({"draw_index":draw.draw_index,"number":draw.number,
           "drawn_at_ms":clock.to_unix_ms(draw.drawn_at_ms),"is_golden":draw.is_golden})
}

fn build_ticket(ticket: &Ticket) -> Value {
    json!({"ticket_id":ticket.ticket_id,"cells":ticket.cells})
}

fn build_award(award: &Award) -> Value {
    let kind = match award.kind {
        AwardKind::TopScore => "top_score",
        AwardKind::MostWins => "most_wins",
        AwardKind::MostFullTickets => "most_full_tickets",
    };
    json!({"kind":kind,"label":award.label,"participant_ids":award.participant_ids,"value":award.value})
}

fn build_result(result: &RoundResult) -> Value {
    let reason = match result.reason {
        FinishReason::Claimed => "claimed",
        FinishReason::NumbersExhausted => "numbers_exhausted",
    };
    json!({"round_id":result.round_id,"reason":reason,"draw_index":result.draw_index,
           "winners":result.winners.iter().map(build_winner).collect::<Vec<_>>()})
}

fn build_winner(winner: &Winner) -> Value {
    json!({"participant_id":winner.participant_id,"ticket_ids":winner.ticket_ids,
           "has_full_ticket":winner.has_full_ticket,"base_points":winner.base_points,
           "golden_bonus_points":winner.golden_bonus_points,"pot_points":winner.pot_points,
           "awarded_points":winner.awarded_points})
}
