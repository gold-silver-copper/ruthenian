// Slovnik — Compact encyclopedic appendices.
// Preserves all analytical datasets (Grammar/Typology/FST, Bible/Corpus/KWIC,
// PIE/Dialectometry/Colexification, PCFP/Flexion/Colophon) in dense tables.

import { wikilinkText } from './article.js';
import { renderColexGraphSvg } from './atlas.js';
import { articleHash, articleLabel } from './data.js';
import { renderGrammar } from './grammar.js';
import { appendixHash, appendixKey, t } from './strings.js';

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
  const qruName = t('ui.lang.qru');
  return `<div class="svg-frame"><svg viewBox="0 0 ${width} ${height}" width="${width}" height="${height}">
    <rect x="${pad}" y="${pad}" width="${width - 2 * pad}" height="${height - 2 * pad}" fill="none" stroke="#3d3b38" stroke-width="1"/>
    ${points.map((p) => {
      const cx = sx(p.x).toFixed(1);
      const cy = sy(p.y).toFixed(1);
      const label = p.name || p.label || '';
      const isQru = label === qruName;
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

export async function renderAppendix(container, ctx, name, param) {
  const activeKey = ['grammatika', 'tipologija', 'biblija', 'sravnjenije', 'kolofon'].includes(name)
    ? name
    : appendixKey(name);

  ctx.setTabs?.([
    { label: t('route.appendix.grammatika'), hash: appendixHash('grammatika'), active: activeKey === 'grammatika' },
    { label: t('route.appendix.tipologija'), hash: appendixHash('tipologija'), active: activeKey === 'tipologija' },
    { label: t('route.appendix.biblija'), hash: appendixHash('biblija'), active: activeKey === 'biblija' },
    { label: t('route.appendix.sravnjenije'), hash: appendixHash('sravnjenije'), active: activeKey === 'sravnjenije' },
    { label: t('route.appendix.kolofon'), hash: appendixHash('kolofon'), active: activeKey === 'kolofon' },
  ]);

  if (activeKey === 'grammatika') await renderGrammar(container, ctx, param);
  else if (activeKey === 'tipologija') await renderTypologyAppendix(container, ctx);
  else if (activeKey === 'biblija') await renderBibleAppendix(container, ctx);
  else if (activeKey === 'sravnjenije') await renderComparativeAppendix(container, ctx);
  else await renderColophonAppendix(container, ctx);
}

async function renderTypologyAppendix(container, ctx) {
  const { esc, fmtNum, fmtPct } = ctx;
  const typ = await ctx.data.loadStation('typology');
  const langs = typ.typology?.languages || [];
  const nouns = typ.typology?.ruthenian_nouns || [];
  const fst = typ.fst_complexity || {};
  const qruName = t('ui.lang.qru');

  container.innerHTML = `
    <h1 class="article-title"><span>${esc(t('route.title.tipologija'))}</span></h1>
    <div class="article-sub">${esc(t('appendix.typo.sub'))}</div>

    <h2 class="wiki-h2">${esc(t('appendix.typo.cmp_heading'))}</h2>
    <div class="scroll-x"><table class="wikitable">
      <thead><tr><th>${esc(t('appendix.typo.col_lang'))}</th><th>${esc(t('appendix.typo.col_cases'))}</th><th>${esc(t('appendix.typo.col_numbers'))}</th><th>${esc(t('appendix.typo.col_genders'))}</th><th>${esc(t('appendix.typo.col_articles'))}</th><th>${esc(t('appendix.typo.col_stress'))}</th><th>${esc(t('appendix.typo.col_cells'))}</th></tr></thead>
      <tbody>${langs.map((l) => `
        <tr class="${l.language === qruName ? 'row-accent' : ''}">
          <th>${esc(l.language)}</th><td>${l.noun_cases}</td><td>${l.noun_numbers}</td><td>${l.genders}</td>
          <td>${esc(l.articles ? t('common.yes') : t('common.no'))}</td><td>${esc(l.stress)}</td><td>${l.noun_slots}</td>
        </tr>`).join('')}
      </tbody>
    </table></div>

    <h2 class="wiki-h2">${esc(t('appendix.typo.sync_heading'))}</h2>
    <div class="scroll-x"><table class="wikitable">
      <thead><tr><th>${esc(t('common.word'))}</th><th>${esc(t('appendix.typo.col_num_tri'))}</th><th>${esc(t('appendix.typo.col_distinct'))}</th><th>${esc(t('appendix.typo.col_sync'))}</th></tr></thead>
      <tbody>${nouns.map((n) => `
        <tr>
          <td><a class="wikilink" href="${articleHash(n.lemma)}"><b>${esc(n.lemma)}</b></a></td>
          <td>${esc((n.by_number || []).join(' / '))}</td>
          <td>${n.distinct_forms}</td>
          <td>${fmtPct(n.syncretism)}</td>
        </tr>`).join('')}
      </tbody>
    </table></div>

    <h2 class="wiki-h2">${esc(t('appendix.typo.fst_heading'))}</h2>
    <div class="scroll-x"><table class="wikitable">
      <thead><tr><th>${esc(t('appendix.typo.col_automaton'))}</th><th>${esc(t('appendix.typo.col_states'))}</th><th>${esc(t('appendix.typo.col_transitions'))}</th><th>${esc(t('appendix.typo.col_classes'))}</th></tr></thead>
      <tbody>
        <tr class="row-accent"><th>${esc(t('appendix.typo.row_qru_nouns'))}</th><td>${fmtNum(fst.ruthenian_nouns?.states)}</td><td>${fmtNum(fst.ruthenian_nouns?.transitions)}</td><td>${fmtNum(fst.ruthenian_nouns?.classes)}</td></tr>
        <tr class="row-accent"><th>${esc(t('appendix.typo.row_qru_verbs'))}</th><td>${fmtNum(fst.ruthenian_verbs?.states)}</td><td>${fmtNum(fst.ruthenian_verbs?.transitions)}</td><td>${fmtNum(fst.ruthenian_verbs?.classes)}</td></tr>
        <tr><th>${esc(t('appendix.typo.row_ru_nouns'))}</th><td>—</td><td>—</td><td>${fmtNum(fst.russian_nouns?.classes)}</td></tr>
        <tr><th>${esc(t('appendix.typo.row_ru_verbs'))}</th><td>—</td><td>—</td><td>${fmtNum(fst.russian_verbs?.classes)}</td></tr>
      </tbody>
    </table></div>
    <p class="dim">${esc(t('appendix.typo.fst_note'))}</p>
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
    <h1 class="article-title"><span>${esc(t('route.title.biblija'))}</span><span class="layer-tag">${esc(t('appendix.bible.tag', { n: fmtNum(corpus.total_tokens) }))}</span></h1>
    <div class="article-sub">${esc(t('appendix.bible.sub'))}</div>

    <div class="kpi-strip">
      <div class="kpi-cell"><div class="kpi-val">${fmtNum(corpus.total_tokens)}</div><div class="kpi-lbl">${esc(t('appendix.bible.kpi_tokens'))}</div></div>
      <div class="kpi-cell"><div class="kpi-val">${fmtNum(corpus.total_types)}</div><div class="kpi-lbl">${esc(t('appendix.bible.kpi_types'))}</div></div>
      <div class="kpi-cell"><div class="kpi-val">${Number(corpus.zipf_alpha || 0).toFixed(3)}</div><div class="kpi-lbl">${esc(t('appendix.bible.kpi_zipf', { r2: Number(corpus.zipf_r2 || 0).toFixed(3) }))}</div></div>
      <div class="kpi-cell"><div class="kpi-val">${Number(corpus.heaps_beta || 0).toFixed(3)}</div><div class="kpi-lbl">${esc(t('appendix.bible.kpi_heaps', { r2: Number(corpus.heaps_r2 || 0).toFixed(3) }))}</div></div>
      <div class="kpi-cell"><div class="kpi-val">${fmtPct(corpus.hapax_ratio)}</div><div class="kpi-lbl">${esc(t('appendix.bible.kpi_hapax'))}</div></div>
    </div>

    <h2 class="wiki-h2">${esc(t('appendix.bible.read_heading'))}</h2>
    <div class="chips" id="bib-tabs">${passages.map((p) => `<button type="button" data-id="${esc(p.id)}" class="${p.id === activeId ? 'btn active' : 'btn'}">${esc(p.title)}</button>`).join('')}</div>
    <div id="bib-body"></div>

    <h2 class="wiki-h2">${esc(t('appendix.bible.kwic_heading'))}</h2>
    <div class="form-row">
      <input id="kwic-in" type="text" value="svjet" aria-label="${esc(t('appendix.bible.kwic_aria'))}" />
      <button type="button" class="btn" id="kwic-go">${esc(t('appendix.bible.kwic_btn'))}</button>
    </div>
    <div id="kwic-out"></div>

    <details class="wiki-box">
      <summary>${esc(t('appendix.bible.charts_summary'))}</summary>
      <div class="box-body">
        ${svgSparkline(zipfPts, 540, 150, esc(t('appendix.bible.axis_rank')), esc(t('appendix.bible.axis_freq')))}
        ${svgSparkline(heapsPts, 540, 150, esc(t('appendix.bible.axis_words')), esc(t('appendix.bible.axis_unique')))}
        <div class="scroll-x"><table class="wikitable">
          <thead><tr><th>#</th><th>${esc(t('common.word'))}</th><th>${esc(t('appendix.bible.col_freq'))}</th></tr></thead>
          <tbody>${(corpus.top_500_frequencies || []).slice(0, 25).map((f, i) => `
            <tr><td>${i + 1}</td><td><a class="wikilink" href="${articleHash(f.word)}">${esc(f.word)}</a></td><td>${fmtNum(f.count)}</td></tr>`).join('')}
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
        <thead><tr><th>${esc(t('appendix.bible.col_verse'))}</th><th>${esc(t('appendix.bible.col_synodal'))}</th><th>${esc(t('appendix.bible.col_ogienko'))}</th></tr></thead>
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
      : `<p class="dim">${esc(t('appendix.bible.kwic_empty'))}</p>`;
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
  const qruName = t('ui.lang.qru');

  const link = ({ word, h }) => `<a class="wikilink" href="${articleHash(word, h)}">${esc(articleLabel(word, h))}</a>`;
  const layer = ({ layer }) => `<span class="layer-tag" title="${esc(ctx.layerLabel(layer))}">${esc(layer)}</span>`;
  const rows = (colex.synonym_layer_showcase || []).filter(row => row.head);

  container.innerHTML = `
    <h1 class="article-title"><span>${esc(t('route.title.sravnjenije'))}</span><span class="layer-tag">${esc(t('appendix.cmp.tag'))}</span></h1>
    <div class="article-sub">${esc(t('appendix.cmp.sub'))}</div>

    <h2 class="wiki-h2">${esc(t('appendix.cmp.mds_heading', { n: fmtNum(dial.swadesh_concept_count) }))}</h2>
    ${svgMdsScatter(dial.mds_swadesh || dial.mds_full || [])}

    <details class="wiki-box" open>
      <summary>${esc(t('appendix.cmp.matrix_summary'))}</summary>
      <div class="box-body">
        <div class="scroll-x"><table class="wikitable">
          <thead><tr><th>${esc(t('appendix.typo.col_lang'))}</th>${langs.map((l) => `<th>${esc(l.slice(0, 6))}</th>`).join('')}</tr></thead>
          <tbody>${langs.map((l, i) => `
            <tr class="${l === qruName ? 'row-accent' : ''}">
              <th>${esc(l)}</th>
              ${(mat[i] || []).map((v) => `<td>${Number(v).toFixed(2)}</td>`).join('')}
            </tr>`).join('')}
          </tbody>
        </table></div>
        <div class="scroll-x"><table class="wikitable">
          <thead><tr><th>${esc(t('appendix.cmp.col_feature'))}</th><th>${esc(t('ui.lang.qru'))}</th><th>${esc(t('ui.lang.ru'))}</th><th>${esc(t('ui.lang.uk'))}</th><th>${esc(t('ui.lang.pl'))}</th><th>${esc(t('appendix.cmp.col_cu_short'))}</th></tr></thead>
          <tbody>${(dial.isogloss_matrix || []).map((f) => {
            const vals = f.values || {};
            const pick = (keys) => keys.map((k) => vals[k]).find(Boolean) || '—';
            return `
            <tr>
              <th>${esc(f.feature)}</th>
              <td class="bone">${esc(pick([t('ui.lang.qru')]))}</td>
              <td>${esc(pick([t('ui.lang.ru')]))}</td>
              <td>${esc(pick([t('ui.lang.uk'), 'Ukrainskij']))}</td>
              <td>${esc(pick([t('ui.lang.pl'), 'Poljskij']))}</td>
              <td>${esc(pick([t('ui.lang.cu'), 'Starocjerkovnoslavjanskij']))}</td>
            </tr>`;
          }).join('')}
          </tbody>
        </table></div>
      </div>
    </details>

    <h2 class="wiki-h2">${esc(t('appendix.cmp.pie_heading'))}</h2>
    <div class="form-row">
      <input id="pie-f" type="text" placeholder="${esc(t('appendix.cmp.pie_placeholder'))}" aria-label="${esc(t('appendix.cmp.pie_aria'))}" />
    </div>
    <div id="pie-tbl"></div>

    <details class="wiki-box" id="synonyms" open>
      <summary>${esc(t('appendix.cmp.col_synonyms'))}</summary>
      <div class="box-body scroll-x"><table class="wikitable">
        <thead><tr><th>${esc(t('common.word'))}</th><th>${esc(t('common.layer'))}</th><th>${esc(t('appendix.cmp.col_synonyms'))}</th></tr></thead>
        <tbody>${rows.map(({ head, candidates }) => `
          <tr><th>${link(head)}</th><td>${layer(head)}</td>
            <td>${candidates.map(c => `${link(c)} ${layer(c)}`).join(', ')}</td></tr>`).join('')}
        </tbody>
      </table></div>
    </details>

    <details class="wiki-box">
      <summary>${esc(t('appendix.cmp.colex_summary', { n: fmtNum(colex.total_concepts) }))}</summary>
      <div class="box-body">
        ${(() => {
          const pairs = (colex.colexification_pairs || []).filter((p) => p.concept_a.length > 2 && p.concept_b.length > 2 && p.concept_a !== p.concept_b);
          return `${renderColexGraphSvg(pairs, esc)}
        <div class="scroll-x"><table class="wikitable">
          <thead><tr><th>${esc(t('appendix.cmp.col_concept_a'))}</th><th>${esc(t('appendix.cmp.col_concept_b'))}</th><th>${esc(t('appendix.cmp.col_weight'))}</th><th>${esc(t('appendix.cmp.col_shared'))}</th></tr></thead>
          <tbody>${pairs.slice(0, 25).map((p) => `
            <tr>
              <td>${esc(p.concept_a)}</td><td>${esc(p.concept_b)}</td><td>${p.weight}</td>
              <td>${(p.shared_headwords || []).map((w) => `<a class="wikilink" href="${articleHash(w)}">${esc(w)}</a>`).join(', ')}</td>
            </tr>`).join('')}
          </tbody>
        </table></div>`;
        })()}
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
      <thead><tr><th>${esc(t('appendix.cmp.col_pie_root'))}</th><th>${esc(t('common.meaning'))}</th><th>${esc(t('appendix.cmp.col_psl'))}</th><th>${esc(t('appendix.cmp.col_descendants'))}</th></tr></thead>
      <tbody>${rows.map((r) => `
        <tr>
          <td><code>${esc(r.pie_root)}</code></td>
          <td>${r.gloss ? wikilinkText(r.gloss, esc) : '—'}</td>
          <td class="dim">${esc((r.psl_forms || []).slice(0, 3).join(', ') || '—')}</td>
          <td>${(r.ruthenian_descendants || []).slice(0, 8).map((w) => `<a class="wikilink" href="${articleHash(w)}">${esc(w)}</a>`).join(', ') || '—'}</td>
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
  const layerOrder = ['S1', 'S1a', 'S2', 'S2m', 'S3', 'S4f', 'S4o', 'S5v', 'S5o'].map((code) => ctx.ui?.layer_short?.[code]);
  const layers = Object.entries(audit.layer_counts || {})
    .sort(([a], [b]) => (layerOrder.indexOf(a) + 1 || 99) - (layerOrder.indexOf(b) + 1 || 99));
  const sources = audit.sources || [];
  const files = col.manifest?.files || [];
  const bitUnit = t('appendix.col.unit_bit');

  container.innerHTML = `
    <h1 class="article-title"><span>${esc(t('route.title.kolofon'))}</span><span class="layer-tag">${esc(audit.totality_verified ? t('appendix.col.tag_ok') : t('appendix.col.tag_check'))}</span></h1>
    <div class="article-sub">${esc(t('appendix.col.sub', { compiler: col.compiler || t('appendix.col.compiler_default'), schema: col.schema_version || '2.0' }))}</div>

    <div class="kpi-strip">
      <div class="kpi-cell"><div class="kpi-val">${fmtNum(audit.total_qru_entries)}</div><div class="kpi-lbl">${esc(t('appendix.col.kpi_entries'))}</div></div>
      <div class="kpi-cell"><div class="kpi-val">${fmtNum(audit.total_qru_unique_headwords)}</div><div class="kpi-lbl">${esc(t('appendix.bible.kpi_types'))}</div></div>
      <div class="kpi-cell"><div class="kpi-val">${esc(audit.totality_verified ? t('appendix.col.kpi_yes_full') : t('common.no'))}</div><div class="kpi-lbl">${esc(t('appendix.col.kpi_coverage'))}</div></div>
      <div class="kpi-cell"><div class="kpi-val">${esc(col.manifest?.verified ? t('common.yes') : t('common.no'))}</div><div class="kpi-lbl">${esc(t('appendix.col.kpi_hashes'))}</div></div>
    </div>

    <h2 class="wiki-h2">${esc(t('appendix.col.layers_heading'))}</h2>
    <div class="scroll-x"><table class="wikitable">
      <thead><tr><th>${esc(t('appendix.col.col_layer'))}</th><th>${esc(t('appendix.col.col_entries'))}</th></tr></thead>
      <tbody>${layers.map(([k, v]) => `<tr><th>${esc(k)}</th><td>${fmtNum(v)}</td></tr>`).join('')}</tbody>
    </table></div>

    ${pcfp ? `
      <h2 class="wiki-h2">${esc(t('appendix.col.pcfp_heading'))}</h2>
      <div class="scroll-x"><table class="wikitable">
        <thead><tr><th>${esc(t('appendix.col.col_corpus'))}</th><th>${esc(t('appendix.col.col_entropy'))}</th><th>${esc(t('appendix.col.col_pred'))}</th></tr></thead>
        <tbody>
          ${pcfp.ruthenian_12cell ? `<tr class="row-accent"><th>${esc(t('appendix.col.row_qru_12'))}</th><td>${Number(pcfp.ruthenian_12cell.paradigm_entropy).toFixed(3)} ${esc(bitUnit)}</td><td>${fmtPct(pcfp.ruthenian_12cell.average_predictability)}</td></tr>` : ''}
          ${pcfp.ruthenian_24cell ? `<tr class="row-accent"><th>${esc(t('appendix.col.row_qru_24'))}</th><td>${Number(pcfp.ruthenian_24cell.paradigm_entropy).toFixed(3)} ${esc(bitUnit)}</td><td>${fmtPct(pcfp.ruthenian_24cell.average_predictability)}</td></tr>` : ''}
          ${pcfp.russian_wiktionary_12cell ? `<tr><th>${esc(t('appendix.col.row_ru_12'))}</th><td>${Number(pcfp.russian_wiktionary_12cell.paradigm_entropy).toFixed(3)} ${esc(bitUnit)}</td><td>${fmtPct(pcfp.russian_wiktionary_12cell.average_predictability)}</td></tr>` : ''}
          ${pcfp.ukrainian_wiktionary_12cell ? `<tr><th>${esc(t('appendix.col.row_uk_12'))}</th><td>${Number(pcfp.ukrainian_wiktionary_12cell.paradigm_entropy).toFixed(3)} ${esc(bitUnit)}</td><td>${fmtPct(pcfp.ukrainian_wiktionary_12cell.average_predictability)}</td></tr>` : ''}
          ${pcfp.polish_wiktionary_12cell ? `<tr><th>${esc(t('appendix.col.row_pl_12'))}</th><td>${Number(pcfp.polish_wiktionary_12cell.paradigm_entropy).toFixed(3)} ${esc(bitUnit)}</td><td>${fmtPct(pcfp.polish_wiktionary_12cell.average_predictability)}</td></tr>` : ''}
        </tbody>
      </table></div>
    ` : ''}

    <details class="wiki-box">
      <summary>${esc(t('appendix.col.manifest_summary', { sources: sources.length, files: files.length }))}</summary>
      <div class="box-body">
        <div class="scroll-x"><table class="wikitable">
          <thead><tr><th>${esc(t('appendix.col.col_source'))}</th><th>${esc(t('appendix.col.col_lemmas'))}</th><th>${esc(t('appendix.col.col_senses'))}</th><th>${esc(t('appendix.col.col_skipped'))}</th></tr></thead>
          <tbody>${sources.map((s) => `
            <tr><th>${esc(s.lang_qru)}</th><td>${fmtNum(s.lemmas_mapped)} / ${fmtNum(s.lemmas_total)}</td><td>${fmtNum(s.senses_mapped)} / ${fmtNum(s.senses_total)}</td><td>${fmtNum(s.form_of_skipped)}</td></tr>`).join('')}
          </tbody>
        </table></div>
        <div class="scroll-x"><table class="wikitable">
          <thead><tr><th>${esc(t('appendix.col.col_file'))}</th><th>${esc(t('appendix.col.col_bytes'))}</th><th>SHA-256</th></tr></thead>
          <tbody>${files.map((f) => `
            <tr><th>${esc(f.label_qru)}</th><td>${fmtNum(f.bytes)}</td><td class="mono dim">${esc((f.sha256 || '').slice(0, 16))}…</td></tr>`).join('')}
          </tbody>
        </table></div>
      </div>
    </details>
  `;
}
