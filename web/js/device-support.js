export function createWakeLockController(navigatorObject = navigator, documentObject = document) {
  let isActive = false, isPending = false, wakeLock = null;
  async function refresh() {
    if (!isActive || documentObject.visibilityState !== "visible") {
      const previous = wakeLock; wakeLock = null;
      try { await previous?.release(); } catch { /* Device may already release it. */ }
      return;
    }
    if (wakeLock || isPending || typeof navigatorObject.wakeLock?.request !== "function") return;
    isPending = true;
    let hasReleasedObsoleteLock = false;
    try {
      const lock = await navigatorObject.wakeLock.request("screen");
      if (!isActive || documentObject.visibilityState !== "visible") {
        hasReleasedObsoleteLock = true;
        await lock.release();
        return;
      }
      wakeLock = lock;
      lock.addEventListener("release", () => { if (wakeLock === lock) wakeLock = null; }, {once:true});
    } catch { /* Unsupported, low battery, or blocked: keep playing. */ }
    finally {
      isPending = false;
      if (hasReleasedObsoleteLock && isActive && documentObject.visibilityState === "visible") {
        await refresh();
      }
    }
  }
  function setActive(value) {
    isActive = value;
    return refresh();
  }
  return {setActive, refresh};
}

export function vibrateClaim(navigatorObject = navigator) {
  try { navigatorObject.vibrate?.(60); } catch { /* Haptics are optional. */ }
}

export function shouldKeepScreenOn(room, isConnected) {
  return Boolean(isConnected && room && !room.is_session_ended &&
    ["playing","claiming"].includes(room.phase));
}
