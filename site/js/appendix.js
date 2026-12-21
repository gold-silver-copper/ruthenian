// Slovnik — Prilozzjenije:* compact encyclopedic appendices
// Preserves all analytical datasets (Grammar/Alphabet/Typology/FST, Bible/Corpus/KWIC,
// PIE/Dialectometry/Colexification, PCFP/Flexion/Colophon) in dense Wiktionary tables.

import { layerBadgeClass, wikilinkText } from './article.js';

const ALPHABET_32 = [
  ['a', 'glasn.'], ['b', 'sogl.'], ['v', 'sogl.'], ['g', 'sogl.'], ['d', 'sogl.'], ['je', 'mjagk.'],
  ['zz', 'szip.'], ['z', 'sogl.'], ['i', 'glasn.'], ['j', 'sogl.'], ['k', 'sogl.'], ['l', 'sogl.'],
  ['m', 'sogl.'], ['n', 'sogl.'], ['o', 'glasn.'], ['p', 'sogl.'], ['r', 'sogl.'], ['s', 'sogl.'],
  ['t', 'sogl.'], ['u', 'glasn.'], ['f', 'sogl.'], ['h', 'sogl.'], ['c', 'sogl.'], ['cz', 'szip.'],
  ['sz', 'szip.'], ['szcz', 'szip.'], ["'", 'razd.'], ['y', 'glasn.'], ['e', 'tvjerd.'], ['ju', 'mjagk.'], ['ja', 'mjagk.'], ['jo', 'j+o'],
];

function svgSparkline(points, width = 560, height = 160, xLabel = '', yLabel = '') {
  if (!points.length) return '';
  const pad = 28;
  const xs = points.map((p) => p[0]);
  const ys = points.map((p) => p[1]);
  const minX = Math.min(...xs), maxX = Math.max(...xs) || 1;
  const minY = Math.min(...ys), maxY = Math.max(...ys) || 1;
  const sx = (x) => pad + ((x - minX) / (maxX - minX || 1)) * (width - 2 * pad);
  const sy = (y) => height - pad - ((y - minY) / (maxY - minY || 1)) * (height - 2 * pad);
  const poly = points.map(([x, y]) => `${sx(x).toFixed(1)},${sy(y).toFixed(1)}`).join(' ');
  return `<div class="svg-frame"><svg viewBox="0 0 ${width} ${height}" width="${width}" height="${height}">
    <line x1="${pad}" y1="${height - pad}" x2="${width - pad}" y2="${height - pad}" stroke="#3d3b38" stroke-width="1"/>
    <line x1="${pad}" y1="${pad}" x2="${pad}" y2="${height - pad}" stroke="#3d3b38" stroke-width="1"/>
    <polyline fill="none" stroke="#cfb53b" stroke-width="1.8" points="${poly}"/>
    <text x="${width - pad}" y="${height - 8}" fill="#786e62" font-size="10" text-anchor="end">${xLabel}</text>
    <text x="${pad + 4}" y="${pad - 8}" fill="#786e62" font-size="10">${yLabel}</text>
  </svg></div>`;
}

function svgMdsScatter(points, width = 560, height = 220) {
  if (!points?.length) return '';
  const pad = 34;
  const xs = points.map((p) => p.x);
  const ys = points.map((p) => p.y);
  const minX = Math.min(...xs), maxX = Math.max(...xs);
  const minY = Math.min(...ys), maxY = Math.max(...ys);
  const sx = (x) => pad + ((x - minX) / (maxX - minX || 1)) * (width - 2 * pad);
  const sy = (y) => height - pad - ((y - minY) / (maxY - minY || 1)) * (height - 2 * pad);
  return `<div class="svg-frame"><svg viewBox="0 0 ${width} ${height}" width="${width}" height="${height}">
    <rect x="${pad}" y="${pad}" width="${width - 2 * pad}" height="${height - 2 * pad}" fill="none" stroke="#3d3b38" stroke-width="1"/>
    ${points.map((p) => {
      const cx = sx(p.x).toFixed(1);
      const cy = sy(p.y).toFixed(1);
      const label = p.name || p.label || '';
      const isQru = label === 'Rusinskij';
      const left = Number(cx) > width * 0.7;
      return `<circle cx="${cx}" cy="${cy}" r="${isQru ? 5 : 3.5}" fill="${isQru ? '#cfb53b' : '#e8e2d2'}"/>
              <text x="${(Number(cx) + (left ? -7 : 7)).toFixed(1)}" y="${(Number(cy) + 3).toFixed(1)}" text-anchor="${left ? 'end' : 'start'}" fill="${isQru ? '#cfb53b' : '#b8b0a0'}" font-size="10.5">${label}</text>`;
    }).join('')}
  </svg></div>`;
}

