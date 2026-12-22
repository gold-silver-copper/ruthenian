// Slovnik — Compact encyclopedic appendices.
// Grammar, the parallel Bible with a word search, and the colophon.

import { wikilinkText } from './article.js';
import { renderGrammar } from './grammar.js';
import { appendixHash, appendixKey, t } from './strings.js';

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
  const activeKey = ['grammatika', 'biblija', 'kolofon'].includes(name)
    ? name
    : appendixKey(name);

  ctx.setTabs?.([
    { label: t('route.appendix.grammatika'), hash: appendixHash('grammatika'), active: activeKey === 'grammatika' },
    { label: t('route.appendix.biblija'), hash: appendixHash('biblija'), active: activeKey === 'biblija' },
    { label: t('route.appendix.kolofon'), hash: appendixHash('kolofon'), active: activeKey === 'kolofon' },
  ]);

  if (activeKey === 'grammatika') await renderGrammar(container, ctx, param);
  else if (activeKey === 'biblija') await renderBibleAppendix(container, ctx);
  else await renderColophonAppendix(container, ctx);
}

async function renderBibleAppendix(container, ctx) {
  const { esc } = ctx;
  const bible = await ctx.data.loadStation('bible_parallel');
  const passages = bible.passages || [];
  let activeId = passages[0]?.id || '';

  container.innerHTML = `
    <h1 class="article-title"><span>${esc(t('route.title.biblija'))}</span></h1>
    <div class="article-sub">${esc(t('appendix.bible.sub'))}</div>

    <h2 class="wiki-h2">${esc(t('appendix.bible.read_heading'))}</h2>
    <div class="chips" id="bib-tabs">${passages.map((p) => `<button type="button" data-id="${esc(p.id)}" class="${p.id === activeId ? 'btn active' : 'btn'}">${esc(p.title)}</button>`).join('')}</div>
    <div id="bib-body"></div>

    <h2 class="wiki-h2">${esc(t('appendix.bible.kwic_heading'))}</h2>
    <div class="form-row">
      <input id="kwic-in" type="text" value="svjet" aria-label="${esc(t('appendix.bible.kwic_aria'))}" />
      <button type="button" class="btn" id="kwic-go">${esc(t('appendix.bible.kwic_btn'))}</button>
    </div>
    <div id="kwic-out"></div>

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
  async function runKwic() {
    const q = kwicIn.value.trim().toLowerCase();
    if (!q) { kwicOut.innerHTML = ''; return; }
    const hits = await ctx.data.loadCorpusMatches(q).catch(() => []);
    kwicOut.innerHTML = hits.length
      ? `<ol class="def-list">${hits.map(([ref, verse]) => `<li><span class="dim">${esc(ref)}</span> ${markKeyword(verse, q, esc)}</li>`).join('')}</ol>`
      : `<p class="dim">${esc(t('appendix.bible.kwic_empty'))}</p>`;
  }
  container.querySelector('#kwic-go').onclick = runKwic;
  runKwic();
}

async function renderColophonAppendix(container, ctx) {
  const { esc, fmtNum } = ctx;
  const col = await ctx.data.loadColophon();
  const audit = col.superset_audit || {};
  const layerOrder = ['S1', 'S1a', 'S2', 'S2m', 'S3', 'S4f', 'S4o', 'S5v', 'S5o'].map((code) => ctx.ui?.layer_short?.[code]);
  const layers = Object.entries(audit.layer_counts || {})
    .sort(([a], [b]) => (layerOrder.indexOf(a) + 1 || 99) - (layerOrder.indexOf(b) + 1 || 99));
  const sources = audit.sources || [];
  const files = col.manifest?.files || [];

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
