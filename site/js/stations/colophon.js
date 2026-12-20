const recipe = `# From the workspace root, with dumps/MANIFEST.sha256 and its dumps.
set -eu
for build in build-a build-b; do
  cargo run --release -p slovnik-compile -- --dumps-dir dumps --bibles-dir . --out-dir "$build" --verify-manifest
  cargo run --release -p slovnik-flexion-eval -- --qru-jsonl "$build/slovnik-qru.jsonl" --out "$build/site-data/stations/flexion_eval.json"
done
diff -rq build-a build-b
cargo build --release --target wasm32-unknown-unknown -p slovnik-wasm
mkdir -p site/wasm site/data
cp target/wasm32-unknown-unknown/release/slovnik_wasm.wasm site/wasm/
cp -R build-a/site-data/. site/data/
python3 -m http.server 8000 --bind 127.0.0.1 --directory site`;

const stages = ['Inherited','Derived','Learned','Modern','Fallback'];
const colors = ['#177f7b','#397fbb','#8462a8','#bd762d','#b1374e'];
const layers = ['Layer1ProtoSlavic','Layer1OcsDoublet','Layer2DerivationReplay','Layer2MorphSegmentation','Layer3LearnedLoan','Layer4ModernIpaLoan','Layer4ModernSpellingLoan','Layer5FallbackAligned','Layer5FallbackOrtho'];

export async function render(container,ctx) {
  const {esc,fmtNum,fmtPct} = ctx;
  const n = v => esc(fmtNum(v ?? 0));
  const pct = (v,total) => total ? esc(fmtPct(v/total,3)) : '—';
  const d = await ctx.data.loadColophon();
  const {superset_audit:a, commuting_square_summary:c, manifest:m} = d;
  const total = a.total_qru_entries;
  const counts = stages.map((_,i) => layers.filter(k => k.startsWith(`Layer${i+1}`)).reduce((sum,k) => sum+(a.layer_counts[k] || 0),0));
  const {Layer4IpaLoan:ipa=0,Layer4SpellingLoan:spelling=0} = a.english_origin_counts || {};
  const langs = [...new Set(['ru','uk','pl','en','be','cu','cs','sh','bg',...Object.keys(a.source_by_layer)])];
  const samples = [...(d.honest_english_tail_samples || []),...(d.honest_fallback_samples || [])];
  const table = (headers,body) => `<div class="table-wrap"><table class="data-table"><tr>${headers.map(h => `<th>${esc(h)}</th>`).join('')}</tr>${body}</table></div>`;
  container.innerHTML = `<h2 class="station-header">17 · Colophon &amp; reproducibility</h2>
    <p>${esc(d.compiler)} · schema ${esc(d.schema_version)} · ${n(total)} entries / ${n(a.total_qru_unique_headwords)} headwords</p>
    <svg class="svg-panel" width="100%" viewBox="0 0 800 88" aria-label="Five provenance layers">
    <path d="M40 40H750" stroke="currentColor" stroke-width="2"/>
    ${stages.map((stage,i) => `<g transform="translate(${160*i+5} 6)"><rect width="138" height="66" rx="7" fill="${colors[i]}"/><text fill="white" text-anchor="middle" x="69" y="26">L${i+1}</text><text text-anchor="middle" fill="white" x="69" y="49">${stage}</text></g>`).join('')}</svg>
    <section class="card"><h3>Superset totality · ${a.totality_verified ? '✓ Verified' : 'Not verified'}</h3>
    <p>Mapped / total source records. Totality measures coverage, not translation quality. Hover over a layer code for its full name.</p>
    <div class="table-wrap"><table class="data-table"><tr><th>Source</th><th>Lemmas</th><th>Senses</th>${layers.map((k,i) => `<th title="${esc(k)}">${['L1','OCS','L2d','L2s','L3','L4i','L4s','L5a','L5o'][i]}</th>`).join('')}</tr>
    ${langs.map(l => `<tr><th>${esc(l==='cu'?'OCS':l.toUpperCase())}</th><td>${n(a.source_lemmas_mapped[l])} / ${n(a.source_lemmas_total[l])}</td><td>${n(a.source_senses_mapped[l])} / ${n(a.source_senses_total[l])}</td>${layers.map(k => `<td>${n(a.source_by_layer[l]?.[k])}</td>`).join('')}</tr>`).join('')}</table></div></section>
    <section class="card"><h3>Provenance census</h3>
    <svg class="svg-panel" width="100%" viewBox="0 0 800 40" aria-label="Entry shares by layer">${counts.map((count,i) => `<rect x="${800*counts.slice(0,i).reduce((x,y)=>x+y,0)/(total||1)}" width="${800*count/(total||1)}" height="40" fill="${colors[i]}"><title>${stages[i]} · ${n(count)}</title></rect>`).join('')}</svg>
    ${table(['Layer','Entries','Share'],counts.map((count,i) => `<tr><th><span style="color:${colors[i]}">■</span> L${i+1} ${stages[i]}</th><td>${n(count)}</td><td>${pct(count,total)}</td></tr>`).join(''))}
    <p>Deterministic tie-break: <code>${esc(d.deterministic_tie_break)}</code></p></section>
    <aside class="embarrassing-callout">Layer 5 fallback: ${n(counts[4])} entries (${pct(counts[4],total)}). Rule-borrowed English tail: ${n(ipa+spelling)} (${pct(ipa+spelling,a.source_lemmas_total.en)} of English). Of those: ${n(ipa)} IPA (${pct(ipa,ipa+spelling)}) vs ${n(spelling)} spelling (${pct(spelling,ipa+spelling)}).</aside>
    <section class="card"><h3>Commuting square · Russian</h3>
    <p>${n(c.all_ru_with_words-c.all_ru_exact_pos_aware)} / ${n(c.all_ru_with_words)} fail POS-aware exact agreement; ${n(c.all_ru_with_words-c.all_ru_ed1_pos_aware)} miss even at edit distance ≤ 1.</p>
    ${table(['Failure category','Count'],Object.entries(c.failure_categories || {}).map(([k,v]) => `<tr><td>${esc(k)}</td><td>${n(v)}</td></tr>`).join(''))}
    <details><summary>Inspect weak layers · ${samples.length} samples</summary>${table(['Headword','Layer','Source','Gloss'],samples.map(s => `<tr><td><button class="pill">${esc(s.word)}</button> ${esc(s.pos)}</td><td>${esc(s.layer)}</td><td>${esc(s.source_etymon || '—')} · ${esc(s.sources.join(', '))}</td><td>${esc(s.gloss)}</td></tr>`).join(''))}</details></section>
    <section class="card"><h3>SHA-256 manifest · ${m.files.length} dumps · ${m.verified?'verified':'not verified'}</h3>
    ${table(['Dump','Pinned / observed SHA-256','Match'],m.files.map(f => `<tr><td>${esc(f.filename)}</td><td class="mono">${esc(f.expected_sha256 || 'unpinned')}${f.matched?'':`<br>${esc(f.actual_sha256 || 'missing')}`}</td><td>${f.matched?'yes':'no'}</td></tr>`).join(''))}</section>
    <section class="card"><h3>Reproduce · two fresh build directories</h3><div class="table-wrap"><pre>${esc(recipe)}</pre></div></section>`;
  container.querySelectorAll('details button').forEach((b,i) => b.onclick = () => ctx.openEntry(samples[i].word));
}
