import assert from "node:assert/strict";
import {createGameSounds} from "../js/game-sounds.js";
import {isWinningTransition} from "../js/state-effects.js";

const starts = [], disconnected = [];
const context = {
  state:"suspended", currentTime:10, destination:{},
  async resume(){this.state="running";},
  createOscillator(){
    return {
      frequency:{}, connect(){}, disconnect(){disconnected.push("oscillator");},
      start(time){starts.push([this.frequency.value,time]);}, stop(){}
    };
  },
  createGain(){
    return {connect(){},disconnect(){disconnected.push("gain");},gain:{
      setValueAtTime(){},linearRampToValueAtTime(){},exponentialRampToValueAtTime(){}
    }};
  }
};
let created = 0;
const sounds = createGameSounds({createContext:()=>{created++;return context;}});
sounds.play("win");
assert.equal(created,0);
sounds.unlock();
sounds.play("win");
assert.deepEqual(starts,[[490,10],[745,10.08]]);
sounds.setEnabled(false);
assert.equal(disconnected.length,4);
sounds.play("challenge");
assert.equal(starts.length,2);
sounds.setEnabled(true);
sounds.play("challenge");
assert.deepEqual(starts.slice(2),[[285,10],[165,10.08]]);
assert.equal(created,1);

const snapshot = (phase,winners=[]) => ({room:{room_code:"ABC123",round_id:"r1",phase,round_result:{winners}}});
assert(isWinningTransition(snapshot("claiming"),snapshot("finished",[{}]),false));
assert(!isWinningTransition(snapshot("claiming"),snapshot("finished",[{}]),true));
assert(!isWinningTransition(snapshot("finished"),snapshot("finished",[{}]),false));
assert(!isWinningTransition(snapshot("claiming"),snapshot("finished"),false));
console.log("WebAudio: gesture, mute, win, challenge and reconnect passed");
