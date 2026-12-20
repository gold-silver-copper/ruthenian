// Both axes are logarithmic. The exporter retains Zipf's slope but not its intercept.
function plot(points, slope, k, label) {
  const data = points.filter(([x,y]) => x > 0 && y > 0);
  if (data.length < 2 || !Number.isFinite(slope)) return 'Malo dannyh.';
  const {log, exp} = Math;
  const intercept = k > 0 ? log(k) : data.reduce((sum,[x,y]) => sum + log(y) - slope * log(x), 0) / data.length;
  const first = data[0][0], last = data.at(-1)[0];
  const fit = x => exp(intercept + slope * log(x));
  const ys = data.map(p => p[1]).concat(fit(first), fit(last));
  const low = Math.min(...ys), high = Math.max(...ys);
  const scale = (v,min,max) => log(v/min) / (log(max/min) || 1);
  const x = n => 65 + 490 * scale(n, first, last);
  const y = n => 225 - 204 * scale(n, low, high);
  const ticks = (a,b) => Array.from({length:5}, (_,i) => a * (b/a) ** (i/4));
  return `<svg class="svg-panel" width="100%" viewBox="0 0 600 278" role="img" aria-label="${label}" fill="currentColor" font-size="12">
    ${ticks(first,last).map(n => `<text x="${x(n)}" y="246" text-anchor="middle">${Math.round(n)}</text>`).join('')}
    ${ticks(low,high).map(n => `<path d="M65 ${y(n)}h490" stroke="currentColor" opacity=".15"/><text x="58" y="${y(n)+4}" text-anchor="end">${+n.toPrecision(3)}</text>`).join('')}
    ${k ? `<polyline points="${data.map(([a,b]) => `${x(a)},${y(b)}`).join(' ')}" fill="none" stroke="#26b5b0" stroke-width="3"/>` : data.map(([a,b]) => `<circle cx="${x(a)}" cy="${y(b)}" r="2.4" fill="#26b5b0"><title>Rang ${a} · ${b}</title></circle>`).join('')}
    <path d="M65 ${y(fit(first))} L555 ${y(fit(last))}" stroke="#e59a37" stroke-width="2" stroke-dasharray="6 4"/>
    <text x="310" y="270" text-anchor="middle">${label} · logarifmiczeskaja szkala</text></svg>`;
}

export async function render(container, ctx) {
  const {esc, fmtNum, fmtPct} = ctx;
  const d = await ctx.data.loadStation('corpus_stats');
  const text = (d.kwic_corpus_verses || []).join('\n');
  const words = (d.top_500_frequencies || []).slice(0,50);
  const metrics = r => `<div class="stat-grid">${Object.entries({
    Slova:fmtNum(r.total_tokens ?? r.tokens), Formy:fmtNum(r.total_types ?? r.types), 'Formy / slova':fmtPct(r.ttr,3),
    'Jedinicznyje formy':`${fmtNum(r.hapax_count)} · ${fmtPct(r.hapax_ratio)}`, 'Zakon Cipfa α':r.zipf_alpha?.toFixed(4), 'Zakon Cipfa R²':r.zipf_r2?.toFixed(4),
    'Zakon Hipsa K':r.heaps_k?.toFixed(4), 'Zakon Hipsa β':r.heaps_beta?.toFixed(4), 'Zakon Hipsa R²':r.heaps_r2?.toFixed(4)
  }).map(([k,v]) => `<div class="stat-box"><div class="stat-val">${esc(String(v ?? '—'))}</div><div class="stat-label">${esc(k)}</div></div>`).join('')}</div>`;
  container.innerHTML = `<h2 class="station-header">09 · Korpus i czastota slov</h2>
    <p>${esc(d.source)}</p>${metrics(d)}
    <aside class="embarrassing-callout">${esc(fmtPct(d.hapax_ratio,2))} form vstrjeczajutsja tolko odin raz. Sczitajem formy, a nje ljemmy. Zakon Cipfa nje objasnjajet ${esc(fmtPct(1-d.zipf_r2,2))} dispjersiji logarifma czastoty.</aside>
    <div class="split-2"><section class="card"><h3>Zakon Cipfa · C r⁻ᵅ</h3>${plot(d.zipf_curve || [], -d.zipf_alpha, null, 'Rang → czastota')}<p>Toczki — vybrannyje rangi. Punktir — naklon dlja vsjego korpusa, vysota po vybrannym rangam.</p></section>
    <section class="card"><h3>Zakon Hipsa · K Nᵝ</h3>${plot((d.growth || []).map(p => [p.tokens,p.types]),d.heaps_beta,d.heaps_k,'Slova → razlicznyje formy')}<p>Splosznaja linija — czislo razlicznyh form. Punktir — stjepjennoj zakon.</p></section></div>
    <section class="card"><h3>Slovo v kontjekstje · vybrannyje stihi</h3><input class="input" aria-label="Kljuczevoje slovo" value="i"><div class="table-wrap" aria-live="polite"></div></section>
    <section class="card"><h3>Razbor tjeksta</h3><form><textarea class="textarea" aria-label="Svoj korpus" required>${esc(text.slice(0,500))}</textarea><button class="btn btn-primary">Razobratj</button></form><div></div></section>
    <details class="card"><summary>50 samyh czastyh form · otkrytj statju</summary><table class="data-table"><tr><th>Rang</th><th>Slovo</th><th>Czastota</th></tr>${words.map((w,i) => `<tr><td>${i+1}</td><td><button class="pill">${esc(w.word)}</button></td><td>${esc(fmtNum(w.count))}</td></tr>`).join('')}</table></details>`;
  container.querySelectorAll('details button').forEach((b,i) => b.onclick = () => ctx.openEntry(words[i].word));
  const input = container.querySelector('input'), form = container.querySelector('form');
  form.onsubmit = async e => {
    e.preventDefault();
    try { form.nextElementSibling.innerHTML = metrics(await ctx.wasm.call('corpus_analyze',{text:form.querySelector('textarea').value})); }
    catch { form.nextElementSibling.textContent = 'Oszibka razbora.'; }
  };
  input.oninput = async () => {
    const query = input.value.trim(), out = input.nextElementSibling;
    if (!query || !text) { out.textContent = text ? 'Vvjedite formu.' : 'Njet stihov.'; return; }
    try {
      const hits = await ctx.wasm.call('kwic_search',{text,query,window:5,limit:60});
      if (query !== input.value.trim()) return;
      out.innerHTML = hits.length ? `<table class="data-table"><tr><th>Sljeva</th><th>Kljuczevoje slovo</th><th>Sprava</th></tr>${hits.map(h => `<tr><td style="text-align:right">${esc(h.left)}</td><td><mark>${esc(h.keyword)}</mark></td><td>${esc(h.right)}</td></tr>`).join('')}</table>` : 'V vybrannyh stihah njet sovpadjenij.';
    } catch { out.textContent = 'Oszibka razbora.'; }
  };
  await input.oninput();
}