// A verse with every occurrence of the keyword set in bold.
function markKeyword(verse, keyword, esc) {
  const low = verse.toLowerCase();
  let out = '';
  let at = 0;
  for (let hit = low.indexOf(keyword); hit !== -1; hit = low.indexOf(keyword, at)) {
    out += `${esc(verse.slice(at, hit))}<b class="gold">${esc(verse.slice(hit, hit + keyword.length))}</b>`;
    at = hit + keyword.length;
  }
  return out + esc(verse.slice(at));
}

export async function renderAppendix(container, ctx, name) {
  const active = name || 'Grammatika';
  ctx.setTabs([
    { label: 'Grammatika', hash: '#/Prilozzjenije:Grammatika', active: active === 'Grammatika' },
    { label: 'Biblija', hash: '#/Prilozzjenije:Biblija', active: active === 'Biblija' },
    { label: 'Sravnjenije', hash: '#/Prilozzjenije:Sravnjenije', active: active === 'Sravnjenije' },
    { label: 'Kolofon', hash: '#/Prilozzjenije:Kolofon', active: active === 'Kolofon' },
  ]);

  if (active === 'Grammatika') await renderGrammarAppendix(container, ctx);
  else if (active === 'Biblija') await renderBibleAppendix(container, ctx);
  else if (active === 'Sravnjenije') await renderComparativeAppendix(container, ctx);
  else await renderColophonAppendix(container, ctx);
}

