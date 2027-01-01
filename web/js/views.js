import {escapeHtml as h, renderTicketChoices, renderPlayingTickets} from "./ticket-view.js";
import {isSoundEnabled} from "./draw-audio.js";
import {renderViewerBoard} from "./viewer-board.js";
const MODE_LABELS = {traditional:"Truyền thống",double_kinh:"Kinh đôi",full_ticket:"Full tờ"};
const ROLE_LABELS = {host:"Chủ xị",player:"Người chơi",viewer:"Khán giả"};
const PHASE_LABELS = {lobby:"Phòng chờ",playing:"Đang chơi",claiming:"Xét kinh",finished:"Kết quả"};
const SIGN_LIGHTS = '<span class="sign-lights" aria-hidden="true"><span class="sign-lights-edge sign-lights-top"></span><span class="sign-lights-edge sign-lights-bottom"></span><span class="sign-lights-edge sign-lights-left"></span><span class="sign-lights-edge sign-lights-right"></span></span>';
const STAGE_DECORATION = `<div class="stage-lantern stage-lantern-left" aria-hidden="true"><div class="stage-lantern-body"></div></div>
      <div class="stage-lantern stage-lantern-right" aria-hidden="true"><div class="stage-lantern-body"></div></div>
      <svg class="stage-fringe" aria-hidden="true">
        <defs><pattern id="stage-tassel-pattern" width="16" height="26" patternUnits="userSpaceOnUse">
          <path d="M0 2h16" stroke="#FFC72C" stroke-width="4"/><path d="M8 3v5" stroke="#FFC72C" stroke-width="2"/>
          <circle cx="8" cy="9" r="3" fill="#FFC72C"/><path d="M8 11 3 23M8 11 6 25M8 11v15M8 11l2 14M8 11l5 12" stroke="#FFC72C" stroke-width="1.7" stroke-linecap="round"/>
        </pattern></defs><rect width="100%" height="26" fill="url(#stage-tassel-pattern)"/>
      </svg>`;
const FLAG = '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true"><path d="M5 21V3m0 1h13l-3 5 3 5H5" stroke-linejoin="round" stroke-linecap="round"/></svg>';
const CAGE = `<svg class="draw-cage" viewBox="0 0 200 180" role="img" aria-label="Lồng cầu quay">
      <g fill="none" stroke="#ffc72c" stroke-width="3" stroke-linecap="round" stroke-linejoin="round">
        <path d="M36 158h127M61 158l15-31m64 31-15-31"/>
        <circle cx="101" cy="79" r="60" fill="#380d12" stroke="#FFC72C" stroke-width="5"/>
        <g class="draw-cage-wheel"><ellipse cx="101" cy="79" rx="39" ry="60"/><ellipse cx="101" cy="79" rx="17" ry="60"/>
        <ellipse cx="101" cy="79" rx="60" ry="24"/><path d="M41 79h120M101 19v120M48 50q53 25 106 0M48 108q53-25 106 0"/>
        </g><path d="M101 79h67v-20h20" stroke-width="5"/><circle cx="188" cy="59" r="7" fill="#B3121F"/>
        <path d="M63 137h76l-10 9H73z" fill="#FFC72C"/>
      </g>
      <g stroke="#7A0B14" stroke-width="1.5"><circle cx="76" cy="111" r="10" fill="#FFF4DC"/><circle cx="101" cy="118" r="10" fill="#FFC72C"/><circle cx="125" cy="109" r="10" fill="#FFF4DC"/></g>
      <g fill="#2B1608" font-size="10" font-family="Arial,sans-serif" font-weight="700" text-anchor="middle"><text x="76" y="114">7</text><text x="101" y="121">12</text><text x="125" y="112">8</text></g>
    </svg>`;
