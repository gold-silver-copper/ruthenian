// Station 3: Inflectional Morphology
// Live inflector for ANY noun/adj/verb/pronoun/numeral (including nonce words!),
// §2.1 citation mark toggles (Capital animate, trailing '), Prost Slovo equivalent,
// forward-verified Reverse Morphological Analyzer & Lemmatizer, and syncretism audit.

const CASES = ['Nominative', 'Genitive', 'Ablative', 'Dative', 'Accusative', 'Instrumental', 'Locative', 'Vocative'];
const NUMBERS = ['Singular', 'Dual', 'Plural'];
const PERSONS = ['First', 'Second', 'Third'];
const GENDERS = ['Masculine', 'Feminine', 'Neuter'];

const NOUN_PRESETS = ['dom', 'Drug', 'golova', "sluga'", 'zjemlja', 'nacija', "noczj'", 'okno', 'polje', 'otjec', 'krabok'];
const ADJ_PRESETS = ['dobryj', 'novyj', 'vjelikij', 'svjetlyj', 'sladkij'];
const VERB_PRESETS = ['czitatj', "pisatj'", 'vidjetj', 'govoritj', 'nositj', 'darovatj'];
const ANALYZE_PRESETS = ['druzi', 'otjecze', 'vidzzu', 'nacijy', 'poczitanyj', 'domogo', 'doma', 'zjemljo', 'svjetczi'];

