function isLiveTransition(previous, next, isRestoring) {
  return Boolean(previous && !isRestoring && next.room.round_id &&
    previous.room.room_code === next.room.room_code && previous.room.round_id === next.room.round_id);
}

export function isWinningTransition(previous, next, isRestoring) {
  return isLiveTransition(previous, next, isRestoring) && previous.room.phase !== "finished" &&
    next.room.phase === "finished" && Boolean(next.room.round_result?.winners?.length);
}

export function showStateEffects(main, previous, next, isRestoring) {
  if (!isLiveTransition(previous,next,isRestoring) ||
      matchMedia("(prefers-reduced-motion: reduce)").matches) return;
  const oldMarkers = previous.private?.markers ?? [];
  const newMarkers = next.private?.markers ?? [];
  for (const marker of newMarkers) {
    if (oldMarkers.some(old => old.ticket_id === marker.ticket_id && old.number === marker.number)) continue;
    const button = [...main.querySelectorAll('[data-action="marker"]')].find(element =>
      element.dataset.ticket === marker.ticket_id && Number(element.dataset.number) === marker.number);
    button?.closest(".ticket-cell")?.classList.add("is-marker-dropping");
  }
  if (!isWinningTransition(previous,next,isRestoring)) return;
  const confetti = document.createElement("div");
  confetti.className = "app-confetti";
  confetti.setAttribute("aria-hidden", "true");
  for (let index = 0; index < 24; index++) {
    const piece = document.createElement("span");
    piece.style.setProperty("--piece-x", `${(index * 37) % 100}%`);
    piece.style.setProperty("--piece-delay", `${(index % 6) * 0.12}s`);
    piece.style.setProperty("--piece-drift", `${(index % 5 - 2) * 22}px`);
    confetti.append(piece);
  }
  document.body.append(confetti);
  setTimeout(() => confetti.remove(), 3500);
}
