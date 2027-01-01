import qrcode from "../vendor/qrcode-generator.js";

export function getInviteUrl(pageUrl, roomCode, isMock = false) {
  if (!/^[A-Z0-9]{6}$/.test(roomCode)) throw new Error("Invalid room code");
  const url = new URL(pageUrl);
  if (!["http:", "https:"].includes(url.protocol)) throw new Error("Invalid invite origin");
  url.username = ""; url.password = ""; url.pathname = "/"; url.search = ""; url.hash = "";
  url.searchParams.set("room", roomCode);
  if (isMock) url.searchParams.set("mock", "1");
  return url.href;
}

export function createQrMatrix(url) {
  const code = qrcode(0, "M");
  code.addData(url, "Byte");
  code.make();
  const size = code.getModuleCount();
  return Array.from({length:size}, (_, row) =>
    Array.from({length:size}, (_, column) => code.isDark(row,column)));
}

export function drawInviteQr(canvas, url) {
  const matrix = createQrMatrix(url);
  const quietZone = 4, modulePx = 6;
  const size = (matrix.length + quietZone * 2) * modulePx;
  canvas.width = size; canvas.height = size;
  const context = canvas.getContext("2d");
  if (!context) return false;
  context.fillStyle = "#fff"; context.fillRect(0,0,size,size);
  context.fillStyle = "#000";
  matrix.forEach((row,y) => row.forEach((isDark,x) => {
    if (isDark) context.fillRect((x+quietZone)*modulePx,(y+quietZone)*modulePx,modulePx,modulePx);
  }));
  return true;
}
