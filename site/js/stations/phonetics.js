// Station 5: Phonology & Phonetics
// Live G2P -> Broad & Narrow IPA, CCCVCC sonority syllabifier, phonotactic validator,
// deterministic Nonce Word Generator, SVG phoneme & onset/coda cluster frequency charts,
// and honest CCCVCC violation audit on borrowed / complex Slavic stems.

const PHON_PRESETS = [
  { word: 'drug', note: 'final devoicing [k]' },
  { word: 'gorod', note: 'final devoicing [t]' },
  { word: 'podpisatj', note: 'regressive devoicing' },
  { word: 'sbitj', note: 'regressive voicing' },
  { word: 'mjedzza', note: 'additive dzz [d͡ʒ]' },
  { word: 'vidzzu', note: 'iotation dzz [d͡ʒ]' },
  { word: 'svjetcza', note: 'additive tcz [t͡ʃ]' },
  { word: 'zjemljy', note: 'morphophonemic jy' },
  { word: 'vstrjetcza', note: '4-C onset stress test' },
  { word: 'vzgljad', note: '4-C onset stress test' },
];

function renderVerticalBarSvg(entries, title, barColor, esc, fmtNum) {
  const top = entries.slice(0, 22);
  if (!top.length) return '<p class="muted">No data.</p>';
  const maxVal = Math.max(...top.map(([, v]) => v), 1);
  const barW = 30;
  const gap = 8;
  const padL = 48;
  const padT = 26;
  const chartH = 170;
  const padB = 46;
  const width = Math.max(460, padL + top.length * (barW + gap) + 20);
  const height = padT + chartH + padB;

  const bars = top.map(([label, val], i) => {
    const x = padL + i * (barW + gap);
    const h = Math.max(3, Math.round((val / maxVal) * chartH));
    const y = padT + (chartH - h);
    return `
      <g>
        <rect x="${x}" y="${y}" width="${barW}" height="${h}" rx="3" fill="${barColor}" opacity="0.88">
          <title>${esc(label)}: ${esc(fmtNum(val))}</title>
        </rect>
        <text x="${x + barW / 2}" y="${y - 4}" text-anchor="middle" fill="#9aa6be" font-family="monospace" font-size="9">${val >= 1000 ? `${(val / 1000).toFixed(1)}k` : val}</text>
        <text x="${x + barW / 2}" y="${padT + chartH + 16}" text-anchor="middle" fill="#e8ecf4" font-family="monospace" font-size="11">${esc(label)}</text>
      </g>
    `;
  }).join('');

  return `
    <svg viewBox="0 0 ${width} ${height}" width="${width}" height="${height}" role="img" aria-label="${esc(title)}">
      <text x="${padL}" y="15" fill="#e5b96c" font-family="monospace" font-size="11" font-weight="700">${esc(title)}</text>
      <line x1="${padL - 4}" y1="${padT + chartH}" x2="${width - 10}" y2="${padT + chartH}" stroke="#2a3448" stroke-width="1" />
      ${bars}
    </svg>
  `;
}

function renderHorizontalBarsSvg(entries, title, barColor, esc, fmtNum) {
  const top = entries.slice(0, 14);
  if (!top.length) return '<p class="muted">No clusters recorded.</p>';
  const maxVal = Math.max(...top.map(([, v]) => v), 1);
  const rowH = 24;
  const labelW = 86;
  const barMaxW = 290;
  const width = labelW + barMaxW + 76;
  const height = top.length * rowH + 30;

  const rows = top.map(([label, val], i) => {
    const y = 24 + i * rowH;
    const w = Math.max(4, Math.round((val / maxVal) * barMaxW));
    return `
      <g>
        <text x="${labelW - 8}" y="${y + 14}" text-anchor="end" fill="#e8ecf4" font-family="monospace" font-size="11.5">${esc(label || '∅')}</text>
        <rect x="${labelW}" y="${y + 3}" width="${w}" height="14" rx="3" fill="${barColor}" opacity="0.88" />
        <text x="${labelW + w + 7}" y="${y + 14}" fill="#9aa6be" font-family="monospace" font-size="11">${esc(fmtNum(val))}</text>
      </g>
    `;
  }).join('');

  return `
    <svg viewBox="0 0 ${width} ${height}" width="${width}" height="${height}" role="img" aria-label="${esc(title)}">
      <text x="6" y="14" fill="#e5b96c" font-family="monospace" font-size="11" font-weight="700">${esc(title)}</text>
      ${rows}
    </svg>
  `;
}

