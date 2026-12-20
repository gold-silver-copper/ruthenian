// Station 2: Historical Phonology
// Proto-Slavic -> Ruthenian sound-law tracer, Commuting-Square scoreboard & failure SVG bar chart,
// §2.6a OCS Doublet generator, §12.3 Loanword Naturalizer, and live sound-law Rule Playground.

const PSL_PRESETS = [
  '*golvà', '*gordъ', '*melkò', '*světja', '*meďa', '*rǫka',
  '*pętь', '*lěsъ', '*noťь', '*viděti', '*vьlkъ', '*dьnь',
];

const DOUBLET_PRESETS = [
  'golova', 'gorod', 'moloko', 'bjerjeg', 'djerjevo', 'svjetcza', 'mjedzza', 'odin', 'oljenj',
];

const LOAN_PRESETS = [
  { lang: 'latin', lemma: 'natio', genitive: 'nationis', ipa: '', pos: 'noun', label: 'Lat. natio' },
  { lang: 'latin', lemma: 'universitas', genitive: 'universitatis', ipa: '', pos: 'noun', label: 'Lat. universitas' },
  { lang: 'latin', lemma: 'museum', genitive: 'musei', ipa: '', pos: 'noun', label: 'Lat. museum' },
  { lang: 'latin', lemma: 'forma', genitive: 'formae', ipa: '', pos: 'noun', label: 'Lat. forma' },
  { lang: 'greek', lemma: 'philosophia', genitive: '', ipa: '', pos: 'noun', label: 'Gk. philosophia' },
  { lang: 'greek', lemma: 'organismos', genitive: '', ipa: '', pos: 'noun', label: 'Gk. organismos' },
  { lang: 'sanskrit', lemma: 'dharma', genitive: '', ipa: '', pos: 'noun', label: 'Skt. dharma' },
  { lang: 'modern', lemma: 'computer', genitive: '', ipa: 'kəmˈpjuːtər', pos: 'noun', label: 'Eng. computer' },
  { lang: 'modern', lemma: 'metro', genitive: '', ipa: 'ˈmɛtroʊ', pos: 'noun', label: 'Mod. metro' },
];

const DEFAULT_PLAYGROUND_RULES = `# Mini East Slavic sound-law program
class V_FRONT = e, i, ě, ь
class C = p, b, t, d, k, g, v, m, n, s, z, l, r

// 1. Pleophony (*TorT -> ToroT, *TolT -> ToloT)
pleophony_or: or => oro / {C} _ {C}
pleophony_ol: ol => olo / {C} _ {C}

// 2. First Velar Palatalization before front vowels
pal1_k: k => cz / _ {V_FRONT}
pal1_g: g => zz / _ {V_FRONT}
pal1_x: x => sz / _ {V_FRONT}

// 3. Nasals & Ruthenian yat reflex (*ě -> i)
nasal_o: ǫ => u
nasal_e: ę => ja
yat_to_i: ě => i

// 4. Final weak jer loss
drop_hard_jer: ъ => 0 / _ $
soft_jer: ь => j / _ $`;

const DEFAULT_PLAYGROUND_WORDS = 'golva gordъ rǫka pętь lěsъ drugě rěka';

function renderFailureBarSvg(categories, esc, fmtNum) {
  const entries = Object.entries(categories || {}).sort((a, b) => b[1] - a[1]);
  if (!entries.length) return '<p class="muted">No failure categories recorded.</p>';
  const maxVal = Math.max(...entries.map(([, v]) => v), 1);
  const rowH = 28;
  const labelW = 210;
  const barMaxW = 420;
  const width = labelW + barMaxW + 90;
  const height = entries.length * rowH + 22;

  const bars = entries.map(([cat, count], i) => {
    const y = 10 + i * rowH;
    const w = Math.max(4, Math.round((count / maxVal) * barMaxW));
    const fill = i === 0 ? '#e05252' : i === 1 ? '#e5b96c' : '#4fc3b5';
    return `
      <g>
        <text x="${labelW - 10}" y="${y + 16}" text-anchor="end" fill="#e8ecf4" font-family="monospace" font-size="12">${esc(cat)}</text>
        <rect x="${labelW}" y="${y + 4}" width="${w}" height="17" rx="3" fill="${fill}" opacity="0.88" />
        <text x="${labelW + w + 8}" y="${y + 16}" fill="#9aa6be" font-family="monospace" font-size="12">${esc(fmtNum(count))}</text>
      </g>
    `;
  }).join('');

  return `<svg viewBox="0 0 ${width} ${height}" width="${width}" height="${height}" role="img" aria-label="Commuting square failure categories">${bars}</svg>`;
}

