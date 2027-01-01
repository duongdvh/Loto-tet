import {createTransport} from "./transport.js";
import {renderHome,renderRoom} from "./views.js";
import {escapeHtml} from "./ticket-view.js";
import {getErrorMessage} from "./errors.js";
import {createDrawAudio, isSoundEnabled} from "./draw-audio.js";
import {getRoomEventMessage} from "./room-events.js";
import {getStoredSession} from "./session-storage.js";
import {createGameSounds} from "./game-sounds.js";
import {isWinningTransition,showStateEffects} from "./state-effects.js";
import {getInviteUrl,drawInviteQr} from "./invite-qr.js";
import {createWakeLockController,shouldKeepScreenOn,vibrateClaim} from "./device-support.js";
import {getWinnerCard,downloadWinnerCard} from "./winner-card.js";

const params = new URLSearchParams(location.search);
const isMock = params.get("mock") === "1";
const SESSION_KEY = isMock ? "loto-mock-session" : "loto-session";
const SAVED_SESSION_KEY=SESSION_KEY+"-saved";
const main = document.querySelector("#app-main");
const notice = document.querySelector("#app-notice");
const connection = document.querySelector("#connection-status");
if(isMock)document.querySelector(".app-brand").href="./?mock=1";
let socket = null, session = readSession(), snapshot = null, reconnectTimer = null;
let noticeTimer = null, requestCounter = 0, reconnectDelayMs = 500;
let pendingResumeId = null;
let offerSignature = "", selectionSignature = "", isAwaitingSnapshot = true;
const drawAudio = createDrawAudio({isMock});
const roomSignalTimers = new Map();
const ROOM_SIGNAL_DURATION_MS = 6500;
const wakeLock=createWakeLockController();
const effectPreference = "loto-game-effects";
const ui = {isEffectSoundOn:readEffectPreference(),isConnected:false,isInviteOpen:false,soundPreference:null,markerStyle:readMarkerStyle(),draftTickets:[],claimTickets:[]};

function readSession() {
  try { return JSON.parse(sessionStorage.getItem(SESSION_KEY) || "null"); } catch { return null; }
}
function readSavedSession() {
  try { return JSON.parse(localStorage.getItem(SAVED_SESSION_KEY)||"null"); } catch { return null; }
}
function saveSession() {
  try { if(session){const text=JSON.stringify(getStoredSession(session));sessionStorage.setItem(SESSION_KEY,text);localStorage.setItem(SAVED_SESSION_KEY,text);}else sessionStorage.removeItem(SESSION_KEY); } catch { /* Offline storage is optional. */ }
}
function clearSavedSession() {
  try { if(readSavedSession()?.session_token===session?.session_token)localStorage.removeItem(SAVED_SESSION_KEY); } catch {}
}
const gameSounds = createGameSounds({isEnabled:ui.isEffectSoundOn});

