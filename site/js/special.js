// Slovnik — Spjecialjnoje:* interactive WASM labs
// Consolidates Search, Inflection/Morphology, Phonology/Orthography, and Syntax
// into 4 compact, crisp Wiktionary Special pages.

import { buildLiveParadigmHtml, layerBadgeClass } from './article.js';

const GRAM_TAG = {
  Noun: 'Suszczestvitjeljnoje', Verb: 'Glagol', Adjective: 'Prilagatjeljnoje', Adverb: 'Narjeczije',
  Pronoun: 'Mjestoimjenije', Preposition: 'Prjedlog', Conjunction: 'Sojuz', Numeral: 'Czislitjeljnoje',
  Particle: 'Czastica', Nominative: 'Im.', Vocative: 'Zv.', Accusative: 'Vin.', Genitive: 'Rod.',
  Ablative: 'Otl.', Dative: 'Dat.', Instrumental: 'Tv.', Locative: 'Mist.',
  Singular: 'Jed.', Dual: 'Dv.', Plural: 'Mn.', Masculine: 'M.', Feminine: 'Zz.', Neuter: 'Sr.',
  Animate: 'Od.', Inanimate: 'Njeod.', Definite: 'Opr.', Indefinite: 'Njeopr.',
  First: '1-je', Second: '2-je', Third: '3-je',
};

// Inherited layers first; 6 and above are English words respelled.
const LAYER_RANK = { S1: 1, S1a: 2, S2: 3, S2m: 4, S3: 5, S5v: 5, S5o: 5, S4f: 6, S4o: 7 };

function fmtFeature(v) {
  if (!v) return '';
  const s = String(v);
  const cap = s.charAt(0).toUpperCase() + s.slice(1).toLowerCase();
  return GRAM_TAG[s] || GRAM_TAG[cap] || s;
}

// Fixed Ruthenian wording for every diagnostic code of the VASM syntax checker.
const SYNTAX_ISSUE = {
  host: 'Klitika trjebujet udarnogo slova-opory.',
  clitic: 'Njeizvjestnaja klitika.',
  position: 'Klitiki dolzzny stojatj vmjestje.',
  order: 'Porjadok klitik: li, by, datjeljnyj, vinitjeljnyj, sja.',
  government: 'Prjedlog trjebujet drugogo padjezza (§9.2).',
  verb: 'Glagol dolzzen soglasovatjsja s podljezzaszczim v licje i czislje.',
  dual: 'Zdjesj trjebujetsja dvojstvjennoje czislo.',
  pronoun: 'Mjestoimjenije nje soglasovano.',
  numeral: 'Czislitjeljnoje trjebujet drugoj formy suszczestvitjeljnogo.',
  negation: 'Naruszjeno pravilo otricanija.',
  definiteness: 'Ukazatjeljnoje slovo trjebujet polnoj formy prilagatjeljnogo.',
  agreement: 'Prilagatjeljnoje dolzzno soglasovatjsja v rodje, czislje i padjezzje.',
};

function segmentRuthenianGraphemes(text) {
  const out = [];
  const s = String(text || '');
  let i = 0;
  while (i < s.length) {
    const rest = s.slice(i);
    const low = rest.toLowerCase();
    if (low.startsWith('szcz')) { out.push(rest.slice(0, 4)); i += 4; continue; }
    if (/^(cz|sz|zz|ja|je|ji|jo|ju|jy)/.test(low)) { out.push(rest.slice(0, 2)); i += 2; continue; }
    out.push(s[i]);
    i += 1;
  }
  return out;
}

