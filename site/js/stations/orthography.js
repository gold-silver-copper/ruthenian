// Station 6: Orthography
// Live two-way RU (strict + mixed), UK, and BE <-> Ruthenian ASCII converters via WASM `ortho_convert`,
// instant round-trip proof/diff witness & error spans, normative §2.1 32-letter alphabet table,
// and honest audit of Ukrainian ґ->г lossy merger & why ё is excluded.

const PRESETS = {
  ru: {
    to_qru: [
      { label: 'голова, город, свеча', text: 'голова, город, свеча, дом, лес' },
      { label: 'подъезд / сзади / шчи vs щи', text: 'подъезд сзади шчи щи' },
      { label: 'ёлка (rejected in strict)', text: 'ёлка и чёрный мёд' },
    ],
    from_qru: [
      { label: 'golova, gorod, svjetcza', text: 'golova, gorod, svjetcza, dom, lis' },
      { label: "pod'jezd s'zadi sz'czi szczi", text: "pod'jezd s'zadi sz'czi szczi" },
    ],
  },
  uk: {
    to_qru: [
      { label: 'Київ, ліс, свіча, їжак', text: 'Київ, ліс, свіча, їжак, сім\'я' },
      { label: 'ґанок / ґрунт (lossy ґ→г)', text: 'ґанок, ґрунт, ґудзик і голова' },
    ],
    from_qru: [
      { label: 'Kyjiv, lis, svicza, jizzak', text: 'Kyjiv, lis, svicza, jizzak' },
    ],
  },
  be: {
    to_qru: [
      { label: 'Мінск, дзень, воўк', text: 'Мінск, дзень, воўк, зямля, лес' },
      { label: 'ўрад / ёсць', text: 'ўрад ёсць і горад' },
    ],
    from_qru: [
      { label: 'Minsk, dzjenj, vouk', text: 'Minsk, dzjenj, vouk, zjamlja, ljes' },
    ],
  },
};

const ALPHABET_32 = [
  ['а', 'a', 'а', 'а', 'vowel'],
  ['б', 'b', 'б', 'б', 'stop'],
  ['в', 'v', 'в', 'в', 'fricative'],
  ['г', 'g', 'г / ґ*', 'г', 'stop (*UK ґ merges → g)'],
  ['д', 'd', 'д', 'д', 'stop'],
  ['е', 'je', 'є (e=е)', 'е', 'iotated / soft'],
  ['ж', 'zz', 'ж', 'ж', 'hard hushing'],
  ['з', 'z', 'з', 'з', 'fricative'],
  ['и', 'i', 'і (y=и)', 'і', 'front vowel'],
  ['й', 'j', 'й', 'й', 'glide'],
  ['к', 'k', 'к', 'к', 'stop'],
  ['л', 'l', 'л', 'л', 'liquid'],
  ['м', 'm', 'м', 'м', 'nasal'],
  ['н', 'n', 'н', 'н', 'nasal'],
  ['о', 'o', 'о', 'о', 'vowel'],
  ['п', 'p', 'п', 'п', 'stop'],
  ['р', 'r', 'р', 'р', 'liquid'],
  ['с', 's', 'с', 'с', 'fricative'],
  ['т', 't', 'т', 'т', 'stop'],
  ['у', 'u', 'у', 'у / ў*', 'vowel (*BE ў merges → u)'],
  ['ф', 'f', 'ф', 'ф', 'fricative'],
  ['х', 'h', 'х', 'х', 'velar fricative'],
  ['ц', 'c', 'ц', 'ц', 'dental affricate'],
  ['ч', 'cz', 'ч', 'ч', 'soft hushing affricate'],
  ['ш', 'sz', 'ш', 'ш', 'hard hushing fricative'],
  ['щ', 'szcz', 'щ', '—', 'soft long hushing'],
  ['ъ', "'", "' (apostr.)", "' (apostr.)", 'letter separator / hard sign'],
  ['ы', 'y', 'и', 'ы', 'back vowel'],
  ['ь', 'j', 'ь', 'ь', 'palatalization mark'],
  ['э', 'e', 'е', 'э', 'hard / unpalatalized e'],
  ['ю', 'ju', 'ю', 'ю', 'iotated u'],
  ['я', 'ja', 'я', 'я', 'iotated a'],
];

