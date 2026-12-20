function renderWordFamilyDagSvg(family, esc) {
  const attested = (family.attested_derived || []).slice(0, 12);
  const productive = (family.productive_section8_sample || []).slice(0, 8);
  const rows = Math.max(attested.length, productive.length, 4);
  const width = 940;
  const rowH = 38;
  const height = Math.max(240, rows * rowH + 64);
  const rootX = 34;
  const rootY = Math.round(height / 2) - 24;
  const midX = 330;
  const rightX = 650;

  let edges = '';
  let nodes = '';

  // Root node
  nodes += `
    <g class="dag-node" data-word="${esc(family.root)}" style="cursor:pointer">
      <rect x="${rootX}" y="${rootY}" width="185" height="54" rx="8" fill="#1f2839" stroke="#e5b96c" stroke-width="2" />
      <text x="${rootX + 12}" y="${rootY + 23}" fill="#e5b96c" font-family="Georgia,serif" font-size="16" font-weight="700">${esc(family.root)}</text>
      <text x="${rootX + 12}" y="${rootY + 41}" fill="#9aa6be" font-family="monospace" font-size="11">${esc(family.root_pos_qru)}${family.psl_etymon ? ` · ${esc(family.psl_etymon)}` : ''}</text>
    </g>
  `;

  // Attested column
  const attStartY = 34;
  const attStep = attested.length > 1 ? (height - 68) / (attested.length - 1) : 0;
  attested.forEach((item, i) => {
    const y = attested.length === 1 ? rootY + 12 : Math.round(attStartY + i * attStep) - 14;
    const midY = y + 14;
    const rootMidY = rootY + 27;
    edges += `<path d="M ${rootX + 185} ${rootMidY} C ${rootX + 250} ${rootMidY}, ${midX - 55} ${midY}, ${midX} ${midY}" fill="none" stroke="#4fc3b5" stroke-opacity="0.45" stroke-width="1.4" />`;
    const shortGloss = (item.gloss || '').slice(0, 22);
    nodes += `
      <g class="dag-node" data-word="${esc(item.derived)}" style="cursor:pointer">
        <rect x="${midX}" y="${y}" width="210" height="28" rx="6" fill="#131823" stroke="#4fc3b5" stroke-opacity="0.7" />
        <text x="${midX + 9}" y="${y + 18}" fill="#e8ecf4" font-family="monospace" font-size="12" font-weight="600">${esc(item.derived)}</text>
        <text x="${midX + 202}" y="${y + 18}" text-anchor="end" fill="#9aa6be" font-family="monospace" font-size="10">${esc(item.pos_qru)}</text>
        <title>${esc(item.derived)} (${esc(item.pos_qru)}): ${esc(item.gloss || shortGloss)}</title>
      </g>
    `;
  });

  // Productive §8 column
  const prodStartY = 34;
  const prodStep = productive.length > 1 ? (height - 68) / (productive.length - 1) : 0;
  productive.forEach((item, i) => {
    const y = productive.length === 1 ? rootY + 12 : Math.round(prodStartY + i * prodStep) - 14;
    const midY = y + 14;
    const srcY = rootY + 27;
    edges += `<path d="M ${rootX + 185} ${srcY} C ${rootX + 380} ${srcY}, ${rightX - 85} ${midY}, ${rightX} ${midY}" fill="none" stroke="#9e86f7" stroke-dasharray="4 3" stroke-opacity="0.45" stroke-width="1.3" />`;
    edges += `<text x="${rightX - 8}" y="${midY - 3}" text-anchor="end" fill="#9e86f7" font-family="monospace" font-size="9.5">${esc(item.rule)}</text>`;
    nodes += `
      <g class="dag-node" data-word="${esc(item.word)}" style="cursor:pointer">
        <rect x="${rightX}" y="${y}" width="256" height="28" rx="6" fill="#131823" stroke="#9e86f7" stroke-opacity="0.75" />
        <text x="${rightX + 9}" y="${y + 18}" fill="#e8ecf4" font-family="monospace" font-size="12">${esc(item.word)}</text>
        <text x="${rightX + 248}" y="${y + 18}" text-anchor="end" fill="#9aa6be" font-family="monospace" font-size="10">${esc(item.pos_qru)}</text>
        <title>§8 Pravilo ${esc(item.rule)}: ${esc(item.word)} (${esc(item.pos_qru)}) — ${esc(item.gloss)}</title>
      </g>
    `;
  });

  const headers = `
    <text x="${rootX}" y="18" fill="#e5b96c" font-family="monospace" font-size="11" font-weight="700">KORENJ</text>
    <text x="${midX}" y="18" fill="#4fc3b5" font-family="monospace" font-size="11" font-weight="700">V SLOVNIKJE (${family.attested_derived?.length || 0})</text>
    <text x="${rightX}" y="18" fill="#9e86f7" font-family="monospace" font-size="11" font-weight="700">§8 PROIZVODNYJE SLOVA (${family.productive_section8_sample?.length || 0})</text>
  `;

  return `<svg viewBox="0 0 ${width} ${height}" width="${width}" height="${height}" role="img" aria-label="Gnjezdo slova ${esc(family.root)}">${headers}${edges}${nodes}</svg>`;
}