function validateRuthenianAscii(text) {
  const bad = [];
  for (const ch of String(text || '')) {
    const ok = /[A-PR-VYZ'0-9\s.,;:!?()\-—–/]/i.test(ch);
    if (!ok) bad.push(ch);
  }
  const doubled = /''/.test(text);
  const badHush = /(cz|sz|zz|szcz)j[aeiouy]/i.test(text);
  return { valid: bad.length === 0 && !doubled && !badHush, bad: [...new Set(bad)], doubled, badHush };
}

export async function renderSpecial(container, ctx, tool, param) {
  const { esc, fmtNum } = ctx;
  const activeTool = tool || 'Poisk';

  ctx.setTabs([
    { label: 'Poisk', hash: '#/Spjecialjnoje:Poisk', active: activeTool === 'Poisk' },
    { label: 'Sklonjenije', hash: '#/Spjecialjnoje:Sklonjenije', active: activeTool === 'Sklonjenije' },
    { label: 'Fonologija', hash: '#/Spjecialjnoje:Fonologija', active: activeTool === 'Fonologija' },
    { label: 'Sintaksis', hash: '#/Spjecialjnoje:Sintaksis', active: activeTool === 'Sintaksis' },
  ]);

  if (activeTool === 'Poisk') {
    await renderSearchSpecial(container, ctx, param);
  } else if (activeTool === 'Sklonjenije') {
    await renderMorphologySpecial(container, ctx, param);
  } else if (activeTool === 'Fonologija') {
    await renderPhonologySpecial(container, ctx, param);
  } else if (activeTool === 'Sintaksis') {
    await renderSyntaxSpecial(container, ctx, param);
  } else {
    await renderSearchSpecial(container, ctx, param);
  }
}

async function renderSearchSpecial(container, ctx, initialQuery) {
  const { esc, fmtNum } = ctx;
  const featured = await ctx.data.loadStation('featured_entries').catch(() => []);
  container.innerHTML = `
    <h1 class="article-title"><span>Spjecialjnoje:Poisk</span></h1>
    <div class="article-sub">Mgnovjennyj poisk po vsjem rusinskim zaglavnym slovam</div>
    <div class="form-row">
      <input id="sp-q" type="text" value="${esc(initialQuery || '')}" placeholder="Vvjeditje rusinskoje slovo…" style="flex:1;min-width:200px" />
      <button type="button" class="btn" id="sp-go">Najti</button>
    </div>
    <div id="sp-results"></div>
    <h2 class="wiki-h2">Izbrannyje statji po pjatim slojam</h2>
    <div class="scroll-x"><table class="wikitable">
      <thead><tr><th>Slovo</th><th>Czastj rjeczi</th><th>Sloj</th><th>Oprjedjeljenije</th></tr></thead>
      <tbody>${featured.slice(0, 30).map((e) => `
        <tr>
          <td><a class="wikilink" href="#/slovo/${encodeURIComponent(e.word)}"><b>${esc(e.word)}</b></a></td>
          <td class="dim">${esc(e.pos_qru || ctx.posLabel(e.pos))}</td>
          <td><span class="layer-tag ${layerBadgeClass(e.provenance?.layer)}">${esc(e.provenance?.layer_short || 'S1')}</span></td>
          <td>${esc(e.gloss || '—')}</td>
        </tr>`).join('')}
      </tbody>
    </table></div>
  `;

  const inp = container.querySelector('#sp-q');
  const box = container.querySelector('#sp-results');
  async function run() {
    const q = inp.value.trim();
    if (!q) { box.innerHTML = ''; return; }
    const rows = await ctx.data.search(q, 50);
    if (!rows.length) {
      box.innerHTML = `<p class="dim">Po zaprosu <code>${esc(q)}</code> niczego nje najdjeno. <a href="#/slovo/${encodeURIComponent(q)}">Otkrytj zzivuju paradigmu</a>.</p>`;
      return;
    }
    box.innerHTML = `
      <p class="dim">Najdjeno: ${fmtNum(rows.length)}</p>
      <div class="scroll-x"><table class="wikitable">
        <thead><tr><th>Slovo</th><th>Czastj rjeczi</th><th>Sloj</th><th>Oprjedjeljenije</th></tr></thead>
        <tbody>${rows.map((r) => `
          <tr>
            <td><a class="wikilink" href="#/slovo/${encodeURIComponent(r.w)}"><b>${esc(r.w)}</b></a></td>
            <td class="dim">${esc(ctx.posLabel(r.p))}</td>
            <td><span class="layer-tag ${layerBadgeClass(r.l)}">${esc(r.l)}</span></td>
            <td>${esc(r.g || '—')}</td>
          </tr>`).join('')}
        </tbody>
      </table></div>`;
  }
  container.querySelector('#sp-go').onclick = run;
  inp.oninput = () => run();
  if (initialQuery) await run();
}

async function renderMorphologySpecial(container, ctx, param) {
  const { esc } = ctx;
  const presets = {
    noun: ['dom', 'Drug', 'drug', "noczj'", 'noczj', "sluga'", 'zzena', 'okno', 'polje', 'konj', 'golova'],
    adj: ['dobryj', 'novyj', 'svjetlyj', 'sladkij'],
    verb: ["pisatj'", 'czitatj', 'govoritj', 'vidjetj', 'njesti', 'moczj', 'idti', 'jisti', 'bytj'],
    pronoun: ['personal', 'clitic', 'reflexive', 'this', 'that', 'moj', 'tvoj', 'svoj', 'nasz', 'vasz', 'who', 'what', 'whose', 'which', 'what_kind', 'relative'],
    numeral: ['1', '2', '3', '4', '5', '11', '21', '1988'],
  };
  const posNames = {
    noun: 'Suszczestvitjeljnoje', adj: 'Prilagatjeljnoje', verb: 'Glagol',
    pronoun: 'Mjestoimjenije', numeral: 'Czislitjeljnoje',
  };
  const pronNames = {
    personal: 'Licznoje', clitic: 'Klitika', reflexive: 'Vozvratnoje',
    this: 'Sjej', that: 'Tot',
    moj: 'Moj', tvoj: 'Tvoj', svoj: 'Svoj', nasz: 'Nasz', vasz: 'Vasz',
    who: 'Kto', what: 'Czto', whose: 'Czij', which: 'Kotoryj', what_kind: 'Jakij',
    relative: 'Otnositjeljnoje',
  };

  let curPos = param && /(tj'?|[^aeiouy]ti|czj)$/.test(param) ? 'verb' : param && /[yi]j$/.test(param) ? 'adj' : 'noun';
  container.innerHTML = `
    <h1 class="article-title"><span>Spjecialjnoje:Sklonjenije</span><span class="layer-tag">VASM</span></h1>
    <div class="article-sub">Zzivoje sklonjenije, sprjazzenije i obratnyj razbor form bjez slovnika</div>
    <div class="chips" id="m-pos-bar">${Object.entries(posNames).map(([k, v]) => `<button type="button" data-pos="${k}" class="${k === curPos ? 'btn active' : 'btn'}">${esc(v)}</button>`).join('')}</div>
    <div id="m-ctrl"></div>
    <div id="m-out"></div>
    <h2 class="wiki-h2">Obratnyj razbor formy</h2>
    <div class="form-row">
      <input id="m-ana-in" type="text" value="doma" aria-label="Forma slova" />
      <button type="button" class="btn" id="m-ana-go">Razobratj</button>
    </div>
    <div id="m-ana-out"></div>
  `;

  const ctrl = container.querySelector('#m-ctrl');
  const out = container.querySelector('#m-out');

  async function selectPos(pos, initVal) {
    curPos = pos;
    container.querySelectorAll('#m-pos-bar button').forEach((b) => b.classList.toggle('active', b.dataset.pos === pos));
    ctrl.innerHTML = `
      ${pos !== 'pronoun' ? `<div class="chips" id="m-pre">${presets[pos].map((w) => `<button type="button">${esc(w)}</button>`).join('')}</div>` : ''}
      <div class="form-row">
        ${pos === 'pronoun'
          ? `<select id="m-kind">${presets.pronoun.map((k) => `<option value="${k}">${esc(pronNames[k])}</option>`).join('')}</select>
             <select id="m-person"><option value="First">1-je</option><option value="Second">2-je</option><option value="Third" selected>3-je</option></select>
             <select id="m-num"><option value="Singular">Jedinstvjennoje</option><option value="Dual">Dvojstvjennoje</option><option value="Plural">Mnozzestvjennoje</option></select>
             <select id="m-gen"><option value="Masculine">Muzzskoj</option><option value="Feminine">Zzjenskij</option><option value="Neuter">Srjednij</option></select>`
          : `<input id="m-val" type="text" value="${esc(initVal || presets[pos][0])}" aria-label="Citatnaja forma" />`}
        ${pos === 'adj' ? `<select id="m-style"><option value="long">Polnaja forma</option><option value="short">Kratkaja forma</option></select>` : ''}
        ${['adj', 'pronoun', 'numeral'].includes(pos) ? `<select id="m-anim"><option value="Inanimate">Njeoduszjevljjennyj</option><option value="Animate">Oduszjevljjennyj</option></select>` : ''}
        <button type="button" class="btn" id="m-run">Postrojitj</button>
      </div>`;

    async function run(flash = false) {
      const val = ctrl.querySelector('#m-val')?.value.trim() || '';
      const html = await buildLiveParadigmHtml(ctx, pos, val, {
        kind: ctrl.querySelector('#m-kind')?.value,
        person: ctrl.querySelector('#m-person')?.value,
        number: ctrl.querySelector('#m-num')?.value,
        gender: ctrl.querySelector('#m-gen')?.value,
        style: ctrl.querySelector('#m-style')?.value,
        animacy: ctrl.querySelector('#m-anim')?.value,
        flash,
      });
      const hint = { noun: 'Nuzzno suszczestvitjeljnoje v imjenitjeljnom padjezzje.', adj: 'Nuzzna polnaja forma na -yj ili -ij.', verb: 'Nuzzen infinitiv na -tj, -ti ili -czj.', numeral: 'Nuzzno cjeloje czislo.' }[pos] || '';
      out.innerHTML = html || `<div class="err-box">Nje udalosj postrojitj paradigmu dlja <code>${esc(val)}</code>. ${hint}</div>`;
    }
    ctrl.querySelector('#m-run').onclick = () => run(true);
    ctrl.querySelector('#m-pre')?.addEventListener('click', (e) => {
      if (e.target.tagName === 'BUTTON') {
        const inp = ctrl.querySelector('#m-val');
        if (inp) inp.value = e.target.textContent;
        run(true);
      }
    });
    ctrl.oninput = () => run(false);
    await run(false);
  }

  container.querySelector('#m-pos-bar').onclick = (e) => {
    const pos = e.target.dataset?.pos;
    if (pos) selectPos(pos);
  };
  await selectPos(curPos, param);

  const anaIn = container.querySelector('#m-ana-in');
  const anaOut = container.querySelector('#m-ana-out');
  async function runAnalyze() {
    try {
      const all = await ctx.wasm.call('analyze_form', { surface: anaIn.value.trim() });
      if (!all.length) {
        anaOut.innerHTML = `<p class="dim">Razborov nje najdjeno.</p>`;
        return;
      }
      // The engine proposes every formally possible lemma. Those the dictionary
      // has with the same part of speech are kept (all of them if it has none),
      // one row per lemma, the inherited words first.
      // Only a headword spelled exactly so counts: the lookup itself forgives
      // case and the citation mark, which here would invent `Dom` and `kniga'`.
      const lemmas = [...new Set(all.map((r) => r.lemma))];
      const known = new Map(await Promise.all(lemmas.map(async (l) =>
        [l, (await ctx.data.loadEntry(l).catch(() => [])).filter((e) => e.word === l)])));
      const posKey = (p) => (p === 'adjective' ? 'adj' : p);
      const rankOf = (r) => Math.min(99, ...(known.get(r.lemma) || [])
        .filter((e) => e.pos === posKey(r.pos))
        .map((e) => LAYER_RANK[e.provenance?.layer_short] ?? 50));
      const groups = new Map();
      for (const r of all) {
        const key = `${r.lemma}|${r.pos}`;
        if (!groups.has(key)) groups.set(key, { lemma: r.lemma, pos: r.pos, rank: rankOf(r), feats: [] });
        const feat = [r.case, r.number, r.gender, r.person].map(fmtFeature).filter(Boolean).join(' ');
        if (feat && !groups.get(key).feats.includes(feat)) groups.get(key).feats.push(feat);
      }
      const ranked = [...groups.values()].sort((x, y) => x.rank - y.rank);
      const best = ranked.length ? ranked[0].rank : 99;
      // Respelled English words (layer 4) are dropped when a real word fits.
      const attested = ranked.filter((g) => g.rank < 99 && (best >= 6 || g.rank < 6));
      const list = attested.length ? attested : ranked;
      anaOut.innerHTML = `${attested.length ? '' : '<p class="dim">V slovarje takoj osnovy njet; pokazany vsje formaljno vozmozznyje razbory.</p>'}<div class="scroll-x"><table class="wikitable">
        <thead><tr><th>Osnova</th><th>Czastj rjeczi</th><th>Formy</th></tr></thead>
        <tbody>${list.slice(0, 8).map((g) => `
          <tr>
            <td><a class="wikilink" href="#/slovo/${encodeURIComponent(g.lemma)}"><b>${esc(g.lemma)}</b></a></td>
            <td>${esc(fmtFeature(g.pos))}</td>
            <td class="dim">${esc(g.feats.slice(0, 6).join(' · '))}${g.feats.length > 6 ? ' …' : ''}</td>
          </tr>`).join('')}
        </tbody>
      </table></div>`;
    } catch {
      anaOut.innerHTML = `<div class="err-box">Oszibka razbora formy.</div>`;
    }
  }
  container.querySelector('#m-ana-go').onclick = runAnalyze;
  await runAnalyze();
}

async function renderPhonologySpecial(container, ctx, param) {
  const { esc } = ctx;
  // Each preset is named by the Ruthenian word the reconstruction yields.
  const pslPresets = [
    { label: 'golova', psl: '*golvà' },
    { label: 'gorod', psl: '*gordъ' },
    { label: 'djenj', psl: '*dьnь' },
    { label: 'svit', psl: '*světъ' },
    { label: 'svjetcza', psl: '*svěťa' },
    { label: 'mjedzza', psl: '*medja' },
    { label: 'noczj', psl: '*noťь' },
    { label: 'moloko', psl: '*melko' },
  ];

  container.innerHTML = `
    <h1 class="article-title"><span>Spjecialjnoje:Fonologija</span><span class="layer-tag">§2 · VASM</span></h1>
    <div class="article-sub">Praslavjanskije zvukovyje zakony, normativnaja orfografija ASKII i slogi</div>

    <h2 class="wiki-h2">Praslavjanskij vyvod (zvukovyje zakony)</h2>
    <div class="chips" id="ph-psl-pre">${pslPresets.map((p, i) => `<button type="button" data-idx="${i}">${esc(p.label)}</button>`).join('')}</div>
    <div class="form-row">
      <input id="ph-psl-in" type="text" value="*golvà" aria-label="Praslavjanskij korjenj" />
      <button type="button" class="btn" id="ph-psl-go">Vyvjesti</button>
    </div>
    <div id="ph-psl-out"></div>

    <h2 class="wiki-h2">Normativnaja orfografija (§2.1–§2.5) i slogi</h2>
    <div class="chips" id="ph-ort-pre">
      <button type="button">svjetcza</button>
      <button type="button">sz'czi</button>
      <button type="button">szczi</button>
      <button type="button">pod'jezd</button>
      <button type="button">V naczali sotvoril Bog njebo i zjemlju.</button>
    </div>
    <div class="form-row">
      <input id="ph-ort-in" type="text" value="${esc(param || 'svjetcza')}" style="flex:1;min-width:220px" aria-label="Rusinskij tjekst" />
      <button type="button" class="btn" id="ph-ort-go">Provjeritj</button>
    </div>
    <div id="ph-ort-out"></div>
  `;

  const pslIn = container.querySelector('#ph-psl-in');
  const pslOut = container.querySelector('#ph-psl-out');
  async function runPsl(proto) {
    try {
      const res = await ctx.wasm.call('derive_psl', { proto });
      const outW = res.trace?.output || '—';
      const ocs = res.doublet?.learned && res.doublet.learned !== outW ? res.doublet.learned : null;
      // The engine names each law in Ruthenian and leaves out steps that change nothing.
      const stepsQru = (res.steps || []).map((st) => `${st.law}: ${st.before} → ${st.after}`);
      pslOut.innerHTML = `
        <div class="said-box">
          Rusinskij: <a class="wikilink" href="#/slovo/${encodeURIComponent(outW)}">${esc(outW)}</a>
          ${ocs ? ` · Knizznyj dubljet (§2.6a): <a class="wikilink" href="#/slovo/${encodeURIComponent(ocs)}">${esc(ocs)}</a>` : ''}
        </div>
        ${stepsQru.length ? `<ol class="def-list">${stepsQru.map((s) => `<li class="mono">${esc(s)}</li>`).join('')}</ol>` : ''}`;
    } catch {
      pslOut.innerHTML = `<div class="err-box">Nje udalosj vyvjesti korjenj.</div>`;
    }
  }
  container.querySelector('#ph-psl-pre').onclick = (e) => {
    const i = e.target.dataset?.idx;
    if (i !== undefined) {
      pslIn.value = pslPresets[Number(i)].psl;
      runPsl(pslIn.value);
    }
  };
  container.querySelector('#ph-psl-go').onclick = () => runPsl(pslIn.value.trim());
  await runPsl(pslIn.value.trim());

  const ortIn = container.querySelector('#ph-ort-in');
  const ortOut = container.querySelector('#ph-ort-out');
  async function runOrtho() {
    const text = ortIn.value.trim();
    const v = validateRuthenianAscii(text);
    const graphemes = segmentRuthenianGraphemes(text);
    // Every word is divided into syllables, not just the first.
    let phonHtml = '';
    const words = text.split(/\s+/).map((w) => w.replace(/[^A-Za-z']/g, '')).filter(Boolean).slice(0, 16);
    if (words.length && v.valid) {
      try {
        const parts = await Promise.all(words.map((w) => ctx.wasm.call('syllabify', { word: w })));
        const ok = parts.every((ph) => ph.phonotactics?.valid);
        phonHtml = `<div class="meta-strip">
          <span>Slogi: <b>${esc(parts.map((ph) => (ph.syllables || []).join('·')).join(' ') || '—')}</b></span>
          <span>Fonotaktika: <b>${ok ? 'vjerno' : 'naruszjenije'}</b></span>
        </div>`;
      } catch {
        phonHtml = '';
      }
    }
    ortOut.innerHTML = `
      <div class="${v.valid ? 'said-box' : 'err-box'}">
        ${v.valid ? '✓ Normativnoje napisanije §2 ASKII vjerno.' : `✗ Naruszjenije normy §2${v.badHush ? ' (poslje szipjaszczih njelzja j)' : ''}${v.doubled ? ' (dvojnoj apostrof)' : ''}.`}
      </div>
      ${phonHtml}
      <div class="alphabet-grid">${graphemes.slice(0, 48).map((g) => `<span class="alpha-cell"><b>${esc(g === ' ' ? '·' : g)}</b></span>`).join('')}</div>`;
  }
  container.querySelector('#ph-ort-pre').onclick = (e) => {
    if (e.target.tagName === 'BUTTON') { ortIn.value = e.target.textContent; runOrtho(); }
  };
  container.querySelector('#ph-ort-go').onclick = runOrtho;
  ortIn.oninput = runOrtho;
  await runOrtho();
}

async function renderSyntaxSpecial(container, ctx, param) {
  const { esc } = ctx;
  const synPresets = [
    'ta dobraja kniga',
    '*ta dobra kniga',
    '*iz domogo',
    'iz doma',
    'ta dobraja knizi jestje',
    '*dva doma jesut',
    'dobrjejszij brata',
  ];
  container.innerHTML = `
    <h1 class="article-title"><span>Spjecialjnoje:Sintaksis</span><span class="layer-tag">§9 · VASM</span></h1>
    <div class="article-sub">Provjerka soglasovanija i upravljenija padjezzami (§9.2)</div>

    <h2 class="wiki-h2">Sintaksis i soglasovanije (§9.2)</h2>
    <div class="chips" id="sx-pre">${synPresets.map((s) => `<button type="button">${esc(s)}</button>`).join('')}</div>
    <div class="form-row">
      <input id="sx-in" type="text" value="${esc(param || 'ta dobraja kniga')}" style="flex:1;min-width:220px" aria-label="Rusinskoje prjedlozzjenije" />
      <button type="button" class="btn" id="sx-go">Provjeritj</button>
    </div>
    <div id="sx-out"></div>

  `;

  const sxIn = container.querySelector('#sx-in');
  const sxOut = container.querySelector('#sx-out');
  async function runSyntax() {
    const clean = sxIn.value.trim().replace(/^\*+/, '').trim();
    if (!clean) { sxOut.innerHTML = ''; return; }
    try {
      const res = await ctx.wasm.call('syntax_check', { sentence: clean });
      const issues = res.issues || [];
      const tokens = res.tokens || [];
      const bad = new Set(issues.map((it) => it.index));
      const msgs = issues.map((it) => ({
        word: tokens[it.index] || '',
        text: SYNTAX_ISSUE[it.code] || 'Naruszjenije sintaksisa.',
      }));
      const misspelt = tokens.filter((tk) => !validateRuthenianAscii(tk).valid);
      if (misspelt.length) {
        sxOut.innerHTML = `<div class="err-box">✗ ${misspelt.map((tk) => `<b>${esc(tk)}</b>`).join(', ')}: nje normativnoje napisanije §2; provjerka sintaksisa njevozmozzna.</div>`;
        return;
      }
      sxOut.innerHTML = `
        <p>${tokens.map((tk, i) => (bad.has(i)
          ? `<b class="copper">${esc(tk)}</b>`
          : `<a class="wikilink" href="#/slovo/${encodeURIComponent(tk)}">${esc(tk)}</a>`)).join(' ')}</p>
        <div class="${msgs.length ? 'err-box' : 'said-box'}">
          ${msgs.length
            ? msgs.map((m) => `<div>✗ <b>${esc(m.word)}</b>: ${esc(m.text)}</div>`).join('')
            : '✓ Oszibok soglasovanija i upravljenija nje najdjeno.'}
        </div>`;
    } catch {
      sxOut.innerHTML = `<div class="err-box">Nje udalosj provjeritj prjedlozzjenije.</div>`;
    }
  }
  container.querySelector('#sx-pre').onclick = (e) => {
    if (e.target.tagName === 'BUTTON') { sxIn.value = e.target.textContent; runSyntax(); }
  };
  container.querySelector('#sx-go').onclick = runSyntax;
  await runSyntax();
}
