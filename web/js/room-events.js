const REACTION_LABELS = { clap: "vỗ tay", laugh: "cười", wow: "ồ!", heart: "thả tim" };

export function getRoomEventMessage(message, room) {
  if (!room || room.is_session_ended) return null;
  const player = room.participants.find(item => item.participant_id === message.participant_id);
  const name = player?.name ?? "Người chơi";
  if (message.type === "reaction" && Object.hasOwn(REACTION_LABELS, message.reaction)) {
    return { kind: "reaction", text: `${name} ${REACTION_LABELS[message.reaction]}.` };
  }
  if (message.type === "claim_challenge" && message.round_id === room.round_id &&
      typeof message.challenge === "string" && message.challenge) {
    return { kind: "challenge", text: `${name} báo kinh sai: ${message.challenge}` };
  }
  return null;
}
