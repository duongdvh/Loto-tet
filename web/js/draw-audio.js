export function isSoundEnabled(role, preference = null) {
  return preference ?? role === "host";
}

export function getNewDrawNumber(previous, next, isAwaitingSnapshot = false) {
  if (!previous || isAwaitingSnapshot || previous.room_code !== next.room_code) return null;
  if (next.round_config.is_speed_enabled || !["playing", "claiming"].includes(next.phase)) return null;
  const draw = next.draws.at(-1);
  if (!draw || !Number.isInteger(draw.number) || draw.number < 1 || draw.number > 90) return null;
  if (previous.round_id !== next.round_id) {
    return previous.phase === "lobby" && draw.draw_index === 1 ? draw.number : null;
  }
  return draw.draw_index > (previous.draws.at(-1)?.draw_index ?? 0) ? draw.number : null;
}

export function createDrawAudio({ createAudio = source => new Audio(source), isMock = false } = {}) {
  let audio = null;
  function stop() {
    const current = audio;
    audio = null;
    current?.pause();
  }
  function update(previous, next, { role, preference, isAwaitingSnapshot }) {
    if (isMock || isAwaitingSnapshot || !isSoundEnabled(role, preference) ||
        next.round_config.is_speed_enabled || next.is_paused_for_host ||
        !["playing", "claiming"].includes(next.phase)) {
      stop();
      return;
    }
    const number = getNewDrawNumber(previous, next);
    if (number === null) return;
    stop();
    try {
      audio = createAudio(`/so/${number}.mp3`);
      const current = audio;
      // Missing recordings and autoplay restrictions must never block the game.
      current.addEventListener("error", () => { if (audio === current) stop(); }, { once: true });
      Promise.resolve(current.play()).catch(() => { if (audio === current) stop(); });
    } catch {
      stop();
    }
  }
  return { update, stop };
}
