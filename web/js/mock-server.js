import {getErrorMessage} from "./errors.js";
import {createId,createRoom,createParticipant,getPlayer,getSnapshot,fail,touchRoom,isExpired,advanceRoom,checkHostTransfer,disconnectPlayer,resumePlayer,updateConfig,selectTickets,startRound,setMarker,submitClaim,returnToLobby,endSession,transferHost,appendEvent} from "./mock-game.js";

const STORE_KEY="loto-mock-rooms-v1";
const HEARTBEAT_TIMEOUT_MS=12000;
const TICK_MS=500;
const COMMAND_TYPES=new Set(["create_room","join_room","resume_session","set_waiting","select_tickets","set_round_config","start_round","set_number_marker","claim","send_reaction","transfer_host","return_to_lobby","end_session"]);
const HOST_COMMANDS=new Set(["set_round_config","start_round","transfer_host","return_to_lobby","end_session"]);
const LOBBY_COMMANDS=new Set(["set_waiting","select_tickets","set_round_config","start_round"]);
const FIELD_TYPES={
  create_room:{name:"string"},join_room:{name:"string",room_code:"string",role:"string"},resume_session:{room_code:"string",session_token:"string"},
  set_waiting:{is_waiting:"boolean"},select_tickets:{ticket_ids:"ids"},set_round_config:{host_token:"string",round_config:"config"},start_round:{host_token:"string"},
  set_number_marker:{round_id:"string",ticket_id:"string",number:"integer",is_marked:"boolean"},claim:{round_id:"string",draw_index:"integer",ticket_ids:"ids"},
  send_reaction:{reaction:"string"},transfer_host:{host_token:"string",participant_id:"string"},return_to_lobby:{host_token:"string"},end_session:{host_token:"string"}
};
function validateFields(command) {
  for(const [key,type] of Object.entries(FIELD_TYPES[command.type])){
    const value=command[key];
    const isValid=type==="ids"?Array.isArray(value)&&value.every(v=>typeof v==="string"):
      type==="integer"?Number.isSafeInteger(value):
      type==="config"?value!==null&&typeof value==="object"&&!Array.isArray(value)&&typeof value.mode==="string"&&Number.isSafeInteger(value.normal_draw_interval_ms)&&typeof value.is_speed_enabled==="boolean"&&typeof value.is_golden_goat_enabled==="boolean":typeof value===type;
    if(!isValid)fail("INVALID_MESSAGE");
  }
}
let fallbackStore={rooms:{}};
function readStore() {
  try{return JSON.parse(localStorage.getItem(STORE_KEY)||'{"rooms":{}}');}catch{return structuredClone(fallbackStore);}
}
function saveStore(store) {
  try{localStorage.setItem(STORE_KEY,JSON.stringify(store));}catch{fallbackStore=structuredClone(store);}
}
async function withStore(callback) {
  const execute=()=>{const store=readStore();let value,error;try{value=callback(store);}catch(cause){error=cause;}finally{saveStore(store);}return {value,error};};
  const outcome=globalThis.navigator?.locks?await navigator.locks.request(STORE_KEY,execute):execute();
  if(outcome.error)throw outcome.error;
  return outcome.value;
}
function advanceStore(store,nowMs) {
  for(const [code,room] of Object.entries(store.rooms)) {
    for(const player of room.participants) {
      const member=room.members[player.participant_id];
      if(player.is_connected&&nowMs-member.lastSeenMs>HEARTBEAT_TIMEOUT_MS)disconnectPlayer(room,player.participant_id,member.socketId,nowMs);
    }
    checkHostTransfer(room,nowMs);advanceRoom(room,nowMs);
    if(room.participants.every(p=>isExpired(room.members[p.participant_id],nowMs)))delete store.rooms[code];
  }
}
function createRoomCode(store) {
  const chars="ABCDEFGHJKLMNPQRSTUVWXYZ23456789";
  let code;
  do{code=Array.from({length:6},()=>chars[Math.floor(Math.random()*chars.length)]).join("");}while(store.rooms[code]);
  return code;
}
function requireName(value) {
  if(typeof value!=="string")fail("INVALID_MESSAGE");
  const name=value.trim();
  if(!name||[...name].length>24||/[\u0000-\u001f\u007f-\u009f]/u.test(name))fail("INVALID_INPUT");
  return name;
}
function requireRoomCode(value) {
  if(typeof value!=="string")fail("INVALID_MESSAGE");
  const code=value.trim().toUpperCase();
  if(!/^[A-Z0-9]{6}$/.test(code))fail("INVALID_INPUT");
  return code;
}
function openSession(store,command,socketId,nowMs) {
  if(command.type==="create_room"){
    const name=requireName(command.name),room=createRoom(createRoomCode(store));store.rooms[room.room_code]=room;
    return {room,player:createParticipant(room,name,"host",socketId,nowMs)};
  }
  const code=requireRoomCode(command.room_code),room=store.rooms[code];
  if(!room)fail("ROOM_NOT_FOUND");
  if(command.type==="resume_session"){
    if(typeof command.session_token!=="string")fail("INVALID_MESSAGE");
    const player=room.participants.find(p=>room.members[p.participant_id].sessionToken===command.session_token);
    if(!player||isExpired(room.members[player.participant_id],nowMs))fail("INVALID_SESSION_TOKEN");
    resumePlayer(room,player,socketId,nowMs);checkHostTransfer(room,nowMs);return {room,player};
  }
  const name=requireName(command.name),role=command.role;
  if(!["player","viewer"].includes(role))fail("INVALID_INPUT");
  if(role==="player"&&room.is_session_ended)fail("SESSION_ENDED");
  const count=room.participants.filter(p=>(p.role==="viewer")===(role==="viewer")&&!isExpired(room.members[p.participant_id],nowMs)).length;
  if(count>=(role==="viewer"?3:50))fail("ROOM_FULL");
  const player=createParticipant(room,name,role,socketId,nowMs);checkHostTransfer(room,nowMs);
  return {room,player};
}
function requirePermission(room,player,member,command) {
  if(room.is_session_ended)fail("SESSION_ENDED");
  if(player.role==="viewer")fail("FORBIDDEN");
  if(HOST_COMMANDS.has(command.type)){
    if(player.role!=="host")fail("FORBIDDEN");
    if(typeof command.host_token!=="string"||command.host_token!==member.hostToken)fail("INVALID_HOST_TOKEN");
  }
  if(LOBBY_COMMANDS.has(command.type)&&room.phase!=="lobby")fail("INVALID_PHASE");
  if(["return_to_lobby","end_session"].includes(command.type)&&room.phase!=="finished")fail("INVALID_PHASE");
  if(["set_number_marker","claim"].includes(command.type)){
    if(!["playing","claiming"].includes(room.phase))fail("INVALID_PHASE");
    if(!room.active_player_ids.includes(player.participant_id))fail("NOT_ACTIVE_PLAYER");
    if(command.round_id!==room.round_id)fail("STALE_DRAW");
  }
}
function handleRoomCommand(room,player,member,command,nowMs) {
  requirePermission(room,player,member,command);
  const id=player.participant_id;
  switch(command.type){
    case "set_waiting":
      if(typeof command.is_waiting!=="boolean")fail("INVALID_MESSAGE");
      if(player.is_waiting!==command.is_waiting){player.is_waiting=command.is_waiting;touchRoom(room);}break;
    case "select_tickets":if(player.is_waiting)fail("FORBIDDEN");selectTickets(room,id,command.ticket_ids);break;
    case "set_round_config":updateConfig(room,command.round_config);break;
    case "start_round":startRound(room,nowMs);break;
    case "set_number_marker":setMarker(room,id,command);break;
    case "claim":submitClaim(room,id,command,nowMs);break;
    case "send_reaction":
      if(!["clap","laugh","wow","heart"].includes(command.reaction))fail("INVALID_INPUT");
      if(member.lastReactionMs!==null&&nowMs-member.lastReactionMs<2000)fail("RATE_LIMITED");
      member.lastReactionMs=nowMs;appendEvent(room,{type:"reaction",participant_id:id,reaction:command.reaction,sent_at_ms:nowMs});break;
    case "transfer_host":{const target=getPlayer(room,command.participant_id);if(!target)fail("INVALID_HOST_TARGET");transferHost(room,target,nowMs);break;}
    case "return_to_lobby":returnToLobby(room);break;
    case "end_session":endSession(room);break;
    default:fail("UNKNOWN_TYPE");
  }
}
export class MockSocket extends EventTarget {
  static CONNECTING=0;
  static OPEN=1;
  static CLOSED=3;
  constructor(){
    super();this.readyState=MockSocket.CONNECTING;this.id=createId();this.roomCode=null;this.participantId=null;this.lastRevision=-1;this.lastEventSequence=0;this.lastHostToken=null;
    this.onStorage=event=>{if(event.key===STORE_KEY)this.sync(readStore());};
    globalThis.addEventListener?.("storage",this.onStorage);
    this.onPageHide=()=>this.close();
    globalThis.addEventListener?.("pagehide",this.onPageHide);
    setTimeout(()=>{if(this.readyState!==MockSocket.CONNECTING)return;this.readyState=MockSocket.OPEN;this.dispatchEvent(new Event("open"));this.timer=setInterval(()=>this.tick(),TICK_MS);},0);
  }
  emit(message){if(this.readyState===MockSocket.OPEN)this.dispatchEvent(new MessageEvent("message",{data:JSON.stringify(message)}));}
  send(raw){if(this.readyState!==MockSocket.OPEN)return;void this.process(raw);}
  async process(raw){
    let command,requestId=null;
    try{
      if(typeof raw!=="string")fail("INVALID_MESSAGE");
      try{command=JSON.parse(raw);}catch{fail("INVALID_MESSAGE");}
      if(!command||Array.isArray(command)||typeof command!=="object")fail("INVALID_MESSAGE");
      if(typeof command.request_id==="string")requestId=command.request_id;
      if(!requestId||typeof command.type!=="string")fail("INVALID_MESSAGE");
      if(!COMMAND_TYPES.has(command.type))fail("UNKNOWN_TYPE");
      validateFields(command);
      await withStore(store=>this.processCommand(store,command,Date.now()));
    }catch(error){this.emit({type:"error",request_id:requestId,code:error.code??"INVALID_MESSAGE",message:getErrorMessage(error.code??"INVALID_MESSAGE"),challenge:error.challenge??null});}
    this.sync(readStore());
  }
  processCommand(store,command,nowMs){
    advanceStore(store,nowMs);
    if(["create_room","join_room","resume_session"].includes(command.type)){
      if(this.roomCode)fail("ALREADY_IN_ROOM");
      const {room,player}=openSession(store,command,this.id,nowMs),member=room.members[player.participant_id];
      this.roomCode=room.room_code;this.participantId=player.participant_id;this.lastEventSequence=room.eventSequence;this.lastHostToken=member.hostToken;this.lastRevision=-1;
      this.emit({type:"session_ready",request_id:command.request_id,room_code:room.room_code,participant_id:player.participant_id,role:player.role,session_token:member.sessionToken,host_token:member.hostToken});
      return;
    }
    const room=store.rooms[this.roomCode],member=room?.members[this.participantId],player=room&&getPlayer(room,this.participantId);
    if(!room||!member||!player||member.socketId!==this.id||!player.is_connected)fail("NOT_IN_ROOM");
    member.lastSeenMs=nowMs;handleRoomCommand(room,player,member,command,nowMs);
    this.emit({type:"ack",request_id:command.request_id,revision:room.revision});
  }
  sync(store){
    if(this.readyState!==MockSocket.OPEN||!this.roomCode)return;
    const room=store.rooms[this.roomCode],member=room?.members[this.participantId];
    if(!room||!member||member.socketId!==this.id){this.close();return;}
    if(member.hostToken&&member.hostToken!==this.lastHostToken)this.emit({type:"host_granted",host_token:member.hostToken});
    this.lastHostToken=member.hostToken;
    if(room.revision!==this.lastRevision){this.lastRevision=room.revision;this.emit(getSnapshot(room,this.participantId));}
    for(const item of room.events)if(item.sequence>this.lastEventSequence)this.emit(item.event);
    this.lastEventSequence=room.eventSequence;
  }
  async tick(){
    if(this.readyState!==MockSocket.OPEN||!this.roomCode)return;
    try{await withStore(store=>{const room=store.rooms[this.roomCode],member=room?.members[this.participantId];const nowMs=Date.now();if(member?.socketId===this.id)member.lastSeenMs=nowMs;advanceStore(store,nowMs);});this.sync(readStore());}catch{this.close();}
  }
  close(){
    if(this.readyState===MockSocket.CLOSED)return;
    this.readyState=MockSocket.CLOSED;clearInterval(this.timer);
    globalThis.removeEventListener?.("storage",this.onStorage);globalThis.removeEventListener?.("pagehide",this.onPageHide);
    void withStore(store=>{const room=store.rooms[this.roomCode];if(room)disconnectPlayer(room,this.participantId,this.id,Date.now());}).catch(()=>{});
    this.dispatchEvent(new Event("close"));
  }
}