function readEffectPreference() {
  try { return localStorage.getItem(effectPreference)!=="off"; } catch { return true; }
}
function readMarkerStyle() {
  try { return localStorage.getItem("loto-marker-style")==="wood"?"wood":"corn"; } catch { return "corn"; }
}
function showNotice(message,isError=false) {
  notice.innerHTML = `<div class="notice ${isError?"notice-error":""}">${escapeHtml(message)}</div>`;
  clearTimeout(noticeTimer);
  noticeTimer=setTimeout(()=>{notice.textContent="";},6500);
}
function clearRoomSignals() {
  for (const kind of ["reaction","challenge"]) {
    clearTimeout(roomSignalTimers.get(kind));
    resetSignal(kind);
  }
  roomSignalTimers.clear();
}
function resetSignal(kind) {
  document.querySelector(`#app-room-${kind}`).textContent="";
  if(kind==="challenge")document.querySelector("#app-challenge-goat").hidden=true;
}
function showRoomSignal(message) {
  const signal=getRoomEventMessage(message,snapshot?.room);
  if(!signal)return;
  const target=document.querySelector(`#app-room-${signal.kind}`);
  target.textContent=signal.text;
  if(signal.kind==="challenge"){
    document.querySelector("#app-challenge-goat").hidden=false;
    gameSounds.play("challenge");
  }
  clearTimeout(roomSignalTimers.get(signal.kind));
  roomSignalTimers.set(signal.kind,setTimeout(()=>{resetSignal(signal.kind);roomSignalTimers.delete(signal.kind);},ROOM_SIGNAL_DURATION_MS));
}
function renderInviteQr() {
  const canvas=document.querySelector("#room-invite-qr");
  if(!canvas||!session)return;
  try {
    if(drawInviteQr(canvas,getInviteUrl(location.href,session.room_code,isMock)))return;
  } catch { /* Keep the link-sharing control available. */ }
  canvas.hidden=true;
  document.querySelector("#room-invite-status").textContent="Không tạo được QR. Hãy dùng Chia sẻ link.";
}
function updateTextSize() {
  const button=document.querySelector("#app-text-size");
  const isLarge=document.documentElement.classList.contains("app-large-text");
  button.setAttribute("aria-pressed",String(isLarge));
  button.textContent=isLarge?"Chữ thường":"Chữ to";
}
function toggleTextSize() {
  const isLarge=document.documentElement.classList.toggle("app-large-text");
  try{localStorage.setItem("loto-large-text",String(isLarge));}catch{}
  updateTextSize();
}
function render() {
  main.setAttribute("aria-busy",String(!ui.isConnected&&!snapshot));
  connection.textContent = ui.isConnected ? (isMock?"Thử nghiệm · Đã kết nối":"Đã kết nối") :
    pendingResumeId ? "Đang khôi phục phòng…" : "Đang kết nối lại…";
  const active = document.activeElement;
  const focusData = active?.dataset?.action ? {action:active.dataset.action,ticket:active.dataset.ticket,number:active.dataset.number} : null;
  const markup = session&&snapshot ? renderRoom(snapshot,session,ui) :
    renderHome({isConnected:ui.isConnected,roomCode:params.get("room")??"",isMock,savedRoom:readSavedSession()?.room_code??""});
  updateMain(markup);
  if(focusData) {
    const target=[...main.querySelectorAll("[data-action]")].find(el=>el.dataset.action===focusData.action&&el.dataset.ticket===focusData.ticket&&el.dataset.number===focusData.number);
    if(target&&!target.disabled)target.focus({preventScroll:true});
  }
  updateCountdown();
  renderInviteQr();
  void wakeLock.setActive(shouldKeepScreenOn(snapshot?.room,ui.isConnected));
}
function updateMain(markup) {
  const template=document.createElement("template");
  template.innerHTML=markup;
  const currentBar=main.firstElementChild, nextBar=template.content.firstElementChild;
  if(currentBar?.classList.contains("app-room-bar")&&nextBar?.isEqualNode(currentBar)){
    // Draw updates must not detach a room control between pointerdown and click.
    while(currentBar.nextSibling)currentBar.nextSibling.remove();
    nextBar.remove();
    main.append(template.content);
    return;
  }
  main.replaceChildren(template.content);
}
function updateCountdown() {
  const label=document.querySelector("#draw-countdown"), room=snapshot?.room;
  if(!label||!room)return;
  const deadline=room.claim_window?.closes_at_ms??room.next_draw_at_ms;
  label.textContent=deadline===null?"":`${room.claim_window?"Còn xét kinh":"Số tiếp theo"}: ${Math.max(0,Math.ceil((deadline-Date.now())/1000))} giây`;
}
function sendFrame(type,fields) {
  if(socket?.readyState!==1)return null;
  const requestId=String(++requestCounter);
  try {
    socket.send(JSON.stringify({type,request_id:requestId,...fields}));
    return requestId;
  } catch { return null; }
}
function send(type,fields={}) {
  if(ui.isConnected&&sendFrame(type,fields))return true;
  showNotice("Chưa kết nối. Hãy đợi vào lại.",true);
  return false;
}
function resumeSession(saved) {
  if(pendingResumeId)return false;
  pendingResumeId=sendFrame("resume_session",{room_code:saved.room_code,session_token:saved.session_token});
  if(!pendingResumeId)return false;
  isAwaitingSnapshot=true;
  ui.isConnected=false;
  render();
  return true;
}
function sendHost(type,fields={}) {
  if(!session?.host_token){showNotice("Bạn không có quyền chủ xị.",true);return false;}
  return send(type,{host_token:session.host_token,...fields});
}
function updateSelections(next) {
  const selection=next.private?.ticket_selection;
  const offers=selection?.offers.map(t=>t.ticket_id).join("|")??"";
  const selected=selection?.selected_ticket_ids.join("|")??"";
  if(offers!==offerSignature||selected!==selectionSignature) {
    ui.draftTickets=[...(selection?.selected_ticket_ids??[])];
    ui.claimTickets=[...(selection?.selected_ticket_ids??[])];
  }
  offerSignature=offers;selectionSignature=selected;
}
function acceptState(next) {
  if(!session||next.room.room_code!==session.room_code)return;
  if(!isAwaitingSnapshot&&snapshot&&next.room.revision<=snapshot.room.revision)return;
  const me=next.room.participants.find(p=>p.participant_id===session.participant_id);
  drawAudio.update(snapshot?.room,next.room,{role:me?.role,preference:ui.soundPreference,isAwaitingSnapshot});
  if(snapshot?.room.round_id!==next.room.round_id || next.room.is_session_ended)clearRoomSignals();
  if(me&&me.role!=="host"){session.host_token=null;session.role=me.role;saveSession();}
  updateSelections(next);
  const previous=snapshot, isRestoring=isAwaitingSnapshot;
  snapshot=next;isAwaitingSnapshot=false;pendingResumeId=null;ui.isConnected=true;render();
  if(isWinningTransition(previous,next,isRestoring))gameSounds.play("win");
  showStateEffects(main,previous,next,isRestoring);
}
function acceptMessage(raw) {
  let message;
  try{message=JSON.parse(raw);}catch{showNotice("Phản hồi không đọc được.",true);return;}
  switch(message.type) {
    case "session_ready":
      if(pendingResumeId&&message.request_id!==pendingResumeId)break;
      if(session?.participant_id!==message.participant_id || session?.room_code!==message.room_code){ui.soundPreference=null;ui.isInviteOpen=false;}
      session={room_code:message.room_code,participant_id:message.participant_id,role:message.role,session_token:message.session_token,host_token:message.host_token};saveSession();isAwaitingSnapshot=true;clearRoomSignals();drawAudio.stop();gameSounds.stop();break;
    case "state":acceptState(message);break;
    case "host_granted":if(session){session.host_token=message.host_token;session.role="host";saveSession();}break;
    case "error":
      showNotice(`${getErrorMessage(message.code)} [${message.code}]${message.challenge?" "+message.challenge:""}`,true);
      if(pendingResumeId&&message.request_id===pendingResumeId){
        const isInvalid=message.code==="INVALID_SESSION_TOKEN"||message.code==="ROOM_NOT_FOUND"||
          message.code==="SESSION_ENDED";
        if(!isInvalid){socket.close();break;}
        pendingResumeId=null;clearSavedSession();session=null;snapshot=null;saveSession();
        ui.soundPreference=null;ui.isInviteOpen=false;clearRoomSignals();drawAudio.stop();gameSounds.stop();
        ui.isConnected=socket.readyState===1;render();
      }
      break;
    case "reaction":
    case "claim_challenge":showRoomSignal(message);break;
    case "ack":break;
  }
}
async function connect() {
  clearTimeout(reconnectTimer);
  try{
    const current=await createTransport(isMock);socket=current;
    current.addEventListener("open",()=>{if(socket!==current)return;reconnectDelayMs=500;isAwaitingSnapshot=true;if(session&&resumeSession(session))return;ui.isConnected=true;render();});
    current.addEventListener("message",event=>{if(socket===current)acceptMessage(event.data);});
    current.addEventListener("close",()=>{if(socket!==current)return;ui.isConnected=false;pendingResumeId=null;drawAudio.stop();gameSounds.stop();clearRoomSignals();render();reconnectTimer=setTimeout(connect,reconnectDelayMs);reconnectDelayMs=Math.min(8000,reconnectDelayMs*2);});
    current.addEventListener("error",()=>{if(socket===current)showNotice("Kết nối gián đoạn. Đang thử lại.",true);});
  }catch{ui.isConnected=false;pendingResumeId=null;drawAudio.stop();gameSounds.stop();clearRoomSignals();render();reconnectTimer=setTimeout(connect,reconnectDelayMs);reconnectDelayMs=Math.min(8000,reconnectDelayMs*2);}
}
function handleForm(event) {
  const form=event.target;if(!form.dataset.form)return;event.preventDefault();
  gameSounds.unlock();
  const data=new FormData(form),name=String(data.get("name")??"").trim();
  switch(form.dataset.form){
    case "create":drawAudio.unlock();send("create_room",{name});break;
    case "join":send("join_room",{name,room_code:String(data.get("room_code")).trim().toUpperCase(),role:data.get("role")});break;
    case "tickets":send("select_tickets",{ticket_ids:ui.draftTickets});break;
    case "config":sendHost("set_round_config",{round_config:{mode:data.get("mode"),normal_draw_interval_ms:Number(data.get("interval"))*1000,is_speed_enabled:data.has("speed"),is_golden_goat_enabled:data.has("golden")}});break;
  }
}
function handleChange(event) {
  const target=event.target;
  if(target.matches("[data-marker-style]")){ui.markerStyle=target.value;try{localStorage.setItem("loto-marker-style",target.value);}catch{}render();return;}
  if(target.matches("[data-ticket-choice]")){
    const id=target.dataset.ticketChoice;
    if(target.checked&&ui.draftTickets.length>=3){target.checked=false;showNotice("Chọn tối đa 3 tờ.",true);return;}
    ui.draftTickets=target.checked?[...ui.draftTickets,id]:ui.draftTickets.filter(x=>x!==id);render();
  }
  if(target.matches("[data-claim-ticket]")){
    const id=target.dataset.claimTicket;
    ui.claimTickets=target.checked?[...new Set([...ui.claimTickets,id])]:ui.claimTickets.filter(x=>x!==id);
  }
}
async function shareRoom() {
  const url=getInviteUrl(location.href,session.room_code,isMock);
  try{await navigator.clipboard.writeText(url);showNotice("Đã sao chép link phòng.");}
  catch{showNotice(url);}
}
function leaveRoom() {
  clearSavedSession();session=null;snapshot=null;saveSession();ui.soundPreference=null;ui.isInviteOpen=false;clearRoomSignals();drawAudio.stop();gameSounds.stop();offerSignature="";selectionSignature="";ui.draftTickets=[];ui.claimTickets=[];
  const previous=socket;socket=null;pendingResumeId=null;ui.isConnected=false;previous?.close();render();connect();
}
function handleAction(event) {
  const button=event.target.closest("[data-action]");if(!button||button.disabled)return;
  if(button.dataset.action!=="effect-sound")gameSounds.unlock();
  if(button.dataset.action==="resume"){const saved=readSavedSession();if(saved&&!pendingResumeId){session=saved;if(!resumeSession(saved))session=null;}return;}
  if(!snapshot||!session)return;
  const room=snapshot.room,me=room.participants.find(p=>p.participant_id===session.participant_id);
  switch(button.dataset.action){
    case "share":shareRoom();break;
    case "invite":ui.isInviteOpen=!ui.isInviteOpen;render();break;
    case "winner-card":{const card=getWinnerCard(room,session.participant_id);if(card)downloadWinnerCard(card).then(ok=>{if(!ok)showNotice("Không thể tải thiệp trên máy này.",true);}).catch(()=>showNotice("Không thể tải thiệp trên máy này.",true));break;}
    case "leave":leaveRoom();break;
    case "waiting":send("set_waiting",{is_waiting:!me.is_waiting});break;
    case "start":
      if(isSoundEnabled(me?.role,ui.soundPreference)&&!room.round_config.is_speed_enabled)drawAudio.unlock();
      sendHost("start_round");break;
    case "transfer":sendHost("transfer_host",{participant_id:button.dataset.player});break;
    case "reaction":send("send_reaction",{reaction:button.dataset.reaction});break;
    case "marker":{const number=Number(button.dataset.number),ticketId=button.dataset.ticket;const isMarked=snapshot.private.markers.some(m=>m.ticket_id===ticketId&&m.number===number);send("set_number_marker",{round_id:room.round_id,ticket_id:ticketId,number,is_marked:!isMarked});break;}
    case "claim":{if(!ui.claimTickets.length){showNotice("Chọn ít nhất một tờ muốn báo kinh.",true);break;}if(send("claim",{round_id:room.round_id,draw_index:room.draws.at(-1).draw_index,ticket_ids:ui.claimTickets}))vibrateClaim();break;}
    case "new-round":sendHost("return_to_lobby");break;
    case "end":sendHost("end_session");break;
    case "effect-sound":
      ui.isEffectSoundOn=!ui.isEffectSoundOn;
      gameSounds.setEnabled(ui.isEffectSoundOn);
      try{localStorage.setItem(effectPreference,ui.isEffectSoundOn?"on":"off");}catch{}
      render();break;
    case "sound":
      ui.soundPreference=!isSoundEnabled(me?.role,ui.soundPreference);
      if(ui.soundPreference)drawAudio.unlock();else drawAudio.stop();
      render();break;
  }
}
try{document.documentElement.classList.toggle("app-large-text",localStorage.getItem("loto-large-text")==="true");}catch{}
updateTextSize();
document.querySelector("#app-text-size").addEventListener("click",toggleTextSize);
document.addEventListener("visibilitychange",()=>void wakeLock.refresh());
window.addEventListener("pagehide",()=>void wakeLock.setActive(false));
window.addEventListener("pageshow",()=>void wakeLock.setActive(shouldKeepScreenOn(snapshot?.room,ui.isConnected)));
main.addEventListener("submit",handleForm);
main.addEventListener("change",handleChange);
main.addEventListener("click",handleAction);
setInterval(updateCountdown,250);
render();connect();