async function renderGrammarAppendix(container, ctx) {
  const { esc, fmtNum, fmtPct } = ctx;
  const typ = await ctx.data.loadStation('typology');
  const langs = typ.typology?.languages || [];
  const nouns = typ.typology?.ruthenian_nouns || [];
  const fst = typ.fst_complexity || {};

  container.innerHTML = `
    <h1 class="article-title"><span>Prilozzjenije:Grammatika</span><span class="layer-tag">§2–§11</span></h1>
    <div class="article-sub">Alfavit ASKII, tipologiczeskij profilj, sinkrjetizm i konjecznyje avtomaty</div>

    <h2 class="wiki-h2">Normativnyj 32-bukvjennyj alfavit (§2.1)</h2>
    <p>Czistyj ASKII bjez diakritiki. Pjatj soglasnyh (<code>j</code>, <code>cz</code>, <code>szcz</code>, <code>zz</code>, <code>sz</code>) nikogda nje bjerut <code>j</code> pjerjed glasnoj. Razdjelitjelj <code>'</code> naczinajet novuju bukvu (<code>sz'czi</code> protiv <code>szczi</code>).</p>
    <div class="alphabet-grid">${ALPHABET_32.map(([g, d]) => `<div class="alpha-cell"><b>${esc(g)}</b><span>${esc(d)}</span></div>`).join('')}</div>

    <h2 class="wiki-h2">Tipologiczeskoje sravnjenije</h2>
    <div class="scroll-x"><table class="wikitable">
      <thead><tr><th>Jazyk</th><th>Padjezzi</th><th>Czisla</th><th>Rody</th><th>Artikli</th><th>Udarjenije</th><th>Jaczjejki</th></tr></thead>
      <tbody>${langs.map((l) => `
        <tr class="${l.language === 'Rusinskij' ? 'row-accent' : ''}">
          <th>${esc(l.language)}</th><td>${l.noun_cases}</td><td>${l.noun_numbers}</td><td>${l.genders}</td>
          <td>${l.articles ? 'Da' : 'Njet'}</td><td>${esc(l.stress)}</td><td>${l.noun_slots}</td>
        </tr>`).join('')}
      </tbody>
    </table></div>

    <h2 class="wiki-h2">Sinkrjetizm rusinskih suszczestvitjeljnyh (§11)</h2>
    <div class="scroll-x"><table class="wikitable">
      <thead><tr><th>Slovo</th><th>Jed. / Dv. / Mn.</th><th>Razlicznyh form</th><th>Sinkrjetizm</th></tr></thead>
      <tbody>${nouns.map((n) => `
        <tr>
          <td><a class="wikilink" href="#/slovo/${encodeURIComponent(n.lemma)}"><b>${esc(n.lemma)}</b></a></td>
          <td>${esc((n.by_number || []).join(' / '))}</td>
          <td>${n.distinct_forms}</td>
          <td>${fmtPct(n.syncretism)}</td>
        </tr>`).join('')}
      </tbody>
    </table></div>

    <h2 class="wiki-h2">Konjecznyje avtomaty klassifikaciji (FST)</h2>
    <div class="scroll-x"><table class="wikitable">
      <thead><tr><th>Avtomat</th><th>Sostojanija</th><th>Pjerjehody</th><th>Klassy</th></tr></thead>
      <tbody>
        <tr class="row-accent"><th>Rusinskije suszczestvitjeljnyje</th><td>${fmtNum(fst.ruthenian_nouns?.states)}</td><td>${fmtNum(fst.ruthenian_nouns?.transitions)}</td><td>${fmtNum(fst.ruthenian_nouns?.classes)}</td></tr>
        <tr class="row-accent"><th>Rusinskije glagoly</th><td>${fmtNum(fst.ruthenian_verbs?.states)}</td><td>${fmtNum(fst.ruthenian_verbs?.transitions)}</td><td>${fmtNum(fst.ruthenian_verbs?.classes)}</td></tr>
        <tr><th>Russkije suszczestvitjeljnyje</th><td>—</td><td>—</td><td>${fmtNum(fst.russian_nouns?.classes)}</td></tr>
        <tr><th>Russkije glagoly</th><td>—</td><td>—</td><td>${fmtNum(fst.russian_verbs?.classes)}</td></tr>
      </tbody>
    </table></div>
    <p class="dim">Rusinskij avtomat czitajet citatnuju formu i nahodit klass slovoizmjenjenija. Russkij klass po napisaniju nje oprjedjeljajetsja, poetomu dlja russkogo dano toljko czislo klassov.</p>
  `;
}

