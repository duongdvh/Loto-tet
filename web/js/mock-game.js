const NORMAL_INTERVAL_MS = 7000;
const CLAIM_WINDOW_MS = 5000;
const HOST_TRANSFER_MS = 60000;
const SESSION_RETENTION_MS = 1800000;
const BASE_POINTS = 100;
const POT_POINTS = 20;
const CHALLENGE = "Hãy chúc mọi người một câu Tết vui vẻ!";
export const DEFAULT_CONFIG = {mode:"traditional",normal_draw_interval_ms:NORMAL_INTERVAL_MS,is_speed_enabled:false,is_golden_goat_enabled:false};
export function createToken() {
  return Array.from(crypto.getRandomValues(new Uint8Array(16)),n=>n.toString(16).padStart(2,"0")).join("");
}
export function createId() { return crypto.randomUUID(); }
export function fail(code,challenge=null) { throw Object.assign(new Error(code),{code,challenge}); }
function shuffle(values) {
  for(let i=values.length-1;i>0;i--){const j=Math.floor(Math.random()*(i+1));[values[i],values[j]]=[values[j],values[i]];}
  return values;
}
export function createOffers() {
  return Array.from({length:6},()=> {
    const numbers=Array.from({length:9},(_,i)=>shuffle(Array.from({length:i===0?9:i===8?11:10},(_,j)=>Math.max(1,i*10)+j)));
    const cells=Array.from({length:9},()=>{const columns=new Set(shuffle(Array.from({length:9},(_,i)=>i)).slice(0,5));return numbers.map((values,i)=>columns.has(i)?values.pop():null);});
    return {ticket_id:createId(),cells};
  });
}
function createPrivate(hasOffers) { return {ticket_selection:hasOffers?{offers:createOffers(),selected_ticket_ids:[]}:null,markers:[],claim_locked_until_draw_index:null,challenge:null}; }
export function createRoom(roomCode) {
  return {room_code:roomCode,revision:0,phase:"lobby",round_config:{...DEFAULT_CONFIG},round_id:null,participants:[],active_player_ids:[],draw_interval_ms:NORMAL_INTERVAL_MS,next_draw_at_ms:null,is_paused_for_host:false,host_transfer_at_ms:null,draws:[],golden_number:null,claim_window:null,pot_points:0,round_result:null,awards:[],is_session_ended:false,members:{},drawOrder:[],goldenSecret:null,claims:{},remainingDrawDelayMs:null,events:[],eventSequence:0};
}
export function touchRoom(room) { room.revision++; }
export function createParticipant(room,name,role,socketId,nowMs) {
  const player={participant_id:createId(),name,role,is_connected:true,is_waiting:role==="player"&&room.phase!=="lobby",score_points:0,wins:0,full_ticket_wins:0};
  room.participants.push(player);
  room.members[player.participant_id]={sessionToken:createToken(),hostToken:role==="host"?createToken():null,socketId,lastSeenMs:nowMs,disconnectedAtMs:null,lastReactionMs:null,private:role==="viewer"?null:createPrivate(room.phase==="lobby")};
  touchRoom(room);return player;
}
export function isExpired(member,nowMs) {return member.disconnectedAtMs!==null&&nowMs-member.disconnectedAtMs>=SESSION_RETENTION_MS;}
export function getPlayer(room,id) {return room.participants.find(p=>p.participant_id===id);}
export function getSnapshot(room,id) {
  const {members,drawOrder,goldenSecret,claims,remainingDrawDelayMs,events,eventSequence,...publicRoom}=room;
  return {type:"state",room:publicRoom,private:members[id]?.private??null};
}
export function appendEvent(room,event) {
  room.events.push({sequence:++room.eventSequence,event});
  if(room.events.length>30)room.events.shift();
}
export function updateConfig(room,config) {
  if(!config||!["traditional","double_kinh","full_ticket"].includes(config.mode)||!Number.isInteger(config.normal_draw_interval_ms)||config.normal_draw_interval_ms<5000||config.normal_draw_interval_ms>10000||typeof config.is_speed_enabled!=="boolean"||typeof config.is_golden_goat_enabled!=="boolean")fail("INVALID_INPUT");
  room.round_config={mode:config.mode,normal_draw_interval_ms:config.normal_draw_interval_ms,is_speed_enabled:config.is_speed_enabled,is_golden_goat_enabled:config.is_golden_goat_enabled};
  room.draw_interval_ms=config.is_speed_enabled?3000:config.normal_draw_interval_ms;touchRoom(room);
}
export function selectTickets(room,id,ticketIds) {
  const selection=room.members[id].private?.ticket_selection;
  if(!selection||!Array.isArray(ticketIds)||ticketIds.length<1||ticketIds.length>3||new Set(ticketIds).size!==ticketIds.length||!ticketIds.every(id=>selection.offers.some(t=>t.ticket_id===id)))fail("INVALID_TICKET_SELECTION");
  selection.selected_ticket_ids=[...ticketIds];touchRoom(room);
}
export function startRound(room,nowMs) {
  const active=room.participants.filter(p=>p.role!=="viewer"&&p.is_connected&&!p.is_waiting);
  if(active.length<2||active.some(p=>!room.members[p.participant_id].private?.ticket_selection?.selected_ticket_ids.length))fail("NOT_READY");
  room.active_player_ids=active.map(p=>p.participant_id);room.round_id=createId();room.phase="playing";
  room.drawOrder=shuffle(Array.from({length:90},(_,i)=>i+1));
  room.goldenSecret=room.round_config.is_golden_goat_enabled?room.drawOrder[Math.floor(Math.random()*90)]:null;
  room.draws=[];room.golden_number=null;room.claim_window=null;room.round_result=null;room.claims={};
  room.pot_points+=POT_POINTS;room.next_draw_at_ms=nowMs+room.draw_interval_ms;touchRoom(room);
}
export function setMarker(room,id,command) {
  const state=room.members[id].private,selection=state.ticket_selection;
  const ticket=selection?.offers.find(t=>t.ticket_id===command.ticket_id);
  if(!selection?.selected_ticket_ids.includes(command.ticket_id)||!ticket?.cells.flat().includes(command.number)||!room.draws.some(d=>d.number===command.number)||typeof command.is_marked!=="boolean")fail("INVALID_MARKER");
  const index=state.markers.findIndex(m=>m.ticket_id===command.ticket_id&&m.number===command.number);
  if(command.is_marked&&index<0){state.markers.push({participant_id:id,ticket_id:command.ticket_id,number:command.number});touchRoom(room);}
  if(!command.is_marked&&index>=0){state.markers.splice(index,1);touchRoom(room);}
}
function qualifies(ticket,drawn,mode) {
  const rows=ticket.cells.filter(row=>row.filter(n=>n!==null).every(n=>drawn.has(n))).length;
  return rows>=(mode==="traditional"?1:mode==="double_kinh"?2:9);
}
export function submitClaim(room,id,command,nowMs) {
  const last=room.draws.at(-1),state=room.members[id].private,selection=state.ticket_selection;
  if(!last||command.draw_index!==last.draw_index||command.round_id!==room.round_id)fail("STALE_DRAW");
  if(state.claim_locked_until_draw_index===last.draw_index)fail("CLAIM_LOCKED");
  if(!Array.isArray(command.ticket_ids)||!command.ticket_ids.length||new Set(command.ticket_ids).size!==command.ticket_ids.length||!command.ticket_ids.every(t=>selection.selected_ticket_ids.includes(t)))fail("INVALID_TICKET_SELECTION");
  const after=new Set(room.draws.map(d=>d.number)),before=new Set(room.draws.slice(0,-1).map(d=>d.number));
  const valid=selection.offers.filter(t=>command.ticket_ids.includes(t.ticket_id)&&qualifies(t,after,room.round_config.mode)&&!qualifies(t,before,room.round_config.mode));
  if(!valid.length){state.claim_locked_until_draw_index=last.draw_index;state.challenge=CHALLENGE;appendEvent(room,{type:"claim_challenge",participant_id:id,round_id:room.round_id,draw_index:last.draw_index,challenge:CHALLENGE});touchRoom(room);fail("FALSE_CLAIM",CHALLENGE);}
  const previous=room.claims[id]??[];
  room.claims[id]=[...new Set([...previous,...valid.map(t=>t.ticket_id)])];
  if(room.phase==="playing"){room.phase="claiming";room.claim_window={draw_index:last.draw_index,closes_at_ms:nowMs+CLAIM_WINDOW_MS};room.next_draw_at_ms=null;room.remainingDrawDelayMs=null;room.is_paused_for_host=false;}
  touchRoom(room);
}
function finishRound(room,reason) {
  const entries=Object.entries(room.claims),count=entries.length,last=room.draws.at(-1);
  const base=count?Math.floor(BASE_POINTS/count):0;
  if(count)room.pot_points+=BASE_POINTS-base*count;
  const pot=count&&room.round_config.mode==="full_ticket"?Math.floor(room.pot_points/count):0;
  room.pot_points-=pot*count;
  const winners=entries.map(([id,ticketIds])=>{
    const player=getPlayer(room,id),selection=room.members[id].private.ticket_selection;
    const hasFull=ticketIds.some(tid=>qualifies(selection.offers.find(t=>t.ticket_id===tid),new Set(room.draws.map(d=>d.number)),"full_ticket"));
    const bonus=last?.is_golden?base:0,total=base+bonus+pot;
    player.score_points+=total;player.wins++;if(hasFull)player.full_ticket_wins++;
    return {participant_id:id,ticket_ids:ticketIds,has_full_ticket:hasFull,base_points:base,golden_bonus_points:bonus,pot_points:pot,awarded_points:total};
  });
  room.phase="finished";room.next_draw_at_ms=null;room.claim_window=null;room.is_paused_for_host=false;room.remainingDrawDelayMs=null;
  room.round_result={round_id:room.round_id,reason,draw_index:last?.draw_index??0,winners};touchRoom(room);
}
export function advanceRoom(room,nowMs) {
  if(room.phase==="claiming"&&nowMs>=room.claim_window.closes_at_ms){finishRound(room,"claimed");return;}
  if(room.phase!=="playing"||room.next_draw_at_ms===null||nowMs<room.next_draw_at_ms)return;
  if(room.draws.length===90){finishRound(room,"numbers_exhausted");return;}
  const number=room.drawOrder[room.draws.length],isGolden=number===room.goldenSecret;
  room.draws.push({draw_index:room.draws.length+1,number,drawn_at_ms:nowMs,is_golden:isGolden});
  if(isGolden)room.golden_number=number;
  for(const member of Object.values(room.members)){if(member.private){member.private.claim_locked_until_draw_index=null;member.private.challenge=null;}}
  room.next_draw_at_ms=nowMs+room.draw_interval_ms;touchRoom(room);
}
export function returnToLobby(room) {
  room.phase="lobby";room.round_id=null;room.active_player_ids=[];room.draws=[];room.golden_number=null;room.claim_window=null;room.round_result=null;room.claims={};room.drawOrder=[];room.goldenSecret=null;
  for(const player of room.participants)if(player.role!=="viewer")room.members[player.participant_id].private=createPrivate(true);
  touchRoom(room);
}
export function endSession(room) {
  room.awards=[["top_score","Vua điểm","score_points"],["most_wins","Vua kinh","wins"],["most_full_tickets","Vua Full tờ","full_ticket_wins"]].flatMap(([kind,label,key])=>{
    const value=Math.max(0,...room.participants.map(p=>p[key]));return value?[{kind,label,value,participant_ids:room.participants.filter(p=>p[key]===value).map(p=>p.participant_id)}]:[];
  });room.is_session_ended=true;room.host_transfer_at_ms=null;touchRoom(room);
}
function resumeDraw(room,nowMs) {
  if(room.phase==="playing"&&room.is_paused_for_host){room.next_draw_at_ms=nowMs+(room.remainingDrawDelayMs??room.draw_interval_ms);room.remainingDrawDelayMs=null;room.is_paused_for_host=false;}
}
export function transferHost(room,target,nowMs) {
  if(target.role!=="player"||!target.is_connected)fail("INVALID_HOST_TARGET");
  const old=room.participants.find(p=>p.role==="host");
  if(old){old.role="player";room.members[old.participant_id].hostToken=null;}
  target.role="host";room.members[target.participant_id].hostToken=createToken();
  room.host_transfer_at_ms=null;resumeDraw(room,nowMs);touchRoom(room);
}
export function disconnectPlayer(room,id,socketId,nowMs) {
  const player=getPlayer(room,id),member=room.members[id];
  if(!player?.is_connected||member.socketId!==socketId)return;
  player.is_connected=false;member.disconnectedAtMs=nowMs;member.hostToken=null;
  if(player.role==="host"&&!room.is_session_ended){
    room.host_transfer_at_ms=nowMs+HOST_TRANSFER_MS;
    if(room.phase==="playing"&&room.next_draw_at_ms!==null){room.remainingDrawDelayMs=Math.max(0,room.next_draw_at_ms-nowMs);room.next_draw_at_ms=null;room.is_paused_for_host=true;}
  }touchRoom(room);
}
export function resumePlayer(room,player,socketId,nowMs) {
  const member=room.members[player.participant_id];
  player.is_connected=true;member.disconnectedAtMs=null;member.socketId=socketId;member.lastSeenMs=nowMs;
  if(player.role==="host"){member.hostToken=createToken();room.host_transfer_at_ms=null;resumeDraw(room,nowMs);}
  touchRoom(room);
}
export function checkHostTransfer(room,nowMs) {
  if(room.host_transfer_at_ms!==null&&nowMs>=room.host_transfer_at_ms&&!room.is_session_ended){
    const target=room.participants.find(p=>p.role==="player"&&p.is_connected);if(target)transferHost(room,target,nowMs);
  }
}
