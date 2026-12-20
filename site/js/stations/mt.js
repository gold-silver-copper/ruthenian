// Station 7: Rule-Based MT & Parallel Bible Corpus
// Live RU/UK -> Ruthenian morphosyntactic transducer (`mt_transduce`) with color-coded
// per-token rule attribution, 5-column Parallel Bible Reader (Genesis 1, Psalm 23,
// Matthew 6, John 1), full 110k-line Bible corpus stats, and honest fallback-token audit.

const MT_PRESETS = [
  { lang: 'ru', text: 'из дома', label: 'RU: из дома (Ablative)' },
  { lang: 'ru', text: 'к руке', label: 'RU: к руке (2nd pal.)' },
  { lang: 'ru', text: 'две книги', label: 'RU: две книги (Dual)' },
  { lang: 'ru', text: 'у него', label: 'RU: у него (no n-)' },
  { lang: 'ru', text: 'он моется', label: 'RU: он моется (free clitic)' },
  { lang: 'ru', text: 'в начале сотворил Бог небо и землю', label: 'RU: Gen 1:1' },
  { lang: 'uk', text: 'з домом', label: 'UK: з домом (Inst)' },
  { lang: 'uk', text: 'у лісі', label: 'UK: у лісі (Locative)' },
];

function methodStyle(method) {
  if (method === 'lexicon') return { cls: 'token-chip-lexicon', badge: 'badge-layer1', label: 'Lexicon' };
  if (method === 'morph_rule') return { cls: 'token-chip-morph', badge: 'badge-layer2', label: 'Morph Rule' };
  return { cls: 'token-chip-fallback', badge: 'badge-layer5', label: 'Fallback' };
}

