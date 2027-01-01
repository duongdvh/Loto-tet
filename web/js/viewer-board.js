export function getViewerNumbers(draws) {
  const called = new Map(draws.map(draw=>[draw.number,draw]));
  const current = draws.at(-1)?.number;
  return Array.from({length:90},(_,index)=>{
    const number=index+1, draw=called.get(number);
    return {number,isDrawn:Boolean(draw),isCurrent:number===current,isGolden:draw?.is_golden===true};
  });
}

export function renderViewerBoard(room) {
  const cells=getViewerNumbers(room.draws).map(({number,isDrawn,isCurrent,isGolden})=>{
    const classes=["viewer-number",isDrawn?"is-drawn":"",isCurrent?"is-current":"",isGolden?"is-golden":""].filter(Boolean).join(" ");
    const label=`Số ${number}, ${isCurrent?"hiện tại":isDrawn?"đã quay":"chưa quay"}${isGolden?", Dê Vàng":""}`;
    return `<li class="${classes}" aria-label="${label}"${isCurrent?' aria-current="true"':""}>${number}</li>`;
  }).join("");
  return `<section class="app-panel viewer-board"><h2>Bảng số 1–90 · ${room.draws.length}/90</h2><ol class="viewer-number-grid" aria-label="Bảng số lô tô">${cells}</ol></section>`;
}
