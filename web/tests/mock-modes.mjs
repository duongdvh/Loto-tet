import assert from "node:assert/strict";
import {createRoom,createParticipant,selectTickets,updateConfig,startRound,advanceRoom,submitClaim,getSnapshot,endSession} from "../js/mock-game.js";

function createFixture(mode,goldenIndex) {
  const room=createRoom("ABC123");
  const host=createParticipant(room,"An","host","host",0);
  const player=createParticipant(room,"Bình","player","player",0);
  const ticket=room.members[host.participant_id].private.ticket_selection.offers[0];
  const other=room.members[player.participant_id].private.ticket_selection.offers[0];
  // Identical cells and a fixed order are test-only fixtures for repeatable shared wins.
  other.cells=structuredClone(ticket.cells);
  selectTickets(room,host.participant_id,[ticket.ticket_id]);
  selectTickets(room,player.participant_id,[other.ticket_id]);
  updateConfig(room,{mode,normal_draw_interval_ms:5000,is_speed_enabled:true,is_golden_goat_enabled:true});
  startRound(room,0);
  const numbers=ticket.cells.flat().filter(number=>number!==null);
  room.drawOrder=[...numbers,...Array.from({length:90},(_,index)=>index+1).filter(number=>!numbers.includes(number))];
  room.goldenSecret=room.drawOrder[goldenIndex-1];
  assert.equal(getSnapshot(room,host.participant_id).room.golden_number,null);
  assert(!("goldenSecret" in getSnapshot(room,host.participant_id).room));
  return {room,host,player,ticket,other};
}

function drawUntil(room,count) {
  while(room.draws.length<count)advanceRoom(room,room.next_draw_at_ms);
}
function claim(fixture,player,ticket) {
  const {room}=fixture;
  return submitClaim(room,player.participant_id,{round_id:room.round_id,draw_index:room.draws.length,ticket_ids:[ticket.ticket_id]},room.draws.at(-1).drawn_at_ms);
}
function finishShared(fixture) {
  const {room,host,player,ticket,other}=fixture;
  claim(fixture,host,ticket);claim(fixture,player,other);
  assert.equal(room.phase,"claiming");
  advanceRoom(room,room.claim_window.closes_at_ms-1);assert.equal(room.phase,"claiming");
  advanceRoom(room,room.claim_window.closes_at_ms);
  assert.equal(room.phase,"finished");
  assert.equal(room.round_result.winners.length,2);
  return room.round_result.winners;
}

const double=createFixture("double_kinh",5);
drawUntil(double.room,5);
assert.equal(double.room.golden_number,double.room.draws[4].number);
assert.throws(()=>claim(double,double.host,double.ticket),{code:"FALSE_CLAIM"});
assert.throws(()=>claim(double,double.host,double.ticket),{code:"CLAIM_LOCKED"});
drawUntil(double.room,10);
const doubleWinners=finishShared(double);
assert(doubleWinners.every(winner=>winner.base_points===50&&winner.golden_bonus_points===0&&winner.pot_points===0&&winner.awarded_points===50&&!winner.has_full_ticket));
assert.equal(double.room.pot_points,20);

const full=createFixture("full_ticket",45);
drawUntil(full.room,44);
assert.equal(full.room.golden_number,null);
assert.throws(()=>claim(full,full.host,full.ticket),{code:"FALSE_CLAIM"});
drawUntil(full.room,45);
assert.equal(full.room.golden_number,full.room.draws[44].number);
assert(full.room.draws[44].is_golden);
const fullWinners=finishShared(full);
assert(fullWinners.every(winner=>winner.base_points===50&&winner.golden_bonus_points===50&&winner.pot_points===10&&winner.awarded_points===110&&winner.has_full_ticket));
assert.equal(full.room.pot_points,0);
assert.equal(full.host.full_ticket_wins,1);
assert.equal(full.player.score_points,110);
endSession(full.room);
assert(full.room.awards.some(award=>award.kind==="most_full_tickets"&&award.participant_ids.length===2));

const traditional=createFixture("traditional",5);
drawUntil(traditional.room,5);
const goldenWinners=finishShared(traditional);
assert(goldenWinners.every(winner=>winner.golden_bonus_points===50&&winner.awarded_points===100));
assert.equal(traditional.room.pot_points,20);
console.log("Mock modes: Kinh đôi, Full tờ, golden reveal, bonus, shared pot and awards passed");
