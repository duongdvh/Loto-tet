import assert from "node:assert/strict";
import {createDrawAudio, getNewDrawNumber, isSoundEnabled} from "../js/draw-audio.js";
import {getRoomEventMessage} from "../js/room-events.js";

const lobby={room_code:"ABC123",round_id:null,phase:"lobby",round_config:{is_speed_enabled:false},draws:[]};
const initial={...lobby,round_id:"r1",phase:"playing"};
const first={...initial,draws:[{draw_index:1,number:7}]};
const second={...first,draws:[...first.draws,{draw_index:2,number:90}]};
assert(isSoundEnabled("host"));
assert(!isSoundEnabled("player")&&!isSoundEnabled("viewer"));
assert(isSoundEnabled("viewer",true)&&!isSoundEnabled("host",false));
assert.equal(getNewDrawNumber(initial,first),7);
assert.equal(getNewDrawNumber(lobby,first),7);
assert.equal(getNewDrawNumber(first,first),null);
assert.equal(getNewDrawNumber(first,second,true),null);
assert.equal(getNewDrawNumber(first,{...second,round_config:{is_speed_enabled:true}}),null);
assert.equal(getNewDrawNumber(first,{...second,room_code:"OTHER1"}),null);
assert.equal(getNewDrawNumber(first,{...second,phase:"finished"}),null);

const recordings=[];
function createAudio(source) {
  const entry={source,paused:false,plays:0,handlers:{},
    addEventListener(type,handler){this.handlers[type]=handler;},
    play(){this.plays++;return Promise.resolve();},
    pause(){this.paused=true;}
  };
  recordings.push(entry);return entry;
}
const audio=createDrawAudio({createAudio});
const host={role:"host",preference:null,isAwaitingSnapshot:false};
audio.update(initial,first,{...host,role:"player"});
audio.update(initial,first,{...host,role:"viewer"});
audio.update(initial,first,{...host,isAwaitingSnapshot:true});
assert.equal(recordings.length,0);
audio.update(initial,first,host);
assert.equal(recordings[0].source,"/so/7.mp3");assert.equal(recordings[0].plays,1);
audio.update(first,first,host);assert.equal(recordings.length,1);
audio.update(first,second,host);
assert(recordings[0].paused);assert.equal(recordings[1].source,"/so/90.mp3");
recordings[0].handlers.error();assert(!recordings[1].paused);
recordings[1].handlers.error();assert(recordings[1].paused);
audio.update(first,second,{...host,role:"viewer",preference:true});
assert.equal(recordings.length,3);
audio.update(second,second,{...host,preference:false});assert(recordings[2].paused);
audio.update(first,{...second,round_config:{is_speed_enabled:true}},host);
assert.equal(recordings.length,3);
createDrawAudio({createAudio,isMock:true}).update(initial,first,host);
assert.equal(recordings.length,3);
const rejected=createDrawAudio({createAudio:source=>{const entry=createAudio(source);entry.play=()=>Promise.reject(new Error("NotAllowedError"));return entry;}});
rejected.update(initial,first,host);await Promise.resolve();await Promise.resolve();assert(recordings.at(-1).paused);

const room={round_id:"r1",is_session_ended:false,participants:[{participant_id:"p1",name:"<An>"}]};
for(const reaction of ["clap","laugh","wow","heart"]){
  const event=getRoomEventMessage({type:"reaction",participant_id:"p1",reaction},room);
  assert.equal(event.kind,"reaction");assert(event.text.startsWith("<An>"));
}
const challenge={type:"claim_challenge",participant_id:"p1",round_id:"r1",draw_index:7,challenge:"Chúc Tết!"};
assert.deepEqual(getRoomEventMessage(challenge,room),{kind:"challenge",text:"<An> báo kinh sai: Chúc Tết!"});
assert.equal(getRoomEventMessage({...challenge,round_id:"old"},room),null);
assert.equal(getRoomEventMessage({type:"reaction",reaction:"constructor"},room),null);
assert.equal(getRoomEventMessage(challenge,{...room,is_session_ended:true}),null);
console.log("Audio/events: role defaults, opt-in, new draws, speed, resume, missing audio, rejection and room messages passed");

const bufferedRequests = [];
const sounds = [];
let isInGesture = false;
let resumes = 0;
const context = {
  state: "suspended",
  destination: {},
  resume() {
    assert(isInGesture, "unlock phải gọi resume trong thao tác chạm");
    resumes++;
    this.state = "running";
    return Promise.resolve();
  },
  async decodeAudioData(bytes) { return bytes; },
  createBufferSource() {
    return {
      connect() {},
      disconnect() {},
      start() { sounds.push({ action: "start", value: this.buffer }); },
      stop() { sounds.push({ action: "stop", value: this.buffer }); }
    };
  }
};
const unlocked = createDrawAudio({
  createContext: () => context,
  createAudio: () => { assert.fail("dùng lại AudioContext đã mở"); },
  fetchAudio(url, { signal }) {
    return new Promise(resolve => bufferedRequests.push({ url, signal, resolve }));
  }
});
isInGesture = true;
const ready = unlocked.unlock();
isInGesture = false;
await ready;
assert.equal(resumes, 1);
await unlocked.unlock();
assert.equal(resumes, 1);
unlocked.update(initial, first, host);
unlocked.update(first, second, host);
assert.deepEqual(bufferedRequests.map(request => request.url), ["/so/7.mp3", "/so/90.mp3"]);
assert(bufferedRequests[0].signal.aborted);
for (const [index, request] of bufferedRequests.entries()) {
  request.resolve({ ok: true, arrayBuffer: async () => index });
}
await new Promise(resolve => setImmediate(resolve));
assert.deepEqual(sounds, [{ action: "start", value: 1 }]);
unlocked.update(second, second, {...host, isAwaitingSnapshot: true});
assert.deepEqual(sounds, [{ action: "start", value: 1 }, { action: "stop", value: 1 }]);
assert.equal(bufferedRequests.length, 2);
await createDrawAudio({isMock: true, createContext: () => assert.fail("mock không mở AudioContext")}).unlock();
console.log("Audio unlock: trusted gesture, reuses context, cancels stale clips and stops on reconnect");