// §8: the same suffix can mean different things for different source classes.
const meanings = {
  action: 'djejstvije', agent: 'djejatjelj', 'activity of the agent': 'djejatjeljnostj',
  'female agent': 'djejatjelnica', 'concrete action': 'oprjedjeljonnoje djejstvije',
  'single instance': 'odin sluczaj', instrument: 'orudije', 'abstract quality': 'kaczestvo',
  collective: 'sovokupnostj', 'person concerned with': 'lico', 'female or thing': 'zzjenszczina ili prjedmjet',
  'female or diminutive': 'zzjenskij rod ili umjenjszjenije', member: 'czljen',
  'place or augmentative': 'mjesto ili uvjeliczjenije', diminutive: 'umjenjszjenije',
  'related to': 'otnoszjenije', 'of a place or people': 'mjesto ili narod', 'belonging to': 'prinadljezznostj',
  'inclined to': 'sklonnostj', 'provided with': 'naliczije', 'made of': 'matjerial',
  'do or be': 'djelatj ili bytj', cause: 'priczina', once: 'odin raz', durative: 'dlitjeljnostj',
  'secondary imperfective': 'vtoricznyj njesovjerszjennyj vid', perfective: 'sovjerszjennyj vid',
  'onto, a quantity': 'na, koliczestvo', 'behind, beginning': 'za, naczalo', arrival: 'pribytije',
  'across, again': 'czerjez, snova', out: 'naruzzu', completion: 'zavjerszjenije', away: 'procz',
  under: 'pod', over: 'nad', apart: 'vrozzj', 'together, down': 'vmjestje, vniz', 'away, completion': 'uhod, konjec',
  into: 'vnutrj', 'out of': 'iz', through: 'czerjez', negation: 'otricanije', without: 'bjez',
  together: 'vmjestje', ancestral: 'drjevnij', superlative: 'prjevoshodnaja stjepjenj',
};