function renderDiffWitness(orig, back, esc) {
  if (back === null || back === undefined) {
    return `<span class="muted">Round-trip unavailable (output contains non-canonical spans).</span>`;
  }
  const a = Array.from(orig);
  const b = Array.from(back);
  const maxLen = Math.max(a.length, b.length);
  let htmlA = '';
  let htmlB = '';
  for (let i = 0; i < maxLen; i += 1) {
    const ca = a[i] ?? '';
    const cb = b[i] ?? '';
    if (ca === cb) {
      htmlA += esc(ca);
      htmlB += esc(cb);
    } else {
      htmlA += `<mark style="background:rgba(224,82,82,0.3);color:#ffb4b4;border-radius:2px;padding:0 1px">${esc(ca || '∅')}</mark>`;
      htmlB += `<mark style="background:rgba(229,185,108,0.3);color:#ffe4a8;border-radius:2px;padding:0 1px">${esc(cb || '∅')}</mark>`;
    }
  }
  return `
    <div style="display:grid;gap:0.35rem;font-family:var(--font-mono);font-size:0.9rem">
      <div><span class="muted">Input:      </span><span class="cyr">${htmlA}</span></div>
      <div><span class="muted">Round-trip: </span><span class="cyr">${htmlB}</span></div>
    </div>
  `;
}