async function renderBibleAppendix(container, ctx) {
  const { esc, fmtNum, fmtPct } = ctx;
  const [bible, corpus] = await Promise.all([
    ctx.data.loadStation('bible_parallel'),
    ctx.data.loadStation('corpus_stats'),
  ]);
  const passages = bible.passages || [];
  let activeId = passages[0]?.id || '';

  const zipfPts = (corpus.zipf_curve || []).slice(0, 120).map(([r, c]) => [Math.log10(r), Math.log10(Math.max(1, c))]);
  const heapsPts = (corpus.growth || []).map((g) => [g.tokens, g.types]);

  container.innerHTML = `
    <h1 class="article-title"><span>Prilozzjenije:Biblija</span><span class="layer-tag">${fmtNum(corpus.total_tokens)} slov</span></h1>
    <div class="article-sub">Paralljeljnyje rusinskije pjerjevody Bibliji, zakony Cipfa i Hipsa, konkordans KWIC</div>

    <div class="kpi-strip">
      <div class="kpi-cell"><div class="kpi-val">${fmtNum(corpus.total_tokens)}</div><div class="kpi-lbl">Slovoupotrjebljenij</div></div>
      <div class="kpi-cell"><div class="kpi-val">${fmtNum(corpus.total_types)}</div><div class="kpi-lbl">Unikaljnyh slov</div></div>
      <div class="kpi-cell"><div class="kpi-val">${Number(corpus.zipf_alpha || 0).toFixed(3)}</div><div class="kpi-lbl">Cipf α (R²=${Number(corpus.zipf_r2 || 0).toFixed(3)})</div></div>
      <div class="kpi-cell"><div class="kpi-val">${Number(corpus.heaps_beta || 0).toFixed(3)}</div><div class="kpi-lbl">Hips β (R²=${Number(corpus.heaps_r2 || 0).toFixed(3)})</div></div>
      <div class="kpi-cell"><div class="kpi-val">${fmtPct(corpus.hapax_ratio)}</div><div class="kpi-lbl">Jedinicznych slov</div></div>
    </div>

    <h2 class="wiki-h2">Paralljeljnoje cztjenije</h2>
    <div class="chips" id="bib-tabs">${passages.map((p) => `<button type="button" data-id="${esc(p.id)}" class="${p.id === activeId ? 'btn active' : 'btn'}">${esc(p.title)}</button>`).join('')}</div>
    <div id="bib-body"></div>

    <h2 class="wiki-h2">Kontjekstnyj poisk po korpusu (KWIC)</h2>
    <div class="form-row">
      <input id="kwic-in" type="text" value="svjet" aria-label="Slovo dlja poiska v korpusje" />
      <button type="button" class="btn" id="kwic-go">Iskatj</button>
    </div>
    <div id="kwic-out"></div>

    <details class="wiki-box">
      <summary>Grafiki Cipfa i Hipsa · czastyje slova</summary>
      <div class="box-body">
        ${svgSparkline(zipfPts, 540, 150, 'log10(rang)', 'log10(czastota)')}
        ${svgSparkline(heapsPts, 540, 150, 'slova', 'unikaljnyje')}
        <div class="scroll-x"><table class="wikitable">
          <thead><tr><th>#</th><th>Slovo</th><th>Czastota</th></tr></thead>
          <tbody>${(corpus.top_500_frequencies || []).slice(0, 25).map((f, i) => `
            <tr><td>${i + 1}</td><td><a class="wikilink" href="#/slovo/${encodeURIComponent(f.word)}">${esc(f.word)}</a></td><td>${fmtNum(f.count)}</td></tr>`).join('')}
          </tbody>
        </table></div>
      </div>
    </details>
  `;

  function showPassage(id) {
    activeId = id;
    container.querySelectorAll('#bib-tabs button').forEach((b) => b.classList.toggle('active', b.dataset.id === id));
    const p = passages.find((x) => x.id === id) || passages[0];
    if (!p) return;
    container.querySelector('#bib-body').innerHTML = `
      <p class="dim">${esc(p.reference)}</p>
      <div class="scroll-x"><table class="wikitable">
        <thead><tr><th>Stih</th><th>Synodaljnyj rusinskij</th><th>Ogijenkov rusinskij</th></tr></thead>
        <tbody>${(p.verses || []).map((v) => `
          <tr>
            <th>${v.verse}</th>
            <td>${esc(v.ruthenian_from_ru || '—')}</td>
            <td>${esc(v.ruthenian_from_uk || '—')}</td>
          </tr>`).join('')}
        </tbody>
      </table></div>`;
  }
  container.querySelector('#bib-tabs').onclick = (e) => {
    if (e.target.dataset?.id) showPassage(e.target.dataset.id);
  };
  showPassage(activeId);

  const kwicIn = container.querySelector('#kwic-in');
  const kwicOut = container.querySelector('#kwic-out');
  const verses = corpus.kwic_corpus_verses || [];
  function runKwic() {
    const q = kwicIn.value.trim().toLowerCase();
    if (!q) { kwicOut.innerHTML = ''; return; }
    const hits = verses.filter((v) => v.toLowerCase().includes(q)).slice(0, 15);
    kwicOut.innerHTML = hits.length
      ? `<ol class="def-list">${hits.map((h) => `<li>${markKeyword(h, q, esc)}</li>`).join('')}</ol>`
      : `<p class="dim">Sovpadjenij nje najdjeno.</p>`;
  }
  container.querySelector('#kwic-go').onclick = runKwic;
  runKwic();
}