export async function render(container, ctx) {
  const { esc } = ctx;

  container.innerHTML = `
    <div class="station-header">
      <h1>03 · Inflectional Morphology</h1>
      <p class="station-subtitle">
        Complete 8-case × 3-number Ruthenian inflector (restoring <strong>Ablative</strong>, <strong>Vocative</strong>, and <strong>Dual</strong>
        with zero fleeting vowels) plus a forward-verified reverse morphological analyzer &amp; lemmatizer running live in WASM.
      </p>
    </div>

    <div id="morph-embarrassing"></div>

    <!-- 1. Live Inflector -->
    <div class="card">
      <h2>Live Paradigm Generator (Any Stem or Nonce Word)</h2>
      <div class="tabs" id="morph-pos-tabs">
        <button type="button" class="tab tab-active" data-pos="noun">Noun (8×3)</button>
        <button type="button" class="tab" data-pos="adj">Adjective (Long/Short)</button>
        <button type="button" class="tab" data-pos="verb">Verb (6 Classes)</button>
        <button type="button" class="tab" data-pos="pronoun">Pronoun &amp; Clitics</button>
        <button type="button" class="tab" data-pos="numeral">Numeral</button>
      </div>
      <div id="morph-controls"></div>
      <div id="morph-output"><div class="loading-box">Generating paradigm…</div></div>
    </div>

    <!-- 2. Forward-Verified Reverse Morphological Analyzer -->
    <div class="card">
      <h2>Forward-Verified Reverse Analyzer &amp; Lemmatizer</h2>
      <p class="muted" style="font-size:0.86rem">
        Every returned <span class="mono">(lemma, POS, features)</span> reading is re-inflected forward through
        <span class="mono">ruthenian-core</span> to prove it reproduces the exact input surface string.
      </p>
      <div class="pill-row" id="analyze-presets">
        ${ANALYZE_PRESETS.map((w) => `<button type="button" class="pill" data-surface="${esc(w)}">${esc(w)}</button>`).join('')}
      </div>
      <div class="form-row">
        <input id="analyze-input" class="input mono" style="flex:1;max-width:340px" value="druzi" placeholder="Type any inflected Ruthenian form…">
        <button id="analyze-run" class="btn btn-primary" type="button">Analyze Surface Form</button>
      </div>
      <div id="analyze-output"><div class="loading-box">Analyzing…</div></div>
    </div>
  `;

  let activePos = 'noun';
  const controlsEl = container.querySelector('#morph-controls');
  const outputEl = container.querySelector('#morph-output');
  const analyzeInput = container.querySelector('#analyze-input');
  const analyzeOutput = container.querySelector('#analyze-output');
  const embarrassingEl = container.querySelector('#morph-embarrassing');

  // --- Embarrassing callout: live syncretism check on `doma` + `druzi` ---
  Promise.all([
    ctx.wasm.call('analyze_form', { surface: 'doma' }),
    ctx.wasm.call('analyze_form', { surface: 'zjemlji' }),
  ]).then(([domaRes, zjemljiRes]) => {
    const domaNoun = domaRes.filter((r) => r.lemma === 'dom' && r.pos === 'noun');
    const domaLabels = domaNoun.map((r) => `${r.case}.${r.number}`).join(', ');
    embarrassingEl.innerHTML = `
      <div class="embarrassing-callout">
        <div class="callout-kicker">Honest Empirical Audit · Homograph Syncretism</div>
        <div>
          Even with 8 restored cases and a dedicated dual, Ruthenian inflection is still locally syncretic:
          analyzing <span class="mono"><strong>doma</strong></span> live in WASM yields
          <strong>${domaRes.length}</strong> total forward-verified readings across candidate stems (including
          <strong>${domaNoun.length}</strong> readings on <span class="mono">dom</span> alone: <span class="mono">${esc(domaLabels || 'Abl.Sg / Nom·Acc·Voc.Du')}</span>),
          and <span class="mono"><strong>zjemlji</strong></span> yields <strong>${zjemljiRes.length}</strong> forward-verified readings.
        </div>
      </div>
    `;
  }).catch(() => {
    embarrassingEl.innerHTML = `
      <div class="embarrassing-callout">
        <div class="callout-kicker">Honest Empirical Audit · Homograph Syncretism</div>
        <div>Ambiguous surface forms such as <span class="mono">doma</span> collapse Ablative Singular and Nom/Acc/Voc Dual into one string.</div>
      </div>
    `;
  });

  function applyCitationMarks(base, animate, marked) {
    let w = base.trim().replace(/'$/, '');
    if (!w) return '';
    w = animate ? (w[0].toUpperCase() + w.slice(1)) : (w[0].toLowerCase() + w.slice(1));
    if (marked) w += "'";
    return w;
  }

  function renderControls() {
    if (activePos === 'noun') {
      const initialWord = ctx.param || 'dom';
      const initAnim = /^[A-Z]/.test(initialWord);
      const initMark = initialWord.endsWith("'");
      controlsEl.innerHTML = `
        <div class="pill-row" id="noun-presets">
          ${NOUN_PRESETS.map((w) => `<button type="button" class="pill" data-val="${esc(w)}">${esc(w)}</button>`).join('')}
        </div>
        <div class="form-row">
          <input id="m-noun-input" class="input mono" value="${esc(initialWord)}" placeholder="Noun citation form…">
          <label class="toggle-label"><input type="checkbox" id="m-noun-anim" ${initAnim ? 'checked' : ''}> Capital (Animate §2.1)</label>
          <label class="toggle-label"><input type="checkbox" id="m-noun-mark" ${initMark ? 'checked' : ''}> Trailing ' (Marked class)</label>
          <button id="m-run" class="btn btn-primary" type="button">Inflect Noun</button>
        </div>
      `;
      const inp = controlsEl.querySelector('#m-noun-input');
      const chkAnim = controlsEl.querySelector('#m-noun-anim');
      const chkMark = controlsEl.querySelector('#m-noun-mark');

      const syncAndRun = () => {
        inp.value = applyCitationMarks(inp.value, chkAnim.checked, chkMark.checked);
        runInflector();
      };
      chkAnim.addEventListener('change', syncAndRun);
      chkMark.addEventListener('change', syncAndRun);
      inp.addEventListener('input', () => {
        chkAnim.checked = /^[A-Z]/.test(inp.value.trim());
        chkMark.checked = inp.value.trim().endsWith("'");
      });
      inp.addEventListener('keydown', (e) => { if (e.key === 'Enter') runInflector(); });
      controlsEl.querySelector('#m-run').addEventListener('click', runInflector);
      controlsEl.querySelector('#noun-presets').addEventListener('click', (e) => {
        const b = e.target.closest('[data-val]');
        if (!b) return;
        inp.value = b.dataset.val;
        chkAnim.checked = /^[A-Z]/.test(inp.value);
        chkMark.checked = inp.value.endsWith("'");
        runInflector();
      });
    } else if (activePos === 'adj') {
      controlsEl.innerHTML = `
        <div class="pill-row" id="adj-presets">
          ${ADJ_PRESETS.map((w) => `<button type="button" class="pill" data-val="${esc(w)}">${esc(w)}</button>`).join('')}
        </div>
        <div class="form-row">
          <input id="m-adj-input" class="input mono" value="dobryj" placeholder="Adjective lemma or stem…">
          <select id="m-adj-anim" class="select">
            <option value="Inanimate">Inanimate</option>
            <option value="Animate">Animate</option>
          </select>
          <select id="m-adj-style" class="select">
            <option value="long">Long (Attributive)</option>
            <option value="short">Short (Predicate)</option>
          </select>
          <button id="m-run" class="btn btn-primary" type="button">Inflect Adjective</button>
        </div>
      `;
      const inp = controlsEl.querySelector('#m-adj-input');
      controlsEl.querySelector('#m-run').addEventListener('click', runInflector);
      controlsEl.querySelector('#m-adj-anim').addEventListener('change', runInflector);
      controlsEl.querySelector('#m-adj-style').addEventListener('change', runInflector);
      inp.addEventListener('keydown', (e) => { if (e.key === 'Enter') runInflector(); });
      controlsEl.querySelector('#adj-presets').addEventListener('click', (e) => {
        const b = e.target.closest('[data-val]');
        if (!b) return;
        inp.value = b.dataset.val;
        runInflector();
      });
    } else if (activePos === 'verb') {
      controlsEl.innerHTML = `
        <div class="pill-row" id="verb-presets">
          ${VERB_PRESETS.map((w) => `<button type="button" class="pill" data-val="${esc(w)}">${esc(w)}</button>`).join('')}
        </div>
        <div class="form-row">
          <input id="m-verb-input" class="input mono" value="czitatj" placeholder="Verb infinitive (-tj)…">
          <label class="toggle-label"><input type="checkbox" id="m-verb-mark"> Trailing ' (Class 6 -atj')</label>
          <button id="m-run" class="btn btn-primary" type="button">Conjugate Verb</button>
        </div>
      `;
      const inp = controlsEl.querySelector('#m-verb-input');
      const chk = controlsEl.querySelector('#m-verb-mark');
      chk.addEventListener('change', () => {
        const clean = inp.value.trim().replace(/'$/, '');
        inp.value = chk.checked ? `${clean}'` : clean;
        runInflector();
      });
      inp.addEventListener('keydown', (e) => { if (e.key === 'Enter') runInflector(); });
      controlsEl.querySelector('#m-run').addEventListener('click', runInflector);
      controlsEl.querySelector('#verb-presets').addEventListener('click', (e) => {
        const b = e.target.closest('[data-val]');
        if (!b) return;
        inp.value = b.dataset.val;
        chk.checked = inp.value.endsWith("'");
        runInflector();
      });
    } else if (activePos === 'pronoun') {
      controlsEl.innerHTML = `
        <div class="form-row">
          <select id="m-pron-kind" class="select">
            <option value="personal">Personal (full)</option>
            <option value="clitic">Personal (clitic)</option>
            <option value="reflexive">Reflexive (full)</option>
            <option value="clitic_reflexive">Reflexive (clitic)</option>
            <option value="this">Demonstrative: this</option>
            <option value="that">Demonstrative: that</option>
            <option value="who">Interrogative: who</option>
            <option value="what">Interrogative: what</option>
            <option value="relative">Relative</option>
          </select>
          <select id="m-pron-person" class="select">
            <option value="1">1st Person</option>
            <option value="2">2nd Person</option>
            <option value="3" selected>3rd Person</option>
          </select>
          <select id="m-pron-number" class="select">
            <option value="sg">Singular</option>
            <option value="du">Dual ★</option>
            <option value="pl">Plural</option>
          </select>
          <select id="m-pron-gender" class="select">
            <option value="m">Masculine</option>
            <option value="f">Feminine</option>
            <option value="n">Neuter</option>
          </select>
          <button id="m-run" class="btn btn-primary" type="button">Decline Pronoun</button>
        </div>
      `;
      controlsEl.querySelectorAll('select').forEach((s) => s.addEventListener('change', runInflector));
      controlsEl.querySelector('#m-run').addEventListener('click', runInflector);
    } else if (activePos === 'numeral') {
      controlsEl.innerHTML = `
        <div class="pill-row" id="num-presets">
          ${[1, 2, 3, 4, 5, 12, 21, 100, 1000].map((n) => `<button type="button" class="pill" data-val="${n}">${n}</button>`).join('')}
        </div>
        <div class="form-row">
          <input id="m-num-input" class="input mono" type="number" min="0" max="999999999" value="2">
          <button id="m-run" class="btn btn-primary" type="button">Decline Numeral</button>
        </div>
      `;
      const inp = controlsEl.querySelector('#m-num-input');
      controlsEl.querySelector('#m-run').addEventListener('click', runInflector);
      inp.addEventListener('keydown', (e) => { if (e.key === 'Enter') runInflector(); });
      controlsEl.querySelector('#num-presets').addEventListener('click', (e) => {
        const b = e.target.closest('[data-val]');
        if (!b) return;
        inp.value = b.dataset.val;
        runInflector();
      });
    }
  }

  async function runInflector() {
    try {
      if (activePos === 'noun') {
        const lemma = controlsEl.querySelector('#m-noun-input').value.trim();
        const data = await ctx.wasm.call('inflect_noun', { lemma });
        const cells = new Map();
        for (const c of data.paradigm || []) cells.set(`${c.case}|${c.number}`, c.form);
        outputEl.innerHTML = `
          <div class="stat-grid">
            <div class="stat-box"><div class="stat-val" style="font-size:1.1rem">${esc(data.gender)}</div><div class="stat-label">Gender</div></div>
            <div class="stat-box"><div class="stat-val" style="font-size:1.1rem">${esc(data.animacy)}</div><div class="stat-label">Animacy</div></div>
            <div class="stat-box"><div class="stat-val" style="font-size:1.1rem">Decl ${esc(data.declension)}</div><div class="stat-label">Declension</div></div>
            <div class="stat-box"><div class="stat-val" style="font-size:1.1rem;color:var(--teal)">${esc(data.prost)}</div><div class="stat-label">Prost Slovo</div></div>
          </div>
          <div class="table-wrap">
            <table class="data-table">
              <thead><tr><th>Case</th><th>Singular</th><th>Dual ★</th><th>Plural</th></tr></thead>
              <tbody>
                ${CASES.map((c) => {
                  const hl = c === 'Ablative' || c === 'Vocative';
                  return `
                    <tr class="${hl ? 'row-highlight' : ''}">
                      <td><strong>${esc(c)}</strong>${hl ? ' <span class="tag">restored</span>' : ''}</td>
                      <td class="mono">${esc(cells.get(`${c}|Singular`) || '—')}</td>
                      <td class="mono" style="color:var(--gold);font-weight:600">${esc(cells.get(`${c}|Dual`) || '—')}</td>
                      <td class="mono">${esc(cells.get(`${c}|Plural`) || '—')}</td>
                    </tr>
                  `;
                }).join('')}
              </tbody>
            </table>
          </div>
        `;
      } else if (activePos === 'adj') {
        const lemma = controlsEl.querySelector('#m-adj-input').value.trim();
        const anim = controlsEl.querySelector('#m-adj-anim').value;
        const style = controlsEl.querySelector('#m-adj-style').value;
        const data = await ctx.wasm.call('inflect_adj', { lemma });
        const list = (style === 'short' ? data.short : data.long) || [];
        const map = new Map();
        for (const c of list) {
          if (c.animacy === anim) map.set(`${c.case}|${c.number}|${c.gender}`, c.form);
        }
        outputEl.innerHTML = `
          <div class="pill-row">
            <span class="tag">Stem: <span class="mono">${esc(data.stem)}</span></span>
            <span class="tag">Comparative: <span class="mono">${esc(data.comparative)}</span></span>
            <span class="tag">Superlative: <span class="mono">${esc(data.superlative)}</span></span>
            <span class="tag">Prost: <span class="mono">${esc(data.prost)}</span></span>
          </div>
          <div class="table-wrap">
            <table class="data-table">
              <thead>
                <tr>
                  <th>Case</th>
                  <th>Sg.M</th><th>Sg.F</th><th>Sg.N</th>
                  <th>Du.M ★</th><th>Du.F ★</th><th>Du.N ★</th>
                  <th>Pl.M</th><th>Pl.F</th><th>Pl.N</th>
                </tr>
              </thead>
              <tbody>
                ${CASES.map((c) => `
                  <tr class="${c === 'Ablative' || c === 'Vocative' ? 'row-highlight' : ''}">
                    <td><strong>${esc(c)}</strong></td>
                    ${NUMBERS.flatMap((n) => GENDERS.map((g) => `
                      <td class="mono" ${n === 'Dual' ? 'style="color:var(--gold)"' : ''}>${esc(map.get(`${c}|${n}|${g}`) || '—')}</td>
                    `)).join('')}
                  </tr>
                `).join('')}
              </tbody>
            </table>
          </div>
        `;
      } else if (activePos === 'verb') {
        const lemma = controlsEl.querySelector('#m-verb-input').value.trim();
        const data = await ctx.wasm.call('inflect_verb', { lemma });
        const np = new Map();
        for (const c of data.non_past || []) np.set(`${c.person}|${c.number}`, c.form);
        const imp = new Map();
        for (const c of data.imperative || []) imp.set(`${c.person}|${c.number}`, c.form);
        const lp = new Map();
        for (const c of data.l_participle || []) lp.set(`${c.gender}|${c.number}`, c.form);
        const p = data.participles || {};
        const ex = data.examples || {};

        outputEl.innerHTML = `
          <div class="stat-grid">
            <div class="stat-box"><div class="stat-val" style="font-size:1.05rem">${esc(data.infinitive)}</div><div class="stat-label">Infinitive</div></div>
            <div class="stat-box"><div class="stat-val" style="font-size:1.05rem;color:var(--teal)">${esc(data.prost)}</div><div class="stat-label">Prost Slovo</div></div>
            <div class="stat-box"><div class="stat-val" style="font-size:1.05rem">${esc(ex.perfect)}</div><div class="stat-label">Perfect</div></div>
            <div class="stat-box"><div class="stat-val" style="font-size:1.05rem">${esc(ex.future)}</div><div class="stat-label">Future</div></div>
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
          <div class="split-2" style="margin-top:0.7rem">
            <div class="table-wrap">
              <table class="data-table">
                <thead><tr><th>L-Participle</th><th>Singular</th><th>Dual ★</th><th>Plural</th></tr></thead>
                <tbody>
                  ${GENDERS.map((g) => `
                    <tr>
                      <td><strong>${esc(g)}</strong></td>
                      <td class="mono">${esc(lp.get(`${g}|Singular`) || '—')}</td>
                      <td class="mono" style="color:var(--gold)">${esc(lp.get(`${g}|Dual`) || '—')}</td>
                      <td class="mono">${esc(lp.get(`${g}|Plural`) || '—')}</td>
                    </tr>
                  `).join('')}
                </tbody>
              </table>
            </div>
            <div class="table-wrap">
              <table class="data-table">
                <thead><tr><th>Participle / Compound</th><th>Form</th></tr></thead>
                <tbody>
                  <tr><td>Present Active</td><td class="mono">${esc(p.present_active)}</td></tr>
                  <tr><td>Past Active</td><td class="mono">${esc(p.past_active)}</td></tr>
                  <tr><td>Present Passive</td><td class="mono">${esc(p.present_passive)}</td></tr>
                  <tr><td>Past Passive</td><td class="mono">${esc(p.past_passive)}</td></tr>
                  <tr><td>Present / Past Gerund</td><td class="mono">${esc(p.present_gerund)} / ${esc(p.past_gerund)}</td></tr>
                  <tr><td>Pluperfect / Conditional</td><td class="mono">${esc(ex.pluperfect)} · ${esc(ex.conditional)}</td></tr>
                </tbody>
              </table>
            </div>
          </div>
        `;
      } else if (activePos === 'pronoun') {
        const payload = {
          kind: controlsEl.querySelector('#m-pron-kind').value,
          person: controlsEl.querySelector('#m-pron-person').value,
          number: controlsEl.querySelector('#m-pron-number').value,
          gender: controlsEl.querySelector('#m-pron-gender').value,
        };
        const data = await ctx.wasm.call('inflect_pronoun', payload);
        const rows = data.paradigm || [];
        const hasAnim = rows.some((r) => r.animacy);
        outputEl.innerHTML = `
          <div class="pill-row">
            <span class="badge badge-layer1">${esc(data.kind)}</span>
            <span class="tag">${esc(data.person)} · ${esc(data.number)} · ${esc(data.gender)}</span>
          </div>
          <div class="table-wrap">
            <table class="data-table">
              <thead><tr><th>Case</th>${hasAnim ? '<th>Animacy</th>' : ''}<th>Form</th></tr></thead>
              <tbody>
                ${rows.map((r) => `
                  <tr class="${r.case === 'Ablative' || r.case === 'Vocative' ? 'row-highlight' : ''}">
                    <td><strong>${esc(r.case)}</strong></td>
                    ${hasAnim ? `<td class="muted">${esc(r.animacy || '')}</td>` : ''}
                    <td class="mono" style="color:var(--gold)">${esc(r.form)}</td>
                  </tr>
                `).join('')}
              </tbody>
            </table>
          </div>
        `;
      } else if (activePos === 'numeral') {
        const value = Math.max(0, Math.floor(Number(controlsEl.querySelector('#m-num-input').value) || 0));
        const data = await ctx.wasm.call('inflect_numeral', { value });
        const map = new Map();
        for (const c of data.paradigm || []) {
          map.set(`${c.case}|${c.gender}|${c.animacy}`, c.form);
        }
        outputEl.innerHTML = `
          <div class="stat-grid">
            <div class="stat-box"><div class="stat-val" style="font-size:1.15rem">${esc(data.cardinal)}</div><div class="stat-label">Cardinal (Nom.M)</div></div>
            <div class="stat-box"><div class="stat-val" style="font-size:1.15rem;color:var(--teal)">${esc(data.ordinal)}</div><div class="stat-label">Ordinal</div></div>
          </div>
          <div class="table-wrap">
            <table class="data-table">
              <thead><tr><th>Case</th><th>Masc (Inan)</th><th>Masc (Anim)</th><th>Fem (Inan)</th><th>Neut (Inan)</th></tr></thead>
              <tbody>
                ${CASES.map((c) => `
                  <tr class="${c === 'Ablative' || c === 'Vocative' ? 'row-highlight' : ''}">
                    <td><strong>${esc(c)}</strong></td>
                    <td class="mono">${esc(map.get(`${c}|Masculine|Inanimate`) || '—')}</td>
                    <td class="mono">${esc(map.get(`${c}|Masculine|Animate`) || '—')}</td>
                    <td class="mono">${esc(map.get(`${c}|Feminine|Inanimate`) || '—')}</td>
                    <td class="mono">${esc(map.get(`${c}|Neuter|Inanimate`) || '—')}</td>
                  </tr>
                `).join('')}
              </tbody>
            </table>
          </div>
        `;
      }
    } catch (err) {
      outputEl.innerHTML = `<div class="error-box">${esc(err.message)}</div>`;
    }
  }

  async function runAnalyze(surface) {
    analyzeInput.value = surface;
    try {
      const readings = await ctx.wasm.call('analyze_form', { surface: surface.trim() });
      if (!readings.length) {
        analyzeOutput.innerHTML = `<div class="muted" style="padding:0.7rem">No forward-verified analyses found for <span class="mono">${esc(surface)}</span>.</div>`;
        return;
      }
      analyzeOutput.innerHTML = `
        <div class="pill-row">
          <span class="badge badge-layer1">${readings.length} forward-verified reading${readings.length === 1 ? '' : 's'}</span>
          <span class="tag">Every cell verified by ruthenian-core replay</span>
        </div>
        <div class="table-wrap">
          <table class="data-table">
            <thead>
              <tr><th>Lemma</th><th>POS</th><th>Form Class</th><th>Case</th><th>Number</th><th>Gender</th><th>Animacy</th><th>Person</th></tr>
            </thead>
            <tbody>
              ${readings.map((r) => `
                <tr>
                  <td class="mono"><a href="#/lexicography/${encodeURIComponent(r.lemma)}"><strong>${esc(r.lemma)}</strong></a></td>
                  <td><span class="tag">${esc(r.pos)}</span></td>
                  <td class="mono muted">${esc(r.form)}</td>
                  <td class="mono">${esc(r.case || '—')}</td>
                  <td class="mono" ${r.number === 'Dual' ? 'style="color:var(--gold)"' : ''}>${esc(r.number || '—')}</td>
                  <td class="mono">${esc(r.gender || '—')}</td>
                  <td class="mono">${esc(r.animacy || '—')}</td>
                  <td class="mono">${esc(r.person || (r.value !== null && r.value !== undefined ? `#${r.value}` : '—'))}</td>
                </tr>
              `).join('')}
            </tbody>
          </table>
        </div>
      `;
    } catch (err) {
      analyzeOutput.innerHTML = `<div class="error-box">${esc(err.message)}</div>`;
    }
  }

  container.querySelector('#morph-pos-tabs').addEventListener('click', (e) => {
    const btn = e.target.closest('[data-pos]');
    if (!btn) return;
    activePos = btn.dataset.pos;
    for (const t of container.querySelectorAll('#morph-pos-tabs .tab')) {
      t.classList.toggle('tab-active', t.dataset.pos === activePos);
    }
    renderControls();
    runInflector();
  });

  container.querySelector('#analyze-presets').addEventListener('click', (e) => {
    const b = e.target.closest('[data-surface]');
    if (b) runAnalyze(b.dataset.surface);
  });
  container.querySelector('#analyze-run').addEventListener('click', () => runAnalyze(analyzeInput.value));
  analyzeInput.addEventListener('keydown', (e) => { if (e.key === 'Enter') runAnalyze(analyzeInput.value); });

  renderControls();
  await Promise.all([runInflector(), runAnalyze('druzi')]);
}
