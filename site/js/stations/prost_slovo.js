const sentences = ['ja imaju dva brata', 'star brat zzivjet v vjelikom gorodi', 'ja jesm byl vidjel novyj dom jej', 'czy ty budjesz pitj vodu?', 'on jest dobrjejszij brata'];
const words = [['Drug','noun'], ["noczj'",'noun'], ['dobryj','adjective'], ["pisatj'",'verb'], ['klastj','verb'], ['idti','verb']];

export async function render(container, ctx) {
  const {esc} = ctx;
  const presets = list => `<div class="pill-row">${list.map(x => `<button class="pill">${esc(x)}</button>`).join('')}</div>`;
  const rules = (title,rows) => `<section class="card"><h3>${title}</h3><div class="table-wrap"><table class="data-table"><tr><th>Pravilo</th><th>Litjeraturnyj jazyk</th><th>Prostoje Slovo</th></tr>
    ${rows.map(row => `<tr>${row.map(v => `<td>${esc(v)}</td>`).join('')}</tr>`).join('')}</table></div></section>`;
  container.innerHTML = `<h2 class="station-header">14 · Prostoje Slovo</h2>
    <aside class="embarrassing-callout">§6 · Da — sojuz ili svjazj glagolov? Razbor po kontjekstu nje vsjegda odnoznaczjen.</aside>
    <section class="card"><h3>§5 · Ot litjeraturnoj rjeczi k prostoj</h3>${presets(sentences)}
    <form class="form-row"><textarea class="textarea" aria-label="Litjeraturnyj rusinskij jazyk" name="text" required>${esc(sentences[0])}</textarea><button class="btn btn-primary">Prjeobrazovatj</button></form><div></div></section>
    <section class="card"><h3>§3 · Slovarnyje formy</h3>${presets(words.map(w => w[0]))}
    <form class="form-row"><input name="lemma" aria-label="Slovarnaja forma" class="input" value="Drug" required><select name="pos" aria-label="Czastj rjeczi" class="select">${['noun','adjective','verb'].map(pos => `<option value="${pos}">${esc(ctx.posLabel(pos))}</option>`).join('')}</select><button class="btn">Prjeobrazovatj</button></form><div></div></section>
    ${rules('§3 · Njeizmjennyje slova',[
      ['Bjez zaglavnoj bukvy i apostrofa', "noczj'", 'noczj'], ['Osnova prilagatjeljnogo', 'dobryj', 'dobr'],
      ['Povjelitjeljnaja forma glagola', 'idti', 'idi'], ['Svjazka', 'bytj', 'je'], ['Odna forma czislitjeljnogo', 'dvje', 'dva'],
    ])}
    ${rules('§4 · Czasticy i prjedlogi',[
      ['Proszjedszeje vrjemja', 'ja czital knigu', 'ja by czitaj kniga'], ['Buduszczeje vrjemja', 'ja budu czitatj', 'ja bud czitaj'],
      ['Sravnjenije', 'dobrjejszij brata', 'po dobr od brat'], ['Misto', 'v gorodi', 'u gorod'],
    ])}
    <section class="card"><h3>Paralljeljnyje tjeksty</h3><div class="loading-box">Zagruzka stihov…</div></section>`;
  const [text, word] = container.querySelectorAll('form');
  async function run(form) {
    const out = form.nextElementSibling;
    const payload = Object.fromEntries(new FormData(form));
    try {
      if (/[qwx]|[^\x20-\x7e\s]/i.test(payload.lemma || payload.text)) throw Error();
      if (form === word) {
        const result = await ctx.wasm.call('prost_word', payload);
        out.innerHTML = `<b>${esc(payload.lemma)} → ${esc(result)}</b>`;
      } else {
        const r = await ctx.wasm.call('prost_transduce', payload);
        out.innerHTML = `<h4>${esc(r.output)}</h4><div class="pill-row">${r.tokens.map(t => `<span class="card">${esc(t.source)}<br><b>${esc(t.target)}</b></span>`).join('')}</div>`;
      }
    } catch { out.textContent = 'Provjerjtje napisanije.'; }
  }
  for (const form of [text,word]) {
    form.onsubmit = e => { e.preventDefault(); run(form); };
    form.oninput = () => run(form);
    form.previousElementSibling.querySelectorAll('button').forEach((b,i) => b.onclick = () => {
      if (form === word) [word.elements.lemma.value, word.elements.pos.value] = words[i];
      else text.elements.text.value = sentences[i];
      run(form);
    });
  }
  const viewer = container.querySelector('.loading-box');
  async function readings() {
    try {
      const {passages} = await ctx.data.loadStation('bible_parallel');
      viewer.className = 'table-wrap';
      viewer.innerHTML = passages.map(p => `<details open><summary>${esc(p.title)} · ${esc(p.reference)}</summary><table class="data-table"><tr><th>Stih</th><th>Litjeraturnyj jazyk</th><th>Prostoje Slovo</th></tr>${p.verses.map(v => `<tr><td>${esc(String(v.verse))}</td><td>${esc(v.ruthenian_from_ru || v.ruthenian_from_uk)}</td><td>${esc(v.prost_slovo)}</td></tr>`).join('')}</table></details>`).join('') || 'Njet paralljeljnyh tjekstov.';
    } catch { viewer.textContent = 'Oszibka zagruzki stihov.'; }
  }
  await Promise.all([run(text), run(word), readings()]);
}
