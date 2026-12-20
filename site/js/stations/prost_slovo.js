const sentences = ['ja imaju dva brata', 'star brat zzivjet v vjelikom gorodi', 'ja jesm byl vidjel novyj dom jej', 'czy ty budjesz pitj vodu?', 'on jest dobrjejszij brata'];
const words = [['Drug','noun'], ["noczj'",'noun'], ['dobryj','adjective'], ["pisatj'",'verb'], ['klastj','verb'], ['idti','verb']];

export async function render(container, ctx) {
  const {esc} = ctx;
  const presets = list => `<div class="pill-row">${list.map(x => `<button class="pill">${esc(x)}</button>`).join('')}</div>`;
  container.innerHTML = `<h2 class="station-header">14 · Prost Slovo</h2>
    <aside class="embarrassing-callout">2 competing analyses of da remain open (§6): complementizer or serial verb construction? The transducer guesses verb lemmas from context, not a unique inverse.</aside>
    <section class="card"><h3>§5 · From high to everyday speech</h3>${presets(sentences)}
    <form class="form-row"><textarea class="textarea" aria-label="High Ruthenian" name="text" required>${esc(sentences[0])}</textarea><button class="btn btn-primary">Transduce</button></form><div></div></section>
    <section class="card"><h3>§3 · Citation shapes</h3>${presets(words.map(w => w[0]))}
    <form class="form-row"><input name="lemma" aria-label="Citation" class="input" value="Drug" required><select name="pos" aria-label="Part of speech" class="select"><option>noun</option><option>adjective</option><option>verb</option></select><button class="btn">Convert</button></form><div></div></section>
    <section class="card"><h3>Parallel readings</h3><div class="loading-box">Loading verses…</div></section>`;
  const [text, word] = container.querySelectorAll('form');
  async function run(form) {
    const out = form.nextElementSibling;
    const payload = Object.fromEntries(new FormData(form));
    try {
      if (form === word) {
        const result = await ctx.wasm.call('prost_word', payload);
        out.innerHTML = `<b>${esc(payload.lemma)} → ${esc(result)}</b>`;
      } else {
        const r = await ctx.wasm.call('prost_transduce', payload);
        out.innerHTML = `<h4>${esc(r.output)}</h4><div class="pill-row">${r.tokens.map(t => `<span class="card">${esc(t.source)}<br><b>${esc(t.target)}</b><br><small>${esc(t.gloss)}</small></span>`).join('')}</div>`;
      }
    } catch (err) { out.textContent = err.message; }
  }
  for (const form of [text,word]) {
    form.onsubmit = e => { e.preventDefault(); run(form); };
    form.onchange = () => run(form);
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
      viewer.innerHTML = passages.map(p => `<details open><summary>${esc(p.title)} · ${esc(p.reference)}</summary><table class="data-table"><tr><th>Verse</th><th>High (RU or UK)</th><th>Prost Slovo</th></tr>${p.verses.map(v => `<tr><td>${esc(String(v.verse))}</td><td>${esc(v.ruthenian_from_ru || v.ruthenian_from_uk)}</td><td>${esc(v.prost_slovo)}</td></tr>`).join('')}</table></details>`).join('') || 'No parallel passages available.';
    } catch (err) { viewer.textContent = err.message; }
  }
  await Promise.all([run(text), run(word), readings()]);
}
