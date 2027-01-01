import assert from "node:assert/strict";

const origin = new URL(process.argv[2] ?? "http://127.0.0.1:3000");
const endpoint = new URL("/ws", origin);
endpoint.protocol = origin.protocol === "https:" ? "wss:" : "ws:";
const clients = [];
const mode=process.argv.find(value=>value.startsWith("--mode="))?.slice(7)??"traditional";
const isGoldenEnabled=process.argv.includes("--golden");
assert(["traditional","double_kinh","full_ticket"].includes(mode),"Unsupported --mode");
const RESPONSE_TIMEOUT_MS = 5000;
const DRAW_TIMEOUT_MS = 12000;
let requestCounter = 0;

function waitFor(check, timeoutMs = RESPONSE_TIMEOUT_MS) {
  const deadline = Date.now() + timeoutMs;
  return new Promise((resolve, reject) => {
    function poll() {
      try {
        const value = check();
        if (value) resolve(value);
        else if (Date.now() >= deadline) reject(new Error("Timed out waiting for server"));
        else setTimeout(poll, 20);
      } catch (error) { reject(error); }
    }
    poll();
  });
}

async function createClient() {
  const socket = new WebSocket(endpoint);
  const client = { socket, messages: [] };
  clients.push(client);
  socket.addEventListener("message", event => client.messages.push(JSON.parse(event.data)));
  await waitFor(() => socket.readyState === WebSocket.OPEN);
  return client;
}

function getState(client) {
  return client.messages.filter(message => message.type === "state").at(-1);
}

async function send(client, type, fields = {}) {
  const request_id = String(++requestCounter);
  client.socket.send(JSON.stringify({ type, request_id, ...fields }));
  return waitFor(() => client.messages.find(message => message.request_id === request_id));
}

async function expectAck(client, type, fields) {
  const response = await send(client, type, fields);
  assert.equal(response.type, "ack", type + ": " + (response.code ?? "unexpected response"));
  await waitFor(() => getState(client)?.room.revision >= response.revision);
  return response;
}

async function expectError(client, type, fields, code) {
  const response = await send(client, type, fields);
  assert.equal(response.type, "error", type);
  assert.equal(response.code, code, type);
  return response;
}

async function checkHttp() {
  const health = await fetch(new URL("/health", origin), { signal: AbortSignal.timeout(RESPONSE_TIMEOUT_MS) });
  assert.equal(health.status, 204);
  for (const file of ["/", "/styleguide.html", "/tokens.css", "/app.css", "/js/app.js", "/assets/goat.webp", "/fonts/Lobster-Regular.woff2", "/fonts/BeVietnamPro-Regular.woff2"]) {
    const response = await fetch(new URL(file, origin), { signal: AbortSignal.timeout(RESPONSE_TIMEOUT_MS) });
    assert.equal(response.status, 200, file);
    assert((await response.arrayBuffer()).byteLength > 0, file);
  }
  assert.equal((await fetch(new URL("/so/0.mp3", origin), { signal: AbortSignal.timeout(RESPONSE_TIMEOUT_MS) })).status, 404);
  console.log("HTTP: health, UI assets, invalid audio route passed");
}

function checkTicket(ticket) {
  assert.equal(ticket.cells.length, 9);
  const numbers = ticket.cells.flat().filter(number => number !== null);
  assert.equal(new Set(numbers).size, 45);
  for (const row of ticket.cells) {
    assert.equal(row.length, 9);
    assert.equal(row.filter(number => number !== null).length, 5);
    row.forEach((number, column) => {
      if (number !== null) {
        const minimum = column === 0 ? 1 : column * 10;
        const maximum = column === 8 ? 90 : column * 10 + 9;
        assert(Number.isInteger(number) && number >= minimum && number <= maximum);
      }
    });
  }
}

async function openRoom() {
  const host = await createClient();
  const hostSession = await send(host, "create_room", { name: "Chủ xị" });
  assert.equal(hostSession.type, "session_ready");
  const room_code = hostSession.room_code;
  assert.match(room_code, /^[A-Z0-9]{6}$/);
  const player = await createClient(), viewer = await createClient();
  const playerSession = await send(player, "join_room", { room_code: room_code.toLowerCase(), name: "Người chơi", role: "player" });
  const viewerSession = await send(viewer, "join_room", { room_code, name: "Khán giả", role: "viewer" });
  assert.equal(playerSession.role, "player");
  assert.equal(viewerSession.role, "viewer");
  await waitFor(() => getState(host)?.room.participants.length === 3 && getState(player) && getState(viewer));
  assert.equal(getState(viewer).private, null);
  for (const client of [host, player]) {
    const offers = getState(client).private.ticket_selection.offers;
    assert.equal(offers.length, 6);
    offers.forEach(checkTicket);
  }
  return { host, player, viewer, hostSession, playerSession, room_code };
}

