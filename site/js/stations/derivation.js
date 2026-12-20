// Station 4: Derivational Morphology
// Interactive SVG Word-Family DAG from word_families.json,
// live §8 Possible-but-Unattested Word Generator, live §8.6 Compound Builder (Rule 2a seam),
// and honest audit of productive-yet-unattested §8 candidates.

const GEN_PRESETS = [
  { root: 'czitatj', pos: 'verb' },
  { root: 'pisatj', pos: 'verb' },
  { root: 'dobryj', pos: 'adjective' },
  { root: 'gorod', pos: 'noun' },
  { root: 'dom', pos: 'noun' },
  { root: 'voda', pos: 'noun' },
  { root: 'drug', pos: 'noun' },
];

const COMPOUND_PRESETS = [
  { left: 'voda', right: 'provod', note: 'hard stem → -o-' },
  { left: 'zjemlja', right: 'opisanije', note: 'soft stem → -je-' },
  { left: 'svjet', right: 'nos', note: 'hard stem → -o-' },
  { left: 'kniga', right: 'ljub', note: 'hard stem → -o-' },
  { left: 'dusza', right: 'gub', note: 'hushing stem → -e- (Rule 2a)' },
  { left: 'morje', right: 'hod', note: 'soft stem → -je-' },
];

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
      <text x="${rootX + 12}" y="${rootY + 41}" fill="#9aa6be" font-family="monospace" font-size="11">${esc(family.root_pos)}${family.psl_etymon ? ` · ${esc(family.psl_etymon)}` : ''}</text>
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
        <text x="${midX + 202}" y="${y + 18}" text-anchor="end" fill="#9aa6be" font-family="monospace" font-size="10">${esc(item.pos)}</text>
        <title>${esc(item.derived)} (${esc(item.pos)}): ${esc(item.gloss || shortGloss)}</title>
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
        <text x="${rightX + 248}" y="${y + 18}" text-anchor="end" fill="#9aa6be" font-family="monospace" font-size="10">${esc(item.gloss)}</text>
        <title>§8 rule ${esc(item.rule)}: ${esc(item.word)} (${esc(item.pos)}) — ${esc(item.gloss)}</title>
      </g>
    `;
  });

  const headers = `
    <text x="${rootX}" y="18" fill="#e5b96c" font-family="monospace" font-size="11" font-weight="700">ROOT</text>
    <text x="${midX}" y="18" fill="#4fc3b5" font-family="monospace" font-size="11" font-weight="700">ATTESTED IN SLOVNIK (${family.attested_derived?.length || 0})</text>
    <text x="${rightX}" y="18" fill="#9e86f7" font-family="monospace" font-size="11" font-weight="700">§8 PRODUCTIVE SAMPLE (${family.productive_section8_sample?.length || 0})</text>
  `;

  return `<svg viewBox="0 0 ${width} ${height}" width="${width}" height="${height}" role="img" aria-label="Word family DAG for ${esc(family.root)}">${headers}${edges}${nodes}</svg>`;
}

export async function render(container, ctx) {
  const { esc, fmtNum, fmtPct } = ctx;

  container.innerHTML = `
    <div class="station-header">
      <h1>04 · Derivational Morphology</h1>
      <p class="station-subtitle">
        Attested Ruthenian word-family DAGs, §8 productive affixation engine (generating possible-but-unattested Slavic coinages),
        and §8.6 compound builder with automatic Rule 2a linking-vowel selection (<span class="mono">-o- / -je- / -e-</span>).
      </p>
    </div>

    <div id="deriv-embarrassing"></div>

    <!-- 1. Interactive Word-Family DAG -->
    <div class="card">
      <h2>Attested Word-Family DAG Explorer</h2>
      <div class="form-row">
        <label class="muted" for="wf-select">Select root family:</label>
        <select id="wf-select" class="select" style="min-width:260px"></select>
        <span class="muted" style="font-size:0.82rem">Click any node in the graph to open its Slovnik entry.</span>
      </div>
      <div class="svg-panel" id="wf-svg-panel">
        <div class="loading-box">Loading word_families.json…</div>
      </div>
      <div id="wf-detail" style="margin-top:0.8rem"></div>
    </div>

    <!-- 2. Live §8 Generator + §8.6 Compound Builder -->
    <div class="split-2">
      <div class="card">
        <h2>§8 Possible-but-Unattested Word Generator</h2>
        <div class="pill-row" id="gen-presets">
          ${GEN_PRESETS.map((p, i) => `<button type="button" class="pill" data-gen-idx="${i}">${esc(p.root)} (${esc(p.pos)})</button>`).join('')}
        </div>
        <div class="form-row">
          <input id="gen-root" class="input mono" value="czitatj" placeholder="Root / citation form…">
          <select id="gen-pos" class="select">
            <option value="verb">verb</option>
            <option value="noun">noun</option>
            <option value="adjective">adjective</option>
          </select>
          <button id="gen-run" class="btn btn-primary" type="button">Generate §8 Family</button>
        </div>
        <div id="gen-output"><div class="loading-box">Generating…</div></div>
      </div>

      <div class="card">
        <h2>§8.6 Compound Builder (Rule 2a Seam)</h2>
        <div class="pill-row" id="cmp-presets">
          ${COMPOUND_PRESETS.map((p, i) => `<button type="button" class="pill" data-cmp-idx="${i}">${esc(p.left)} + ${esc(p.right)}</button>`).join('')}
        </div>
        <div class="form-row">
          <input id="cmp-left" class="input mono" value="voda" placeholder="Left stem">
          <span class="mono" style="color:var(--gold)">+</span>
          <input id="cmp-right" class="input mono" value="provod" placeholder="Right stem">
          <button id="cmp-run" class="btn btn-primary" type="button">Compound</button>
        </div>
        <div id="cmp-output"><div class="loading-box">Building compound…</div></div>
      </div>
    </div>
  `;

  const wfSelect = container.querySelector('#wf-select');
  const wfSvgPanel = container.querySelector('#wf-svg-panel');
  const wfDetail = container.querySelector('#wf-detail');
  const embarrassingEl = container.querySelector('#deriv-embarrassing');

  // --- 1. Load word_families.json ---
  ctx.data.loadStation('word_families').then((families) => {
    if (!Array.isArray(families) || !families.length) {
      wfSvgPanel.innerHTML = `<div class="muted">No word families found in dataset.</div>`;
      return;
    }

    // Compute productive-yet-unattested rate across top families
    let totalProd = 0;
    let unattestedProd = 0;
    for (const fam of families) {
      const attSet = new Set((fam.attested_derived || []).map((a) => (a.derived || '').toLowerCase()));
      attSet.add((fam.root || '').toLowerCase());
      for (const p of fam.productive_section8_sample || []) {
        totalProd += 1;
        if (!attSet.has((p.word || '').toLowerCase())) {
          unattestedProd += 1;
        }
      }
    }

    embarrassingEl.innerHTML = `
      <div class="embarrassing-callout">
        <div class="callout-kicker">Honest Empirical Audit · Productive-Yet-Unattested §8 Overgeneration</div>
        <div>
          Across the top <strong>${esc(fmtNum(families.length))}</strong> compiled word families,
          <strong>${esc(fmtNum(unattestedProd))}</strong> of <strong>${esc(fmtNum(totalProd))}</strong> sampled §8 productive derivatives
          (<strong>${esc(totalProd ? fmtPct(unattestedProd / totalProd) : '—')}</strong>) are morphologically well-formed coinages
          that are <em>unattested</em> in the Russian/Slavic Wiktionary family list — demonstrating the classic morphological blocking gap
          between competence (regular affixation) and lexical convention.
        </div>
      </div>
    `;

    wfSelect.innerHTML = families.map((f, idx) => `
      <option value="${idx}">${esc(f.root)} (${esc(f.root_pos)}) — ${esc(f.attested_derived?.length || 0)} attested · ${esc((f.root_gloss || '').slice(0, 42))}</option>
    `).join('');

    function renderSelectedFamily(idx) {
      const fam = families[idx] || families[0];
      wfSvgPanel.innerHTML = renderWordFamilyDagSvg(fam, esc);
      wfSvgPanel.querySelectorAll('.dag-node').forEach((node) => {
        node.addEventListener('click', () => {
          const w = node.getAttribute('data-word');
          if (w) ctx.openEntry(w);
        });
      });

      wfDetail.innerHTML = `
        <div class="pill-row">
          <span class="badge badge-layer1">Root: ${esc(fam.root)}</span>
          ${fam.psl_etymon ? `<span class="tag">PSl ${esc(fam.psl_etymon)}</span>` : ''}
          <span class="tag">${esc(fam.root_gloss || 'no gloss')}</span>
        </div>
        <div class="table-wrap">
          <table class="data-table">
            <thead><tr><th>Attested Descendant</th><th>POS</th><th>Layer</th><th>Gloss</th></tr></thead>
            <tbody>
              ${(fam.attested_derived || []).slice(0, 20).map((d) => `
                <tr>
                  <td class="mono"><a href="#/lexicography/${encodeURIComponent(d.derived)}"><strong>${esc(d.derived)}</strong></a></td>
                  <td><span class="tag">${esc(d.pos)}</span></td>
                  <td class="mono muted">${esc(d.layer)}</td>
                  <td>${esc(d.gloss || '—')}</td>
                </tr>
              `).join('')}
            </tbody>
          </table>
        </div>
      `;
    }

    wfSelect.addEventListener('change', () => renderSelectedFamily(Number(wfSelect.value)));
    renderSelectedFamily(0);
  }).catch((err) => {
    wfSvgPanel.innerHTML = `<div class="error-box">Could not load word_families.json: ${esc(err.message)}</div>`;
  });

  // --- 2a. Live §8 Generator ---
  const genRoot = container.querySelector('#gen-root');
  const genPos = container.querySelector('#gen-pos');
  const genOutput = container.querySelector('#gen-output');

  async function runGen() {
    const root = genRoot.value.trim();
    const pos = genPos.value;
    try {
      const list = await ctx.wasm.call('generate_word_family', { root, pos });
      genOutput.innerHTML = `
        <div class="pill-row">
          <span class="badge badge-layer2">${esc(list.length)} §8 derivations generated</span>
          <span class="tag">Step 1 + Step 2 chains</span>
        </div>
        <div class="table-wrap" style="max-height:380px;overflow-y:auto">
          <table class="data-table">
            <thead><tr><th>Derived Word</th><th>POS</th><th>Rule</th><th>Step</th><th>Affix Semantics</th></tr></thead>
            <tbody>
              ${list.map((d) => `
                <tr>
                  <td class="mono"><a href="#/lexicography/${encodeURIComponent(d.word)}"><strong>${esc(d.word)}</strong></a></td>
                  <td><span class="tag">${esc(d.pos)}</span></td>
                  <td class="mono" style="color:var(--gold)">${esc(d.rule)}</td>
                  <td class="mono muted">${esc(d.step)}</td>
                  <td class="muted">${esc(d.gloss)}</td>
                </tr>
              `).join('')}
            </tbody>
          </table>
        </div>
      `;
    } catch (err) {
      genOutput.innerHTML = `<div class="error-box">${esc(err.message)}</div>`;
    }
  }

  container.querySelector('#gen-presets').addEventListener('click', (e) => {
    const b = e.target.closest('[data-gen-idx]');
    if (!b) return;
    const p = GEN_PRESETS[Number(b.dataset.genIdx)];
    genRoot.value = p.root;
    genPos.value = p.pos;
    runGen();
  });
  container.querySelector('#gen-run').addEventListener('click', runGen);
  genRoot.addEventListener('keydown', (e) => { if (e.key === 'Enter') runGen(); });

  // --- 2b. Live §8.6 Compound Builder ---
  const cmpLeft = container.querySelector('#cmp-left');
  const cmpRight = container.querySelector('#cmp-right');
  const cmpOutput = container.querySelector('#cmp-output');

  async function runCompound() {
    const left = cmpLeft.value.trim();
    const right = cmpRight.value.trim();
    try {
      const res = await ctx.wasm.call('compound', { left, right });
      const w = res.word || '';
      const ipa = res.ipa || {};
      const ph = res.phonotactics || {};
      // Identify linking seam cleanly
      let seam = '-o-';
      if (w.includes(`je${right}`) || w.includes(`je${right.toLowerCase()}`)) seam = '-je- (soft stem)';
      else if (w.includes(`e${right}`) || w.includes(`e${right.toLowerCase()}`)) seam = '-e- (hushing Rule 2a)';

      cmpOutput.innerHTML = `
        <div class="stat-grid">
          <div class="stat-box">
            <div class="stat-val" style="font-size:1.25rem;color:var(--gold)">${esc(w)}</div>
            <div class="stat-label">Compound Output</div>
          </div>
          <div class="stat-box">
            <div class="stat-val" style="font-size:1rem;color:var(--teal)">${esc(seam)}</div>
            <div class="stat-label">Linking Vowel Seam</div>
          </div>
        </div>
        <div class="pill-row">
          <span class="tag">Broad IPA: <span class="ipa">${esc(ipa.broad || '—')}</span></span>
          <span class="tag">Narrow IPA: <span class="ipa">${esc(ipa.narrow || '—')}</span></span>
          <span class="tag">Syllables: <span class="mono">${esc((res.syllables || []).join('·'))}</span></span>
          <span class="badge ${ph.valid ? 'badge-layer1' : 'badge-layer5'}">${ph.valid ? 'CCCVCC Valid' : 'Phonotactic Issue'}</span>
        </div>
        <div style="margin-top:0.5rem">
          <button type="button" class="btn btn-secondary" id="cmp-inflect-btn">Inflect "${esc(w)}" in Morphology →</button>
        </div>
      `;
      cmpOutput.querySelector('#cmp-inflect-btn')?.addEventListener('click', () => ctx.navigate('morphology', w));
    } catch (err) {
      cmpOutput.innerHTML = `<div class="error-box">${esc(err.message)}</div>`;
    }
  }

  container.querySelector('#cmp-presets').addEventListener('click', (e) => {
    const b = e.target.closest('[data-cmp-idx]');
    if (!b) return;
    const p = COMPOUND_PRESETS[Number(b.dataset.cmpIdx)];
    cmpLeft.value = p.left;
    cmpRight.value = p.right;
    runCompound();
  });
  container.querySelector('#cmp-run').addEventListener('click', runCompound);
  cmpRight.addEventListener('keydown', (e) => { if (e.key === 'Enter') runCompound(); });

  await Promise.all([runGen(), runCompound()]);
}
