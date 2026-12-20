// Station 1: Lexicography · Slovnik
// Multi-script sharded search, featured showcase, full Wiktionary entry view,
// live WASM paradigms, §12.4 ranked synonyms, Slavic cognates, and honest Layer 4/5 audit.

const SCRIPTS = [
  { id: 'qru', label: 'Ruthenian (qru)', placeholder: 'Search Ruthenian headwords: golova, drug, lis, nacija…' },
  { id: 'ru', label: 'Russian (RU)', placeholder: 'Search Russian: голова, дом, лес, свеча…' },
  { id: 'uk', label: 'Ukrainian (UK)', placeholder: 'Search Ukrainian: голова, ліс, свіча, ніч…' },
  { id: 'pl', label: 'Polish (PL)', placeholder: 'Search Polish: głowa, las, świeca, ręka…' },
  { id: 'en', label: 'English (EN)', placeholder: 'Search English glosses: head, water, light, city…' },
];

const CASES = ['Nominative', 'Genitive', 'Ablative', 'Dative', 'Accusative', 'Instrumental', 'Locative', 'Vocative'];
const NUMBERS = ['Singular', 'Dual', 'Plural'];
const PERSONS = ['First', 'Second', 'Third'];
const GENDERS = ['Masculine', 'Feminine', 'Neuter'];
const SLAVIC_LANGS = ['ru', 'uk', 'be', 'pl', 'cu', 'orv', 'cs', 'sh', 'bg'];

function layerBadgeClass(layerStr) {
  const s = String(layerStr || '');
  if (s.startsWith('Layer1') || s === 'L1' || s === 'OCS') return 'badge-layer1';
  if (s.startsWith('Layer2') || s.startsWith('L2')) return 'badge-layer2';
  if (s.startsWith('Layer3') || s === 'L3') return 'badge-layer3';
  if (s.startsWith('Layer4') || s.startsWith('L4')) return 'badge-layer4';
  return 'badge-layer5';
}

function shortLayerLabel(layerStr) {
  const map = {
    Layer1ProtoSlavic: 'L1 · Proto-Slavic',
    Layer1OcsDoublet: 'L1 · §2.6a OCS Doublet',
    Layer2DerivationReplay: 'L2 · §8 Derivation',
    Layer2MorphSegmentation: 'L2 · Morph Seg',
    Layer3LearnedLoan: 'L3 · Classical Loan',
    Layer4ModernIpaLoan: 'L4 · Modern IPA Loan',
    Layer4ModernSpellingLoan: 'L4 · Modern Spelling Loan',
    Layer5FallbackAligned: 'L5 · Cognate-Aligned',
    Layer5FallbackOrtho: 'L5 · Ortho Fallback',
  };
  return map[layerStr] || layerStr || 'Unknown';
}

function renderNounParadigmHtml(data, esc) {
  const map = new Map();
  for (const cell of data.paradigm || []) {
    map.set(`${cell.case}|${cell.number}`, cell.form);
  }
  return `
    <div class="pill-row">
      <span class="tag">Gender: ${esc(data.gender)}</span>
      <span class="tag">Animacy: ${esc(data.animacy)}</span>
      <span class="tag">Declension: ${esc(data.declension)}</span>
      <span class="tag">Stem: <span class="mono">${esc(data.stem)}</span></span>
      <span class="tag">Prost: <span class="mono">${esc(data.prost)}</span></span>
    </div>
    <div class="table-wrap">
      <table class="data-table">
        <thead>
          <tr>
            <th>Case</th>
            <th>Singular</th>
            <th>Dual ★</th>
            <th>Plural</th>
          </tr>
        </thead>
        <tbody>
          ${CASES.map((c) => {
            const hl = c === 'Ablative' || c === 'Vocative';
            return `
              <tr class="${hl ? 'row-highlight' : ''}">
                <td><strong>${esc(c)}</strong>${hl ? ' <span class="tag">restored</span>' : ''}</td>
                <td class="mono">${esc(map.get(`${c}|Singular`) || '—')}</td>
                <td class="mono" style="color:var(--gold)">${esc(map.get(`${c}|Dual`) || '—')}</td>
                <td class="mono">${esc(map.get(`${c}|Plural`) || '—')}</td>
              </tr>
            `;
          }).join('')}
        </tbody>
      </table>
    </div>
  `;
}