async function prepareRound({ host, player, viewer, hostSession }, roundMode = "traditional", isGolden = false) {
  const host_token = hostSession.host_token;
  await expectError(host, "start_round", { host_token }, "NOT_READY");
  await expectError(viewer, "send_reaction", { reaction: "clap" }, "FORBIDDEN");
  await expectError(host, "start_round", { host_token: "invalid" }, "INVALID_HOST_TOKEN");
  await expectAck(player, "set_waiting", { is_waiting: true });
  await expectAck(player, "set_waiting", { is_waiting: false });
  await expectAck(host, "set_round_config", { host_token, round_config: {
    mode: roundMode, normal_draw_interval_ms: 5000, is_speed_enabled: true, is_golden_goat_enabled: isGolden
  } });
  const tickets = new Map();
  for (const client of [host, player]) {
    const selected = getState(client).private.ticket_selection.offers.slice(0, 3);
    tickets.set(client, selected);
    await expectAck(client, "select_tickets", { ticket_ids: selected.map(ticket => ticket.ticket_id) });
  }
  await expectAck(host, "start_round", { host_token });
  await waitFor(() => getState(viewer)?.room.phase === "playing");
  assert.equal(getState(host).room.draw_interval_ms, 3000);
  console.log("Lobby: roles, private tickets, waiting, configuration and start passed");
  return tickets;
}

function getClaimTickets(tickets, draws, roundMode) {
  const before = new Set(draws.slice(0, -1).map(draw => draw.number));
  const after = new Set(draws.map(draw => draw.number));
  const required = {traditional:1,double_kinh:2,full_ticket:9}[roundMode];
  const qualifies = (ticket, numbers) => ticket.cells.filter(row =>
    row.filter(number => number !== null).every(number => numbers.has(number))).length >= required;
  return tickets.filter(ticket => qualifies(ticket, after) && !qualifies(ticket, before));
}

async function checkFirstDraw({ host, viewer }, tickets) {
  const room = await waitFor(() => {
    const next = getState(host)?.room;
    return next?.draws.length === 1 && next;
  }, DRAW_TIMEOUT_MS);
  const { round_id, draws } = room;
  const number = draws[0].number;
  const markable = tickets.get(host).find(ticket => ticket.cells.flat().includes(number));
  if (markable) {
    await expectAck(host, "set_number_marker", { round_id, ticket_id: markable.ticket_id, number, is_marked: true });
    assert.equal(getState(host).private.markers.length, 1);
  }
  const fields = { round_id, draw_index: 1, ticket_ids: tickets.get(host).map(ticket => ticket.ticket_id) };
  await expectError(host, "claim", fields, "FALSE_CLAIM");
  await expectError(host, "claim", fields, "CLAIM_LOCKED");
  await waitFor(() => viewer.messages.some(message => message.type === "claim_challenge"));
  console.log("Draw: false claim, lock, challenge" + (markable ? ", private marker" : "") + " passed");
}

async function checkResult({ host, player, viewer, hostSession }, tickets) {
  for (let index = 2; index <= 90; index++) {
    const room = await waitFor(() => {
      const next = getState(host)?.room;
      return next?.draws.length >= index && next;
    }, DRAW_TIMEOUT_MS);
    assert.equal(new Set(room.draws.map(draw => draw.number)).size, room.draws.length);
    const claims = [host, player].map(client => ({ client, valid: getClaimTickets(tickets.get(client), room.draws, room.round_config.mode) }))
      .filter(claim => claim.valid.length > 0);
    if (!claims.length) continue;
    await Promise.all(claims.map(({ client, valid }) => expectAck(client, "claim", {
      round_id: room.round_id, draw_index: index, ticket_ids: valid.map(ticket => ticket.ticket_id)
    })));
    await waitFor(() => getState(viewer)?.room.phase === "claiming");
    const finished = await waitFor(() => {
      const next = getState(host)?.room;
      return next?.phase === "finished" && next;
    }, DRAW_TIMEOUT_MS);
    assert.equal(finished.round_result.winners.length, claims.length);
    assert.equal(finished.round_result.reason, "claimed");
    assert(finished.round_result.winners.every(winner => winner.base_points === Math.floor(100 / claims.length)));
    const pot=20 + 100 % claims.length, isFull=room.round_config.mode==="full_ticket";
    const potShare=isFull?Math.floor(pot/claims.length):0;
    const goldenBonus=room.draws.at(-1).is_golden?Math.floor(100/claims.length):0;
    assert.equal(finished.pot_points,pot-potShare*claims.length);
    assert.equal(room.golden_number,room.draws.find(draw=>draw.is_golden)?.number??null);
    for(const winner of finished.round_result.winners){
      assert.equal(winner.golden_bonus_points,goldenBonus);
      assert.equal(winner.pot_points,potShare);
      assert.equal(winner.awarded_points,winner.base_points+goldenBonus+potShare);
      if(isFull)assert(winner.has_full_ticket);
    }
    for (const winner of finished.round_result.winners) {
      assert.equal(finished.participants.find(participant => participant.participant_id === winner.participant_id).score_points, winner.awarded_points);
    }
    await expectAck(host, "return_to_lobby", { host_token: hostSession.host_token });
    assert.equal(getState(host).room.phase, "lobby");
    console.log("Result: valid claim, claim window, score, viewer, new round passed at draw " + index);
    return;
  }
  assert.fail("No valid claim before exhaustion");
}

