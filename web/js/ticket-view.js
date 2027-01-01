export function escapeHtml(value) {
  return String(value ?? "").replace(/[&<>"']/g, char => ({"&":"&amp;","<":"&lt;",">":"&gt;",'"':"&quot;","'":"&#39;"})[char]);
}
export function renderTicket(ticket, {draws = [], markers = [], isInteractive = false, markerStyle = "corn", color = "yellow"} = {}) {
  const drawn = new Set(draws.map(draw => draw.number));
  const marked = new Set(markers.filter(marker => marker.ticket_id === ticket.ticket_id).map(marker => marker.number));
  const rows = ticket.cells.map(row => `<tr>${row.map(number => {
    if (number === null) return '<td class="ticket-cell ticket-cell-empty" aria-label="Ô trống"></td>';
    const isDrawn = drawn.has(number), isMarked = marked.has(number);
    const classes = "ticket-cell" + (isDrawn ? " ticket-cell-drawn" : "") + (isMarked ? " ticket-cell-marked" : "");
    const label = `Số ${number}${isDrawn ? ", đã quay" : ""}${isMarked ? ", đã dằn" : ""}`;
    const digit = `<span class="ticket-cell-number">${number}</span>`;
    const control = isInteractive ? `<button class="ticket-cell-button" type="button" data-action="marker" data-ticket="${escapeHtml(ticket.ticket_id)}" data-number="${number}" aria-label="${label}" aria-pressed="${isMarked}" ${isDrawn ? "" : "disabled"}>${digit}</button>` : digit;
    return `<td class="${classes}" aria-label="${label}">${control}</td>`;
  }).join("")}</tr>`).join("");
  return `<div class="ticket ticket-${color} ${markerStyle === "wood" ? "app-marker-wood" : ""}"><table class="ticket-grid" aria-label="Tờ dò 9 hàng, 9 cột"><tbody>${rows}</tbody></table></div>`;
}
export function renderTicketChoices(offers, selectedIds, markerStyle, {isDisabled = false} = {}) {
  return offers.map((ticket,index) => {
    const isSelected = selectedIds.includes(ticket.ticket_id);
    return `<article class="app-ticket-card ${isSelected ? "is-selected" : ""}">
      <label class="app-ticket-label"><span>Tờ ${index + 1}</span><input type="checkbox" data-ticket-choice="${escapeHtml(ticket.ticket_id)}" ${isSelected ? "checked" : ""} ${isDisabled ? "disabled" : ""} aria-label="Chọn tờ ${index+1}"></label>
      ${renderTicket(ticket,{markerStyle,color:["yellow","pink","green"][index%3]})}
    </article>`;
  }).join("");
}
export function renderPlayingTickets(tickets, room, privateState, markerStyle, isInteractive, claimTickets) {
  return tickets.map((ticket,index) => `<article class="app-ticket-card">
    <div class="app-ticket-label">Tờ ${index+1}<label class="app-check"><input type="checkbox" data-claim-ticket="${escapeHtml(ticket.ticket_id)}" ${claimTickets.includes(ticket.ticket_id) ? "checked" : ""} ${isInteractive ? "" : "disabled"}> Báo kinh</label></div>
    ${renderTicket(ticket,{draws:room.draws,markers:privateState.markers,markerStyle,color:["yellow","pink","green"][index%3],isInteractive})}</article>`).join("");
}
