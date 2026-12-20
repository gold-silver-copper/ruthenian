const colors = ['#177f7b','#397fbb','#8462a8','#bd762d','#b1374e'];

export async function render(container,ctx) {
  const {esc,fmtNum,fmtPct} = ctx;
  const n = v => esc(fmtNum(v));
  const yes = v => v ? 'Da' : 'Njet';
  const d = await ctx.data.loadColophon();
  const {superset_audit:a, commuting_square_summary:c, manifest:m} = d;
  const table = (headers,body) => `<div class="table-wrap"><table class="data-table"><tr>${headers.map(h => `<th>${esc(h)}</th>`).join('')}</tr>${body}</table></div>`;
  function chart(title, counts) {
    const rows = Object.entries(counts);
    const sum = rows.reduce((s,[,v]) => s+v,0);
    let start = 0;
    return `<h4>${esc(title)}</h4><svg class="svg-panel" width="100%" viewBox="0 0 800 42" aria-label="${esc(title)}">
      ${rows.map(([label,v],i) => {
        const x = start;
        start += 800*v/(sum || 1);
        return `<rect x="${x}" width="${start-x}" height="42" fill="${colors[i%5]}"><title>${esc(label)} · ${n(v)}</title></rect>`;
      }).join('')}</svg>
      ${table([title,'Czislo','Dolja'],rows.map(([label,v],i) => `<tr><th><span style="color:${colors[i%5]}">■</span> ${esc(label)}</th><td>${n(v)}</td><td>${sum ? esc(fmtPct(v/sum,3)) : '—'}</td></tr>`).join(''))}`;
  }
  const samples = (title, list) => `<details><summary>${title} · ${n(list.length)}</summary>
    ${table(['Slovo','Sloj','Istocznik','Znaczenije'],list.map(s => `<tr><td><button class="pill">${esc(s.word)}</button> ${esc(s.pos_qru)}</td><td>${esc(s.layer_qru)}</td><td>${esc(s.source_etymon || '—')} · ${esc(s.sources.join(', '))}</td><td>${esc(s.gloss)}</td></tr>`).join(''))}</details>`;
  container.innerHTML = `<h2 class="station-header">17 · Kolofon i provjerka</h2>
    <p>${esc(d.compiler)} · shjema ${esc(d.schema_version.split('-')[0])} · ${n(a.total_qru_entries)} statjej / ${n(a.total_qru_unique_headwords)} slov</p>
    <section class="card"><h3>Polnota provjerjena: ${yes(a.totality_verified)}</h3>
    <p>Sopostavljeno / vsjego. Polnota nje izmjerjajet kaczestva pjerevoda.</p>
    ${table(['Istocznik','Ljemmy','Znaczenija','Propuszczennyje formy'],a.sources.map(s => `<tr><th>${esc(s.lang_qru)}</th><td>${n(s.lemmas_mapped)} / ${n(s.lemmas_total)}</td><td>${n(s.senses_mapped)} / ${n(s.senses_total)}</td><td>${n(s.form_of_skipped)}</td></tr>`).join(''))}</section>
    <section class="card"><h3>Proishozzdjenije slov</h3>
    ${chart('Sloj 0 · zagruzzennyje zapisi',d.layer0_loaded)}${chart('Sloji slovnika',a.layer_counts)}${chart('Anglijskije istoczniki',a.english_origin_counts)}
    <p>Porjadok vybora pri ravjenstvje: ${esc(d.deterministic_tie_break.replaceAll('_',' '))}</p>
    ${samples('Anglijskije zaimstvovanija',d.honest_english_tail_samples)}${samples('Zapasnyje formy',d.honest_fallback_samples)}</section>
    <section class="card"><h3>Kommutativnyj kvadrat</h3>
    <p>Praslavjanskih statjej: ${n(c.total_psl_entries)} · praviljnaja rusinskaja zapisj: ${n(c.valid_ruthenian_ascii_count)} · starocjerkovnoslavjanskih dubljetov: ${n(c.ocs_doublets_generated)}</p>
    ${table(['Vyborka','Vsjego','Tocznoje sovpadjenije','Rasstojanije ≤ 1'],[
      ['Russkij',c.all_ru_with_words,c.all_ru_exact_pos_aware,c.all_ru_ed1_pos_aware],
      ['Russkij · tri jazyka',c.ru_uk_pl_nonempty_count,c.ru_uk_pl_ru_exact_pos_aware,c.ru_uk_pl_ru_ed1_pos_aware],
      ['Ukrainskij · tri jazyka',c.ru_uk_pl_nonempty_count,c.ru_uk_pl_uk_exact_pos_aware,c.ru_uk_pl_uk_ed1_pos_aware],
    ].map(([label,...values]) => `<tr><th>${label}</th>${values.map(v => `<td>${n(v)}</td>`).join('')}</tr>`).join(''))}
    ${chart('Pricziny rasshozzdjenij',c.failure_categories)}</section>
    <section class="card"><h3>Manifjest · ${m.manifest_present ? `provjerjen: ${yes(m.verified)}` : 'otsutstvujet'}</h3>
    ${table(['Fajl','Bajty','Kontroljnaja summa · SzA-256','Sovpadjenije'],m.files.map(f => `<tr><td>${esc(f.label_qru)}</td><td>${n(f.bytes)}</td><td class="mono" style="overflow-wrap:anywhere">${esc(f.sha256 || '—')}</td><td>${yes(f.matched)}</td></tr>`).join(''))}</section>`;
  container.querySelectorAll('details button').forEach(b => b.onclick = () => ctx.openEntry(b.textContent));
}
