export async function render(container,ctx) {
  const {esc} = ctx;
  const {typology:{languages, ruthenian_nouns:nouns}} = await ctx.data.loadStation('typology');
  const slots = name => Number(languages.find(l => l.language === name)?.noun_slots || 0);
  const rows = nouns.map(n => [n.lemma,slots('Rusinskij'),n.section_11_total,n.section_11_total]);
  rows.push(['Russkij',slots('Russkij'),9,11]);
  container.innerHTML = `<h2 class="station-header">13 · Tipologija jazykov</h2>
    <aside class="embarrassing-callout">Nje vosstanovljeny aorist, impjerfjekt, supin, razliczije glasnyh po dolgotje i osobyj srjednij zalog.</aside>
    <section class="card"><h3>Sravnjenije jazykov</h3>
    <div class="table-wrap"><table class="data-table"><tr><th>Jazyk</th><th>Padjezzi</th><th>Czisla</th><th>Rody</th><th>Artikli</th><th>Udarjenije</th><th>Imjennyje kljetki</th></tr>
    ${languages.map(l => `<tr>${[l.language,l.noun_cases,l.noun_numbers,l.genders,l.articles?'Da':'Njet',l.stress,l.noun_slots].map(v => `<td>${esc(String(v))}</td>`).join('')}</tr>`).join('')}</table></div>
    <p class="muted">Jesli katjegorija otsutstvujet, sczitajem odnu njeizmjennuju formu.</p></section>
    <section class="card"><h3>§11 · Skoljko form dobavljajet dvojstvjennoje czislo?</h3>
    <p>Fon — kljetki. Zalivka — summa razlicznyh form po czislam. Sztrihovka — ocjenka dlja russkogo jazyka iz §11.</p>
    <svg class="svg-panel" width="100%" viewBox="0 0 670 ${rows.length*50}" fill="currentColor" role="img" aria-label="Imjennyje kljetki i formy">
    <defs><pattern id="ru-range" width="6" height="6" patternUnits="userSpaceOnUse"><path d="M0 6L6 0" stroke="#e9a333" stroke-width="3"/></pattern></defs>
    ${rows.map(([lemma,n,min,max],i) => `<g transform="translate(0 ${i*50+8})"><text y="21">${esc(lemma)}</text>
      <rect x="100" width="${18*n}" height="29" fill="currentColor" opacity=".16"/><rect x="100" width="${18*min}" height="29" fill="#29acac"/>
      <rect x="${100+18*min}" width="${18*(max-min)}" height="29" fill="url(#ru-range)"/><text x="${112+18*n}" y="21">${n} → ${esc(String(min))}${max !== min ? `–${Number(max)}` : ''}</text></g>`).join('')}</svg>
    <h4>Sovpadjenija form v raznyh czislah</h4><div class="table-wrap"><table class="data-table"><tr><th>Ljemma</th><th>Jed / Dv / Mn</th><th>Razlicznyje formy</th><th>Sinkrjetizm</th></tr>
    ${nouns.map(n => `<tr><td>${esc(n.lemma)}</td><td>${esc(n.by_number.join(' / '))}</td><td>${Number(n.distinct_forms)}</td><td>${esc(ctx.fmtPct(n.syncretism))}</td></tr>`).join('')}</table></div></section>`;
}
