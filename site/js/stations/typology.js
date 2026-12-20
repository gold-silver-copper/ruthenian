export async function render(container,ctx) {
  const {esc} = ctx;
  const {typology:{languages, ruthenian_nouns:nouns}} = await ctx.data.loadStation('typology');
  const slots = name => Number(languages.find(l => l.language === name)?.noun_slots || 0);
  const rows = nouns.map(n => [n.lemma,slots('Ruthenian'),n.section_11_total,n.section_11_total]);
  rows.push(['Russian',slots('Russian'),9,11]);
  container.innerHTML = `<h2 class="station-header">13 · Linguistic typology</h2>
    <aside class="embarrassing-callout">5 deliberate omissions: no restored aorist, imperfect, supine, contrastive vowel quantity or distinct middle voice.</aside>
    <section class="card"><h3>Comparative profiles · WALS-style</h3>
    <div class="table-wrap"><table class="data-table"><tr><th>Language</th><th>Cases</th><th>Numbers</th><th>Genders</th><th>Articles</th><th>Stress</th><th>Nominal slots</th></tr>
    ${languages.map(l => `<tr>${[l.language,l.noun_cases,l.noun_numbers,l.genders,l.articles?'yes':'no',l.stress,l.noun_slots].map(v => `<td>${esc(String(v))}</td>`).join('')}</tr>`).join('')}</table></div>
    <p class="muted">A missing inflectional dimension contributes one invariant slot.</p></section>
    <section class="card"><h3>§11 · How much does the dual cost?</h3>
    <p>Track: cells. Solid: distinct forms counted within each number and summed. Hatched range: typical Russian estimate from §11, not a dump measurement.</p>
    <svg class="svg-panel" width="100%" viewBox="0 0 670 ${rows.length*50}" fill="currentColor" role="img" aria-label="Nominal cells and forms">
    <defs><pattern id="ru-range" width="6" height="6" patternUnits="userSpaceOnUse"><path d="M0 6L6 0" stroke="#e9a333" stroke-width="3"/></pattern></defs>
    ${rows.map(([lemma,n,min,max],i) => `<g transform="translate(0 ${i*50+8})"><text y="21">${esc(lemma)}</text>
      <rect x="100" width="${18*n}" height="29" fill="currentColor" opacity=".16"/><rect x="100" width="${18*min}" height="29" fill="#29acac"/>
      <rect x="${100+18*min}" width="${18*(max-min)}" height="29" fill="url(#ru-range)"/><text x="${112+18*n}" y="21">${n} → ${esc(String(min))}${max !== min ? `–${Number(max)}` : ''}</text></g>`).join('')}</svg>
    <h4>Pooling across numbers can collapse more forms</h4><div class="table-wrap"><table class="data-table"><tr><th>Lemma</th><th>SG / DU / PL</th><th>Pooled distinct</th><th>Syncretism</th></tr>
    ${nouns.map(n => `<tr><td>${esc(n.lemma)}</td><td>${esc(n.by_number.join(' / '))}</td><td>${Number(n.distinct_forms)}</td><td>${esc(ctx.fmtPct(n.syncretism))}</td></tr>`).join('')}</table></div></section>`;
}
