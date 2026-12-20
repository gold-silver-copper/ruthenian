// Slovnik — Wiktionary article renderer (`#/slovo/<headword>`)
// Renders authentic MediaWiki Wiktionary entries in 100% pure Ruthenian with
// clickable wikilinks inside every definition, boxed Sodjerzzanije TOC, live
// collapsible WASM paradigms, derivation proofs, synonyms, families, and Katjegoriji.

const CASES = ['Nominative', 'Vocative', 'Accusative', 'Genitive', 'Ablative', 'Dative', 'Instrumental', 'Locative'];
const NUMBERS = ['Singular', 'Dual', 'Plural'];
const GENDERS = ['Masculine', 'Feminine', 'Neuter'];
const PERSONS = ['First', 'Second', 'Third'];

const GRAM = {
  Nominative: 'Imjenitjeljnyj', Vocative: 'Zvatjeljnyj', Accusative: 'Vinitjeljnyj', Genitive: 'Roditjeljnyj',
  Ablative: 'Otlozznyj', Dative: 'Datjeljnyj', Instrumental: 'Tvoritjeljnyj', Locative: 'Mistnyj',
  Singular: 'Jedinstvjennoje', Dual: 'Dvojstvjennoje', Plural: 'Mnozzestvjennoje',
  Masculine: 'Muzzskoj', Feminine: 'Zzjenskij', Neuter: 'Srjednij',
  First: '1-je', Second: '2-je', Third: '3-je',
  Animate: 'Oduszjevljjennyj', Inanimate: 'Njeoduszjevljjennyj',
};

const POS_PRIORITY = { noun: 1, verb: 2, adj: 3, adv: 4, pron: 5, num: 6, prep: 7, conj: 8 };
const LAYER_PRIORITY = {
  Layer1ProtoSlavic: 1, Layer1OcsDoublet: 2, Layer2DerivationReplay: 3, Layer2MorphSegmentation: 4,
  Layer3LearnedLoan: 5, Layer4ModernIpaLoan: 6, Layer4ModernSpellingLoan: 7,
  Layer5FallbackAligned: 8, Layer5FallbackOrtho: 9,
};

export function layerBadgeClass(layer) {
  if (layer === 'Layer1OcsDoublet' || layer === 'S1a') return 'l-ocs';
  if (String(layer).includes('Layer2') || String(layer).startsWith('S2')) return 'l-l2';
  if (String(layer).includes('Layer3') || layer === 'S3') return 'l-l3';
  if (String(layer).includes('Layer4') || String(layer).startsWith('S4')) return 'l-l4';
  if (String(layer).includes('Layer5') || String(layer).startsWith('S5')) return 'l-l5';
  return 'l-l1';
}

export function wikilinkText(text, esc) {
  if (!text) return '';
  return String(text).replace(/[A-Za-z][A-Za-z']{1,}/g, (tok) => {
    const clean = tok.replace(/^'+|'+$/g, '');
    if (clean.length < 2) return esc(tok);
    return `<a class="wikilink" href="#/slovo/${encodeURIComponent(clean.toLowerCase())}">${esc(tok)}</a>`;
  });
}

export function renderParadigmGrid(ctx, cells, rows = CASES, rowKey = 'case', cols = NUMBERS, colKey = 'number', flash = false) {
  const { esc } = ctx;
  const lbl = (k) => ctx.ui?.cases?.[k] || ctx.ui?.numbers?.[k] || ctx.ui?.genders?.[k] || GRAM[k] || k;
  const head = rowKey === 'case' ? 'Padjezz' : rowKey === 'gender' ? 'Rod' : 'Lico';
  return `<div class="scroll-x"><table class="wikitable paradigm">
    <thead><tr><th>${head}</th>${cols.map((c) => `<th>${esc(lbl(c))}</th>`).join('')}</tr></thead>
    <tbody>${rows.map((r) => `
      <tr class="${r === 'Vocative' || r === 'Ablative' ? 'row-accent' : ''}">
        <th>${esc(lbl(r))}</th>
        ${cols.map((c) => {
          const hit = cells.find((x) => x[rowKey] === r && x[colKey] === c);
          return `<td class="${flash ? 'struck' : ''}">${esc(hit?.form || '—')}</td>`;
        }).join('')}
      </tr>`).join('')}
    </tbody>
  </table></div>`;
}

