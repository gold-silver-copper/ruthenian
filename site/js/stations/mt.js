const presets = [
  'V naczali sotvoril Bog njebo i zjemlju.',
  'Iz doma vyszel dobryj drug.',
  'Dva brata idjeta k rjeki.',
  'Ta dobraja kniga lezzit na stoli.',
];

export async function render(container, ctx) {
  const { esc, fmtNum } = ctx;
  const meta = ctx.stationMeta('mt');
  container.innerHTML = `
    <header class="station-header"><h1>${meta.num} · ${esc(meta.title)}</h1>
      <p class="station-subtitle">${esc(meta.subtitle)}</p></header>
    <section class="card">
      <h2>Litjeraturnyj Rusinskij → Prostoje Slovo</h2>
      <div class="pill-row" id="mt-presets">${presets.map(s => `<button class="pill">${esc(s)}</button>`).join('')}</div>
      <textarea class="textarea" rows="2" id="mt-input" aria-label="Litjeraturnyj Rusinskij">${presets[0]}</textarea>
      <button class="btn btn-primary" id="mt-run">Prjeobrazovatj</button>
      <div id="mt-output" aria-live="polite"></div>
    </section>
    <section class="card">
      <h2>Paralljeljnoje cztjenije Bibliji</h2>
      <div class="stat-grid" id="bible-stats"></div>
      <div class="tabs" id="bible-tabs"></div>
      <div class="table-wrap" id="bible-table-wrap"></div>
    </section>`;
  const input = container.querySelector('#mt-input');
  const output = container.querySelector('#mt-output');
  const table = container.querySelector('#bible-table-wrap');
  const tabs = container.querySelector('#bible-tabs');
  const statsBox = container.querySelector('#bible-stats');
  async function convert() {
    const text = input.value.trim();
    output.replaceChildren();
    if (!text) return;
    if (/[^ -~\s]|[qwx]/i.test(text)) {
      output.textContent = 'Provjerjtje napisanije.';
      return;
    }
    try {
      const result = await ctx.wasm.call('prost_transduce', { text });
      if (text !== input.value.trim()) return;
      output.innerHTML = `<h3>${esc(result.output)}</h3><div class="pill-row">${result.tokens
        .filter(t => t.source !== t.target)
        .map(t => `<span class="tag">${esc(t.source)} → ${esc(t.target)}</span>`).join('')}</div>`;
    } catch {
      output.textContent = 'Nje udalosj prjeobrazovatj tjekst.';
    }
  }
  container.querySelector('#mt-presets').onclick = e => {
    if (!e.target.matches('button')) return;
    input.value = e.target.textContent;
    convert();
  };
  container.querySelector('#mt-run').onclick = convert;
  input.oninput = convert;
  convert();

  try {
    const { passages, stats } = await ctx.data.loadStation('bible_parallel');
    const titles = ['Bytije 1', 'Psalom 23', 'Matfjej 6', 'Ioann 1'];
    const columns = ['Synodaljnyj rusinskij', 'Ogijenkov rusinskij', 'Prostoje Slovo'];
    statsBox.innerHTML = ['ru', 'uk'].map((key, i) => `
      <div class="stat-box"><span class="stat-label">${columns[i]} · vsja Biblija</span>
        <span class="stat-val">${fmtNum(stats[`${key}_ruthenian_tokens`])} slov</span>
        <span class="muted">Stihov: ${fmtNum(stats[`${key}_verse_lines`])} · Strok: ${fmtNum(stats[`${key}_total_lines`])}</span>
      </div>`).join('');
    function show(index) {
      tabs.innerHTML = passages.map((p, i) => `<button class="tab ${i === index ? 'tab-active' : ''}" data-index="${i}">${esc(titles[i] || p.title)}</button>`).join('');
      table.innerHTML = `<table class="data-table" style="table-layout:fixed;white-space:normal;overflow-wrap:anywhere">
        <thead><tr><th style="width:4em">Stih</th>${columns.map(c => `<th>${c}</th>`).join('')}</tr></thead>
        <tbody>${passages[index].verses.map(v => `<tr><th class="bible-verse-num">${v.verse}</th>
          ${[v.ruthenian_from_ru, v.ruthenian_from_uk, v.prost_slovo].map(s => `<td style="white-space:normal">${esc(s)}</td>`).join('')}</tr>`).join('')}</tbody>
      </table>`;
    }
    tabs.onclick = e => { if (e.target.matches('button')) show(+e.target.dataset.index); };
    show(0);
  } catch {
    table.textContent = 'Nje udalosj zagruzitj stihi.';
  }
}
