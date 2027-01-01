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

function createBrowserAudioContext() {
  const AudioContext = globalThis.AudioContext ?? globalThis.webkitAudioContext;
  return AudioContext ? new AudioContext() : null;
}

function createBufferedAudio(context, url, fetchAudio) {
  const request = new AbortController();
  let source = null;

  async function play() {
    const response = await fetchAudio(url, { signal: request.signal });
    if (!response.ok || request.signal.aborted) return;
    const buffer = await context.decodeAudioData(await response.arrayBuffer());
    if (request.signal.aborted) return;

    const nextSource = context.createBufferSource();
    nextSource.buffer = buffer;
    nextSource.connect(context.destination);
    nextSource.onended = () => {
      nextSource.disconnect();
      if (source === nextSource) source = null;
    };
    nextSource.start();
    source = nextSource;
  }

  function pause() {
    request.abort();
    if (!source) return;
    source.onended = null;
    source.stop();
    source.disconnect();
    source = null;
  }
  return { play, pause };
}

export function createDrawAudio({
  createAudio = source => new Audio(source),
  createContext = createBrowserAudioContext,
  fetchAudio = (...args) => fetch(...args),
  isMock = false
} = {}) {
  let audio = null;
  let context = null;

  function unlock() {
    if (isMock) return Promise.resolve();
    try {
      context ??= createContext();
      if (context && context.state !== "running") {
        // Safari requires this call to start inside the trusted click handler.
        return Promise.resolve(context.resume()).catch(() => {});
      }
    } catch {
      context = null;
    }
    return Promise.resolve();
  }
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
      const url = `/so/${number}.mp3`;
      audio = context?.state === "running"
        ? createBufferedAudio(context, url, fetchAudio)
        : createAudio(url);
      const current = audio;
      // Missing recordings and autoplay restrictions must never block the game.
      current.addEventListener?.("error", () => { if (audio === current) stop(); }, { once: true });
      Promise.resolve(current.play()).catch(() => { if (audio === current) stop(); });
    } catch {
      stop();
    }
  }
  return { unlock, update, stop };
}