export async function buildLiveParadigmHtml(ctx, pos, lemma, opts = {}) {
  const { esc } = ctx;
  const p = pos === 'adjective' ? 'adj' : pos;
  if (!['noun', 'adj', 'verb', 'pronoun', 'numeral'].includes(p)) return '';
  try {
    const payload = p === 'pronoun' ? opts : p === 'numeral' ? { value: Number(lemma) } : { lemma };
    const d = await ctx.wasm.call(`inflect_${p}`, payload);
    const anim = opts.animacy || 'Inanimate';
    const flash = Boolean(opts.flash);

    if (p === 'noun') {
      return `<p class="dim">${esc(GRAM[d.gender] || d.gender)} · ${esc(GRAM[d.animacy] || d.animacy)} · Sklonjenije ${esc(d.declension)} · Osnova: <code>${esc(d.stem)}</code></p>` +
        renderParadigmGrid(ctx, d.paradigm, CASES, 'case', NUMBERS, 'number', flash);
    }
    if (p === 'adj') {
      const style = opts.style || 'long';
      const subset = (d[style] || []).filter((c) => c.animacy === anim);
      return `<p class="dim">${style === 'long' ? 'Polnaja forma' : 'Kratkaja forma'} · ${esc(GRAM[anim])} · Sravn.: <code>${esc(d.comparative)}</code> · Prjev.: <code>${esc(d.superlative)}</code></p>` +
        GENDERS.map((g) => `<h4 class="wiki-h3">${esc(GRAM[g])}</h4>${renderParadigmGrid(ctx, subset.filter((c) => c.gender === g), CASES, 'case', NUMBERS, 'number', flash)}`).join('');
    }
    if (p === 'verb') {
      const ex = d.examples || {};
      const pt = d.participles || {};
      return `<h4 class="wiki-h3">Njeproszjedszeje vrjemja</h4>` +
        renderParadigmGrid(ctx, d.non_past, PERSONS, 'person', NUMBERS, 'number', flash) +
        `<h4 class="wiki-h3">Proszjedszeje vrjemja (l-priczastije)</h4>` +
        renderParadigmGrid(ctx, d.l_participle, GENDERS, 'gender', NUMBERS, 'number', flash) +
        `<h4 class="wiki-h3">Povjelitjeljnoje naklonjenije</h4>` +
        renderParadigmGrid(ctx, d.imperative, PERSONS, 'person', NUMBERS, 'number', flash) +
        `<div class="meta-strip"><span>Sov.: <code>${esc(ex.perfect || '—')}</code></span><span>Davn.: <code>${esc(ex.pluperfect || '—')}</code></span><span>Bud.: <code>${esc(ex.future || '—')}</code></span><span>Usl.: <code>${esc(ex.conditional || '—')}</code></span><span>Pricz.: <code>${esc(pt.present_active || '—')}</code> / <code>${esc(pt.past_passive || '—')}</code></span></div>`;
    }
    if (p === 'numeral') {
      return `<p class="dim">Kolicz.: <code>${esc(d.cardinal)}</code> · Porjadk.: <code>${esc(d.ordinal)}</code></p>` +
        renderParadigmGrid(ctx, d.paradigm.filter((c) => c.animacy === anim), CASES, 'case', GENDERS, 'gender', flash);
    }
    const norm = d.paradigm.map((c) => ({ ...c, number: d.number })).filter((c) => !c.animacy || c.animacy === anim);
    return renderParadigmGrid(ctx, norm, CASES, 'case', [d.number], 'number', flash);
  } catch {
    return '';
  }
}

function rankEntries(list) {
  return [...list].sort((a, b) => {
    const la = LAYER_PRIORITY[a.provenance?.layer] ?? 99;
    const lb = LAYER_PRIORITY[b.provenance?.layer] ?? 99;
    if (la !== lb) return la - lb;
    const pa = POS_PRIORITY[a.pos] ?? 50;
    const pb = POS_PRIORITY[b.pos] ?? 50;
    if (pa !== pb) return pa - pb;
    return (a.word || '').localeCompare(b.word || '');
  });
}