export async function render(container, ctx) {
  const { esc } = ctx;

  container.innerHTML = `
    <div class="station-header">
      <h1>06 · Orthography</h1>
      <p class="station-subtitle">
        Pure-ASCII §2.1 Ruthenian orthography with bijective Russian Cyrillic transliteration, Ukrainian &amp; Belarusian
        two-way converters, live round-trip witness verification, and strict/mixed error-span diagnostics.
      </p>
    </div>

    <div id="ortho-embarrassing"></div>

    <!-- 1. Interactive Two-Way Converter -->
    <div class="card">
      <h2>Live Two-Way Orthography Converter &amp; Round-Trip Proof</h2>
      <div class="tabs" id="ortho-script-tabs">
        <button type="button" class="tab tab-active" data-script="ru">Russian (RU · Bijective)</button>
        <button type="button" class="tab" data-script="uk">Ukrainian (UK)</button>
        <button type="button" class="tab" data-script="be">Belarusian (BE)</button>
      </div>
      <div class="form-row">
        <select id="ortho-dir" class="select">
          <option value="to_qru">Cyrillic → Ruthenian ASCII</option>
          <option value="from_qru">Ruthenian ASCII → Cyrillic</option>
        </select>
        <select id="ortho-mode" class="select">
          <option value="mixed">Mode: mixed (reports skipped spans)</option>
          <option value="strict">Mode: strict (rejects invalid chars)</option>
        </select>
        <button id="ortho-swap" class="btn btn-secondary" type="button">⇄ Swap Output to Input</button>
        <button id="ortho-run" class="btn btn-primary" type="button">Convert &amp; Verify</button>
      </div>
      <div class="pill-row" id="ortho-presets"></div>
      <textarea id="ortho-input" class="textarea" rows="3" spellcheck="false">подъезд сзади шчи щи голова свеча</textarea>
      <div id="ortho-output" style="margin-top:0.85rem"><div class="loading-box">Converting…</div></div>
    </div>

    <!-- 2. Normative §2.1 32-Letter Reference Table -->
    <div class="card">
      <h2>Normative §2.1 Alphabet Table (32 Letters · Zero Diacritics)</h2>
      <p class="muted" style="font-size:0.86rem">
        Excluded ASCII letters: <span class="mono">q w x</span>. The separator <span class="mono">'</span> splits ambiguous digraphs
        (<span class="mono">sz'czi</span> = ш+ч vs <span class="mono">szczi</span> = щ; <span class="mono">s'zadi</span> = с+з vs <span class="mono">sz</span> = ш)
        and word-finally marks non-default lexical class (<span class="mono">noczj'</span> fem., <span class="mono">sluga'</span> masc., <span class="mono">pisatj'</span> class 6).
      </p>
      <div class="table-wrap">
        <table class="data-table">
          <thead>
            <tr>
              <th>#</th>
              <th>Russian (32)</th>
              <th>Ruthenian ASCII</th>
              <th>Ukrainian</th>
              <th>Belarusian</th>
              <th>Phonetic / Orthographic Role</th>
            </tr>
          </thead>
          <tbody>
            ${ALPHABET_32.map((row, idx) => `
              <tr>
                <td class="mono muted">${idx + 1}</td>
                <td class="cyr" style="font-size:1.15rem;color:var(--gold)">${esc(row[0])}</td>
                <td class="mono" style="color:var(--teal);font-weight:700">${esc(row[1])}</td>
                <td class="cyr">${esc(row[2])}</td>
                <td class="cyr">${esc(row[3])}</td>
                <td class="muted">${esc(row[4])}</td>
              </tr>
            `).join('')}
          </tbody>
        </table>
      </div>
    </div>
  `;

  let script = 'ru';
  let lastOutput = '';
  const dirSel = container.querySelector('#ortho-dir');
  const modeSel = container.querySelector('#ortho-mode');
  const presetsEl = container.querySelector('#ortho-presets');
  const inputEl = container.querySelector('#ortho-input');
  const outputEl = container.querySelector('#ortho-output');
  const embarrassingEl = container.querySelector('#ortho-embarrassing');

  // --- Live Embarrassing Audit: Ukrainian ґ->г lossy round-trip + Russian ё exclusion ---
  Promise.all([
    ctx.wasm.call('ortho_convert', { script: 'uk', direction: 'to_qru', text: 'ґанок', mode: null }),
    ctx.wasm.call('ortho_convert', { script: 'ru', direction: 'to_qru', text: 'ёлка', mode: 'mixed' }),
  ]).then(([ukRes, ruRes]) => {
    embarrassingEl.innerHTML = `
      <div class="embarrassing-callout">
        <div class="callout-kicker">Honest Empirical Audit · Lossy Mergers &amp; Why ё Is Excluded</div>
        <div>
          While the 32-letter Russian Cyrillic ↔ Ruthenian ASCII map is strictly bijective, cross-East-Slavic extensions are
          <strong>not</strong> lossless: Ukrainian <span class="cyr"><strong>ґанок</strong></span> converts to
          <span class="mono">${esc(ukRes.output)}</span> and round-trips to <span class="cyr"><strong>${esc(ukRes.round_trip)}</strong></span>
          (<span class="mono">exact=${ukRes.exact}</span>, collapsing <span class="cyr">ґ</span> → <span class="cyr">г</span>),
          and Belarusian <span class="cyr">ў</span> merges with <span class="cyr">у</span> into <span class="mono">u</span>.
          Meanwhile Russian <span class="cyr"><strong>ё</strong></span> is deliberately excluded from the 32-letter alphabet because
          <span class="cyr">ё</span> encodes lexical stress (<span class="cyr">нёс</span> / <span class="cyr">несу</span>) while §2.1 never writes stress:
          converting <span class="cyr"><strong>ёлка</strong></span> in mixed mode flags
          <strong>${(ruRes.skipped || []).length}</strong> skipped span (<span class="mono">${esc(ruRes.strict_error?.kind || 'UnsupportedChar')}</span>).
        </div>
      </div>
    `;
  }).catch(() => {
    embarrassingEl.innerHTML = `
      <div class="embarrassing-callout">
        <div class="callout-kicker">Honest Empirical Audit · Lossy Mergers &amp; Excluded ё</div>
        <div>Ukrainian <span class="cyr">ґ</span> merges lossily into <span class="cyr">г</span> (<span class="mono">g</span>), and Russian <span class="cyr">ё</span> is excluded because §2.1 does not write stress.</div>
      </div>
    `;
  });

  function renderPresets() {
    const dir = dirSel.value;
    const list = PRESETS[script]?.[dir] || [];
    presetsEl.innerHTML = list.map((p, i) => `
      <button type="button" class="pill" data-pidx="${i}">${esc(p.label)}</button>
    `).join('');
    modeSel.style.display = script === 'ru' && dir === 'to_qru' ? '' : 'none';
  }

  async function runConvert() {
    const dir = dirSel.value;
    const text = inputEl.value;
    const mode = script === 'ru' && dir === 'to_qru' ? modeSel.value : null;
    try {
      const res = await ctx.wasm.call('ortho_convert', { script, direction: dir, text, mode });
      lastOutput = res.output || '';
      const skipped = res.skipped || [];
      const strictErr = res.strict_error;

      outputEl.innerHTML = `
        <div class="card" style="background:var(--bg-elevated);margin-bottom:0.75rem">
          <div style="display:flex;justify-content:space-between;align-items:center;gap:0.5rem;flex-wrap:wrap;margin-bottom:0.45rem">
            <span class="muted" style="font-size:0.8rem">Converted Output (${esc(script.toUpperCase())} · ${esc(dir)})</span>
            <span class="badge ${res.exact ? 'badge-layer1' : 'badge-layer5'}">
              ${res.exact ? '✓ Exact Round-Trip Bijection' : '✗ Non-Exact / Lossy Round-Trip'}
            </span>
          </div>
          <div class="${dir === 'to_qru' ? 'mono' : 'cyr'}" style="font-size:1.25rem;color:var(--gold);word-break:break-word">
            ${esc(res.output || '')}
          </div>
        </div>

        <div class="card" style="background:var(--bg-elevated);margin-bottom:0">
          <h3>Round-Trip Proof &amp; Diff Witness</h3>
          ${renderDiffWitness(text, res.round_trip, esc)}
          ${strictErr ? `
            <div class="error-box" style="margin-top:0.65rem;margin-bottom:0">
              <strong>Strict-mode diagnostic:</strong> ${esc(strictErr.kind)} at byte offset ${esc(strictErr.offset)}
              (found <span class="mono">${esc(strictErr.found)}</span>)
            </div>
          ` : ''}
          ${skipped.length ? `
            <div style="margin-top:0.65rem">
              <div class="muted" style="font-size:0.8rem;margin-bottom:0.3rem">Mixed-mode skipped spans (${skipped.length}):</div>
              <div class="pill-row" style="margin-bottom:0">
                ${skipped.map((s) => `<span class="tag">${esc(s.kind)} [${esc(s.start)}..${esc(s.end)}]</span>`).join('')}
              </div>
            </div>
          ` : ''}
        </div>
      `;
    } catch (err) {
      lastOutput = '';
      outputEl.innerHTML = `
        <div class="error-box">
          <strong>Strict-mode conversion rejected input:</strong> ${esc(err.message)}
        </div>
      `;
    }
  }

  container.querySelector('#ortho-script-tabs').addEventListener('click', (e) => {
    const b = e.target.closest('[data-script]');
    if (!b) return;
    script = b.dataset.script;
    for (const t of container.querySelectorAll('#ortho-script-tabs .tab')) {
      t.classList.toggle('tab-active', t.dataset.script === script);
    }
    renderPresets();
    const first = PRESETS[script]?.[dirSel.value]?.[0];
    if (first) inputEl.value = first.text;
    runConvert();
  });

  dirSel.addEventListener('change', () => {
    renderPresets();
    const first = PRESETS[script]?.[dirSel.value]?.[0];
    if (first) inputEl.value = first.text;
    runConvert();
  });

  modeSel.addEventListener('change', runConvert);
  container.querySelector('#ortho-run').addEventListener('click', runConvert);
  container.querySelector('#ortho-swap').addEventListener('click', () => {
    if (!lastOutput) return;
    dirSel.value = dirSel.value === 'to_qru' ? 'from_qru' : 'to_qru';
    inputEl.value = lastOutput;
    renderPresets();
    runConvert();
  });

  presetsEl.addEventListener('click', (e) => {
    const b = e.target.closest('[data-pidx]');
    if (!b) return;
    const item = PRESETS[script]?.[dirSel.value]?.[Number(b.dataset.pidx)];
    if (item) {
      inputEl.value = item.text;
      runConvert();
    }
  });

  inputEl.addEventListener('input', () => runConvert());

  renderPresets();
  await runConvert();
}