export async function render(container, ctx) {
  const { esc } = ctx;
  const meta = ctx.stationMeta('derivation');
  const types = { noun: 'Suszczestvitjeljnoje', adjective: 'Prilagatjeljnoje', verb: 'Glagol' };
  const presets = { dom: 'noun', gorod: 'noun', voda: 'noun', dobryj: 'adjective', czitatj: 'verb', pisatj: 'verb' };
  container.innerHTML = `
    <header class="station-header"><h1>${meta.num} · ${esc(meta.title)}</h1><p class="station-subtitle">${esc(meta.subtitle)}</p></header>
    <section class="card"><h2>Gnjezda slov</h2><select id="wf-select" class="select" aria-label="Korenj"></select>
      <div id="wf-svg-panel" class="svg-panel"></div><div id="wf-detail"></div></section>
    <section class="card"><h2>§8 · Pristavki i suffiksy</h2>
      <div class="pill-row" id="gen-presets">${Object.keys(presets).map(s => `<button class="pill">${s}</button>`).join('')}</div>
      <div class="form-row"><input id="gen-root" class="input mono" aria-label="Slovo" value="dom">
        <select id="gen-pos" class="select" aria-label="Czastj rjeczi">${Object.entries(types).map(([k, v]) => `<option value="${k}">${v}</option>`).join('')}</select>
        <button class="btn btn-primary" id="gen-run">Obrazovatj</button></div>
      <p class="muted">Vozmozznyje slova po pravilam §8. Nje vsje oni jestj v slovarje.</p>
      <label>Razbor slova iz gnjezda<input id="segment-input" class="input mono" value="domnik"></label>
      <p id="segment-output"></p><div id="gen-output" class="table-wrap"></div>
    </section>
    <section class="card"><h2>§8.6 · Slozznyje slova</h2>
      <div class="form-row"><input id="cmp-left" class="input mono" aria-label="Pjervaja osnova" value="svjet"> +
        <input id="cmp-right" class="input mono" aria-label="Vtoraja osnova" value="nos">
        <button class="btn btn-primary" id="cmp-run">Slozzitj</button></div><div id="cmp-output"></div></section>`;
  const rootInput = container.querySelector('#gen-root');
  const type = container.querySelector('#gen-pos');
  const output = container.querySelector('#gen-output');
  const segment = container.querySelector('#segment-input');
  const analysis = container.querySelector('#segment-output');
  async function generate() {
    const root = rootInput.value.trim();
    output.replaceChildren();
    analysis.replaceChildren();
    segment.oninput = null;
    if (!/^[a-pr-vyz']+-?$/i.test(root)) return;
    try {
      const family = await ctx.wasm.call('generate_word_family', { root, pos: type.value });
      const rows = await Promise.all(family.map(async d => {
        const meaning = d.gloss.split(':')[0];
        const gloss = meanings[meaning] || await ctx.wasm.translateEnToQru(meaning);
        // WASM emits literal Ruthenian affixes such as -nik and nje-.
        const rule = /^(-[a-pr-vyz]+-?|[a-pr-vyz]+-)$/.test(d.rule) ? d.rule : await ctx.wasm.translateEnToQru(d.rule);
        const parts = rule.startsWith('-') ? `${root} + ${rule}` : `${rule} + ${root}`;
        return { word: d.word, parts, gloss, pos: ctx.ui?.pos?.[d.pos] || types[d.pos] };
      }));
      if (root !== rootInput.value.trim()) return;
      output.innerHTML = `<table class="data-table"><thead><tr><th>Slovo</th><th>Obrazovanije</th><th>Czastj rjeczi</th><th>Znaczenije</th></tr></thead>
        <tbody>${rows.map(r => `<tr><td><button class="pill">${esc(r.word)}</button></td><td>${esc(r.parts)}</td><td>${esc(r.pos)}</td><td>${esc(r.gloss)}</td></tr>`).join('')}</tbody></table>`;
      segment.oninput = () => {
        const matches = rows.filter(r => r.word === segment.value.trim().toLowerCase());
        analysis.textContent = matches.map(r => `${r.word} ← ${r.parts}`).join('; ') || 'Njet v etom gnjezdje.';
      };
      if (!rows.some(r => r.word === segment.value)) segment.value = rows[0]?.word || '';
      segment.oninput();
    } catch {
      output.textContent = 'Nje udalosj obrazovatj slova.';
    }
  }
  output.onclick = e => {
    if (e.target.matches('button')) {
      segment.value = e.target.textContent;
      segment.oninput();
    }
  };
  container.querySelector('#gen-presets').onclick = e => {
    if (!e.target.matches('button')) return;
    rootInput.value = e.target.textContent;
    type.value = presets[rootInput.value];
    generate();
  };
  rootInput.oninput = type.onchange = container.querySelector('#gen-run').onclick = generate;
  generate();
  const left = container.querySelector('#cmp-left');
  const right = container.querySelector('#cmp-right');
  const compoundBox = container.querySelector('#cmp-output');
  async function compound() {
    try {
      const result = await ctx.wasm.call('compound', { left: left.value.trim(), right: right.value.trim() });
      compoundBox.innerHTML = `<button class="pill">${esc(result.word)}</button> <span class="ipa">${esc(result.ipa.narrow)}</span> · ${esc(result.syllables.join(' · '))}`;
      compoundBox.querySelector('button').onclick = () => ctx.navigate('morphology', result.word);
    } catch {
      compoundBox.textContent = 'Nje udalosj slozzitj slovo.';
    }
  }
  left.oninput = right.oninput = container.querySelector('#cmp-run').onclick = compound;
  compound();
  const selector = container.querySelector('#wf-select');
  const panel = container.querySelector('#wf-svg-panel');
  const detail = container.querySelector('#wf-detail');
  try {
    const families = await ctx.data.loadStation('word_families');
    selector.innerHTML = families.map((f, i) => `<option value="${i}">${esc(f.root)} · ${esc(f.root_pos_qru)}</option>`).join('');
    selector.onchange = () => {
      const family = families[selector.value];
      panel.innerHTML = renderWordFamilyDagSvg(family, esc);
      detail.innerHTML = `<p>${esc(family.root_gloss)}</p><div class="pill-row">${family.attested_derived.map(item =>
        `<button class="pill" title="${esc(item.gloss)} · ${esc(item.layer_qru)}" data-word="${esc(item.derived)}">${esc(item.derived)}</button>`).join('')}</div>`;
    };
    panel.onclick = detail.onclick = e => ctx.openEntry(e.target.closest('[data-word]')?.dataset.word);
    selector.onchange();
  } catch {
    panel.textContent = 'Nje udalosj zagruzitj gnjezda slov.';
  }
}
