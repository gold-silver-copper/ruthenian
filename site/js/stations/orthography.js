// §2.1: j represents both the glide and the softness marker.
const alphabet = "a b v g d je zz z i j k l m n o p r s t u f h c cz sz szcz ' y j e ju ja".split(' ');
const presets = ['V naczali sotvoril Bog njebo i zjemlju.', "sz'czi / szczi", "s'zadi", "pod'jezd", 'svjetcza', 'ja je ji jo ju jy'];
const citations = ['Drug', 'drug', "noczj'", 'noczj', "sluga'", 'sluga', "pisatj'", 'pisatj'];

export function spellingErrors(text) {
  return Array.from(text, (c, i) => /[^ -~\n\r\t]|[qwx]/i.test(c) ? i + 1 : null).filter(Boolean);
}

export async function render(container, ctx) {
  const { esc } = ctx;
  const meta = ctx.stationMeta('orthography');
  container.innerHTML = `
    <header class="station-header"><h1>${meta.num} · ${esc(meta.title)}</h1>
      <p class="station-subtitle">${esc(meta.subtitle)}</p></header>
    <section class="card">
      <h2>§2 · Provjerka napisanija</h2>
      <div id="ortho-presets" class="pill-row">
        ${presets.map(s => `<button class="pill">${esc(s)}</button>`).join('')}
        <button class="pill" id="ortho-invalid">Zapreszczjonnyje bukvy</button>
      </div>
      <textarea class="textarea" rows="2" id="ortho-input" aria-label="Rusinskij tjekst">${presets[0]}</textarea>
      <button class="btn btn-primary" id="ortho-run">Provjeritj</button>
      <div id="ortho-output" aria-live="polite"></div>
      <h3>Razdjeljenije na grafjemy</h3>
      <div class="pill-row" id="ortho-tokens"></div>
      <p class="muted">Poslje znaka ' naczinajetsja novaja bukva: sz'czi i szczi.</p>
    </section>
    <section class="card">
      <h2>§2.1 · Znaki slovarnoj formy</h2>
      <p>Boljszaja bukva oznaczajet oduszjevljennostj. Znak ' na konci slova mjenjajet rod ili sprjazzjenije.</p>
      <div id="citation-presets" class="pill-row">${citations.map(s => `<button class="pill">${esc(s)}</button>`).join('')}</div>
      <div id="citation-output" class="table-wrap"></div>
    </section>
    <div class="split-2">
      <section class="card"><h2>§2.1 · Azbuka</h2>
        <div class="pill-row">${alphabet.map((s, i) => `<span class="tag" title="Bukva ${i + 1}">${s}</span>`).join('')}</div>
        <p>32 bukvy. Dva znaczenija j: soglasnyj i znak mjagkosti.</p>
        <h3>§2.3 · Glasnyje</h3><p class="mono">a e i o u y</p>
        <p>Mjagkostj: ja je ji jo ju jy. Pod udarjenijem vmjesto jo piszjem je.</p>
      </section>
      <section class="card"><h2>§2.2 · Szipjaszczije</h2>
        <table class="data-table"><thead><tr><th>Bukvy</th><th>Zvuki</th><th>Primjer</th></tr></thead>
          <tbody><tr><td>cz, szcz</td><td>Mjagkije</td><td>czitatj, szczi</td></tr>
          <tr><td>sz, zz</td><td>Tvjordyje</td><td>szum, zzena</td></tr></tbody></table>
        <h3>§2.4 · Palatalizacija</h3><p>drug → druzze, drug → druzi</p>
        <h3>§2.5 · Fonotaktika</h3><p>Ogluszjenije na konci slova nje piszjetsja.</p>
      </section>
    </div>`;
  const input = container.querySelector('#ortho-input');
  const output = container.querySelector('#ortho-output');
  const tokens = container.querySelector('#ortho-tokens');
  const citationBox = container.querySelector('#citation-output');
  function validate() {
    const errors = spellingErrors(input.value);
    output.className = errors.length ? 'error-box' : 'badge badge-layer1';
    output.textContent = errors.length ? `Njedopustimyje znaki na mjestah: ${errors.join(', ')}` : 'Napisanije vjerno.';
    const graphemes = input.value.match(/szcz|cz|sz|zz|j[aeiouy]|[a-pr-vyz']|\s+/gi) || [];
    tokens.innerHTML = graphemes.map(g => g.trim() ? `<span class="tag">${esc(g)}</span>` : '<span>·</span>').join('');
  }
  container.querySelector('#ortho-presets').onclick = e => {
    if (!e.target.matches('button')) return;
    input.value = e.target.id === 'ortho-invalid' ? 'qwx' : e.target.textContent;
    validate();
  };
  input.oninput = validate;
  container.querySelector('#ortho-run').onclick = validate;
  validate();

  async function compare(word) {
    const pair = citations.indexOf(word) & ~1;
    const verb = word.startsWith('pisatj');
    const labels = verb ? ['Infinitiv', '1 lico', '2 lico'] : ['Rod', 'Imjenitjeljnyj', 'Vinitjeljnyj'];
    try {
      const rows = await Promise.all(citations.slice(pair, pair + 2).map(async lemma => {
        const data = await ctx.wasm.call(verb ? 'inflect_verb' : 'inflect_noun', { lemma });
        const forms = verb ? [data.infinitive, ...data.non_past.slice(0, 2).map(f => f.form)] : [
          ctx.ui?.genders[data.gender] || ({ Masculine: 'Muzzskoj', Feminine: 'Zzjenskij' })[data.gender],
          ...data.paradigm.filter(f => f.number === 'Singular' && ['Nominative', 'Accusative'].includes(f.case)).map(f => f.form),
        ];
        return `<tr class="${lemma === word ? 'row-highlight' : ''}"><th>${esc(lemma)}</th>${forms.map(s => `<td>${esc(s)}</td>`).join('')}</tr>`;
      }));
      citationBox.innerHTML = `<table class="data-table"><thead><tr><th>Slovo</th>${labels.map(l => `<th>${l}</th>`).join('')}</tr></thead><tbody>${rows.join('')}</tbody></table>`;
    } catch {
      citationBox.textContent = 'Nje udalosj poluczitj formy.';
    }
  }
  container.querySelector('#citation-presets').onclick = e => { if (e.target.matches('button')) compare(e.target.textContent); };
  await compare('Drug');
}
