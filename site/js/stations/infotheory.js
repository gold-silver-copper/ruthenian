function entropy(report, esc, pct) {
  const {cells, conditional_entropy: rows} = report;
  const size = cells.length * 29 + 126;
  const values = rows.flat();
  const max = Math.max(...values, 0.00001);
  const mean = values.reduce((a,b) => a+b, 0) / Math.max(1, cells.length * (cells.length-1));
  const parts = report.optimal_principal_parts ?? report.principal_parts;
  const label = (i,j,h) => esc(`${cells[i]} → ${cells[j]}: ${h.toFixed(5)} bits`);
  return `<p>${esc(String(report.paradigms))} paradigms · H(P) ${report.paradigm_entropy.toFixed(4)} bits · mean off-diagonal H ${mean.toFixed(4)} bits · syncretism ${esc(pct(report.syncretism,2))}</p>
    <p>${report.optimal_principal_parts ? 'Minimal principal parts' : 'Greedy parts (minimum not certified)'}: <b>${esc(parts.join(' · ') || 'none required')}</b></p>
    <p>Known row → predicted column · darker means more uncertainty.</p>
    <div class="table-wrap"><svg class="svg-panel" width="${size}" viewBox="0 0 ${size} ${size}" font-size="11" fill="currentColor" aria-label="Conditional entropy in bits">
    ${cells.map((c,i) => `<text text-anchor="end" x="104" y="${129+i*29}">${esc(c)}</text><text transform="translate(${128+i*29} 104) rotate(-65)">${esc(c)}</text>`).join('')}
    ${rows.map((row,i) => row.map((h,j) => `<rect class="heatmap-cell" x="${110+j*29}" y="${110+i*29}" width="27" height="27" fill="hsl(340 65% ${92-62*h/max}%)"><title>${label(i,j,h)}</title></rect>`).join('')).join('')}</svg></div>`;
}

function flexion(panel, report, esc) {
  const rows = Object.entries(report.results || {});
  const baselines = Object.entries(report.baselines || {});
  const accuracy = p => p == null ? '—' : `${p.toFixed(5)}%`;
  const groups = [];
  for (const [pos, scores] of rows) {
    for (const condition of ['citation_marked','bare_surface']) {
      for (const [reason, group] of Object.entries(scores[condition].miss_audit || {})) {
        groups.push({label:`${pos} · ${condition} · ${reason} (${group.count})`, witnesses:group.witnesses});
      }
    }
  }
  panel.innerHTML = `<h3>Flexion · top-1 held-out accuracy</h3>
    <aside class="embarrassing-callout">Cost of stripping §2.1 marks (percentage points): ${rows.map(([pos,r]) => {
      const m = r.citation_marked;
      return `${esc(pos)}: ${esc(String(r.gain_percentage_points ?? '—'))} pp; marked misses ${m.held_out_forms-m.top1_correct}/${Number(m.held_out_forms)}`;
    }).join(' · ')}</aside>
    <div class="table-wrap"><table class="data-table"><tr><th>POS</th><th>QRU citation_marked</th><th>QRU bare_surface</th><th>Δ bits</th>${baselines.map(([k]) => `<th>${esc(k)}</th>`).join('')}</tr>
    ${rows.map(([pos,r]) => {
      const m = r.citation_marked.top1_accuracy, b = r.bare_surface.top1_accuracy;
      return `<tr><th>${esc(pos)}</th><td>${accuracy(m)}</td><td>${accuracy(b)}</td><td>${m > 0 && b > 0 ? Math.log2(m/b).toFixed(6) : '—'}</td>${baselines.map(([,v]) => `<td>${accuracy(v[pos])}</td>`).join('')}</tr>`;
    }).join('')}</table></div>
    <p>Δ bits = log₂(marked / bare top-1 accuracy), the change in surprisal of a correct guess, not mutual information. Capitalization and the apostrophe encode at most two bits per citation.</p>
    <p class="muted">${esc(report.baseline_note || '')}</p><h4>Miss audit</h4>${groups.length ? `<select class="select" aria-label="Miss group">${groups.map(g => `<option>${esc(g.label)}</option>`).join('')}</select><div class="table-wrap"></div>` : 'No audited misses.'}`;
  const select = panel.querySelector('select');
  if (!select) return;
  select.onchange = () => {
    select.nextElementSibling.innerHTML = `<table class="data-table"><tr><th>Lemma</th><th>Cell</th><th>Expected</th><th>Predicted</th><th>Explanation</th></tr>${groups[select.selectedIndex].witnesses.map(w => `<tr>${[w.lemma,w.cell,w.expected,w.predicted,w.explanation].map(s => `<td>${esc(s ?? '—')}</td>`).join('')}</tr>`).join('')}</table>`;
  };
  select.onchange();
}

export async function render(container,ctx) {
  const {esc} = ctx;
  const d = await ctx.data.loadStation('pcfp_comparison');
  const tabs = [['QRU · 12',d.ruthenian_12cell],['QRU · 24',d.ruthenian_24cell],['Russian',d.russian_wiktionary_12cell],['Ukrainian',d.ukrainian_wiktionary_12cell],['Polish',d.polish_wiktionary_12cell]];
  container.innerHTML = `<h2 class="station-header">10 · Information-theoretic morphology</h2>
    <section class="card"><h3>Paradigm cell filling · H(cⱼ | cᵢ)</h3><div class="tabs">${tabs.map(([name,r]) => `<button class="tab" ${r ? '' : 'disabled'}>${esc(name)}</button>`).join('')}</div><div></div></section>
    <section class="card"><aside class="embarrassing-callout">QRU · 24 cells: ${esc(ctx.fmtPct(d.ruthenian_24cell.syncretism))} syncretism. Loading held-out audit…</aside></section>`;
  const buttons = container.querySelectorAll('.tab');
  buttons.forEach((b,i) => b.onclick = () => {
    buttons.forEach(t => t.classList.toggle('tab-active', t === b));
    b.parentElement.nextElementSibling.innerHTML = entropy(tabs[i][1],esc,ctx.fmtPct);
  });
  buttons[0].click();
  const panel = container.lastElementChild;
  try { flexion(panel, await ctx.data.loadStation('flexion_eval'), esc); }
  catch (err) { panel.innerHTML = `<aside class="embarrassing-callout">QRU · 24 cells: ${esc(ctx.fmtPct(d.ruthenian_24cell.syncretism))} syncretism. Optional flexion audit unavailable: ${esc(err.message)}</aside>`; }
}
