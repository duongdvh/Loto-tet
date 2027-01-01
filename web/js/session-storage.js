export function getStoredSession(session) {
  const {room_code, participant_id, role, session_token} = session;
  return {room_code, participant_id, role, session_token};
}