const disabled = isDisabled => isDisabled ? "disabled" : "";
function getPlayerName(room,id) { return room.participants.find(player=>player.participant_id===id)?.name ?? "Người chơi"; }
function renderMarkerStyle(markerStyle) {
  return `<label class="field"><span>Vật dằn số (chỉ hiển thị trên máy này)</span><select data-marker-style><option value="corn" ${markerStyle==="corn"?"selected":""}>Hạt bắp</option><option value="wood" ${markerStyle==="wood"?"selected":""}>Con cờ gỗ</option></select></label>`;
}
export function renderHome({isConnected,roomCode="",isMock=false,savedRoom=""}) {
  return `<section class="app-hero">${STAGE_DECORATION}<div class="sign">${SIGN_LIGHTS}<p>Đêm gánh lô tô hội chợ ngày Tết</p><h1 class="heading">Lô tô Tết</h1><p>Tạo phòng, rủ bạn bè, chờ kinh!</p></div><img src="assets/goat.webp" alt="Linh vật dê bên hoa mai" width="1200" height="800"></section>
    ${isMock?'<p class="notice notice-wait"><strong>Chế độ thử nghiệm.</strong> Các tab cùng trình duyệt có thể chơi chung dữ liệu mô phỏng.</p>':""}
    ${savedRoom?`<div class="app-panel" style="margin-bottom:1rem"><div class="app-row"><span>Phiên đã lưu: ${h(savedRoom)}</span><button class="button button-secondary" data-action="resume" ${disabled(!isConnected)}>Vào lại phiên</button></div></div>`:""}
    <div class="app-grid"><section class="app-panel"><h2>Tạo phòng</h2><form class="app-form" data-form="create"><label class="field"><span>Tên của bạn</span><input name="name" required maxlength="24" autocomplete="nickname"></label><button class="button button-gold" ${disabled(!isConnected)}>Tạo phòng</button></form></section>
    <section class="app-panel"><h2>Vào phòng</h2><form class="app-form" data-form="join"><label class="field"><span>Mã phòng</span><input name="room_code" required maxlength="6" minlength="6" pattern="[A-Za-z0-9]{6}" value="${h(roomCode)}" autocapitalize="characters"></label><label class="field"><span>Tên của bạn</span><input name="name" maxlength="24" required autocomplete="nickname"></label><label class="field"><span>Vai trò</span><select name="role"><option value="player">Người chơi</option><option value="viewer">Khán giả (màn hình chung)</option></select></label><button class="button button-primary" ${disabled(!isConnected)}>Vào phòng</button></form></section></div>`;
}
function renderRoomBar(room,me,ui) {
  const isConnected=ui.isConnected, isSoundOn=isSoundEnabled(me.role,ui.soundPreference);
  return `<div class="app-room-bar"><div><h1 class="heading app-title">${PHASE_LABELS[room.phase]}</h1><span class="app-subtle">Mã phòng</span> <strong class="app-room-code">${h(room.room_code)}</strong></div><div class="app-row"><span class="badge badge-${me.role}">${ROLE_LABELS[me.role]}</span><button class="button button-secondary" data-action="sound" aria-pressed="${isSoundOn}">${isSoundOn?"Tắt tiếng hô":"Bật tiếng hô"}</button><button class="button button-secondary" data-action="effect-sound" aria-pressed="${Boolean(ui.isEffectSoundOn)}">${ui.isEffectSoundOn?"Tắt âm hiệu ứng":"Bật âm hiệu ứng"}</button><button class="button button-secondary" data-action="share">Chia sẻ link</button><button class="button button-secondary" data-action="invite" aria-expanded="${Boolean(ui.isInviteOpen)}" aria-controls="room-invite-panel">${ui.isInviteOpen?"Ẩn QR":"Mã QR"}</button><button class="button button-secondary" data-action="leave">Rời giao diện</button></div></div>${!isConnected?'<div class="notice notice-wait">Mất kết nối. Đang thử vào lại…</div>':""}`;
}
function renderInvitePanel(isOpen) {
  return `<section id="room-invite-panel" class="app-panel app-invite" ${isOpen?"":"hidden"}><div><h2>Mời bạn vào phòng</h2><p id="room-invite-status">Quét mã để mở trang vào phòng. Không chứa token phiên.</p></div>${isOpen?'<canvas id="room-invite-qr" role="img" aria-label="Mã QR mời vào phòng"></canvas>':""}</section>`;
}
function renderParticipants(room,me,isConnected) {
  const list=room.participants.map(player=>`<li class="app-member"><div><span class="app-member-name">${h(player.name)}</span> <span class="badge badge-${player.role}">${ROLE_LABELS[player.role]}</span> ${player.is_waiting?'<span class="badge badge-waiting">Chờ</span>':""}<div class="app-subtle">${player.is_connected?"Đang kết nối":"Mất kết nối"} · ${player.score_points} điểm</div></div>${me.role==="host"&&player.role==="player"&&player.is_connected&&!room.is_session_ended?`<button class="button button-secondary" data-action="transfer" data-player="${h(player.participant_id)}" ${disabled(!isConnected)}>Chuyển chủ xị</button>`:""}</li>`).join("");
  return `<section class="app-panel"><h2>Thành viên (${room.participants.length})</h2><ul class="app-member-list">${list}</ul></section>`;
}
function renderConfig(room,me,isConnected) {
  const c=room.round_config,isReadOnly=me.role!=="host"||!isConnected;
  if(me.role!=="host") return `<section class="app-panel"><h2>Luật ván</h2><p>${MODE_LABELS[c.mode]} · ${room.draw_interval_ms/1000} giây</p><p>Siêu tốc: ${c.is_speed_enabled?"Bật":"Tắt"} · Dê Vàng: ${c.is_golden_goat_enabled?"Bật":"Tắt"}</p></section>`;
  return `<section class="app-panel"><h2>Luật ván</h2><form class="app-form" data-form="config"><label class="field"><span>Điều kiện thắng</span><select name="mode" ${disabled(isReadOnly)}>${Object.entries(MODE_LABELS).map(([v,l])=>`<option value="${v}" ${v===c.mode?"selected":""}>${l}</option>`).join("")}</select></label><label class="field"><span>Nhịp thường (giây)</span><input name="interval" type="number" min="5" max="10" step="1" value="${c.normal_draw_interval_ms/1000}" required ${disabled(isReadOnly)}></label><label class="app-check"><input type="checkbox" name="speed" ${c.is_speed_enabled?"checked":""} ${disabled(isReadOnly)}>Siêu tốc (3 giây)</label><label class="app-check"><input type="checkbox" name="golden" ${c.is_golden_goat_enabled?"checked":""} ${disabled(isReadOnly)}>Dê Vàng</label><button class="button button-secondary" ${disabled(isReadOnly)}>Lưu lựa chọn</button></form></section>`;
}
function renderLobby(room,me,privateState,ui) {
  const selection=privateState?.ticket_selection;
  const isPlayer=me.role!=="viewer";
  return `<div class="app-grid"><div class="app-stack">${renderParticipants(room,me,ui.isConnected)}${renderConfig(room,me,ui.isConnected)}</div><div class="app-stack"><section class="app-panel"><h2>Sẵn sàng</h2><p>Hũ lộc: <strong>${room.pot_points} điểm</strong></p>${isPlayer?`<div class="app-row"><button data-action="waiting" class="button button-waiting" ${disabled(!ui.isConnected)}>${FLAG}${me.is_waiting?"Tham gia ván":"Chờ!"}</button>${me.role==="host"?`<button class="button button-gold" data-action="start" ${disabled(!ui.isConnected)}>Bắt đầu</button>`:""}</div><p class="app-field-note">Chủ xị bắt đầu khi có ít nhất 2 người sẵn sàng, mỗi người đã chọn 1–3 tờ.</p>`:'<p>Khán giả theo dõi khi chủ xị bắt đầu ván.</p>'}</section></div></div>
    ${isPlayer&&selection?`<section class="app-panel" style="margin-top:1rem"><h2>Chọn 1–3 trong 6 tờ</h2>${renderMarkerStyle(ui.markerStyle)}<form data-form="tickets" class="app-form"><div class="app-choices">${renderTicketChoices(selection.offers,ui.draftTickets,ui.markerStyle,{isDisabled:me.is_waiting||!ui.isConnected})}</div><p>Đã chọn ${ui.draftTickets.length}/3 tờ · Đã lưu ${selection.selected_ticket_ids.length} tờ</p><button class="button button-primary" ${disabled(me.is_waiting||!ui.isConnected||ui.draftTickets.length<1)}>Xác nhận tờ</button></form></section>`:""}`;
}
function renderDrawStage(room) {
  const last=room.draws.at(-1);
  return `<div class="draw-stage ${room.phase === "playing" && !room.is_paused_for_host ? "is-turning" : ""}"><div><div class="draw-marker-current" aria-label="Số hiện tại ${last?.number??"chưa quay"}" ${last?.is_golden?'style="border-color:var(--color-gold)"':""}>${last?.number??"–"}</div><span class="draw-stage-label">${last?.is_golden?"Dê Vàng":"Số hiện tại"}</span></div><div>${CAGE}<span class="draw-stage-label">Lồng cầu quay</span></div></div>`;
}
function renderDrawHistory(room) {
  return `<section class="app-panel"><h2>Đã quay ${room.draws.length}/90</h2>${room.draws.length?`<ol class="app-draw-history">${room.draws.map((draw,i)=>`<li class="draw-ball ${draw.is_golden?"draw-ball-golden":i===room.draws.length-1?"draw-ball-current":""}">${draw.number}</li>`).join("")}</ol>`:'<p class="app-draw-empty">Chưa có số nào.</p>'}</section>`;
}
function renderReactions(room,me,isConnected) {
  if(me.role==="viewer"||room.is_session_ended)return "";
  return `<div class="app-row" aria-label="Biểu cảm">${[["clap","Vỗ tay"],["laugh","Cười"],["wow","Ồ!"],["heart","Yêu thích"]].map(([v,l])=>`<button class="button button-secondary" data-action="reaction" data-reaction="${v}" ${disabled(!isConnected)}>${l}</button>`).join("")}</div>`;
}
function renderPlaying(room,me,privateState,ui) {
  const isActive=room.active_player_ids.includes(me.participant_id),isViewer=me.role==="viewer";
  const last=room.draws.at(-1),isLocked=privateState?.claim_locked_until_draw_index!==null&&privateState?.claim_locked_until_draw_index!==undefined;
  const selected=privateState?.ticket_selection?.selected_ticket_ids??[];
  const tickets=privateState?.ticket_selection?.offers.filter(ticket=>selected.includes(ticket.ticket_id))??[];
  const canMark=ui.isConnected&&isActive&&!isViewer;
  const canClaim=canMark&&!!last&&!isLocked&&tickets.length>0;
  return `<div class="${isViewer?"app-viewer":""}"><section class="app-panel"><div class="app-row"><span class="badge badge-host">Hũ lộc: ${room.pot_points} điểm</span><span class="badge badge-player">${MODE_LABELS[room.round_config.mode]}</span><span class="app-subtle" id="draw-countdown" aria-live="off"></span>${room.round_config.is_speed_enabled?'<span class="app-subtle">Siêu tốc · Không hô số</span>':""}</div>${room.is_paused_for_host?'<p class="notice notice-wait"><strong>Tạm dừng.</strong> Chủ xị mất kết nối.</p>':""}${room.claim_window?'<p class="notice">Đang xét các báo kinh trong 5 giây.</p>':""}
    <div class="app-draw-layout">${renderDrawStage(room)}${isViewer?renderViewerBoard(room):renderDrawHistory(room)}</div></section>
    ${!isViewer&&isActive&&tickets.length?`<section class="app-panel" style="margin-top:1rem"><h2>Tờ dò của bạn</h2>${renderMarkerStyle(ui.markerStyle)}<div class="app-choices">${renderPlayingTickets(tickets,room,privateState,ui.markerStyle,canMark,ui.claimTickets)}</div><div class="app-claim-actions"><button class="button button-waiting" disabled title="Hợp đồng chưa có lệnh Chờ kinh trong ván">${FLAG}Chờ!</button><button class="button button-gold" data-action="claim" ${disabled(!canClaim)}>KINH!</button></div><p class="app-field-note">Chờ kinh trong ván chưa có lệnh trong hợp đồng. Chọn các tờ muốn báo, sau đó bấm KINH.</p>${privateState.challenge?`<p class="notice notice-error">${h(privateState.challenge)}</p>`:""}</section>`:(!isViewer?'<p class="notice notice-wait">Bạn đang Chờ ván sau.</p>':"")}
    <div class="app-stack" style="margin-top:1rem">${renderParticipants(room,me,ui.isConnected)}${renderReactions(room,me,ui.isConnected)}</div></div>`;
}
function renderResults(room,me,ui) {
  const r=room.round_result,winners=r?.winners??[],isWinner=winners.some(w=>w.participant_id===me.participant_id);
  return `<section class="sign app-result-banner">${SIGN_LIGHTS}<h2 class="heading">${room.is_session_ended?"Chốt buổi":winners.length>1?"Trùng kinh!":winners.length===1?"KINH!":"Hết số"}</h2><p>Hũ lộc: ${room.pot_points} điểm</p></section><div class="app-grid"><section class="app-panel"><h2>Người thắng</h2>${winners.length?`<ul class="app-winner-list">${winners.map(w=>`<li class="app-winner"><div><strong>${h(getPlayerName(room,w.participant_id))}</strong><div class="app-subtle">${w.ticket_ids.length} tờ hợp lệ · ${w.base_points} cơ bản · ${w.golden_bonus_points} Dê Vàng · ${w.pot_points} hũ</div></div><span class="badge badge-host">+${w.awarded_points} điểm</span></li>`).join("")}</ul>`:"<p>Không có người thắng.</p>"}${room.awards.map(a=>`<p><strong>${h(a.label)}:</strong> ${a.participant_ids.map(id=>h(getPlayerName(room,id))).join(", ")} (${a.value})</p>`).join("")}${isWinner?'<div class="app-row"><button class="button button-gold" data-action="winner-card">Tải thiệp khoe kinh</button></div>':""}${me.role==="host"&&!room.is_session_ended?`<div class="app-row"><button class="button button-gold" data-action="new-round" ${disabled(!ui.isConnected)}>Ván mới</button><button class="button button-secondary" data-action="end" ${disabled(!ui.isConnected)}>Chốt buổi</button></div>`:""}</section>${renderParticipants(room,me,ui.isConnected)}</div>${renderReactions(room,me,ui.isConnected)}`;
}
export function renderRoom(snapshot,session,ui) {
  const room=snapshot.room,me=room.participants.find(player=>player.participant_id===session.participant_id);
  if(!me)return '<p class="notice notice-wait">Đang nhận lại phiên…</p>';
  const content=room.phase==="lobby"?renderLobby(room,me,snapshot.private,ui):room.phase==="finished"?renderResults(room,me,ui):renderPlaying(room,me,snapshot.private,ui);
  return renderRoomBar(room,me,ui)+renderInvitePanel(ui.isInviteOpen)+content+(room.phase==="lobby"?renderReactions(room,me,ui.isConnected):"");
}