export async function render(container, ctx) {
  const { esc, fmtNum, fmtPct } = ctx;

  container.innerHTML = `
    <div class="station-header">
      <h1>02 · Historical Phonology</h1>
      <p class="station-subtitle">
        Executable Proto-Slavic → Ruthenian <span class="mono">sound-law</span> compiler, commuting-square validation
        against attested Russian/Ukrainian/Polish descendants, §2.6a OCS doublet synthesis, §12.3 loanword naturalization,
        and an interactive WASM rule playground.
      </p>
    </div>

    <div id="hist-embarrassing"></div>

    <!-- 1. Live Proto-Slavic Derivation Tracer -->
    <div class="card">
      <h2>Proto-Slavic → Ruthenian Sound-Law Tracer</h2>
      <div class="pill-row" id="psl-presets">
        ${PSL_PRESETS.map((p) => `<button type="button" class="pill" data-psl="${esc(p)}">${esc(p)}</button>`).join('')}
      </div>
      <div class="form-row">
        <input id="psl-input" class="input mono" style="flex:1;max-width:340px" value="*golvà" placeholder="*golvà, *světja, *lěsъ…">
        <button id="psl-run" class="btn btn-primary" type="button">Derive in WASM</button>
      </div>
      <div id="psl-result"><div class="loading-box">Running Proto-Slavic derivation…</div></div>
    </div>

    <!-- 2. Commuting-Square Scoreboard -->
    <div class="card">
      <h2>Commuting-Square Empirical Scoreboard</h2>
      <p class="muted" style="font-size:0.86rem">
        Applying Ruthenian sound laws to Proto-Slavic and projecting forward via Russian/Ukrainian/Polish mergers should
        commute with attested Wiktionary descendants. Every miss is categorized and inspectable below.
      </p>
      <div id="commuting-stats" class="stat-grid"></div>
      <div class="svg-panel" id="commuting-chart" style="margin-bottom:0.9rem">
        <div class="loading-box">Loading commuting_square.json…</div>
      </div>
      <h3>Inspect Real Commuting-Square Misses</h3>
      <div class="tabs" id="commuting-cat-tabs"></div>
      <div id="commuting-samples"></div>
    </div>

    <!-- 3. OCS Doublet + Loanword Naturalizer -->
    <div class="split-2">
      <div class="card">
        <h2>§2.6a Productive OCS Doublet Generator</h2>
        <div class="pill-row" id="doublet-presets">
          ${DOUBLET_PRESETS.map((w) => `<button type="button" class="pill" data-doublet="${esc(w)}">${esc(w)}</button>`).join('')}
        </div>
        <div class="form-row">
          <input id="doublet-input" class="input mono" style="flex:1" value="golova" placeholder="Ruthenian word…">
          <button id="doublet-run" class="btn btn-primary" type="button">Generate Doublet</button>
        </div>
        <div id="doublet-result"></div>
      </div>

      <div class="card">
        <h2>§12.3 Loanword Naturalizer</h2>
        <div class="pill-row" id="loan-presets">
          ${LOAN_PRESETS.map((lp, i) => `<button type="button" class="pill" data-loan-idx="${i}">${esc(lp.label)}</button>`).join('')}
        </div>
        <div class="form-row">
          <select id="loan-lang" class="select">
            <option value="latin">Latin</option>
            <option value="greek">Greek</option>
            <option value="sanskrit">Sanskrit</option>
            <option value="modern">Modern (IPA)</option>
          </select>
          <input id="loan-lemma" class="input mono" value="natio" placeholder="Lemma">
          <input id="loan-gen" class="input mono" value="nationis" placeholder="Genitive / IPA (optional)">
          <select id="loan-pos" class="select">
            <option value="noun">noun</option>
            <option value="adj">adj</option>
            <option value="verb">verb</option>
          </select>
          <button id="loan-run" class="btn btn-primary" type="button">Adapt &amp; Decline</button>
        </div>
        <div id="loan-result"></div>
      </div>
    </div>

    <!-- 4. Live WASM sound-law Rule Playground -->
    <div class="card">
      <h2>Live WASM <span class="mono">sound-law</span> Rule Playground</h2>
      <p class="muted" style="font-size:0.86rem">
        Write declarative <span class="mono">class</span>, <span class="mono">map</span>, and <span class="mono">name: target =&gt; replacement / left _ right</span> rules compiled and executed safely inside Rust WASM.
      </p>
      <div class="form-row">
        <label class="muted" for="pg-words">Test words:</label>
        <input id="pg-words" class="input mono" style="flex:1" value="${esc(DEFAULT_PLAYGROUND_WORDS)}">
        <button id="pg-run" class="btn btn-primary" type="button">Compile &amp; Trace</button>
      </div>
      <textarea id="pg-rules" class="textarea" rows="12" spellcheck="false">${esc(DEFAULT_PLAYGROUND_RULES)}</textarea>
      <div id="pg-result" style="margin-top:0.85rem"></div>
    </div>
  `;

  // --- 1. PSL Tracer ---
  const pslInput = container.querySelector('#psl-input');
  const pslResult = container.querySelector('#psl-result');

  async function runPsl(proto) {
    pslInput.value = proto;
    try {
      const res = await ctx.wasm.call('derive_psl', { proto });
      const tr = res.trace || {};
      const steps = tr.steps || [];
      const dbl = res.doublet;
      pslResult.innerHTML = `
        <div class="stat-grid">
          <div class="stat-box">
            <div class="stat-val" style="font-size:1.2rem;color:var(--gold)">
              <a href="#/lexicography/${encodeURIComponent(tr.output || '')}" style="color:var(--gold)">${esc(tr.output)}</a>
            </div>
            <div class="stat-label">Ruthenian (normalized: <span class="mono">${esc(tr.normalized)}</span>)</div>
          </div>
          <div class="stat-box">
            <div class="stat-val cyr" style="font-size:1.15rem;color:var(--teal)">${esc(res.russian || '—')}</div>
            <div class="stat-label">Projected Russian (RU)</div>
          </div>
          <div class="stat-box">
            <div class="stat-val cyr" style="font-size:1.15rem;color:var(--teal)">${esc(res.ukrainian || '—')}</div>
            <div class="stat-label">Projected Ukrainian (UK)</div>
          </div>
          <div class="stat-box">
            <div class="stat-val" style="font-size:1.15rem;color:var(--violet)">${esc(res.polish || '—')}</div>
            <div class="stat-label">Approx Polish (PL)</div>
          </div>
        </div>
        ${tr.override_reason ? `<div class="embarrassing-callout" style="margin-bottom:0.7rem"><strong>Documented Override:</strong> ${esc(tr.override_reason)}</div>` : ''}
        ${dbl && dbl.eligible ? `
          <div class="pill-row">
            <span class="badge badge-layer1">§2.6a OCS Doublet Eligible</span>
            <button type="button" class="pill" data-open-entry="${esc(dbl.learned)}">
              ${esc(dbl.native)} → <strong>${esc(dbl.learned)}</strong>
            </button>
            ${(dbl.patterns || []).map((p) => `<span class="tag">${esc(p)}</span>`).join('')}
          </div>
        ` : ''}
        <h3>Fired Sound Laws (${steps.length} steps)</h3>
        ${steps.length ? steps.map((s, i) => `
          <div class="trace-step">
            <span class="trace-step-num">${i + 1}.</span>
            <span class="trace-step-rule">${esc(s.rule)}</span>
            <span>${esc(s.before)}</span>
            <span class="trace-step-arrow">→</span>
            <strong style="color:var(--text)">${esc(s.after)}</strong>
          </div>
        `).join('') : '<p class="muted">No phonological rewrites needed (identity derivation).</p>'}
      `;
      pslResult.querySelectorAll('[data-open-entry]').forEach((b) => {
        b.addEventListener('click', () => ctx.openEntry(b.dataset.openEntry));
      });
    } catch (err) {
      pslResult.innerHTML = `<div class="error-box">${esc(err.message)}</div>`;
    }
  }

  container.querySelector('#psl-presets').addEventListener('click', (e) => {
    const btn = e.target.closest('[data-psl]');
    if (btn) runPsl(btn.dataset.psl);
  });
  container.querySelector('#psl-run').addEventListener('click', () => runPsl(pslInput.value));
  pslInput.addEventListener('keydown', (e) => { if (e.key === 'Enter') runPsl(pslInput.value); });

  // --- 2. Commuting-Square Scoreboard ---
  ctx.data.loadStation('commuting_square').then((rep) => {
    const sub = rep.ru_uk_pl_subset || {};
    const all = rep.all_entries || {};
    const subRuRate = sub.ru_with_words ? sub.ru_exact_pos_aware / sub.ru_with_words : 0;
    const subRuEd1 = sub.ru_with_words ? sub.ru_ed1_pos_aware / sub.ru_with_words : 0;
    const subUkRate = sub.uk_with_words ? sub.uk_exact_pos_aware / sub.uk_with_words : 0;
    const allRuRate = all.ru_with_words ? all.ru_exact_pos_aware / all.ru_with_words : 0;
    const nonExactSub = sub.ru_with_words ? (sub.ru_with_words - sub.ru_exact_pos_aware) : 0;
    const nonExactRate = sub.ru_with_words ? nonExactSub / sub.ru_with_words : 0;

    const cats = rep.failure_categories || {};
    const hushingKey = Object.keys(cats).find((k) => k === 'final_soft_sign_diff' || k.toLowerCase().includes('hush') || k.toLowerCase().includes('soft_sign'));
    const hushingCount = hushingKey ? cats[hushingKey] : null;
    const topCat = Object.entries(cats).sort((a, b) => b[1] - a[1])[0];

    container.querySelector('#hist-embarrassing').innerHTML = `
      <div class="embarrassing-callout">
        <div class="callout-kicker">Honest Empirical Audit · Commuting-Square Non-Exact Rate</div>
        <div>
          Across the <strong>${esc(fmtNum(sub.ru_with_words || rep.ru_uk_pl_nonempty_count))}</strong> RU+UK+PL commuting-square etyma,
          <strong>${esc(fmtNum(nonExactSub))}</strong> (<strong>${esc(fmtPct(nonExactRate))}</strong>) do <em>not</em> match attested Russian
          with edit-distance 0 (POS-aware exact = <strong>${esc(fmtPct(subRuRate))}</strong>, ED≤1 = <strong>${esc(fmtPct(subRuEd1))}</strong>).
          ${hushingKey ? `Masculine hushing <span class="mono">-j</span> / gender split (<span class="mono">${esc(hushingKey)}</span>) accounts for <strong>${esc(fmtNum(hushingCount))}</strong> misses.` : ''}
          ${topCat ? ` Largest failure bucket: <span class="mono">${esc(topCat[0])}</span> (<strong>${esc(fmtNum(topCat[1]))}</strong> entries).` : ''}
        </div>
      </div>
    `;

    container.querySelector('#commuting-stats').innerHTML = `
      <div class="stat-box">
        <div class="stat-val">${esc(fmtPct(subRuRate))}</div>
        <div class="stat-label">RU Exact · RU+UK+PL (${esc(fmtNum(sub.ru_exact_pos_aware))}/${esc(fmtNum(sub.ru_with_words))})</div>
      </div>
      <div class="stat-box">
        <div class="stat-val" style="color:var(--teal)">${esc(fmtPct(subRuEd1))}</div>
        <div class="stat-label">RU ED≤1 · RU+UK+PL (${esc(fmtNum(sub.ru_ed1_pos_aware))})</div>
      </div>
      <div class="stat-box">
        <div class="stat-val">${esc(fmtPct(subUkRate))}</div>
        <div class="stat-label">UK Exact · RU+UK+PL (${esc(fmtNum(sub.uk_exact_pos_aware))}/${esc(fmtNum(sub.uk_with_words))})</div>
      </div>
      <div class="stat-box">
        <div class="stat-val">${esc(fmtPct(allRuRate))}</div>
        <div class="stat-label">RU Exact · All ${esc(fmtNum(rep.total_entries))} PSl</div>
      </div>
      <div class="stat-box">
        <div class="stat-val" style="color:var(--violet)">${esc(fmtNum(rep.ocs_doublets_generated))}</div>
        <div class="stat-label">§2.6a OCS Doublets Generated</div>
      </div>
      <div class="stat-box">
        <div class="stat-val" style="color:var(--teal)">${esc(fmtNum(rep.valid_ruthenian_ascii_count))}</div>
        <div class="stat-label">Valid §2.1 ASCII Outputs</div>
      </div>
    `;

    container.querySelector('#commuting-chart').innerHTML = renderFailureBarSvg(cats, esc, fmtNum);

    const samplesByCat = rep.failure_samples || {};
    const catKeys = Object.keys(samplesByCat);
    const tabsEl = container.querySelector('#commuting-cat-tabs');
    const samplesEl = container.querySelector('#commuting-samples');

    function showCat(cat) {
      for (const t of tabsEl.querySelectorAll('.tab')) {
        t.classList.toggle('tab-active', t.dataset.cat === cat);
      }
      const rows = samplesByCat[cat] || [];
      samplesEl.innerHTML = rows.length ? `
        <div class="table-wrap">
          <table class="data-table">
            <thead>
              <tr><th>Proto-Slavic</th><th>POS</th><th>Ruthenian</th><th>Predicted RU</th><th>Attested RU</th><th>Dist</th></tr>
            </thead>
            <tbody>
              ${rows.map((r) => `
                <tr>
                  <td class="mono">${esc(r.psl)}</td>
                  <td><span class="tag">${esc(r.pos)}</span></td>
                  <td class="mono"><a href="#/lexicography/${encodeURIComponent(r.ruthenian)}">${esc(r.ruthenian)}</a></td>
                  <td class="cyr" style="color:var(--crimson)">${esc(r.pred_ru)}</td>
                  <td class="cyr" style="color:var(--teal)">${esc(r.attested_ru)}</td>
                  <td class="mono">${esc(r.dist)}</td>
                </tr>
              `).join('')}
            </tbody>
          </table>
        </div>
      ` : '<p class="muted">No sample failures recorded for this category.</p>';
    }

    if (catKeys.length) {
      tabsEl.innerHTML = catKeys.map((k, idx) => `
        <button type="button" class="tab ${idx === 0 ? 'tab-active' : ''}" data-cat="${esc(k)}">
          ${esc(k)} (${esc(fmtNum(cats[k] ?? samplesByCat[k].length))})
        </button>
      `).join('');
      tabsEl.addEventListener('click', (e) => {
        const b = e.target.closest('[data-cat]');
        if (b) showCat(b.dataset.cat);
      });
      showCat(catKeys[0]);
    }
  }).catch((err) => {
    container.querySelector('#commuting-chart').innerHTML = `<div class="error-box">Could not load commuting_square.json: ${esc(err.message)}</div>`;
  });

  // --- 3a. OCS Doublet Generator ---
  const doubletInput = container.querySelector('#doublet-input');
  const doubletResult = container.querySelector('#doublet-result');

  async function runDoublet(word) {
    doubletInput.value = word;
    try {
      const res = await ctx.wasm.call('ocs_doublet', { word });
      doubletResult.innerHTML = `
        <div class="pill-row">
          <span class="badge ${res.eligible ? 'badge-layer1' : 'badge-layer5'}">
            ${res.eligible ? 'Eligible Doublet' : 'No OCS Shift Triggered'}
          </span>
          ${(res.patterns || []).map((p) => `<span class="tag">${esc(p)}</span>`).join('')}
        </div>
        <div style="font-size:1.15rem;margin-bottom:0.65rem">
          <span class="mono">${esc(res.native)}</span>
          <span style="color:var(--teal);margin:0 0.45rem">→</span>
          <strong class="mono" style="color:var(--gold)">${esc(res.learned)}</strong>
        </div>
        ${(res.steps || []).map((s, i) => `
          <div class="trace-step">
            <span class="trace-step-num">${i + 1}.</span>
            <span class="trace-step-rule">${esc(s.rule)}</span>
            <span>${esc(s.before)} → <strong>${esc(s.after)}</strong></span>
          </div>
        `).join('')}
      `;
    } catch (err) {
      doubletResult.innerHTML = `<div class="error-box">${esc(err.message)}</div>`;
    }
  }

  container.querySelector('#doublet-presets').addEventListener('click', (e) => {
    const b = e.target.closest('[data-doublet]');
    if (b) runDoublet(b.dataset.doublet);
  });
  container.querySelector('#doublet-run').addEventListener('click', () => runDoublet(doubletInput.value));

  // --- 3b. Loanword Naturalizer ---
  const loanLang = container.querySelector('#loan-lang');
  const loanLemma = container.querySelector('#loan-lemma');
  const loanGen = container.querySelector('#loan-gen');
  const loanPos = container.querySelector('#loan-pos');
  const loanResult = container.querySelector('#loan-result');

  async function runLoan() {
    const lang = loanLang.value;
    const lemma = loanLemma.value.trim();
    const extra = loanGen.value.trim();
    const pos = loanPos.value;
    const payload = {
      source_lang: lang,
      lemma,
      pos,
      genitive: lang === 'latin' && extra ? extra : null,
      ipa: lang === 'modern' && extra ? extra : null,
    };
    try {
      const res = await ctx.wasm.call('adapt_loan', payload);
      const a = res.adaptation || {};
      const p = res.paradigm || {};
      const sampleCells = (p.paradigm || []).filter((c) => c.number === 'Singular');
      loanResult.innerHTML = `
        <div class="pill-row">
          <span class="badge badge-layer3">${esc(a.source_lang)} → ${esc(a.ruthenian)}</span>
          ${a.gender ? `<span class="tag">${esc(a.gender)}</span>` : ''}
          ${a.declension ? `<span class="tag">Decl ${esc(a.declension)}</span>` : ''}
          <span class="tag">${esc(a.rule_applied)}</span>
        </div>
        ${(a.steps || []).slice(0, 8).map((s, i) => `
          <div class="trace-step">
            <span class="trace-step-num">${i + 1}.</span>
            <span class="trace-step-rule">${esc(s.rule)}</span>
            <span>${esc(s.before)} → <strong>${esc(s.after)}</strong></span>
          </div>
        `).join('')}
        ${sampleCells.length ? `
          <div class="table-wrap" style="margin-top:0.55rem">
            <table class="data-table">
              <thead><tr><th>Case (Sg)</th><th>Declined Form</th></tr></thead>
              <tbody>
                ${sampleCells.map((c) => `
                  <tr class="${c.case === 'Ablative' || c.case === 'Vocative' ? 'row-highlight' : ''}">
                    <td>${esc(c.case)}</td>
                    <td class="mono">${esc(c.form)}</td>
                  </tr>
                `).join('')}
              </tbody>
            </table>
          </div>
        ` : ''}
      `;
    } catch (err) {
      loanResult.innerHTML = `<div class="error-box">${esc(err.message)}</div>`;
    }
  }

  container.querySelector('#loan-presets').addEventListener('click', (e) => {
    const b = e.target.closest('[data-loan-idx]');
    if (!b) return;
    const p = LOAN_PRESETS[Number(b.dataset.loanIdx)];
    loanLang.value = p.lang;
    loanLemma.value = p.lemma;
    loanGen.value = p.lang === 'modern' ? p.ipa : p.genitive;
    loanPos.value = p.pos;
    runLoan();
  });
  container.querySelector('#loan-run').addEventListener('click', runLoan);

  // --- 4. Rule Playground ---
  const pgRules = container.querySelector('#pg-rules');
  const pgWords = container.querySelector('#pg-words');
  const pgResult = container.querySelector('#pg-result');

  async function runPlayground() {
    try {
      const res = await ctx.wasm.call('run_rule_playground', {
        rules_text: pgRules.value,
        words: pgWords.value,
      });
      pgResult.innerHTML = `
        <div class="pill-row">
          <span class="badge badge-layer1">${esc(res.class_count)} classes</span>
          <span class="badge badge-layer2">${esc(res.rule_count)} rules compiled</span>
          <span class="tag">${esc((res.results || []).length)} words traced</span>
        </div>
        <div class="table-wrap">
          <table class="data-table">
            <thead><tr><th>Input</th><th>Output</th><th>Fired Steps</th></tr></thead>
            <tbody>
              ${(res.results || []).map((r) => `
                <tr>
                  <td class="mono">${esc(r.input)}</td>
                  <td class="mono" style="color:var(--gold);font-weight:700">${esc(r.output)}</td>
                  <td class="mono" style="font-size:0.78rem">
                    ${(r.steps || []).length
                      ? r.steps.map((s) => `<span class="tag" style="margin:1px">${esc(s.rule)}: ${esc(s.before)}→${esc(s.after)}</span>`).join(' ')
                      : '<span class="muted">(unchanged)</span>'}
                  </td>
                </tr>
              `).join('')}
            </tbody>
          </table>
        </div>
      `;
    } catch (err) {
      pgResult.innerHTML = `<div class="error-box">${esc(err.message)}</div>`;
    }
  }

  container.querySelector('#pg-run').addEventListener('click', runPlayground);

  // Kick off live WASM panels in parallel
  await Promise.all([
    runPsl('*golvà'),
    runDoublet('golova'),
    runLoan(),
    runPlayground(),
  ]);
}
