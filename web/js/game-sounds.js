const EFFECTS = {
  win: [[490, 0, .14], [745, .08, .24]],
  challenge: [[285, 0, .1], [165, .08, .11]]
};

function createBrowserContext() {
  const AudioContext = globalThis.AudioContext ?? globalThis.webkitAudioContext;
  return AudioContext ? new AudioContext() : null;
}

export function createGameSounds({isEnabled = true, createContext = createBrowserContext} = {}) {
  let context = null;
  const active = new Set();

  function unlock() {
    if (!isEnabled) return;
    try {
      context ??= createContext();
      if (context && context.state !== "running") void context.resume().catch(() => {});
    } catch { context = null; }
  }

  function stop() {
    for (const voice of active) {
      voice.oscillator.onended = null;
      voice.oscillator.stop();
      voice.oscillator.disconnect();
      voice.gain.disconnect();
    }
    active.clear();
  }

  function play(kind) {
    if (!isEnabled || context?.state !== "running" || !EFFECTS[kind]) return;
    stop();
    for (const [frequency, delay, duration] of EFFECTS[kind]) {
      const oscillator = context.createOscillator(), gain = context.createGain();
      const start = context.currentTime + delay, end = start + duration;
      oscillator.frequency.value = frequency;
      oscillator.connect(gain);
      gain.connect(context.destination);
      gain.gain.setValueAtTime(0, start);
      gain.gain.linearRampToValueAtTime(.08, start + .018);
      gain.gain.exponentialRampToValueAtTime(.001, end);
      const voice = {oscillator, gain};
      active.add(voice);
      oscillator.onended = () => {
        active.delete(voice);
        oscillator.disconnect();
        gain.disconnect();
      };
      oscillator.start(start);
      oscillator.stop(end);
    }
  }

  function setEnabled(value) {
    isEnabled = value;
    if (value) unlock();
    else stop();
  }

  return {unlock, play, setEnabled, stop};
}