export async function render(container, ctx) {
  const { esc, fmtNum, fmtPct } = ctx;

  container.innerHTML = `
    <div class="station-header">
      <h1>07 · Rule-Based MT &amp; Parallel Bible Corpus</h1>
      <p class="station-subtitle">
        Conservative one-word-lookahead Russian &amp; Ukrainian → Ruthenian morphosyntactic transducer (restoring ablative
        from source prepositions, dual after <span class="mono">2</span>, second palatalization in locative/dative, and free reflexive clitics)
        paired with a 5-column parallel Bible reader.
      </p>
    </div>

    <div id="mt-embarrassing"></div>

    <!-- 1. Live Morphosyntactic Transducer -->
    <div class="card">
      <h2>Live Russian / Ukrainian → Ruthenian Transducer</h2>
      <div class="pill-row" id="mt-presets">
        ${MT_PRESETS.map((p, i) => `<button type="button" class="pill" data-mt-idx="${i}">${esc(p.label)}</button>`).join('')}
      </div>
      <div class="form-row">
        <select id="mt-lang" class="select">
          <option value="ru">Russian (ru)</option>
          <option value="uk">Ukrainian (uk)</option>
        </select>
        <input id="mt-input" class="input cyr" style="flex:1;min-width:260px" value="из дома к руке две книги у него он моется" placeholder="Type Russian or Ukrainian sentence…">
        <button id="mt-run" class="btn btn-primary" type="button">Transduce</button>
      </div>
      <div id="mt-output"><div class="loading-box">Running MT transducer…</div></div>
    </div>

    <!-- 2. Full 110k-Line Bible Stats & 5-Column Parallel Reader -->
    <div class="card">
      <h2>5-Column Parallel Bible Corpus Reader</h2>
      <div id="bible-stats" class="stat-grid"></div>
      <div class="tabs" id="bible-tabs"></div>
      <div id="bible-table-wrap"><div class="loading-box">Loading bible_parallel.json…</div></div>
    </div>
  `;

  const langSel = container.querySelector('#mt-lang');
  const mtInput = container.querySelector('#mt-input');
  const mtOutput = container.querySelector('#mt-output');
  const embarrassingEl = container.querySelector('#mt-embarrassing');

  // --- 1. Live Transducer ---
  async function runMt() {
    const source_lang = langSel.value;
    const text = mtInput.value;
    try {
      const res = await ctx.wasm.call('mt_transduce', { source_lang, text });
      const st = res.stats || { total: 0, lexicon: 0, morph_rule: 0, fallback: 0 };
      const tokens = res.tokens || [];
      const fbPct = st.total ? st.fallback / st.total : 0;

      mtOutput.innerHTML = `
        <div class="card" style="background:var(--bg-elevated);margin-bottom:0.75rem">
          <div class="muted" style="font-size:0.78rem;margin-bottom:0.25rem">Transduced Ruthenian Output</div>
          <div class="mono" style="font-size:1.22rem;color:var(--gold);line-height:1.5">${esc(res.output || '—')}</div>
        </div>
        <div class="pill-row">
          <span class="tag">Tokens: ${esc(st.total)}</span>
          <span class="badge badge-layer1">Lexicon: ${esc(st.lexicon)}</span>
          <span class="badge badge-layer2">Morph Rule: ${esc(st.morph_rule)}</span>
          <span class="badge badge-layer5">Fallback: ${esc(st.fallback)} (${esc(fmtPct(fbPct))})</span>
        </div>
        <div style="display:flex;flex-wrap:wrap;gap:0.5rem">
          ${tokens.map((tok) => {
            const m = methodStyle(tok.method);
            return `
              <div class="token-chip ${m.cls}">
                <div>
                  <span class="cyr muted">${esc(tok.source)}</span>
                  <span style="color:var(--teal)"> → </span>
                  <strong style="color:var(--text)">${esc(tok.target)}</strong>
                </div>
                <div style="display:flex;gap:0.3rem;align-items:center;flex-wrap:wrap">
                  <span class="badge ${m.badge}" style="font-size:0.66rem;padding:0.04rem 0.38rem">${esc(m.label)}</span>
                  ${(tok.rule_notes || []).map((n) => `<span class="muted" style="font-size:0.72rem">${esc(n)}</span>`).join(' · ')}
                </div>
              </div>
            `;
          }).join('')}
        </div>
      `;
    } catch (err) {
      mtOutput.innerHTML = `<div class="error-box">${esc(err.message)}</div>`;
    }
  }

  container.querySelector('#mt-presets').addEventListener('click', (e) => {
    const b = e.target.closest('[data-mt-idx]');
    if (!b) return;
    const p = MT_PRESETS[Number(b.dataset.mtIdx)];
    langSel.value = p.lang;
    mtInput.value = p.text;
    runMt();
  });
  container.querySelector('#mt-run').addEventListener('click', runMt);
  langSel.addEventListener('change', runMt);
  mtInput.addEventListener('keydown', (e) => { if (e.key === 'Enter') runMt(); });

  // --- 2. Load bible_parallel.json + live fallback-rate audit ---
  ctx.data.loadStation('bible_parallel').then(async (rep) => {
    const st = rep.stats || {};
    const passages = rep.passages || [];
    const totalLines = (st.ru_total_lines || 0) + (st.uk_total_lines || 0);

    container.querySelector('#bible-stats').innerHTML = `
      <div class="stat-box"><div class="stat-val">${esc(fmtNum(st.ru_total_lines))}</div><div class="stat-label">RU Bible Lines</div></div>
      <div class="stat-box"><div class="stat-val">${esc(fmtNum(st.ru_verse_lines))}</div><div class="stat-label">RU Verse Lines</div></div>
      <div class="stat-box"><div class="stat-val" style="color:var(--teal)">${esc(fmtNum(st.ru_ruthenian_tokens))}</div><div class="stat-label">RU → QRU Tokens</div></div>
      <div class="stat-box"><div class="stat-val">${esc(fmtNum(st.uk_total_lines))}</div><div class="stat-label">UK Bible Lines</div></div>
      <div class="stat-box"><div class="stat-val">${esc(fmtNum(st.uk_verse_lines))}</div><div class="stat-label">UK Verse Lines</div></div>
      <div class="stat-box"><div class="stat-val" style="color:var(--violet)">${esc(fmtNum(st.uk_ruthenian_tokens))}</div><div class="stat-label">UK → QRU Tokens</div></div>
    `;

    // Measure exact live morphosyntactic MT fallback-token % across all parallel Bible verses
    const allRuText = passages.flatMap((p) => (p.verses || []).map((v) => v.russian)).filter(Boolean).join('\n');
    const allUkText = passages.flatMap((p) => (p.verses || []).map((v) => v.ukrainian)).filter(Boolean).join('\n');

    try {
      const [ruMt, ukMt] = await Promise.all([
        allRuText ? ctx.wasm.call('mt_transduce', { source_lang: 'ru', text: allRuText }) : Promise.resolve({ stats: { total: 0, fallback: 0, morph_rule: 0 } }),
        allUkText ? ctx.wasm.call('mt_transduce', { source_lang: 'uk', text: allUkText }) : Promise.resolve({ stats: { total: 0, fallback: 0, morph_rule: 0 } }),
      ]);
      const ruTot = ruMt.stats?.total || 0;
      const ruFb = ruMt.stats?.fallback || 0;
      const ruRule = ruMt.stats?.morph_rule || 0;
      const ukTot = ukMt.stats?.total || 0;
      const ukFb = ukMt.stats?.fallback || 0;

      embarrassingEl.innerHTML = `
        <div class="embarrassing-callout">
          <div class="callout-kicker">Honest Empirical Audit · Bible Transduction Fallback-Token Share</div>
          <div>
            When running the zero-lexicon morphosyntactic transducer live across the parallel Bible passages,
            <strong>${esc(fmtNum(ruFb))}/${esc(fmtNum(ruTot))}</strong> Russian tokens
            (<strong>${esc(ruTot ? fmtPct(ruFb / ruTot) : '—')}</strong>; only <strong>${esc(fmtNum(ruRule))}</strong> triggered morphosyntactic rules)
            and <strong>${esc(fmtNum(ukFb))}/${esc(fmtNum(ukTot))}</strong> Ukrainian tokens
            (<strong>${esc(ukTot ? fmtPct(ukFb / ukTot) : '—')}</strong>) fall back to pure orthographic conversion.
            Furthermore, the full <strong>${esc(fmtNum(totalLines))}</strong>-line Synodal + Ohienko Bible corpus
            (<strong>${esc(fmtNum(st.ru_ruthenian_tokens))}</strong> RU→QRU + <strong>${esc(fmtNum(st.uk_ruthenian_tokens))}</strong> UK→QRU tokens)
            uses bulk orthographic transduction rather than full syntactic disambiguation — so ambiguous prepositions like Russian <span class="cyr">в</span>
            (Acc vs Loc) remain conservatively untouched without a parser.
          </div>
        </div>
      `;
    } catch {
      embarrassingEl.innerHTML = `
        <div class="embarrassing-callout">
          <div class="callout-kicker">Honest Empirical Audit · Bulk Bible Transduction</div>
          <div>The full <strong>${esc(fmtNum(totalLines))}</strong>-line Bible transduction falls back to orthographic mapping on open-class tokens without syntactic disambiguation.</div>
        </div>
      `;
    }

    const tabsEl = container.querySelector('#bible-tabs');
    const wrapEl = container.querySelector('#bible-table-wrap');

    function showPassage(id) {
      const p = passages.find((x) => x.id === id) || passages[0];
      if (!p) {
        wrapEl.innerHTML = `<p class="muted">No parallel Bible passages available.</p>`;
        return;
      }
      for (const t of tabsEl.querySelectorAll('.tab')) {
        t.classList.toggle('tab-active', t.dataset.pid === p.id);
      }
      wrapEl.innerHTML = `
        <div class="pill-row">
          <span class="badge badge-layer1">${esc(p.title)}</span>
          <span class="tag">${esc(p.reference)}</span>
          <span class="tag">${esc((p.verses || []).length)} verses</span>
        </div>
        <div class="table-wrap">
          <table class="data-table">
            <thead>
              <tr>
                <th>V.</th>
                <th>Russian (Synodal)</th>
                <th>Ukrainian (Ohienko)</th>
                <th>QRU from RU</th>
                <th>QRU from UK</th>
                <th>Prost Slovo</th>
              </tr>
            </thead>
            <tbody>
              ${(p.verses || []).map((v) => `
                <tr>
                  <td class="bible-verse-num">${esc(v.verse)}</td>
                  <td class="cyr">${esc(v.russian || '—')}</td>
                  <td class="cyr">${esc(v.ukrainian || '—')}</td>
                  <td class="mono" style="color:var(--gold)">${esc(v.ruthenian_from_ru || '—')}</td>
                  <td class="mono" style="color:var(--teal)">${esc(v.ruthenian_from_uk || '—')}</td>
                  <td class="mono muted">${esc(v.prost_slovo || '—')}</td>
                </tr>
              `).join('')}
            </tbody>
          </table>
        </div>
      `;
    }

    if (passages.length) {
      tabsEl.innerHTML = passages.map((p, i) => `
        <button type="button" class="tab ${i === 0 ? 'tab-active' : ''}" data-pid="${esc(p.id)}">${esc(p.title)}</button>
      `).join('');
      tabsEl.addEventListener('click', (e) => {
        const b = e.target.closest('[data-pid]');
        if (b) showPassage(b.dataset.pid);
      });
      showPassage(passages[0].id);
    }
  }).catch((err) => {
    container.querySelector('#bible-table-wrap').innerHTML = `<div class="error-box">Could not load bible_parallel.json: ${esc(err.message)}</div>`;
  });

  await runMt();
}