async function renderComparativeAppendix(container, ctx) {
  const { esc, fmtNum } = ctx;
  const [dial, pie, colex] = await Promise.all([
    ctx.data.loadStation('dialectometry'),
    ctx.data.loadStation('pie_roots'),
    ctx.data.loadStation('colexification'),
  ]);
  const langs = dial.languages || [];
  const mat = dial.swadesh_distance_matrix || dial.full_distance_matrix || [];

  container.innerHTML = `
    <h1 class="article-title"><span>Prilozzjenije:Sravnjenije</span><span class="layer-tag">PIE · Slav.</span></h1>
    <div class="article-sub">Slavjanskaja dialjektomjetrija, izoglossy, praindojevropjejskije korni i koljeksifikacija</div>

    <h2 class="wiki-h2">Dvumjernaja karta slavjanskih jazykov (MDS · ${fmtNum(dial.swadesh_concept_count)} ponjatij)</h2>
    ${svgMdsScatter(dial.mds_swadesh || dial.mds_full || [])}

    <details class="wiki-box" open>
      <summary>Matrica rasstojanij i sravnitjeljnyje izoglossy</summary>
      <div class="box-body">
        <div class="scroll-x"><table class="wikitable">
          <thead><tr><th>Jazyk</th>${langs.map((l) => `<th>${esc(l.slice(0, 6))}</th>`).join('')}</tr></thead>
          <tbody>${langs.map((l, i) => `
            <tr class="${l === 'Rusinskij' ? 'row-accent' : ''}">
              <th>${esc(l)}</th>
              ${(mat[i] || []).map((v) => `<td>${Number(v).toFixed(2)}</td>`).join('')}
            </tr>`).join('')}
          </tbody>
        </table></div>
        <div class="scroll-x"><table class="wikitable">
          <thead><tr><th>Priznak</th><th>Rusinskij</th><th>Russkij</th><th>Ukrainskij</th><th>Poljskij</th><th>Starocjerk.</th></tr></thead>
          <tbody>${(dial.isogloss_matrix || []).map((f) => `
            <tr>
              <th>${esc(f.feature)}</th>
              <td class="bone">${esc(f.values?.Rusinskij || '—')}</td>
              <td>${esc(f.values?.Russkij || '—')}</td>
              <td>${esc(f.values?.Ukrainskij || '—')}</td>
              <td>${esc(f.values?.Poljskij || '—')}</td>
              <td>${esc(f.values?.Starocjerkovnoslavjanskij || '—')}</td>
            </tr>`).join('')}
          </tbody>
        </table></div>
      </div>
    </details>

    <h2 class="wiki-h2">Praindojevropjejskije i prabaltoslavjanskije korni</h2>
    <div class="form-row">
      <input id="pie-f" type="text" placeholder="Filjtr po kornju ili znaczeniju…" aria-label="Filjtr kornjej" />
    </div>
    <div id="pie-tbl"></div>

    <details class="wiki-box">
      <summary>Koljeksifikacija i konkurjencija sinonimov (${fmtNum(colex.total_concepts)} ponjatij)</summary>
      <div class="box-body">
        <div class="scroll-x"><table class="wikitable">
          <thead><tr><th>Ponjatije A</th><th>Ponjatije B</th><th>Vjes</th><th>Obszczije slova</th></tr></thead>
          <tbody>${(colex.colexification_pairs || []).filter((p) => p.concept_a.length > 2 && p.concept_b.length > 2 && p.concept_a !== p.concept_b).slice(0, 25).map((p) => `
            <tr>
              <td>${esc(p.concept_a)}</td><td>${esc(p.concept_b)}</td><td>${p.weight}</td>
              <td>${(p.shared_headwords || []).map((w) => `<a class="wikilink" href="#/slovo/${encodeURIComponent(w)}">${esc(w)}</a>`).join(', ')}</td>
            </tr>`).join('')}
          </tbody>
        </table></div>
      </div>
    </details>
  `;

  const pieIn = container.querySelector('#pie-f');
  const pieBox = container.querySelector('#pie-tbl');
  function renderPie() {
    const q = pieIn.value.trim().toLowerCase();
    const rows = (pie || []).filter((r) => !q ||
      r.pie_root.toLowerCase().includes(q) ||
      r.gloss.toLowerCase().includes(q) ||
      (r.ruthenian_descendants || []).some((w) => w.toLowerCase().includes(q))
    ).slice(0, 40);
    pieBox.innerHTML = `<div class="scroll-x"><table class="wikitable">
      <thead><tr><th>Korjenj PIE</th><th>Znaczenije</th><th>Praslavjanskij</th><th>Rusinskije potomki</th></tr></thead>
      <tbody>${rows.map((r) => `
        <tr>
          <td><code>${esc(r.pie_root)}</code></td>
          <td>${r.gloss ? wikilinkText(r.gloss, esc) : '—'}</td>
          <td class="dim">${esc((r.psl_forms || []).slice(0, 3).join(', ') || '—')}</td>
          <td>${(r.ruthenian_descendants || []).slice(0, 8).map((w) => `<a class="wikilink" href="#/slovo/${encodeURIComponent(w)}">${esc(w)}</a>`).join(', ') || '—'}</td>
        </tr>`).join('')}
      </tbody>
    </table></div>`;
  }
  pieIn.oninput = renderPie;
  renderPie();
}

