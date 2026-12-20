function renderFailureBarSvg(categories, esc, fmtNum) {
  const entries = Object.entries(categories || {}).sort((a, b) => b[1] - a[1]);
  if (!entries.length) return '<p class="muted">Njet rashozzdjenij.</p>';
  const maxVal = Math.max(...entries.map(([, v]) => v), 1);
  const rowH = 28;
  const labelW = 350;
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

  return `<svg viewBox="0 0 ${width} ${height}" width="${width}" height="${height}" role="img" aria-label="Kategoriji rashozzdjenij">${bars}</svg>`;
}

// The engine distinguishes the two jers and yat; keep those distinctions off the display surface.
const proto = {
  '*golva': '*golva', "*gord'": '*gord\u044a', '*voda': '*voda', "*djn'": '*d\u044cn\u044c',
  "*svjet'": '*sv\u011bt\u044a', '*svjetja': '*sv\u011btja', "*nokt'": '*nokt\u044c',
  '*medja': '*medja', '*berza': '*berza', '*melko': '*melko',
};
const roots = ['golova', 'gorod', 'moloko', 'bjerjeg', 'djerjevo', 'svjetcza', 'mjedzza', 'odin', 'oljenj'];
const letters = {
  '\u044a': "'", '\u044c': 'j', '\u042a': 'o', '\u042c': 'e', '\u011b': 'je',
  '\u1d42': "'", '\u1d7d': 'j', '\u010d': 'cz', '\u0161': 'sz', '\u017e': 'zz', '\u017d': 'dzz',
  '\u0107': 'tcz', '\u0111': 'dzz', '\u0165': 'tj', '\u010f': 'dj', '\u0119': 'ja', '\u01eb': 'u',
  '\u013e': 'lj', '\u0148': 'nj', '\u0159': 'rj', '\u015d': 'szcz', '\u00c4': 'ja', x: 'h',
};
function display(word) {
  return Array.from(word, ch => letters[ch] || ch).join('').normalize('NFD').replace(/[^a-pr-vyz*' -]/gi, '');
}
function ruleName(rule, learned) {
  if (rule.includes('pleophony')) return learned ? 'Nje polnoglasije' : 'Polnoglasije';
  if (/jer|havlik/.test(rule)) return 'Padjenije rjeducirovannyh';
  if (/yat/.test(rule)) return 'Izmjenjenije jatja';
  if (/additive|cluster|_j$/.test(rule)) return 'Jotacija';
  if (/nasal/.test(rule)) return 'Nosovyje glasnyje';
  if (/metathesis/.test(rule)) return 'Pjerjestanovka';
  if (/infinitive/.test(rule)) return 'Infinitiv';
  return 'Izmjenjenije zvukov';
}

export async function render(container, ctx) {
  const { esc, fmtNum, fmtPct } = ctx;
  const meta = ctx.stationMeta('historical');
  function lab(id, title, presets) {
    return `<section class="card"><h2>${title}</h2>
      <div class="pill-row" id="${id}-presets">${presets.map(p => `<button class="pill">${esc(p)}</button>`).join('')}</div>
      <div class="form-row"><input class="input mono" id="${id}-input" aria-label="${title}" value="${esc(presets[0])}">
        <button class="btn btn-primary" id="${id}-run">Vyvjesti</button></div><div id="${id}-result"></div></section>`;
  }
  container.innerHTML = `
    <header class="station-header"><h1>${meta.num} · ${esc(meta.title)}</h1><p class="station-subtitle">${esc(meta.subtitle)}</p></header>
    ${lab('psl', '§2.6 · Praslavjanskij → Rusinskij', Object.keys(proto))}
    ${lab('doublet', '§2.6a · Staroslavjanskij dubljet', roots)}
    <section class="card"><h2>Provjerka zvukovyh zakonov</h2>
      <div id="commuting-stats"></div>
      <h3>Kategoriji rashozzdjenij</h3><div class="svg-panel" id="commuting-chart"></div>
      <div class="tabs" id="commuting-cat-tabs"></div><div id="commuting-samples"></div>
      <h3>Primjery vyvoda</h3><div id="commuting-examples"></div>
    </section>
    <section class="card"><h2>Svoi zvukovyje pravila</h2>
      <textarea class="textarea" rows="3" id="pg-rules" aria-label="Pravila">polnoglasije: or => oro / g _ d\npolnoglasije_ol: ol => olo / g _ v</textarea>
      <div class="form-row"><input class="input mono" id="pg-words" aria-label="Slova" value="golva gord voda">
      <button class="btn btn-primary" id="pg-run">Primjenitj</button></div><div id="pg-result"></div></section>`;
  function table(headers, rows) {
    return `<div class="table-wrap"><table class="data-table"><thead><tr>${headers.map(h => `<th>${h}</th>`).join('')}</tr></thead>
      <tbody>${rows.map(row => `<tr>${row.map(cell => `<td>${esc(cell ?? '—')}</td>`).join('')}</tr>`).join('')}</tbody></table></div>`;
  }
  function bind(id, learned) {
    const input = container.querySelector(`#${id}-input`);
    const result = container.querySelector(`#${id}-result`);
    async function run() {
      const word = input.value.trim();
      result.replaceChildren();
      if (!word) return;
      try {
        const trace = learned ? await ctx.wasm.call('ocs_doublet', { word }) :
          (await ctx.wasm.call('derive_psl', { proto: proto[word] || word })).trace;
        const target = learned ? trace.learned : trace.output;
        result.innerHTML = `<h3>${esc(display(word))} → ${learned && !trace.eligible ? 'Njet dubljeta' : esc(display(target))}</h3>
          ${trace.steps.map((s, i) => `<div class="trace-step"><span class="trace-step-num">${i + 1}</span>
            <span class="trace-step-rule">${ruleName(s.rule, learned)}</span><span class="mono">${esc(display(s.before))} → ${esc(display(s.after))}</span></div>`).join('')}`;
      } catch {
        result.textContent = 'Nje udalosj vyvjesti formu.';
      }
    }
    container.querySelector(`#${id}-presets`).onclick = e => {
      if (!e.target.matches('button')) return;
      input.value = e.target.textContent;
      run();
    };
    input.oninput = container.querySelector(`#${id}-run`).onclick = run;
    run();
  }
  bind('psl', false);
  bind('doublet', true);
  const playground = container.querySelector('#pg-result');
  container.querySelector('#pg-run').onclick = async () => {
    try {
      const { results } = await ctx.wasm.call('run_rule_playground', {
        rules_text: container.querySelector('#pg-rules').value, words: container.querySelector('#pg-words').value,
      });
      playground.innerHTML = table(['Slovo', 'Rjezultat', 'Szagov'], results.map(r => [display(r.input), display(r.output), r.steps.length]));
    } catch {
      playground.textContent = 'Provjerjtje pravila.';
    }
  };
  const stats = container.querySelector('#commuting-stats');
  const chart = container.querySelector('#commuting-chart');
  const tabs = container.querySelector('#commuting-cat-tabs');
  const samples = container.querySelector('#commuting-samples');
  const examples = container.querySelector('#commuting-examples');
  try {
    const d = await ctx.data.loadStation('commuting_square');
    const ratio = (n, total) => `${fmtNum(n)} / ${fmtNum(total)} · ${total ? fmtPct(n / total) : '—'}`;
    stats.innerHTML = `<p>Po normje: ${ratio(d.valid_ruthenian_ascii_count, d.total_entries)} · Dubljetov: ${fmtNum(d.ocs_doublets_generated)}</p>
      <p>Tri jazyka: ${ratio(d.ru_uk_pl_nonempty_count, d.ru_uk_pl_nodes_count)}</p>` +
      table(['Slova', 'Jazyk', 'Toczno', 'Rasstojanije ≤ 1', 'Rasstojanije ≤ 2'], [d.all_entries, d.ru_uk_pl_subset].flatMap((s, i) => {
        const group = i ? 'Tri jazyka' : 'Vsje';
        return [[group, 'Russkij', ratio(s.ru_exact_pos_aware, s.ru_with_words), ratio(s.ru_ed1_pos_aware, s.ru_with_words), null],
          [group, 'Ukrainskij', ratio(s.uk_exact_pos_aware, s.uk_with_words), ratio(s.uk_ed1_pos_aware, s.uk_with_words), null],
          [group, 'Poljskij', null, null, ratio(s.pl_ed2_approx, s.pl_with_words)]];
      }));
    chart.innerHTML = renderFailureBarSvg(d.failure_categories, esc, fmtNum);
    const categories = Object.keys(d.failure_categories);
    function select(index) {
      tabs.innerHTML = categories.map((c, i) => `<button class="tab ${i === index ? 'tab-active' : ''}" data-index="${i}">${esc(c)}</button>`).join('');
      samples.innerHTML = table(['Praslavjanskij', 'Czastj rjeczi', 'Rusinskij', 'Po pravilu', 'V slovarje', 'Rasstojanije'],
        (d.failure_samples[categories[index]] || []).map(s => [display(s.psl), s.pos_qru, s.ruthenian, s.pred_qru, s.attested_qru, s.dist]));
    }
    tabs.onclick = e => { if (e.target.matches('button')) select(+e.target.dataset.index); };
    select(0);
    examples.innerHTML = table(['Praslavjanskij', 'Rusinskij', 'Czastj rjeczi', 'Znaczenije', 'Dubljet', 'Szagi'],
      d.sample_derivations.map(s => [display(s.psl), s.ruthenian, s.pos_qru, s.gloss, s.ocs_doublet, s.steps.join(' · ')]));
  } catch {
    stats.textContent = 'Nje udalosj zagruzitj dannyje provjerki.';
  }
}