export async function renderArticle(container, ctx, rawWord, subTab = 'statja') {
  const { esc, fmtNum } = ctx;
  const word = String(rawWord || 'golova').trim();

  ctx.setTabs([
    { label: 'Statja', hash: `#/slovo/${encodeURIComponent(word)}`, active: subTab === 'statja' },
    { label: 'Paradigma', hash: `#/slovo/${encodeURIComponent(word)}/paradigma`, active: subTab === 'paradigma' },
    { label: 'Zakon', hash: `#/slovo/${encodeURIComponent(word)}/zakon`, active: subTab === 'zakon' },
    { label: 'Prostoje Slovo', hash: `#/slovo/${encodeURIComponent(word)}/prostoje`, active: subTab === 'prostoje' },
  ]);

  // Parts of speech without a single dictionary equivalent are shown only when
  // the headword has no defined part of speech at all.
  const hasGloss = (e) => (e.senses || []).some((s) => (s.glosses || []).join('').trim());
  const allEntries = rankEntries(await ctx.data.loadEntry(word));
  // Prefer parts of speech with a sense attested outside the English pivot.
  const hasSlavicGloss = (e) => (e.senses || []).some((s) => (s.glosses || []).join('').trim()
    && (s.source_langs || []).some((l) => l !== 'Anglijskij'));
  const entries = allEntries.some(hasSlavicGloss) ? allEntries.filter(hasSlavicGloss)
    : allEntries.some(hasGloss) ? allEntries.filter(hasGloss) : allEntries;

  if (!entries.length) {
    // Offer close prefix search suggestions + live WASM inflection even for unseen Ruthenian words
    const near = await ctx.data.search(word, 12);
    const liveHtml = await buildLiveParadigmHtml(ctx, /tj'?$/.test(word) ? 'verb' : /[yi]j$/.test(word) ? 'adj' : 'noun', word);
    container.innerHTML = `
      <h1 class="article-title"><span>${esc(word)}</span><span class="layer-tag l-l5">Nje v slovarikje</span></h1>
      <div class="article-sub">Iz Slovnika, svobodnogo rusinskogo slovarja</div>
      <p>Statja <strong>${esc(word)}</strong> nje najdjena v slovarnom korpusje. ${liveHtml ? 'Nizze pokazano zzivoje slovoizmjenjenije po pravilam jadra VASM:' : ''}</p>
      ${liveHtml ? `<details class="wiki-box" open><summary>Zzivaja paradigma VASM</summary><div class="box-body">${liveHtml}</div></details>` : ''}
      ${near.length ? `
        <h2 class="wiki-h2">Blizkije statji</h2>
        <div class="chips">${near.map((r) => `<a class="btn" href="#/slovo/${encodeURIComponent(r.w)}">${esc(r.w)}</a>`).join('')}</div>
      ` : ''}
    `;
    return;
  }

  const primary = entries[0];
  const prov = primary.provenance || {};
  const hasDoublet = Boolean(prov.ocs_doublet || prov.doublet_of);

  // Build compact Wiktionary TOC
  const tocItems = entries.map((e, idx) => {
    const n = idx + 1;
    const posQ = e.pos_qru || ctx.posLabel(e.pos);
    return `<li><a href="#sec-pos-${n}">${esc(posQ)}</a></li>`;
  }).join('');

  // Render each POS section on this headword
  const sectionsHtml = await Promise.all(entries.map(async (entry, idx) => {
    const n = idx + 1;
    const p = entry.provenance || {};
    const posQ = entry.pos_qru || ctx.posLabel(entry.pos);
    const layerShort = p.layer_short || ctx.layerShort(p.layer);
    const layerFull = p.layer_qru || ctx.layerLabel(p.layer);
    const senses = (Array.isArray(entry.senses) ? entry.senses : []).filter((s) => (s.glosses || []).join('').trim());
    const seenDerived = new Set([String(entry.word || '').toLowerCase()]);
    const derived = (entry.derived_words || []).filter((dw) => {
      const k = String(dw).toLowerCase();
      if (!k || k.includes('-') || k.includes(' ') || seenDerived.has(k)) return false;
      seenDerived.add(k);
      return true;
    }).slice(0, 24);
    // Concept-map neighbours: same part of speech, inherited/derived/learned layers
    // only (layers 4-5 are other languages' spellings of the same word), and not
    // already listed in a definition.
    const glossWords = new Set(senses.flatMap((s) => (s.glosses || []).join(', ').split(/[ ,]+/)));
    const seenSyn = new Set();
    const syns = (Array.isArray(entry.synonyms) ? entry.synonyms : []).filter((s) => {
      const w = String(s.word || '').toLowerCase().replace(/'$/, '');
      if (s.pos !== entry.pos || (LAYER_PRIORITY[s.layer] ?? 99) > 5) return false;
      if (!w || w.includes(' ') || glossWords.has(w) || seenSyn.has(w)) return false;
      seenSyn.add(w);
      return true;
    }).slice(0, 8);
    const steps = Array.isArray(p.derivation_steps) ? p.derivation_steps : [];
    const srcCounts = p.source_counts && typeof p.source_counts === 'object' ? Object.entries(p.source_counts) : [];

    // Live WASM paradigm (open automatically on primary section or Paradigma tab)
    const canInflect = ['noun', 'adj', 'adjective', 'verb'].includes(entry.pos);
    const openParadigm = subTab === 'paradigma' || (subTab === 'statja' && idx === 0);
    const paradigmHtml = canInflect ? await buildLiveParadigmHtml(ctx, entry.pos, entry.word) : '';

    // Filter view if user clicked a focused namespace tab
    const showAll = subTab === 'statja';
    const showPara = showAll || subTab === 'paradigma';
    const showZakon = showAll || subTab === 'zakon';
    const showProst = showAll || subTab === 'prostoje';

    return `
      <section id="sec-pos-${n}">
        <h2 class="wiki-h2">${esc(posQ)} <span class="layer-tag ${layerBadgeClass(p.layer)}">${esc(layerShort)}</span></h2>

        <div class="meta-strip">
          <span><b>${esc(entry.word)}</b></span>
          <span class="ipa-inline">${esc(entry.ipa_broad || '—')}</span>
          ${entry.ipa_narrow && entry.ipa_narrow !== entry.ipa_broad ? `<span class="dim ipa-inline">${esc(entry.ipa_narrow)}</span>` : ''}
          ${entry.syllables?.length ? `<span class="dim">Slogi: <span class="bone">${esc(entry.syllables.join('·'))}</span></span>` : ''}
          ${entry.prost_slovo ? `<span class="dim">Prostoje: <a class="wikilink" href="#/Spjecialjnoje:Sintaksis">${esc(entry.prost_slovo)}</a></span>` : ''}
        </div>

        ${showAll ? `
          <h3 class="wiki-h3">Znaczenije</h3>
          ${senses.length ? `<ol class="def-list">${senses.map((s) => {
            const tags = (s.tags || []).map((tg) => `<span class="tag-chip">${esc(tg)}</span> `).join('');
            const sl = s.source_langs || [];
            const langs = sl.length
              ? ` <span class="dim" title="${esc(sl.join(', '))}">[${esc(sl.slice(0, 3).join(', '))}${sl.length > 3 ? ` +${sl.length - 3}` : ''}]</span>`
              : '';
            const text = (s.glosses || []).map((g) => wikilinkText(g, esc)).join('; ');
            return `<li>${tags}${text || '<span class="dim">—</span>'}${langs}</li>`;
          }).join('')}</ol>` : `<p class="dim">Slovarnyh sootvjetstvij njet; sm. etimologiju i paradigmu nizze.</p>`}
        ` : ''}

        ${showZakon ? `
          <h3 class="wiki-h3">Etimologija i vyvod</h3>
          <p>
            <span class="gold">${esc(layerFull)}</span>
            ${p.tier_qru ? ` · <span class="dim">${esc(p.tier_qru)}</span>` : ''}
            ${p.confidence_qru ? ` · <span class="dim">${esc(p.confidence_qru)}</span>` : ''}.
            ${p.source_etymon ? ` Korjenj: <code>${esc(p.source_etymon)}</code>.` : ''}
            ${p.pie_root ? ` Praindojevropjejskij: <code>${esc(p.pie_root)}</code>.` : ''}
            ${p.pbs_etymon ? ` Prabaltoslavjanskij: <code>${esc(p.pbs_etymon)}</code>.` : ''}
            ${p.ocs_doublet ? ` Knizznyj dubljet (§2.6a): <a class="wikilink" href="#/slovo/${encodeURIComponent(p.ocs_doublet)}">${esc(p.ocs_doublet)}</a>.` : ''}
            ${p.doublet_of ? ` Dubljet slova: <a class="wikilink" href="#/slovo/${encodeURIComponent(p.doublet_of)}">${esc(p.doublet_of)}</a>.` : ''}
          </p>
          ${srcCounts.length ? `<p class="dim">Zasvidjetjeljstvovano: ${srcCounts.map(([l, c]) => `${esc(l)} (${fmtNum(c)})`).join(' · ')}</p>` : ''}
          ${steps.length ? `
            <details class="wiki-box" ${subTab === 'zakon' ? 'open' : ''}>
              <summary>Cjepj dokazatjeljstva (${steps.length})</summary>
              <div class="box-body">
                <ol class="def-list">${steps.map((st) => `<li class="mono">${esc(st)}</li>`).join('')}</ol>
              </div>
            </details>
          ` : ''}
        ` : ''}

        ${showPara && paradigmHtml ? `
          <h3 class="wiki-h3">${entry.pos === 'verb' ? 'Sprjazzenije' : 'Sklonjenije'}</h3>
          <details class="wiki-box" ${openParadigm ? 'open' : ''}>
            <summary>Polnaja paradigma · ${esc(entry.word)}</summary>
            <div class="box-body">${paradigmHtml}</div>
          </details>
        ` : ''}

        ${showAll && syns.length ? `
          <h3 class="wiki-h3">Sinonimy (§12.4)</h3>
          <p>${syns.map((s) => `<a class="wikilink" href="#/slovo/${encodeURIComponent(s.word)}">${esc(s.word)}</a>`).join(' · ')}</p>
        ` : ''}

        ${showAll && (entry.word_family_root || derived.length) ? `
          <h3 class="wiki-h3">Rodstvjennyje slova</h3>
          <p>
            ${entry.word_family_root ? `Korjenj: <a class="wikilink" href="#/slovo/${encodeURIComponent(entry.word_family_root)}">${esc(entry.word_family_root)}</a>. ` : ''}
            ${derived.length ? derived.map((dw) => `<a class="wikilink" href="#/slovo/${encodeURIComponent(dw)}">${esc(dw)}</a>`).join(' · ') : ''}
          </p>
        ` : ''}

        ${showProst && subTab === 'prostoje' ? `
          <h3 class="wiki-h3">Prostoje Slovo</h3>
          <div class="said-box">${esc(entry.prost_slovo || entry.word)}</div>
          <p class="dim">Analiticzeskaja bjezfljeksijnaja forma dlja slova <code>${esc(entry.word)}</code>. <a href="#/Spjecialjnoje:Sintaksis">Otkrytj pjerjevodnik prjedlozzenij</a>.</p>
        ` : ''}
      </section>
    `;
  }));

  // Collect categories for authentic Wiktionary bottom Katjegoriji box
  const cats = new Set(['Rusinskij']);
  for (const e of entries) {
    cats.add(e.pos_qru || ctx.posLabel(e.pos));
    if (e.provenance?.layer_qru) cats.add(e.provenance.layer_qru);
  }
  if (hasDoublet) cats.add('Knizznyje dubljety (§2.6a)');
  if (/^[A-Z]/.test(primary.word)) cats.add('Oduszjevljjennyje (§2.1)');
  if (primary.word.endsWith("'")) cats.add('Otmjeczennyje citaty (§2.1)');

  container.innerHTML = `
    <h1 class="article-title">
      <span>${esc(primary.word)}</span>
      <span class="layer-tag ${layerBadgeClass(prov.layer)}">${esc(prov.layer_short || ctx.layerShort(prov.layer))}</span>
    </h1>
    <div class="article-sub">Iz Slovnika, svobodnogo rusinskogo slovarja · ${entries.length > 1 ? `${entries.length} czasti rjeczi` : esc(primary.pos_qru || ctx.posLabel(primary.pos))}</div>

    ${subTab === 'statja' ? `
      <nav class="wiki-toc" aria-label="Sodjerzzanije">
        <div class="toc-title">Sodjerzzanije</div>
        <ol>${tocItems}</ol>
        <div class="rope" aria-hidden="true">─•─╬─•─</div>
        <div class="dim">
          <a href="#/Spjecialjnoje:Sklonjenije/${encodeURIComponent(primary.word)}">Izmjenitj</a> ·
          <a href="#/Spjecialjnoje:Fonologija/${encodeURIComponent(primary.word)}">Fonjetika</a>
        </div>
      </nav>
    ` : ''}

    ${sectionsHtml.join('<div class="rope" aria-hidden="true">─•─•─•─•─╬─•─•─•─•─</div>')}

    <div class="catlinks">
      <strong>Katjegoriji:</strong>
      ${[...cats].map((c) => `<span>${esc(c)}</span>`).join(' | ')}
    </div>
  `;
}
