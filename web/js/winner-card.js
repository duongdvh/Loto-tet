const MODE_LABELS = {traditional:"Truyền thống",double_kinh:"Kinh đôi",full_ticket:"Full tờ"};
const CARD_SIZE_PX = 1080;

export function getWinnerCard(room, participantId) {
  if (room.phase !== "finished") return null;
  const winner = room.round_result?.winners.find(item => item.participant_id === participantId);
  const player = room.participants.find(item => item.participant_id === participantId);
  if (!winner || !player) return null;
  return {name:player.name, roomCode:room.room_code, mode:MODE_LABELS[room.round_config.mode],
    number:room.draws.at(-1)?.number??"–", points:winner.awarded_points,
    base:winner.base_points, bonus:winner.golden_bonus_points, pot:winner.pot_points};
}

function drawCenteredText(context, text, y, fontSize, family, color, weight = 700) {
  let size = fontSize;
  context.textAlign = "center"; context.textBaseline = "middle"; context.fillStyle = color;
  do {
    context.font = `${weight} ${size}px ${family}`;
    if (context.measureText(text).width <= 920 || size <= 24) break;
    size -= 2;
  } while (size > 0);
  context.fillText(text,CARD_SIZE_PX/2,y,920);
}

export function drawWinnerCard(canvas, card) {
  canvas.width = CARD_SIZE_PX; canvas.height = CARD_SIZE_PX;
  const context = canvas.getContext("2d");
  if (!context) return false;
  const red="#B3121F", deep="#7A0B14", gold="#FFC72C", paper="#FFF4DC";
  const gradient=context.createLinearGradient(0,0,CARD_SIZE_PX,CARD_SIZE_PX);
  gradient.addColorStop(0,red);gradient.addColorStop(1,deep);
  context.fillStyle=gradient;context.fillRect(0,0,CARD_SIZE_PX,CARD_SIZE_PX);
  context.strokeStyle=gold;context.lineWidth=8;context.strokeRect(30,30,1020,1020);
  context.strokeStyle=paper;context.lineWidth=2;context.strokeRect(48,48,984,984);
  for (let x=80;x<=1000;x+=80) {
    context.fillStyle=gold;context.beginPath();context.arc(x,75,8,0,Math.PI*2);context.fill();
    context.beginPath();context.arc(x,1005,8,0,Math.PI*2);context.fill();
  }
  const title=(text,y,size)=>drawCenteredText(context,text,y,size,'"Lobster", cursive',gold,400);
  const body=(text,y,size,color=paper)=>drawCenteredText(context,text,y,size,'"Be Vietnam Pro", sans-serif',color);
  title("Lô tô Tết",160,78);title("Có kinh!",300,122);
  body(card.name,440,66);body(`Số ${card.number} · ${card.mode}`,540,42);
  body(`+${card.points} điểm`,690,100,gold);
  body(`${card.base} cơ bản · ${card.bonus} Dê Vàng · ${card.pot} hũ lộc`,800,32);
  body(`Phòng ${card.roomCode} · Chơi điểm vui`,925,30);
  return true;
}

export async function downloadWinnerCard(card) {
  await document.fonts?.ready;
  const canvas=document.createElement("canvas");
  if (!drawWinnerCard(canvas,card)) return false;
  const blob=await new Promise(resolve=>canvas.toBlob(resolve,"image/png"));
  if (!blob) return false;
  const url=URL.createObjectURL(blob);
  const link=document.createElement("a");
  link.href=url;link.download="loto-khoe-kinh.png";
  document.body.append(link);
  link.click();link.remove();
  setTimeout(()=>URL.revokeObjectURL(url),1000);
  return true;
}