function renderAdjParadigmHtml(data, esc) {
  const longInan = new Map();
  for (const cell of data.long || []) {
    if (cell.animacy === 'Inanimate') {
      longInan.set(`${cell.case}|${cell.number}|${cell.gender}`, cell.form);
    }
  }
  const shortInan = new Map();
  for (const cell of data.short || []) {
    if (cell.animacy === 'Inanimate' && cell.case === 'Nominative') {
      shortInan.set(`${cell.number}|${cell.gender}`, cell.form);
    }
  }
  return `
    <div class="pill-row">
      <span class="tag">Stem: <span class="mono">${esc(data.stem)}</span></span>
      <span class="tag">Comparative: <span class="mono">${esc(data.comparative)}</span></span>
      <span class="tag">Superlative: <span class="mono">${esc(data.superlative)}</span></span>
      <span class="tag">Prost: <span class="mono">${esc(data.prost)}</span></span>
    </div>
    <h4 style="margin:0.5rem 0 0.35rem;font-size:0.86rem;color:var(--muted)">Long Form (Singular Masc / Fem / Neut · Dual Masc · Plural Masc)</h4>
    <div class="table-wrap" style="margin-bottom:0.75rem">
      <table class="data-table">
        <thead>
          <tr>
            <th>Case</th>
            <th>Sg.M</th>
            <th>Sg.F</th>
            <th>Sg.N</th>
            <th>Du.M ★</th>
            <th>Pl.M</th>
          </tr>
        </thead>
        <tbody>
          ${CASES.map((c) => `
            <tr class="${c === 'Ablative' || c === 'Vocative' ? 'row-highlight' : ''}">
              <td><strong>${esc(c)}</strong></td>
              <td class="mono">${esc(longInan.get(`${c}|Singular|Masculine`) || '—')}</td>
              <td class="mono">${esc(longInan.get(`${c}|Singular|Feminine`) || '—')}</td>
              <td class="mono">${esc(longInan.get(`${c}|Singular|Neuter`) || '—')}</td>
              <td class="mono" style="color:var(--gold)">${esc(longInan.get(`${c}|Dual|Masculine`) || '—')}</td>
              <td class="mono">${esc(longInan.get(`${c}|Plural|Masculine`) || '—')}</td>
            </tr>
          `).join('')}
        </tbody>
      </table>
    </div>
    <h4 style="margin:0.4rem 0 0.35rem;font-size:0.86rem;color:var(--muted)">Short Predicate Nominative</h4>
    <div class="table-wrap">
      <table class="data-table">
        <thead><tr><th>Number</th><th>Masculine</th><th>Feminine</th><th>Neuter</th></tr></thead>
        <tbody>
          ${NUMBERS.map((n) => `
            <tr>
              <td><strong>${esc(n)}</strong></td>
              <td class="mono">${esc(shortInan.get(`${n}|Masculine`) || '—')}</td>
              <td class="mono">${esc(shortInan.get(`${n}|Feminine`) || '—')}</td>
              <td class="mono">${esc(shortInan.get(`${n}|Neuter`) || '—')}</td>
            </tr>
          `).join('')}
        </tbody>
      </table>
    </div>
  `;
}