async function renderColophonAppendix(container, ctx) {
  const { esc, fmtNum, fmtPct } = ctx;
  const [col, pcfp] = await Promise.all([
    ctx.data.loadColophon(),
    ctx.data.loadStation('pcfp_comparison').catch(() => null),
  ]);
  const audit = col.superset_audit || {};
  // In the order of the layers, not of their names.
  const layerOrder = ['S1', 'S1a', 'S2', 'S2m', 'S3', 'S4f', 'S4o', 'S5v', 'S5o'].map((code) => ctx.ui?.layer_short?.[code]);
  const layers = Object.entries(audit.layer_counts || {})
    .sort(([a], [b]) => (layerOrder.indexOf(a) + 1 || 99) - (layerOrder.indexOf(b) + 1 || 99));
  const sources = audit.sources || [];
  const files = col.manifest?.files || [];

  container.innerHTML = `
    <h1 class="article-title"><span>Prilozzjenije:Kolofon</span><span class="layer-tag">${audit.totality_verified ? '✓ POLNOTA' : 'PROVERKA'}</span></h1>
    <div class="article-sub">${esc(col.compiler || 'slovnik-kompiljator')} · shjema ${esc(col.schema_version || '2.0')} · djetjerminirovannaja sborka</div>

    <div class="kpi-strip">
      <div class="kpi-cell"><div class="kpi-val">${fmtNum(audit.total_qru_entries)}</div><div class="kpi-lbl">Statjej v slovarje</div></div>
      <div class="kpi-cell"><div class="kpi-val">${fmtNum(audit.total_qru_unique_headwords)}</div><div class="kpi-lbl">Unikaljnyh slov</div></div>
      <div class="kpi-cell"><div class="kpi-val">${audit.totality_verified ? 'Da (100%)' : 'Njet'}</div><div class="kpi-lbl">Polnota ohvata</div></div>
      <div class="kpi-cell"><div class="kpi-val">${col.manifest?.verified ? 'Da' : 'Njet'}</div><div class="kpi-lbl">Hjeszy SHA-256</div></div>
    </div>

    <h2 class="wiki-h2">Rasprjedjeljenije po pjatim slojam</h2>
    <div class="scroll-x"><table class="wikitable">
      <thead><tr><th>Sloj kompiljaciji</th><th>Statjej</th></tr></thead>
      <tbody>${layers.map(([k, v]) => `<tr><th>${esc(k)}</th><td>${fmtNum(v)}</td></tr>`).join('')}</tbody>
    </table></div>

    ${pcfp ? `
      <h2 class="wiki-h2">Entropija paradigmy (PCFP)</h2>
      <div class="scroll-x"><table class="wikitable">
        <thead><tr><th>Korpus</th><th>Entropija</th><th>Prjedskazujemostj</th></tr></thead>
        <tbody>
          ${pcfp.ruthenian_12cell ? `<tr class="row-accent"><th>Rusinskij (12 kljetok)</th><td>${Number(pcfp.ruthenian_12cell.paradigm_entropy).toFixed(3)} bit</td><td>${fmtPct(pcfp.ruthenian_12cell.average_predictability)}</td></tr>` : ''}
          ${pcfp.ruthenian_24cell ? `<tr class="row-accent"><th>Rusinskij (24 kljetki)</th><td>${Number(pcfp.ruthenian_24cell.paradigm_entropy).toFixed(3)} bit</td><td>${fmtPct(pcfp.ruthenian_24cell.average_predictability)}</td></tr>` : ''}
          ${pcfp.russian_wiktionary_12cell ? `<tr><th>Russkij (12 kljetok)</th><td>${Number(pcfp.russian_wiktionary_12cell.paradigm_entropy).toFixed(3)} bit</td><td>${fmtPct(pcfp.russian_wiktionary_12cell.average_predictability)}</td></tr>` : ''}
          ${pcfp.ukrainian_wiktionary_12cell ? `<tr><th>Ukrainskij (12 kljetok)</th><td>${Number(pcfp.ukrainian_wiktionary_12cell.paradigm_entropy).toFixed(3)} bit</td><td>${fmtPct(pcfp.ukrainian_wiktionary_12cell.average_predictability)}</td></tr>` : ''}
          ${pcfp.polish_wiktionary_12cell ? `<tr><th>Poljskij (12 kljetok)</th><td>${Number(pcfp.polish_wiktionary_12cell.paradigm_entropy).toFixed(3)} bit</td><td>${fmtPct(pcfp.polish_wiktionary_12cell.average_predictability)}</td></tr>` : ''}
        </tbody>
      </table></div>
    ` : ''}

    <details class="wiki-box">
      <summary>Ohvat istocznikov (${sources.length}) i kriptograficzeskij manifjest (${files.length})</summary>
      <div class="box-body">
        <div class="scroll-x"><table class="wikitable">
          <thead><tr><th>Istocznik</th><th>Ljemmy</th><th>Znaczenija</th><th>Propuszczeno form</th></tr></thead>
          <tbody>${sources.map((s) => `
            <tr><th>${esc(s.lang_qru)}</th><td>${fmtNum(s.lemmas_mapped)} / ${fmtNum(s.lemmas_total)}</td><td>${fmtNum(s.senses_mapped)} / ${fmtNum(s.senses_total)}</td><td>${fmtNum(s.form_of_skipped)}</td></tr>`).join('')}
          </tbody>
        </table></div>
        <div class="scroll-x"><table class="wikitable">
          <thead><tr><th>Vhodnoj fajl</th><th>Bajty</th><th>SHA-256</th></tr></thead>
          <tbody>${files.map((f) => `
            <tr><th>${esc(f.label_qru)}</th><td>${fmtNum(f.bytes)}</td><td class="mono dim">${esc((f.sha256 || '').slice(0, 16))}…</td></tr>`).join('')}
          </tbody>
        </table></div>
      </div>
    </details>
  `;
}
