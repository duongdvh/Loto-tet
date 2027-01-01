export async function createTransport(isMock) {
  if (isMock) {
    const {MockSocket} = await import("./mock-server.js");
    return new MockSocket();
  }
  const url = new URL("/ws", window.location.href);
  url.protocol = location.protocol === "https:" ? "wss:" : "ws:";
  return new WebSocket(url);
}