function renderVerbParadigmHtml(data, esc) {
  const np = new Map();
  for (const c of data.non_past || []) np.set(`${c.person}|${c.number}`, c.form);
  const imp = new Map();
  for (const c of data.imperative || []) imp.set(`${c.person}|${c.number}`, c.form);
  const lp = new Map();
  for (const c of data.l_participle || []) lp.set(`${c.gender}|${c.number}`, c.form);
  const p = data.participles || {};
  const ex = data.examples || {};

  return `
    <div class="pill-row">
      <span class="tag">Infinitive: <span class="mono">${esc(data.infinitive)}</span></span>
      <span class="tag">Prost: <span class="mono">${esc(data.prost)}</span></span>
      <span class="tag">Perfect: <span class="mono">${esc(ex.perfect)}</span></span>
      <span class="tag">Future: <span class="mono">${esc(ex.future)}</span></span>
      <span class="tag">Cond: <span class="mono">${esc(ex.conditional)}</span></span>
    </div>
    <div class="split-2">
      <div class="table-wrap">
        <table class="data-table">
          <thead><tr><th>Non-Past</th><th>Singular</th><th>Dual ★</th><th>Plural</th></tr></thead>
          <tbody>
            ${PERSONS.map((per) => `
              <tr>
                <td><strong>${esc(per)}</strong></td>
                <td class="mono">${esc(np.get(`${per}|Singular`) || '—')}</td>
                <td class="mono" style="color:var(--gold)">${esc(np.get(`${per}|Dual`) || '—')}</td>
                <td class="mono">${esc(np.get(`${per}|Plural`) || '—')}</td>
              </tr>
            `).join('')}
          </tbody>
        </table>
      </div>
      <div class="table-wrap">
        <table class="data-table">
          <thead><tr><th>Imperative</th><th>Singular</th><th>Dual ★</th><th>Plural</th></tr></thead>
          <tbody>
            ${PERSONS.map((per) => `
              <tr>
                <td><strong>${esc(per)}</strong></td>
                <td class="mono">${esc(imp.get(`${per}|Singular`) || '—')}</td>
                <td class="mono" style="color:var(--gold)">${esc(imp.get(`${per}|Dual`) || '—')}</td>
                <td class="mono">${esc(imp.get(`${per}|Plural`) || '—')}</td>
              </tr>
            `).join('')}
          </tbody>
        </table>
      </div>
    </div>
    <div class="table-wrap" style="margin-top:0.6rem">
      <table class="data-table">
        <thead><tr><th>Participle / Form</th><th>Ruthenian</th></tr></thead>
        <tbody>
          <tr><td>L-Participle (Sg M/F/N)</td><td class="mono">${esc(lp.get('Masculine|Singular'))} / ${esc(lp.get('Feminine|Singular'))} / ${esc(lp.get('Neuter|Singular'))}</td></tr>
          <tr><td>Present Active / Passive</td><td class="mono">${esc(p.present_active)} · ${esc(p.present_passive)}</td></tr>
          <tr><td>Past Active / Passive</td><td class="mono">${esc(p.past_active)} · ${esc(p.past_passive)}</td></tr>
          <tr><td>Present / Past Gerund</td><td class="mono">${esc(p.present_gerund)} · ${esc(p.past_gerund)}</td></tr>
        </tbody>
      </table>
    </div>
  `;
}

