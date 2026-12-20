import { spellingErrors } from './orthography.js';

function renderVerticalBarSvg(entries, title, barColor, esc, fmtNum) {
  const top = entries.slice(0, 22);
  if (!top.length) return '<p class="muted">Njet dannyh.</p>';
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
        <text x="${x + barW / 2}" y="${y - 4}" text-anchor="middle" fill="#9aa6be" font-family="monospace" font-size="9">${val}</text>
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
  if (!top.length) return '<p class="muted">Njet soczetanij.</p>';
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
  const meta = ctx.stationMeta('phonetics');
  const presets = ['drug', 'gorod', 'podpisatj', 'sbitj', 'mjedzza', 'vidzzu', 'zjemlja', 'svjetcza', 'szczuka', 'zdravstvuj'];
  container.innerHTML = `
    <header class="station-header"><h1>${meta.num} · ${esc(meta.title)}</h1><p class="station-subtitle">${esc(meta.subtitle)}</p></header>
    <section class="card"><h2>Fonjeticzeskaja transkripcija</h2>
      <div class="pill-row" id="phon-presets">${presets.map(w => `<button class="pill">${w}</button>`).join('')}</div>
      <div class="form-row"><input class="input mono" id="phon-input" aria-label="Slovo" value="${esc(ctx.param || 'drug')}">
        <button class="btn btn-primary" id="phon-run">Pokazatj proiznoszjenije</button></div>
      <div id="phon-output"></div>
    </section>
    <section class="card"><h2>Czastota fonjem v korpusje</h2>
      <div id="census-stats" class="stat-grid"></div>
      <div class="svg-panel" id="census-phonemes"></div>
      <div class="split-2"><div class="svg-panel" id="census-onsets"></div><div class="svg-panel" id="census-codas"></div></div>
    </section>
    <section class="card"><h2>Novyje slova</h2><div class="form-row">
      ${[['seed', 'Naczaljnoje czislo', 1], ['count', 'Slov', 8], ['min', 'Slogov ot', 2], ['max', 'Slogov do', 3]].map(([id, title, value]) => `<label>${title}<input class="input" type="number" id="nonce-${id}" value="${value}"></label>`).join('')}
      <button class="btn btn-primary" id="nonce-run">Sozdatj</button></div><div class="pill-row" id="nonce-output"></div>
    </section>`;
  const input = container.querySelector('#phon-input');
  const output = container.querySelector('#phon-output');
  async function transcribe() {
    const word = input.value.trim();
    if (!word || spellingErrors(word).length) {
      output.textContent = 'Provjerjtje napisanije.';
      return;
    }
    try {
      // to_ipa includes syllabification and phonotactic validation in one call.
      const { ipa, syllables, phonotactics } = await ctx.wasm.call('to_ipa', { word });
      output.innerHTML = `<div class="stat-grid">${[
        ['Szirokaja transkripcija', ipa.broad], ['Uzkaja transkripcija', ipa.narrow],
        ['Slogi', syllables.join(' · ')], ['Proiznoszjenije po slogam', ipa.syllables_ipa.join(' · ')],
      ].map(([name, value]) => `<div class="stat-box"><span class="stat-label">${name}</span><span class="stat-val ipa">${esc(value)}</span></div>`).join('')}</div>
        <p>§2.5 · Fonotaktika: ${phonotactics.valid ? 'soglasno normje' : `naruszjenij: ${phonotactics.issues.length}`}</p>`;
    } catch {
      output.textContent = 'Nje udalosj poluczitj transkripciju.';
    }
  }
  const nonce = container.querySelector('#nonce-output');
  nonce.onclick = container.querySelector('#phon-presets').onclick = e => {
    if (!e.target.matches('button')) return;
    input.value = e.target.textContent;
    transcribe();
  };
  input.oninput = transcribe;
  container.querySelector('#phon-run').onclick = transcribe;
  transcribe();
  container.querySelector('#nonce-run').onclick = async () => {
    const value = id => +container.querySelector(`#nonce-${id}`).value;
    try {
      const words = await ctx.wasm.call('generate_nonce', {
        seed: value('seed'), count: value('count'), min_syllables: value('min'), max_syllables: value('max'),
      });
      nonce.innerHTML = words.map(w => `<button class="pill" title="${esc(w.ipa_narrow)}">${esc(w.word)}</button>`).join('');
    } catch {
      nonce.textContent = 'Do 200 slov, ot 1 do 6 slogov.';
    }
  };
  const stats = container.querySelector('#census-stats');
  const charts = ['phonemes', 'onsets', 'codas'].map(id => container.querySelector(`#census-${id}`));
  try {
    const data = await ctx.data.loadStation('phoneme_census');
    stats.innerHTML = [['Slov', data.word_count], ['Fonjem', data.total_phonemes], ['Slogov', data.total_syllables],
      ['Glasnyh', data.vowel_count], ['Soglasnyh', data.consonant_count]].map(([label, n]) =>
      `<div class="stat-box"><span class="stat-label">${label}</span><span class="stat-val">${fmtNum(n)}</span></div>`).join('');
    const sorted = freq => Object.entries(freq).sort((a, b) => b[1] - a[1]);
    charts[0].innerHTML = renderVerticalBarSvg(sorted(data.phoneme_frequencies), 'Samyje czastyje fonjemy', '#4fc3b5', esc, fmtNum);
    charts[1].innerHTML = renderHorizontalBarsSvg(sorted(data.onset_clusters), 'Naczaljnyje soczetanija', '#e5b96c', esc, fmtNum);
    charts[2].innerHTML = renderHorizontalBarsSvg(sorted(data.coda_clusters), 'Konjecznyje soczetanija', '#4fc3b5', esc, fmtNum);
  } catch {
    stats.textContent = 'Nje udalosj zagruzitj dannyje korpusa.';
  }
}
