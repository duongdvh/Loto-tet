import assert from "node:assert/strict";
import {getStoredSession} from "../js/session-storage.js";

const current = {
  room_code:"ABC123", participant_id:"p1", role:"host", session_token:"stored",
  host_token:"memory-only", tickets:"private"
};
assert.deepEqual(getStoredSession(current),{
  room_code:"ABC123", participant_id:"p1", role:"host", session_token:"stored"
});
assert.equal(current.host_token,"memory-only");
console.log("Storage keeps the resume token without the host grant or private state");
