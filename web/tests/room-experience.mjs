import assert from "node:assert/strict";
import {getInviteUrl,createQrMatrix,drawInviteQr} from "../js/invite-qr.js";
import {getViewerNumbers,renderViewerBoard} from "../js/viewer-board.js";
import {getWinnerCard,drawWinnerCard} from "../js/winner-card.js";
import {createWakeLockController,shouldKeepScreenOn,vibrateClaim} from "../js/device-support.js";

const url=getInviteUrl("https://name:secret@example.test/private-token?session_token=secret&host_token=secret#private","ABC123");
assert.equal(url,"https://example.test/?room=ABC123");
assert.equal(getInviteUrl("http://localhost:4173/?mock=1&token=private","ABC123",true),"http://localhost:4173/?room=ABC123&mock=1");
assert.throws(()=>getInviteUrl("https://example.test/","invalid"));
const matrix=createQrMatrix(url);
assert(matrix.length>=21&&matrix.every(row=>row.length===matrix.length));
let fills=[];
const qrCanvas={getContext:()=>({fillRect:(...args)=>fills.push(args)})};
assert(drawInviteQr(qrCanvas,url));
assert.equal(qrCanvas.width,(matrix.length+8)*6);assert.equal(qrCanvas.height,qrCanvas.width);
assert(fills.length>50);
assert(fills.slice(1).every(([x,y])=>x>=24&&y>=24));

const draws=[{number:7,is_golden:true},{number:90,is_golden:false}];
const board=getViewerNumbers(draws);
assert.equal(board.length,90);assert.equal(board[0].number,1);assert.equal(board.at(-1).number,90);
assert.equal(board.filter(cell=>cell.isDrawn).length,2);
assert(board[6].isGolden&&board[89].isCurrent&&!board[0].isDrawn);
const boardHtml=renderViewerBoard({draws});
assert.equal((boardHtml.match(/<li /g)||[]).length,90);
assert.equal((boardHtml.match(/aria-current="true"/g)||[]).length,1);

const room={phase:"finished",room_code:"ABC123",round_config:{mode:"full_ticket"},draws,
  participants:[{participant_id:"p1",name:"<An>",session_token:"private"}],
  round_result:{winners:[{participant_id:"p1",awarded_points:120,base_points:100,golden_bonus_points:0,pot_points:20}]}};
const card=getWinnerCard(room,"p1");
assert.deepEqual(card,{name:"<An>",roomCode:"ABC123",mode:"Full tờ",number:90,points:120,base:100,bonus:0,pot:20});
assert.equal(getWinnerCard(room,"p2"),null);
assert.equal(getWinnerCard({...room,phase:"playing"},"p1"),null);
const text=[];
const context={createLinearGradient:()=>({addColorStop(){}}),fillRect(){},strokeRect(){},beginPath(){},arc(){},fill(){},measureText:t=>({width:t.length*14}),fillText:t=>text.push(t)};
const cardCanvas={getContext:()=>context};
assert(drawWinnerCard(cardCanvas,card));assert.equal(cardCanvas.width,1080);assert(text.includes("<An>")&&text.includes("+120 điểm"));
assert(!text.join().includes("private"));

let requests=0,releases=0,listener;
const visible={visibilityState:"visible"};
const lock={release:async()=>{releases++;listener?.()},addEventListener:(type,fn)=>{listener=fn}};
const controller=createWakeLockController({wakeLock:{request:async type=>{assert.equal(type,"screen");requests++;return lock;}}},visible);
await controller.setActive(true);await controller.setActive(true);
assert.equal(requests,1);
visible.visibilityState="hidden";await controller.refresh();assert.equal(releases,1);
visible.visibilityState="visible";await controller.refresh();assert.equal(requests,2);
await controller.setActive(false);assert.equal(releases,2);
await createWakeLockController({},visible).setActive(true);
await createWakeLockController({wakeLock:{request:async()=>{throw Error("blocked")}}},visible).setActive(true);
let resolveLock;
const race=createWakeLockController({wakeLock:{request:()=>new Promise(resolve=>{resolveLock=resolve;})}},visible);
const pending=race.setActive(true);await race.setActive(false);resolveLock(lock);await pending;assert.equal(releases,3);
assert(shouldKeepScreenOn({phase:"playing"},true));assert(shouldKeepScreenOn({phase:"claiming"},true));
assert(!shouldKeepScreenOn({phase:"finished"},true)&&!shouldKeepScreenOn({phase:"playing"},false));
let duration;vibrateClaim({vibrate:ms=>{duration=ms}});assert.equal(duration,60);vibrateClaim({});vibrateClaim({vibrate(){throw Error("unsupported")}});
console.log("Room experience: safe QR, board 1–90, confirmed winner card, wake lock lifecycle and optional vibration passed");

let resolveFirst, finishRelease, notifyRelease;
const releaseStarted = new Promise(resolve => { notifyRelease = resolve; });
let attempts = 0;
const lockAfterReturn = { async release() {}, addEventListener() {} };
const returnDuringRelease = createWakeLockController({
  wakeLock: {
    request() {
      attempts++;
      if (attempts > 1) return Promise.resolve(lockAfterReturn);
      return new Promise(resolve => { resolveFirst = resolve; });
    }
  }
}, visible);
const original = returnDuringRelease.setActive(true);
await returnDuringRelease.setActive(false);
resolveFirst({ release: () => new Promise(resolve => { finishRelease = resolve; notifyRelease(); }) });
await releaseStarted;
await returnDuringRelease.setActive(true);
finishRelease();
await original;
assert.equal(attempts, 2, "re-entering a live round during release must reacquire a lock");