async function checkResume({ host, player, hostSession, playerSession, room_code }) {
  player.socket.close();
  await waitFor(() => getState(host).room.participants.find(participant => participant.participant_id === playerSession.participant_id)?.is_connected === false);
  const resumed = await createClient();
  const response = await send(resumed, "resume_session", { room_code, session_token: playerSession.session_token });
  assert.equal(response.type, "session_ready");
  assert.equal(response.participant_id, playerSession.participant_id);
  await waitFor(() => getState(resumed));
  await expectAck(host, "transfer_host", { host_token: hostSession.host_token, participant_id: playerSession.participant_id });
  await waitFor(() => resumed.messages.some(message => message.type === "host_granted"));
  await waitFor(() => getState(resumed).room.participants.find(participant => participant.participant_id === playerSession.participant_id)?.role === "host");
  console.log("Session: reconnect and explicit host transfer passed");
}

async function checkHostPauseAndResume() {
  const context = await openRoom();
  const { host, player, viewer, hostSession, room_code } = context;
  await prepareRound(context);
  const before = await waitFor(() => {
    const room = getState(host)?.room;
    return room?.draws.length === 1 && room;
  }, DRAW_TIMEOUT_MS);
  await expectAck(player, "send_reaction", { reaction: "clap" });
  await waitFor(() => viewer.messages.some(message => message.type === "reaction" && message.reaction === "clap"));
  await expectError(player, "send_reaction", { reaction: "clap" }, "RATE_LIMITED");
  host.socket.close();
  const paused = await waitFor(() => {
    const room = getState(player)?.room;
    return room?.is_paused_for_host && room;
  });
  assert.equal(paused.next_draw_at_ms, null);
  assert(Number.isInteger(paused.host_transfer_at_ms));
  const resumed = await createClient();
  const session = await send(resumed, "resume_session", { room_code, session_token: hostSession.session_token });
  assert.equal(session.type, "session_ready");
  assert.equal(session.participant_id, hostSession.participant_id);
  assert.equal(session.role, "host");
  assert(session.host_token !== hostSession.host_token, "host token must rotate");
  const room = await waitFor(() => {
    const state = getState(resumed)?.room;
    return state && !state.is_paused_for_host && state.next_draw_at_ms !== null && state;
  });
  assert.equal(room.round_id, before.round_id);
  assert(room.draws.length >= before.draws.length);
  await expectError(resumed, "transfer_host", { host_token: hostSession.host_token, participant_id: getState(player).room.participants.find(x => x.role === "player").participant_id }, "INVALID_HOST_TOKEN");
  await expectAck(resumed, "transfer_host", { host_token: session.host_token, participant_id: getState(player).room.participants.find(x => x.role === "player").participant_id });
  await waitFor(() => player.messages.some(message => message.type === "host_granted"));
  await waitFor(() => getState(player)?.room.participants.find(x => x.role === "host")?.participant_id !== hostSession.participant_id);
  console.log("Host disconnect: timer paused, resume, host token rotated, old token rejected, transfer; reaction and rate limit passed");
}

try {
  try { await checkHttp(); }
  catch (error) {
    throw new Error("Rust server HTTP prerequisite failed: " + origin.origin, { cause: error });
  }
  if (!process.argv.includes("--pause-only")) {
    const room = await openRoom();
    const tickets = await prepareRound(room,mode,isGoldenEnabled);
    await checkFirstDraw(room, tickets);
    await checkResult(room, tickets);
    await checkResume(room);
  }
  await checkHostPauseAndResume();
  console.log("Real Rust server integration passed");
} finally {
  for (const client of clients) client.socket.close();
}