export async function render(container, ctx) {
  const { esc, fmtNum, fmtPct } = ctx;

  container.innerHTML = `
    <div class="station-header">
      <h1>01 · Lexicography · Slovnik</h1>
      <p class="station-subtitle">
        Five-layer Ruthenian (<span class="mono">qru</span>) computational dictionary with instant multi-script sharded search,
        full derivation proofs, §12.4 ranked synonyms, Slavic cognates, and live WASM-generated paradigms.
      </p>
    </div>

    <div id="lex-embarrassing"></div>

    <div class="card">
      <div class="tabs" id="lex-script-tabs">
        ${SCRIPTS.map((s, idx) => `
          <button type="button" class="tab ${idx === 0 ? 'tab-active' : ''}" data-lang="${esc(s.id)}">${esc(s.label)}</button>
        `).join('')}
      </div>
      <div class="form-row" style="margin-bottom:0.55rem">
        <input id="lex-search-input" class="input" style="flex:1;min-width:240px" type="search"
               placeholder="${esc(SCRIPTS[0].placeholder)}" autocomplete="off" spellcheck="false">
        <button id="lex-search-clear" class="btn btn-secondary" type="button">Clear</button>
      </div>
      <div id="lex-featured-wrap">
        <div class="muted" style="font-size:0.78rem;margin-bottom:0.35rem">Featured entries across all 5 compilation layers:</div>
        <div class="pill-row" id="lex-featured-pills"><span class="muted">Loading featured entries…</span></div>
      </div>
    </div>

    <div class="lex-layout">
      <div class="card" style="padding:0.85rem">
        <div style="display:flex;justify-content:space-between;align-items:center;margin-bottom:0.55rem">
          <h3 style="margin:0" id="lex-results-heading">Featured Entries</h3>
          <span class="tag" id="lex-results-count">0</span>
        </div>
        <div class="search-results-list" id="lex-results-list">
          <div class="loading-box">Loading…</div>
        </div>
      </div>

      <div id="lex-entry-pane">
        <div class="loading-box">Loading dictionary entry…</div>
      </div>
    </div>
  `;

  let currentLang = 'qru';
  let featuredEntries = [];
  let activeWord = ctx.param || 'golova';
  let searchTimer = null;
  let entryLoadSeq = 0;

  const searchInput = container.querySelector('#lex-search-input');
  const resultsList = container.querySelector('#lex-results-list');
  const resultsHeading = container.querySelector('#lex-results-heading');
  const resultsCount = container.querySelector('#lex-results-count');
  const entryPane = container.querySelector('#lex-entry-pane');
  const featuredPills = container.querySelector('#lex-featured-pills');
  const embarrassingEl = container.querySelector('#lex-embarrassing');

  // 1. Load colophon for honest Layer 4/5 audit callout
  ctx.data.loadColophon().then((colophon) => {
    const audit = colophon?.superset_audit || {};
    const lc = audit.layer_counts || {};
    const total = audit.total_qru_entries || 0;
    const l5Aligned = lc.Layer5FallbackAligned || 0;
    const l5Ortho = lc.Layer5FallbackOrtho || 0;
    const l5Total = l5Aligned + l5Ortho;
    const l4Ipa = lc.Layer4ModernIpaLoan || 0;
    const l4Spell = lc.Layer4ModernSpellingLoan || 0;
    const l4Total = l4Ipa + l4Spell;
    const enOrigins = audit.english_origin_counts || {};
    const enRuleLoan = (enOrigins.Layer4IpaLoan || 0) + (enOrigins.Layer4SpellingLoan || 0);

    embarrassingEl.innerHTML = `
      <div class="embarrassing-callout">
        <div class="callout-kicker">Honest Empirical Audit · Fallback &amp; English-Tail Share</div>
        <div>
          Out of <strong>${esc(fmtNum(total))}</strong> compiled <span class="mono">qru</span> entries,
          <strong>${esc(fmtNum(l5Total))}</strong> (<strong>${esc(total ? fmtPct(l5Total / total) : '—')}</strong>)
          are Layer 5 fallbacks (<strong>${esc(fmtNum(l5Aligned))}</strong> cognate-aligned + <strong>${esc(fmtNum(l5Ortho))}</strong>
          unreconstructed orthographic transliterations), and
          <strong>${esc(fmtNum(l4Total))}</strong> (<strong>${esc(total ? fmtPct(l4Total / total) : '—')}</strong>)
          are Layer 4 modern rule-adapted borrowings (<strong>${esc(fmtNum(l4Ipa))}</strong> IPA + <strong>${esc(fmtNum(l4Spell))}</strong> spelling;
          <strong>${esc(fmtNum(enRuleLoan))}</strong> English-tail rule-borrows). Nothing is hidden behind silent drops: totality audit =
          <span class="mono">${audit.totality_verified ? 'VERIFIED' : 'UNVERIFIED'}</span>.
        </div>
      </div>
    `;
  }).catch((err) => {
    embarrassingEl.innerHTML = `<div class="error-box">Could not load colophon audit: ${esc(err.message)}</div>`;
  });

  function renderResultsRows(rows, headingText) {
    resultsHeading.textContent = headingText;
    resultsCount.textContent = String(rows.length);
    if (!rows.length) {
      resultsList.innerHTML = `<div class="muted" style="padding:0.8rem;text-align:center">No matching entries found.</div>`;
      return;
    }
    resultsList.innerHTML = rows.map((r) => {
      const targetWord = r.w || r.word;
      const queryDisp = r.q && r.q !== targetWord ? `<span class="cyr muted" style="font-size:0.82rem">${esc(r.q)} → </span>` : '';
      const layerCode = r.l || (r.provenance ? r.provenance.layer : '');
      const pos = r.p || r.pos || '';
      const gloss = r.g || r.gloss || '';
      const isActive = targetWord === activeWord;
      return `
        <button type="button" class="search-row ${isActive ? 'active' : ''}" data-word="${esc(targetWord)}">
          <div class="search-row-top">
            <span>${queryDisp}<span class="search-row-headword">${esc(targetWord)}</span></span>
            <span>
              <span class="tag">${esc(pos)}</span>
              <span class="badge ${layerBadgeClass(layerCode)}">${esc(layerCode.replace('Layer', 'L').slice(0, 8))}</span>
            </span>
          </div>
          <div class="search-row-gloss">${esc(gloss || '—')}</div>
        </button>
      `;
    }).join('');
  }

  async function runLiveSearch() {
    const q = searchInput.value.trim();
    if (!q) {
      renderResultsRows(featuredEntries, 'Featured Entries');
      return;
    }
    resultsList.innerHTML = `<div class="loading-box" style="padding:0.8rem">Searching ${esc(currentLang)} shards…</div>`;
    try {
      const rows = await ctx.data.search(currentLang, q, 50);
      renderResultsRows(rows, `Matches (${currentLang.toUpperCase()})`);
    } catch (err) {
      resultsList.innerHTML = `<div class="error-box">${esc(err.message)}</div>`;
    }
  }

  async function renderSingleEntry(entry, allEntriesForWord, selectedIdx) {
    const prov = entry.provenance || {};
    const attested = prov.attested_sources || {};
    const slavicRows = SLAVIC_LANGS.filter((k) => attested[k]?.length);
    const otherLangs = Object.keys(attested).filter((k) => !SLAVIC_LANGS.includes(k) && attested[k]?.length);

    const posTabsHtml = allEntriesForWord.length > 1
      ? `
        <div class="tabs" id="lex-pos-tabs" style="margin-bottom:0.8rem">
          ${allEntriesForWord.map((e, i) => `
            <button type="button" class="tab ${i === selectedIdx ? 'tab-active' : ''}" data-pos-idx="${i}">
              ${esc(e.word)} · ${esc(e.pos)} (${esc(shortLayerLabel(e.provenance?.layer))})
            </button>
          `).join('')}
        </div>
      `
      : '';

    const doubletsHtml = [
      prov.ocs_doublet ? `<button type="button" class="pill" data-open-word="${esc(prov.ocs_doublet)}">§2.6a OCS Doublet: <strong>${esc(prov.ocs_doublet)}</strong></button>` : '',
      prov.doublet_of ? `<button type="button" class="pill" data-open-word="${esc(prov.doublet_of)}">Native Doublet of: <strong>${esc(prov.doublet_of)}</strong></button>` : '',
      entry.word_family_root ? `<button type="button" class="pill" data-open-word="${esc(entry.word_family_root)}">Root Family: <strong>${esc(entry.word_family_root)}</strong></button>` : '',
    ].filter(Boolean).join('');

    entryPane.innerHTML = `
      <div class="card">
        ${posTabsHtml}
        <div style="display:flex;justify-content:space-between;align-items:flex-start;gap:0.75rem;flex-wrap:wrap">
          <div>
            <div class="entry-headword">${esc(entry.word)}</div>
            <div class="entry-meta-bar">
              <span class="tag">${esc(entry.pos)}</span>
              <span class="badge ${layerBadgeClass(prov.layer)}">${esc(shortLayerLabel(prov.layer))}</span>
              ${prov.confidence ? `<span class="badge">${esc(prov.confidence)}</span>` : ''}
              ${prov.tier ? `<span class="tag">Tier: ${esc(prov.tier)}</span>` : ''}
              ${prov.pie_root ? `<span class="badge badge-layer3">PIE ${esc(prov.pie_root)}</span>` : ''}
              ${prov.pbs_etymon ? `<span class="tag">PBS ${esc(prov.pbs_etymon)}</span>` : ''}
            </div>
          </div>
          <div style="display:flex;gap:0.45rem;flex-wrap:wrap">
            <button type="button" class="btn btn-secondary" id="lex-open-morph">Open in Morphology →</button>
            <button type="button" class="btn btn-secondary" id="lex-open-phon">Open in Phonetics →</button>
          </div>
        </div>

        <div class="stat-grid" style="margin-bottom:0.9rem">
          <div class="stat-box">
            <div class="stat-val ipa" style="font-size:1.05rem">${esc(entry.ipa_broad || '—')}</div>
            <div class="stat-label">Broad IPA</div>
          </div>
          <div class="stat-box">
            <div class="stat-val ipa" style="font-size:1.05rem">${esc(entry.ipa_narrow || '—')}</div>
            <div class="stat-label">Narrow IPA</div>
          </div>
          <div class="stat-box">
            <div class="stat-val" style="font-size:1.05rem">${esc((entry.syllables || []).join('·') || '—')}</div>
            <div class="stat-label">Syllabification (CCCVCC)</div>
          </div>
          <div class="stat-box">
            <div class="stat-val" style="font-size:1.05rem;color:var(--teal)">${esc(entry.prost_slovo || '—')}</div>
            <div class="stat-label">Prost Slovo Shape</div>
          </div>
        </div>

        ${doubletsHtml ? `<div class="pill-row">${doubletsHtml}</div>` : ''}

        <h3>Definitions &amp; Senses</h3>
        ${(entry.senses || []).length ? `
          <ol class="sense-list">
            ${entry.senses.map((s) => `
              <li>
                <div>${esc((s.glosses || []).join('; ') || '(no gloss)')}</div>
                <div style="display:flex;gap:0.35rem;flex-wrap:wrap;margin-top:0.2rem">
                  ${(s.source_langs || []).map((l) => `<span class="tag">${esc(l)}</span>`).join('')}
                  ${(s.tags || []).slice(0, 6).map((t) => `<span class="tag">${esc(t)}</span>`).join('')}
                </div>
              </li>
            `).join('')}
          </ol>
        ` : `<p class="muted">No glosses recorded on this entry.</p>`}

        ${(entry.synonyms || []).length ? `
          <h3>§12.4 Ranked Synonyms</h3>
          <div class="table-wrap" style="margin-bottom:0.95rem">
            <table class="data-table">
              <thead><tr><th>Word</th><th>POS</th><th>Layer</th><th>§12.4 Rank</th><th>Shared Concept</th></tr></thead>
              <tbody>
                ${entry.synonyms.map((syn) => `
                  <tr>
                    <td><button type="button" class="pill" data-open-word="${esc(syn.word)}" style="padding:0.12rem 0.5rem">${esc(syn.word)}</button></td>
                    <td><span class="tag">${esc(syn.pos)}</span></td>
                    <td><span class="badge ${layerBadgeClass(syn.layer)}">${esc(shortLayerLabel(syn.layer))}</span></td>
                    <td class="mono">#${esc(syn.rank_score)}</td>
                    <td class="muted">${esc(syn.shared_concept)}</td>
                  </tr>
                `).join('')}
              </tbody>
            </table>
          </div>
        ` : ''}

        <div class="split-2">
          <div>
            <h3>Slavic Cognates &amp; Attested Sources</h3>
            ${(slavicRows.length || otherLangs.length) ? `
              <div class="table-wrap">
                <table class="data-table">
                  <thead><tr><th>Lang</th><th>Attested Forms</th></tr></thead>
                  <tbody>
                    ${slavicRows.map((lang) => `
                      <tr>
                        <td class="mono"><strong>${esc(lang)}</strong></td>
                        <td class="cyr">${esc(attested[lang].join(', '))}</td>
                      </tr>
                    `).join('')}
                    ${otherLangs.map((lang) => `
                      <tr>
                        <td class="mono muted">${esc(lang)}</td>
                        <td class="mono">${esc(attested[lang].slice(0, 8).join(', '))}</td>
                      </tr>
                    `).join('')}
                  </tbody>
                </table>
              </div>
            ` : `<p class="muted">No external attestations listed.</p>`}
          </div>

          <div>
            <h3>Etymology &amp; Derivation Proof</h3>
            ${prov.source_etymon ? `<p>Source etymon: <strong class="mono" style="color:var(--gold)">${esc(prov.source_etymon)}</strong></p>` : ''}
            ${(prov.derivation_steps || []).length ? `
              <div>
                ${prov.derivation_steps.map((step, i) => `
                  <div class="trace-step">
                    <span class="trace-step-num">${i + 1}.</span>
                    <span>${esc(step)}</span>
                  </div>
                `).join('')}
              </div>
            ` : `<p class="muted">Direct lexical rule without intermediate rewrite steps.</p>`}
          </div>
        </div>

        ${(entry.derived_words || []).length ? `
          <h3 style="margin-top:0.85rem">Word Family Descendants (${esc(fmtNum(entry.derived_words.length))})</h3>
          <div class="pill-row">
            ${entry.derived_words.slice(0, 36).map((dw) => `
              <button type="button" class="pill" data-open-word="${esc(dw)}">${esc(dw)}</button>
            `).join('')}
          </div>
        ` : ''}

        <h3 style="margin-top:0.95rem">Live WASM Inflectional Paradigm</h3>
        <div id="lex-paradigm-box">
          <div class="loading-box" style="padding:0.85rem">Computing live paradigm in WASM…</div>
        </div>
      </div>
    `;

    entryPane.querySelector('#lex-pos-tabs')?.addEventListener('click', (e) => {
      const btn = e.target.closest('[data-pos-idx]');
      if (!btn) return;
      renderSingleEntry(allEntriesForWord[Number(btn.dataset.posIdx)], allEntriesForWord, Number(btn.dataset.posIdx));
    });

    entryPane.querySelector('#lex-open-morph')?.addEventListener('click', () => {
      ctx.navigate('morphology', entry.word);
    });
    entryPane.querySelector('#lex-open-phon')?.addEventListener('click', () => {
      ctx.navigate('phonetics', entry.word);
    });

    // Live WASM paradigm generation
    const paradigmBox = entryPane.querySelector('#lex-paradigm-box');
    const pos = String(entry.pos || '').toLowerCase();
    const isMultiWord = entry.word.includes(' ');
    if (isMultiWord) {
      paradigmBox.innerHTML = `<p class="muted">Multi-word expression — inspect individual stems in the Morphology station.</p>`;
      return;
    }

    try {
      if (pos === 'noun' || pos === 'name') {
        const res = await ctx.wasm.call('inflect_noun', { lemma: entry.word });
        paradigmBox.innerHTML = renderNounParadigmHtml(res, esc);
      } else if (pos === 'adj' || pos === 'adjective') {
        const res = await ctx.wasm.call('inflect_adj', { lemma: entry.word });
        paradigmBox.innerHTML = renderAdjParadigmHtml(res, esc);
      } else if (pos === 'verb') {
        const res = await ctx.wasm.call('inflect_verb', { lemma: entry.word });
        paradigmBox.innerHTML = renderVerbParadigmHtml(res, esc);
      } else {
        paradigmBox.innerHTML = `<p class="muted">Closed/invariant POS (<span class="mono">${esc(entry.pos)}</span>) — full closed-class tables are available in Station 03 (Inflectional Morphology).</p>`;
      }
    } catch (err) {
      paradigmBox.innerHTML = `<div class="error-box">WASM inflection note for <span class="mono">${esc(entry.word)}</span> (${esc(pos)}): ${esc(err.message)}</div>`;
    }
  }

  async function openWordInPlace(lemma) {
    if (!lemma) return;
    const mySeq = ++entryLoadSeq;
    activeWord = lemma;
    for (const row of resultsList.querySelectorAll('.search-row')) {
      row.classList.toggle('active', row.dataset.word === lemma);
    }
    entryPane.innerHTML = `<div class="loading-box">Loading entry <span class="mono">${esc(lemma)}</span>…</div>`;

    // Sync URL hash without re-mounting whole station
    const targetHash = `#/lexicography/${encodeURIComponent(lemma)}`;
    if (window.location.hash !== targetHash) {
      window.history.replaceState(null, '', targetHash);
    }

    try {
      const entries = await ctx.data.loadEntry(lemma);
      if (mySeq !== entryLoadSeq) return;
      if (!entries.length) {
        entryPane.innerHTML = `
          <div class="card">
            <div class="error-box">No compiled dictionary entry found for <span class="mono">${esc(lemma)}</span>.</div>
            <p class="muted">You can still inflect any nonce or custom word live in Station 03 (Inflectional Morphology).</p>
            <button type="button" class="btn btn-primary" id="lex-try-morph">Inflect "${esc(lemma)}" in WASM →</button>
          </div>
        `;
        entryPane.querySelector('#lex-try-morph')?.addEventListener('click', () => ctx.navigate('morphology', lemma));
        return;
      }
      const posRank = (p) => ({ noun: 0, verb: 1, adj: 2, pron: 3, num: 4, adv: 5, prep: 6, conj: 7, name: 8 }[p] ?? 9);
      const tierRank = (t) => (t === 'Primary' ? 0 : t === 'Secondary' ? 1 : 2);
      const sortedEntries = [...entries].sort((a, b) => {
        const ta = tierRank(a.provenance?.tier), tb = tierRank(b.provenance?.tier);
        if (ta !== tb) return ta - tb;
        const sa = Object.keys(a.provenance?.attested_sources || {}).length;
        const sb = Object.keys(b.provenance?.attested_sources || {}).length;
        if (sa !== sb) return sb - sa;
        const pa = posRank(a.pos), pb = posRank(b.pos);
        if (pa !== pb) return pa - pb;
        return String(a.pos).localeCompare(String(b.pos));
      });
      await renderSingleEntry(sortedEntries[0], sortedEntries, 0);
    } catch (err) {
      if (mySeq !== entryLoadSeq) return;
      entryPane.innerHTML = `<div class="error-box">Failed to load entry <span class="mono">${esc(lemma)}</span>: ${esc(err.message)}</div>`;
    }
  }

  // Event wiring
  container.querySelector('#lex-script-tabs').addEventListener('click', (e) => {
    const btn = e.target.closest('[data-lang]');
    if (!btn) return;
    currentLang = btn.dataset.lang;
    for (const t of container.querySelectorAll('#lex-script-tabs .tab')) {
      t.classList.toggle('tab-active', t.dataset.lang === currentLang);
    }
    const spec = SCRIPTS.find((s) => s.id === currentLang);
    if (spec) searchInput.placeholder = spec.placeholder;
    runLiveSearch();
    searchInput.focus();
  });

  searchInput.addEventListener('input', () => {
    clearTimeout(searchTimer);
    searchTimer = setTimeout(runLiveSearch, 110);
  });

  container.querySelector('#lex-search-clear').addEventListener('click', () => {
    searchInput.value = '';
    runLiveSearch();
    searchInput.focus();
  });

  resultsList.addEventListener('click', (e) => {
    const row = e.target.closest('.search-row');
    if (!row) return;
    openWordInPlace(row.dataset.word);
  });

  featuredPills.addEventListener('click', (e) => {
    const pill = e.target.closest('[data-word]');
    if (!pill) return;
    openWordInPlace(pill.dataset.word);
  });

  entryPane.addEventListener('click', (e) => {
    const btn = e.target.closest('[data-open-word]');
    if (!btn) return;
    openWordInPlace(btn.dataset.openWord);
  });

  // Load featured showcase & initial entry
  try {
    featuredEntries = await ctx.data.loadStation('featured_entries');
    featuredPills.innerHTML = featuredEntries.slice(0, 24).map((f) => `
      <button type="button" class="pill" data-word="${esc(f.word)}">
        <span>${esc(f.word)}</span>
        <span class="muted" style="font-size:0.7rem">${esc(f.pos)}</span>
      </button>
    `).join('');
    renderResultsRows(featuredEntries, 'Featured Entries');
  } catch (err) {
    featuredPills.innerHTML = `<span class="muted">Featured list unavailable (${esc(err.message)})</span>`;
    resultsList.innerHTML = `<div class="muted" style="padding:0.75rem">Type above to search sharded indexes.</div>`;
  }

  const initialLemma = ctx.param
    || (featuredEntries.find((f) => f.word === 'golova')?.word)
    || (featuredEntries[0]?.word)
    || 'golova';
  await openWordInPlace(initialLemma);
}
