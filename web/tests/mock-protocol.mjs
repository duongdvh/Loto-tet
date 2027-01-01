import assert from "node:assert/strict";
import {MockSocket} from "../js/mock-server.js";

const store=new Map();
Object.defineProperty(globalThis,"localStorage",{value:{getItem:key=>store.get(key)??null,setItem:(key,value)=>store.set(key,value),removeItem:key=>store.delete(key)},configurable:true});
const wait=ms=>new Promise(resolve=>setTimeout(resolve,ms));
let request=0;
const clients=[];
function createClient(){const socket=new MockSocket(),messages=[];socket.addEventListener("message",e=>messages.push(JSON.parse(e.data)));const client={socket,messages};clients.push(client);return client;}
async function until(fn){for(let i=0;i<200;i++){const value=fn();if(value)return value;await wait(10);}throw Error("Timeout");}
async function send(client,type,fields={}){const request_id=String(++request);client.socket.send(JSON.stringify({type,request_id,...fields}));return until(()=>client.messages.find(m=>m.request_id===request_id));}
const state=client=>client.messages.filter(m=>m.type==="state").at(-1);
async function testProtocol(){
  const host=createClient(),player=createClient(),viewer=createClient();
  await until(()=>[host,player,viewer].every(c=>c.socket.readyState===1));
  const h=await send(host,"create_room",{name:"An"}),room_code=h.room_code;
  assert.equal(h.type,"session_ready");
  const p=await send(player,"join_room",{name:"Bình",room_code,role:"player"});
  const v=await send(viewer,"join_room",{name:"Xem",room_code,role:"viewer"});
  assert.equal(v.role,"viewer");await viewer.socket.tick();assert.equal(state(viewer).private,null);
  assert.equal((await send(host,"start_round",{host_token:h.host_token})).code,"NOT_READY");
  assert.equal((await send(viewer,"send_reaction",{reaction:"clap"})).code,"FORBIDDEN");
  assert.equal((await send(host,"set_round_config",{host_token:"bogus",round_config:{mode:"traditional",normal_draw_interval_ms:5000,is_speed_enabled:false,is_golden_goat_enabled:false}})).code,"INVALID_HOST_TOKEN");
  const offerH=state(host).private.ticket_selection.offers[0],offerP=state(player).private.ticket_selection.offers[0];
  assert.equal(offerH.cells.length,9);assert.equal(new Set(offerH.cells.flat().filter(n=>n!==null)).size,45);assert(offerH.cells.every(row=>row.filter(n=>n!==null).length===5));
  assert.equal((await send(host,"select_tickets",{ticket_ids:[offerH.ticket_id]})).type,"ack");
  assert.equal((await send(player,"select_tickets",{ticket_ids:[offerP.ticket_id]})).type,"ack");
  assert.equal((await send(host,"start_round",{host_token:h.host_token})).type,"ack");await player.socket.tick();
  const key="loto-mock-rooms-v1";
  function modify(fn){const data=JSON.parse(store.get(key));fn(data.rooms[room_code]);store.set(key,JSON.stringify(data));}
  const row=offerH.cells[0].filter(n=>n!==null);
  // The fixture fixes the draw order and two identical rows to exercise simultaneous valid claims deterministically.
  modify(room=>{room.members[p.participant_id].private.ticket_selection.offers[0].cells=structuredClone(offerH.cells);room.drawOrder=[...row,...Array.from({length:90},(_,i)=>i+1).filter(n=>!row.includes(n))];});
  async function draw(){modify(room=>room.next_draw_at_ms=Date.now()-1);await host.socket.tick();await player.socket.tick();}
  await draw();const playing=state(host).room;assert.equal(playing.draws[0].number,row[0]);
  assert.equal((await send(host,"set_number_marker",{round_id:playing.round_id,ticket_id:offerH.ticket_id,number:row[0],is_marked:true})).type,"ack");
  assert.equal(state(host).private.markers.length,1);
  assert.equal((await send(host,"claim",{round_id:playing.round_id,draw_index:1,ticket_ids:[offerH.ticket_id]})).code,"FALSE_CLAIM");
  assert.equal((await send(host,"claim",{round_id:playing.round_id,draw_index:1,ticket_ids:[offerH.ticket_id]})).code,"CLAIM_LOCKED");
  for(let i=1;i<5;i++)await draw();
  assert.equal((await send(host,"claim",{round_id:playing.round_id,draw_index:5,ticket_ids:[offerH.ticket_id]})).type,"ack");
  assert.equal((await send(player,"claim",{round_id:playing.round_id,draw_index:5,ticket_ids:[offerP.ticket_id]})).type,"ack");
  modify(room=>room.claim_window.closes_at_ms=Date.now()-1);await host.socket.tick();await player.socket.tick();
  const result=state(host).room.round_result;assert.equal(result.winners.length,2);assert(result.winners.every(w=>w.awarded_points===50));assert.equal(state(host).room.pot_points,20);
  assert.equal((await send(host,"return_to_lobby",{host_token:h.host_token})).type,"ack");assert.equal(state(host).room.phase,"lobby");
  player.socket.close();await wait(50);const resumed=createClient();await until(()=>resumed.socket.readyState===1);
  const response=await send(resumed,"resume_session",{room_code,session_token:p.session_token});assert.equal(response.participant_id,p.participant_id);assert.equal(response.type,"session_ready");
  console.log("Mock protocol: create/join/viewer, permissions, tickets, draws, marker, false claim, lock, shared win, pot, lobby, resume passed");
}
try{await testProtocol();}finally{for(const c of clients)c.socket.close();}