export async function render(container, ctx) {
  const { esc, fmtNum } = ctx;

  container.innerHTML = `
    <div class="station-header">
      <h1>05 · Phonology &amp; Phonetics</h1>
      <p class="station-subtitle">
        Live grapheme-to-phoneme Broad &amp; Narrow IPA transcription (final devoicing, regressive voicing assimilation,
        additive <span class="mono">dzz</span> [<span class="ipa">d͡ʒ</span>]), <span class="mono">CCCVCC</span> sonority syllabification,
        deterministic nonce-word synthesis, and core-lexicon phoneme census.
      </p>
    </div>

    <div id="phon-embarrassing"></div>

    <!-- 1. Live G2P / IPA / Syllabifier / Validator -->
    <div class="card">
      <h2>Live G2P → IPA, Syllabifier &amp; Phonotactic Validator</h2>
      <div class="pill-row" id="phon-presets">
        ${PHON_PRESETS.map((p) => `<button type="button" class="pill" data-word="${esc(p.word)}" title="${esc(p.note)}">${esc(p.word)}</button>`).join('')}
      </div>
      <div class="form-row">
        <input id="phon-input" class="input mono" style="flex:1;max-width:340px" value="${esc(ctx.param || 'podpisatj')}" placeholder="Enter Ruthenian word…">
        <button id="phon-run" class="btn btn-primary" type="button">Transcribe &amp; Validate</button>
      </div>
      <div id="phon-output"><div class="loading-box">Running G2P in WASM…</div></div>
    </div>

    <!-- 2. Deterministic Nonce Word Generator -->
    <div class="card">
      <h2>Deterministic Phonotactic Nonce-Word Generator</h2>
      <div class="form-row">
        <label class="muted" for="nonce-seed">Seed:</label>
        <input id="nonce-seed" class="input mono" style="width:110px" type="number" value="42">
        <label class="muted" for="nonce-count">Count:</label>
        <input id="nonce-count" class="input mono" style="width:80px" type="number" min="1" max="100" value="18">
        <label class="muted" for="nonce-min">Min syl:</label>
        <input id="nonce-min" class="input mono" style="width:70px" type="number" min="1" max="6" value="2">
        <label class="muted" for="nonce-max">Max syl:</label>
        <input id="nonce-max" class="input mono" style="width:70px" type="number" min="1" max="6" value="3">
        <button id="nonce-run" class="btn btn-primary" type="button">Generate</button>
        <button id="nonce-rand" class="btn btn-secondary" type="button">Random Seed</button>
      </div>
      <div id="nonce-output"><div class="loading-box">Generating nonce words…</div></div>
    </div>

    <!-- 3. Phoneme & Cluster Census Charts -->
    <div class="card">
      <h2>Core-Lexicon Phoneme &amp; Cluster Census</h2>
      <div id="census-stats" class="stat-grid"></div>
      <div class="svg-panel" id="census-phonemes" style="margin-bottom:0.9rem">
        <div class="loading-box">Loading phoneme_census.json…</div>
      </div>
      <div class="split-2">
        <div class="svg-panel" id="census-onsets"></div>
        <div class="svg-panel" id="census-codas"></div>
      </div>
    </div>
  `;

  const phonInput = container.querySelector('#phon-input');
  const phonOutput = container.querySelector('#phon-output');
  const embarrassingEl = container.querySelector('#phon-embarrassing');

  // --- Live Phonotactic Violation Audit ---
  const probeWords = ['vstrjetcza', 'vzgljad', 'vspljesk', 'ekstrakt'];
  Promise.all(probeWords.map((w) => ctx.wasm.call('to_ipa', { word: w }))).then((results) => {
    const failed = results.filter((r) => r.phonotactics && !r.phonotactics.valid);
    const details = failed.map((r) => `<span class="mono"><strong>${esc(r.word)}</strong></span> (${esc((r.phonotactics.issues || []).join('; '))})`).join(' · ');
    embarrassingEl.innerHTML = `
      <div class="embarrassing-callout">
        <div class="callout-kicker">Honest Empirical Audit · Real Stems Violating Literal §2.5 CCCVCC</div>
        <div>
          §2.5 states a maximal <span class="mono">CCCVCC</span> syllable template, yet real Slavic prefix+stem clusters
          and unadapted borrowings exceed 3 onset consonants: live WASM validation flags
          <strong>${failed.length}/${probeWords.length}</strong> classic probes —
          ${details || '<span class="mono">vstrjetcza</span> / <span class="mono">vzgljad</span> (4-consonant onsets)'}.
        </div>
      </div>
    `;
  }).catch(() => {
    embarrassingEl.innerHTML = `
      <div class="embarrassing-callout">
        <div class="callout-kicker">Honest Empirical Audit · CCCVCC Boundary Violations</div>
        <div>Real Slavic and borrowed stems with 4-consonant onsets (e.g. <span class="mono">vstrjetcza</span>, <span class="mono">vzgljad</span>) exceed literal §2.5 <span class="mono">CCCVCC</span>.</div>
      </div>
    `;
  });

  // --- 1. Live G2P ---
  async function runPhon(word) {
    phonInput.value = word;
    try {
      const res = await ctx.wasm.call('to_ipa', { word: word.trim() });
      const ipa = res.ipa || {};
      const ph = res.phonotactics || {};
      const issues = ph.issues || [];
      phonOutput.innerHTML = `
        <div class="stat-grid">
          <div class="stat-box">
            <div class="stat-val ipa" style="font-size:1.25rem">${esc(ipa.broad || '—')}</div>
            <div class="stat-label">Broad Phonemic IPA</div>
          </div>
          <div class="stat-box">
            <div class="stat-val ipa" style="font-size:1.25rem;color:var(--gold)">${esc(ipa.narrow || '—')}</div>
            <div class="stat-label">Narrow Phonetic IPA (allophony)</div>
          </div>
          <div class="stat-box">
            <div class="stat-val" style="font-size:1.15rem">${esc((res.syllables || []).join(' · ') || '—')}</div>
            <div class="stat-label">Orthographic Syllables (${(res.syllables || []).length})</div>
          </div>
          <div class="stat-box">
            <div class="stat-val" style="font-size:1.1rem;color:${ph.valid ? 'var(--teal)' : 'var(--crimson)'}">
              ${ph.valid ? '✓ Valid' : `✗ ${issues.length} Issue${issues.length === 1 ? '' : 's'}`}
            </div>
            <div class="stat-label">§2.5 CCCVCC Validator</div>
          </div>
        </div>
        ${(ipa.syllables_ipa || []).length ? `
          <div class="pill-row">
            <span class="tag">IPA Syllables:</span>
            ${ipa.syllables_ipa.map((s) => `<span class="tag ipa">${esc(s)}</span>`).join('')}
          </div>
        ` : ''}
        ${issues.length ? `
          <div class="error-box" style="margin-bottom:0">
            <strong>Phonotactic violation(s):</strong>
            <ul style="margin:0.35rem 0 0 1.2rem;padding:0">
              ${issues.map((iss) => `<li class="mono">${esc(iss)}</li>`).join('')}
            </ul>
          </div>
        ` : ''}
      `;
    } catch (err) {
      phonOutput.innerHTML = `<div class="error-box">${esc(err.message)}</div>`;
    }
  }

  container.querySelector('#phon-presets').addEventListener('click', (e) => {
    const b = e.target.closest('[data-word]');
    if (b) runPhon(b.dataset.word);
  });
  container.querySelector('#phon-run').addEventListener('click', () => runPhon(phonInput.value));
  phonInput.addEventListener('keydown', (e) => { if (e.key === 'Enter') runPhon(phonInput.value); });

  // --- 2. Nonce Word Generator ---
  const nonceSeed = container.querySelector('#nonce-seed');
  const nonceCount = container.querySelector('#nonce-count');
  const nonceMin = container.querySelector('#nonce-min');
  const nonceMax = container.querySelector('#nonce-max');
  const nonceOutput = container.querySelector('#nonce-output');

  async function runNonce() {
    const seed = Math.max(0, Math.floor(Number(nonceSeed.value) || 0));
    const count = Math.min(200, Math.max(1, Math.floor(Number(nonceCount.value) || 12)));
    const minSyl = Math.min(6, Math.max(1, Math.floor(Number(nonceMin.value) || 2)));
    const maxSyl = Math.min(6, Math.max(minSyl, Math.floor(Number(nonceMax.value) || 3)));
    nonceMax.value = String(maxSyl);

    try {
      const words = await ctx.wasm.call('generate_nonce', {
        seed,
        count,
        min_syllables: minSyl,
        max_syllables: maxSyl,
      });
      nonceOutput.innerHTML = `
        <div class="table-wrap">
          <table class="data-table">
            <thead><tr><th>Nonce Word</th><th>Syllables</th><th>Broad IPA</th><th>Narrow IPA</th><th>Test</th></tr></thead>
            <tbody>
              ${words.map((w) => `
                <tr>
                  <td class="mono" style="color:var(--gold);font-weight:700">${esc(w.word)}</td>
                  <td class="mono">${esc((w.syllables || []).join('·'))}</td>
                  <td class="ipa">${esc(w.ipa_broad)}</td>
                  <td class="ipa muted">${esc(w.ipa_narrow)}</td>
                  <td><button type="button" class="pill" data-inflect="${esc(w.word)}" style="padding:0.12rem 0.5rem">Inflect →</button></td>
                </tr>
              `).join('')}
            </tbody>
          </table>
        </div>
      `;
      nonceOutput.querySelectorAll('[data-inflect]').forEach((btn) => {
        btn.addEventListener('click', () => ctx.navigate('morphology', btn.dataset.inflect));
      });
    } catch (err) {
      nonceOutput.innerHTML = `<div class="error-box">${esc(err.message)}</div>`;
    }
  }

  container.querySelector('#nonce-run').addEventListener('click', runNonce);
  container.querySelector('#nonce-rand').addEventListener('click', () => {
    nonceSeed.value = String(Math.floor(Math.random() * 100000));
    runNonce();
  });

  // --- 3. Phoneme Census Charts ---
  ctx.data.loadStation('phoneme_census').then((stats) => {
    container.querySelector('#census-stats').innerHTML = `
      <div class="stat-box"><div class="stat-val">${esc(fmtNum(stats.word_count))}</div><div class="stat-label">Core Lexicon Words</div></div>
      <div class="stat-box"><div class="stat-val">${esc(fmtNum(stats.total_phonemes))}</div><div class="stat-label">Total Phonemes</div></div>
      <div class="stat-box"><div class="stat-val">${esc(fmtNum(stats.total_syllables))}</div><div class="stat-label">Total Syllables</div></div>
      <div class="stat-box"><div class="stat-val" style="color:var(--teal)">${Number(stats.cv_ratio || 0).toFixed(2)}</div><div class="stat-label">C / V Ratio</div></div>
      <div class="stat-box"><div class="stat-val" style="color:var(--violet)">${Number(stats.mean_syllables_per_word || 0).toFixed(2)}</div><div class="stat-label">Mean Syllables / Word</div></div>
    `;

    const phEntries = Object.entries(stats.phoneme_frequencies || {}).sort((a, b) => b[1] - a[1]);
    const onsetEntries = Object.entries(stats.onset_clusters || {}).filter(([k]) => k.length > 0).sort((a, b) => b[1] - a[1]);
    const codaEntries = Object.entries(stats.coda_clusters || {}).filter(([k]) => k.length > 0).sort((a, b) => b[1] - a[1]);

    container.querySelector('#census-phonemes').innerHTML = renderVerticalBarSvg(
      phEntries,
      'TOP 22 PHONEMES BY FREQUENCY (LAYERS 1–3 CORE)',
      '#4fc3b5',
      esc,
      fmtNum
    );
    container.querySelector('#census-onsets').innerHTML = renderHorizontalBarsSvg(
      onsetEntries,
      'TOP ONSET CLUSTERS',
      '#e5b96c',
      esc,
      fmtNum
    );
    container.querySelector('#census-codas').innerHTML = renderHorizontalBarsSvg(
      codaEntries,
      'TOP CODA CLUSTERS',
      '#9e86f7',
      esc,
      fmtNum
    );
  }).catch((err) => {
    container.querySelector('#census-phonemes').innerHTML = `<div class="error-box">Could not load phoneme_census.json: ${esc(err.message)}</div>`;
  });

  await Promise.all([runPhon(phonInput.value), runNonce()]);
}
