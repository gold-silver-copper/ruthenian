// Slovnik — Osobnoje:Kornjeslov ("Judge the Language" Paninian Root Basis).
// Drives live WASM `kornjeslov_showcase` + `kornjeslov_ablate`, empirical
// `kornjeslov_basis` station data, Latin/Cyrillic toggle, voice playback,
// expandable §8 derivative trees, and localStorage-persisted verdict triage.

import { gramLabel, layerBadgeClass } from './article.js';
import { articleHash } from './data.js';
import { t } from './strings.js';

const STORAGE_KEY = 'slovnik.kornjeslov.verdicts.v1';

let showcaseCache = null;
let basisCache = null;

function loadVerdicts() {
  try {
    const raw = window.localStorage?.getItem(STORAGE_KEY);
    if (!raw) return {};
    const parsed = JSON.parse(raw);
    return parsed && typeof parsed === 'object' ? parsed : {};
  } catch {
    return {};
  }
}

function saveVerdicts(map) {
  try {
    window.localStorage?.setItem(STORAGE_KEY, JSON.stringify(map));
  } catch {
    // Private browsing or quota exceeded: keep in-memory state.
  }
}

function triggerDownload(filename, mime, content) {
  const blob = new Blob([content], { type: mime });
  const url = URL.createObjectURL(blob);
  const a = document.createElement('a');
  a.setAttribute('href', url);
  a.setAttribute('download', filename);
  document.body.appendChild(a);
  a.click();
  a.remove();
  setTimeout(() => URL.revokeObjectURL(url), 1000);
}

function buildMarkdownExport(entries, verdicts) {
  const lines = [`# ${t('route.title.kornjeslov')}`, ''];
  const counts = { keep: 0, rethink: 0, change: 0 };
  for (const e of entries) {
    const v = verdicts[e.id];
    if (v?.status && counts[v.status] !== undefined) counts[v.status] += 1;
  }
  lines.push(`- ✓ ${counts.keep} · ? ${counts.rethink} · ✗ ${counts.change}`, '');
  for (const e of entries) {
    const v = verdicts[e.id];
    if (!v || (!v.status && !v.note)) continue;
    const sym = v.status === 'keep' ? '✓' : v.status === 'rethink' ? '?' : v.status === 'change' ? '✗' : '·';
    const note = v.note ? ` — ${v.note}` : '';
    lines.push(`- ${sym} **${e.ruthenian}** (${e.cyrillic}) \`${e.source_lang}:${e.source_etymon}\` [${e.axis}]${note}`);
  }
  return `${lines.join('\n')}\n`;
}

function buildJsonExport(entries, verdicts) {
  const rows = [];
  for (const e of entries) {
    const v = verdicts[e.id];
    if (!v || (!v.status && !v.note)) continue;
    rows.push({
      id: e.id,
      axis: e.axis,
      ruthenian: e.ruthenian,
      cyrillic: e.cyrillic,
      source_lang: e.source_lang,
      source_etymon: e.source_etymon,
      status: v.status || null,
      note: v.note || '',
    });
  }
  return `${JSON.stringify({ total: entries.length, decisions: rows }, null, 2)}\n`;
}

function renderInflectionStrip(cells, baselineCells, esc) {
  if (!cells?.length) return '';
  const baseMap = new Map((baselineCells || []).map((c) => [c.label, c.form]));
  return `<div class="ks-inflections">${cells.map((c) => {
    const changed = baselineCells && baseMap.get(c.label) !== c.form;
    return `<span class="ks-infl-pill${changed ? ' ks-changed' : ''}">
      <span class="dim">${esc(c.label)}</span>
      <b>${esc(c.form)}</b>
    </span>`;
  }).join('')}</div>`;
}

function renderDerivativeChips(items, baselineItems, esc, limit) {
  if (!items?.length) return '';
  const baseSet = baselineItems ? new Set(baselineItems.map((d) => `${d.rule}|${d.word}`)) : null;
  const slice = limit ? items.slice(0, limit) : items;
  return `<div class="ks-deriv-list">${slice.map((d) => {
    const changed = baseSet && !baseSet.has(`${d.rule}|${d.word}`);
    return `<span class="ks-deriv-chip${changed ? ' ks-changed' : ''}">
      <span class="dim mono">${esc(d.rule)}</span>
      <a class="wikilink" href="${articleHash(d.word)}">${esc(d.word)}</a>
      <button type="button" class="mini-btn speak-btn" data-speak="${esc(d.word)}" aria-pressed="false" aria-label="${esc(d.word)}">♪</button>
    </span>`;
  }).join('')}</div>`;
}

function renderAblationPanel(entry, abl, script, esc) {
  if (!abl) return '';
  const baseForm = script === 'Cyrillic' ? entry.cyrillic : entry.ruthenian;
  const ablForm = script === 'Cyrillic' ? abl.cyrillic : abl.ablated;
  const deltaTag = abl.changed
    ? `<span class="ks-delta-changed">${esc(baseForm)} → <b class="gold">${esc(ablForm)}</b></span>`
    : `<span class="dim">${esc(ablForm)} · ${esc(t('kornjeslov.ablate_same'))}</span>`;
  return `<div class="ks-ablation">
    <div class="ks-ablation-head">
      ${deltaTag}
      <button type="button" class="mini-btn speak-btn" data-speak="${esc(abl.ablated)}" aria-pressed="false" aria-label="${esc(abl.ablated)}">♪</button>
      <span class="dim mono">− ${esc(abl.skipped.join(', '))}</span>
    </div>
    ${renderInflectionStrip(abl.inflections, entry.inflections, esc)}
    ${renderDerivativeChips(abl.derivatives, entry.derivatives, esc, 12)}
  </div>`;
}

function renderCardHtml(entry, state, esc) {
  const { script, verdicts, skips, ablations, expanded } = state;
  const primary = script === 'Cyrillic' ? entry.cyrillic : entry.ruthenian;
  const secondary = script === 'Cyrillic' ? entry.ruthenian : entry.cyrillic;
  const skipSet = skips.get(entry.id) || new Set();
  const abl = skipSet.size ? ablations.get(entry.id) : null;
  const isOpen = expanded.has(entry.id);
  const verdict = verdicts[entry.id] || {};
  const status = verdict.status || '';
  const note = verdict.note || '';

  const doubletHtml = entry.ocs_doublet
    ? `<span class="ks-doublet">
        <span class="dim">§2.6a</span>
        <a class="wikilink" href="${articleHash(entry.ocs_doublet)}"><b>${esc(entry.ocs_doublet)}</b></a>
        <button type="button" class="mini-btn speak-btn" data-speak="${esc(entry.ocs_doublet)}" aria-pressed="false" aria-label="${esc(entry.ocs_doublet)}">♪</button>
      </span>`
    : '';

  const sistersHtml = entry.sisters?.length
    ? `<div class="ks-sisters">
        <span class="ks-lbl">${esc(t('kornjeslov.sisters_lbl'))}:</span>
        ${entry.sisters.map((s) => `<span class="ks-sister"><span class="dim mono">${esc(s.lang)}</span> ${esc(s.form)}</span>`).join('')}
      </div>`
    : '';

  const rulesHtml = entry.steps?.length
    ? `<div class="ks-rules">
        <span class="ks-lbl">${esc(t('kornjeslov.rules_lbl'))}${entry.ablatable ? ` (${esc(t('kornjeslov.ablate_hint'))})` : ''}:</span>
        <div class="chips ks-rule-chips">
          ${entry.steps.map((st) => {
            if (st.ablatable) {
              const off = skipSet.has(st.rule);
              return `<button type="button" data-ks-skip="${esc(st.rule)}" aria-pressed="${off ? 'true' : 'false'}">
                <span>${esc(st.label_qru)}</span>
                <span class="mono ks-step-io">${esc(st.before)}→${esc(st.after)}</span>
              </button>`;
            }
            return `<span class="ks-rule-static">
              <span>${esc(st.label_qru)}</span>
              <span class="mono ks-step-io">${esc(st.before)}→${esc(st.after)}</span>
            </span>`;
          }).join('')}
          ${skipSet.size ? `<button type="button" class="mini-btn" data-ks-reset="1">${esc(t('kornjeslov.ablate_reset'))}</button>` : ''}
        </div>
      </div>`
    : '';

  const chainHtml = entry.chain?.length
    ? `<div class="ks-chain">
        <span class="ks-lbl">${esc(t('kornjeslov.chain_lbl'))}:</span>
        <span class="mono">${esc(entry.ruthenian)}</span>
        ${entry.chain.map((step) => `
          <span class="dim">→</span>
          <span class="dim mono">${esc(step.rule)}</span>
          <a class="wikilink" href="${articleHash(step.word)}"><b>${esc(step.word)}</b></a>
          <button type="button" class="mini-btn speak-btn" data-speak="${esc(step.word)}" aria-pressed="false" aria-label="${esc(step.word)}">♪</button>
        `).join('')}
      </div>`
    : '';

  const treeToggleHtml = entry.derivatives?.length
    ? `<div class="ks-tree-wrap">
        <button type="button" class="mini-btn" data-ks-tree="1" aria-expanded="${isOpen ? 'true' : 'false'}">
          ${esc(isOpen ? t('kornjeslov.hide_tree') : t('kornjeslov.show_tree', { n: entry.derivatives.length }))}
        </button>
        ${isOpen ? renderDerivativeChips(entry.derivatives, null, esc, 0) : ''}
      </div>`
    : '';

  return `<article class="ks-card${status ? ` ks-v-${status}` : ''}" data-root-id="${esc(entry.id)}">
    <header class="ks-card-head">
      <div class="ks-head-left">
        <a class="wikilink ks-headword" href="${articleHash(entry.ruthenian)}">${esc(primary)}</a>
        <button type="button" class="mini-btn speak-btn" data-speak="${esc(entry.ruthenian)}" aria-pressed="false" aria-label="${esc(entry.ruthenian)}">♪</button>
        <span class="dim mono ks-alt-script">${esc(secondary)}</span>
        ${doubletHtml}
      </div>
      <div class="ks-head-meta">
        <span class="layer-tag l-l1">${esc(gramLabel(entry.pos, true))}</span>
        <span class="mono ks-etymon"><span class="dim">${esc(entry.source_lang)}</span> ${esc(entry.source_etymon)}</span>
      </div>
    </header>
    ${sistersHtml}
    ${rulesHtml}
    ${abl ? renderAblationPanel(entry, abl, script, esc) : ''}
    ${renderInflectionStrip(entry.inflections, null, esc)}
    ${chainHtml}
    ${treeToggleHtml}
    <footer class="ks-triage">
      <div class="ks-verdict-btns">
        <button type="button" class="mini-btn ks-vbtn" data-ks-verdict="keep" aria-pressed="${status === 'keep' ? 'true' : 'false'}">${esc(t('kornjeslov.verdict_keep'))}</button>
        <button type="button" class="mini-btn ks-vbtn" data-ks-verdict="rethink" aria-pressed="${status === 'rethink' ? 'true' : 'false'}">${esc(t('kornjeslov.verdict_rethink'))}</button>
        <button type="button" class="mini-btn ks-vbtn" data-ks-verdict="change" aria-pressed="${status === 'change' ? 'true' : 'false'}">${esc(t('kornjeslov.verdict_change'))}</button>
      </div>
      <input type="text" class="ks-note" data-ks-note="1" value="${esc(note)}" placeholder="${esc(t('kornjeslov.note_placeholder'))}" aria-label="${esc(t('kornjeslov.note_placeholder'))}" />
    </footer>
  </article>`;
}

function renderEmpiricalHtml(basis, ctx) {
  const { esc, fmtNum, fmtPct } = ctx;
  if (!basis) {
    return `<div class="said-box dim">${esc(t('kornjeslov.emp_unavailable'))}</div>`;
  }
  const derivedPct = basis.total_entries > 0
    ? (basis.derived_entries / basis.total_entries) * 100
    : 0;
  const layerOrder = ['S1', 'S1a', 'S2', 'S2m', 'S3', 'S4f', 'S4o', 'S5v', 'S5o'];
  const layerPairs = layerOrder
    .filter((k) => (basis.roots_by_layer?.[k] || 0) > 0)
    .map((k) => [k, basis.roots_by_layer[k]]);

  return `
    <h2 class="wiki-h2">${esc(t('kornjeslov.emp_heading'))}</h2>
    <div class="kpi-strip">
      <div class="kpi-cell">
        <div class="kpi-val">${esc(fmtNum(basis.total_entries))}</div>
        <div class="kpi-lbl">${esc(t('kornjeslov.emp_entries'))}</div>
      </div>
      <div class="kpi-cell">
        <div class="kpi-val gold">${esc(fmtNum(basis.irreducible_roots))}</div>
        <div class="kpi-lbl">${esc(t('kornjeslov.emp_roots'))}</div>
      </div>
      <div class="kpi-cell">
        <div class="kpi-val">${esc(fmtNum(basis.derived_entries))} (${esc(fmtPct(derivedPct, 1))})</div>
        <div class="kpi-lbl">${esc(t('kornjeslov.emp_derived'))}</div>
      </div>
    </div>

    <div class="portal-grid">
      <div class="portal-box">
        <h3>${esc(t('kornjeslov.emp_coverage'))}</h3>
        <div class="scroll-x"><table class="wikitable">
          <thead><tr><th>${esc(t('kornjeslov.emp_roots'))}</th><th>${esc(t('kornjeslov.emp_entries'))}</th><th>%</th></tr></thead>
          <tbody>${(basis.coverage_curve || []).map((p) => `
            <tr>
              <td class="mono">${esc(fmtNum(p.top_roots))}</td>
              <td class="mono">${esc(fmtNum(p.entries_covered))}</td>
              <td class="mono gold">${esc(fmtPct(p.pct, 2))}</td>
            </tr>`).join('')}
          </tbody>
        </table></div>
      </div>
      <div class="portal-box">
        <h3>${esc(t('kornjeslov.emp_layers'))}</h3>
        <div class="ks-layer-grid">${layerPairs.map(([code, count]) => `
          <div class="ks-layer-item">
            <span class="layer-tag ${layerBadgeClass(code)}">${esc(code)}</span>
            <span class="mono">${esc(fmtNum(count))}</span>
          </div>`).join('')}
        </div>
      </div>
    </div>

    <div class="scroll-x"><table class="wikitable ks-emp-table">
      <thead><tr>
        <th>#</th>
        <th>${esc(t('common.word'))}</th>
        <th>${esc(t('common.layer'))}</th>
        <th>${esc(t('kornjeslov.emp_col_family'))}</th>
        <th>${esc(t('kornjeslov.emp_col_attested'))}</th>
        <th>${esc(t('kornjeslov.emp_col_rules'))}</th>
      </tr></thead>
      <tbody>${(basis.top_roots || []).map((r, i) => `
        <tr>
          <td class="dim mono">${i + 1}</td>
          <td>
            <a class="wikilink" href="${articleHash(r.root)}"><b>${esc(r.root)}</b></a>
            <button type="button" class="mini-btn speak-btn" data-speak="${esc(r.root)}" aria-pressed="false" aria-label="${esc(r.root)}">♪</button>
            <div class="dim mono ks-emp-etym">${esc(r.pos_qru)}${r.source_etymon ? ` · ${esc(r.source_etymon)}` : ''}</div>
          </td>
          <td><span class="layer-tag ${layerBadgeClass(r.layer)}">${esc(r.layer)}</span></td>
          <td class="mono gold">${esc(fmtNum(r.family_size))}</td>
          <td class="ks-emp-samples">${(r.attested_sample || []).slice(0, 6).map((w) =>
            `<a class="wikilink" href="${articleHash(w)}">${esc(w)}</a>`
          ).join(' · ')}</td>
          <td class="dim mono ks-emp-samples">${(r.rule_sample || []).slice(0, 5).map((w) => esc(w)).join(' · ')}</td>
        </tr>`).join('')}
      </tbody>
    </table></div>
  `;
}

export async function renderKornjeslovSpecial(container, ctx, initialAxis) {
  const { esc } = ctx;
  container.innerHTML = `
    <h1 class="article-title"><span>${esc(t('route.title.kornjeslov'))}</span></h1>
    <div class="article-sub">${esc(t('kornjeslov.sub'))}</div>
    <div class="dim">${esc(t('rail.loading'))}</div>
  `;

  let showcase;
  try {
    showcase = showcaseCache || await ctx.wasm.call('kornjeslov_showcase', {});
    showcaseCache = showcase;
  } catch {
    container.innerHTML = `
      <h1 class="article-title"><span>${esc(t('route.title.kornjeslov'))}</span></h1>
      <div class="err-box">${esc(t('kornjeslov.err'))}</div>
    `;
    return;
  }

  const axes = showcase.axes || [];
  const entries = showcase.entries || [];
  const byId = new Map(entries.map((e) => [e.id, e]));
  const axisIds = new Set(axes.map((a) => a.id));

  const state = {
    axis: initialAxis && (axisIds.has(initialAxis) || initialAxis === 'empirical') ? initialAxis : 'all',
    verdictFilter: 'all',
    script: 'Latin',
    verdicts: loadVerdicts(),
    skips: new Map(),
    ablations: new Map(),
    expanded: new Set(),
  };

  container.innerHTML = `
    <h1 class="article-title">
      <span>${esc(t('route.title.kornjeslov'))}</span>
      <span class="layer-tag l-l1">${entries.length}</span>
    </h1>
    <div class="article-sub">${esc(t('kornjeslov.sub'))}</div>
    <div class="ks-toolbar" id="ks-toolbar"></div>
    <div class="chips ks-axis-tabs" id="ks-axis-tabs"></div>
    <div id="ks-axis-desc" class="dim ks-axis-desc" hidden></div>
    <div id="ks-body"></div>
  `;

  const toolbarEl = container.querySelector('#ks-toolbar');
  const tabsEl = container.querySelector('#ks-axis-tabs');
  const descEl = container.querySelector('#ks-axis-desc');
  const bodyEl = container.querySelector('#ks-body');

  function countVerdicts() {
    let keep = 0;
    let rethink = 0;
    let change = 0;
    for (const e of entries) {
      const s = state.verdicts[e.id]?.status;
      if (s === 'keep') keep += 1;
      else if (s === 'rethink') rethink += 1;
      else if (s === 'change') change += 1;
    }
    return { keep, rethink, change };
  }

  function renderToolbar(flashMsg = '') {
    const c = countVerdicts();
    toolbarEl.innerHTML = `
      <div class="ks-tool-group">
        <span class="dim">${esc(t('kornjeslov.script_lbl'))}:</span>
        <button type="button" class="mini-btn" data-ks-script="Latin" aria-pressed="${state.script === 'Latin' ? 'true' : 'false'}">${esc(t('ui.lang.qru'))} (ASCII)</button>
        <button type="button" class="mini-btn" data-ks-script="Cyrillic" aria-pressed="${state.script === 'Cyrillic' ? 'true' : 'false'}">${esc(t('ui.lang.cu'))}</button>
      </div>
      <div class="ks-tool-group">
        <button type="button" class="mini-btn" data-ks-vfilter="all" aria-pressed="${state.verdictFilter === 'all' ? 'true' : 'false'}">${esc(t('kornjeslov.verdict_all'))} (${entries.length})</button>
        <button type="button" class="mini-btn" data-ks-vfilter="keep" aria-pressed="${state.verdictFilter === 'keep' ? 'true' : 'false'}">✓ ${c.keep}</button>
        <button type="button" class="mini-btn" data-ks-vfilter="rethink" aria-pressed="${state.verdictFilter === 'rethink' ? 'true' : 'false'}">? ${c.rethink}</button>
        <button type="button" class="mini-btn" data-ks-vfilter="change" aria-pressed="${state.verdictFilter === 'change' ? 'true' : 'false'}">✗ ${c.change}</button>
      </div>
      <div class="ks-tool-group">
        <button type="button" class="mini-btn" data-ks-export="md">${esc(t('kornjeslov.export_md'))}</button>
        <button type="button" class="mini-btn" data-ks-export="json">${esc(t('kornjeslov.export_json'))}</button>
        ${(c.keep + c.rethink + c.change) > 0 ? `<button type="button" class="mini-btn" data-ks-clear="1">${esc(t('kornjeslov.clear_verdicts'))}</button>` : ''}
        ${flashMsg ? `<span class="gold mono">${esc(flashMsg)}</span>` : ''}
      </div>
    `;
  }

  function renderAxisTabs() {
    const axisCounts = new Map();
    for (const e of entries) axisCounts.set(e.axis, (axisCounts.get(e.axis) || 0) + 1);
    tabsEl.innerHTML = [
      `<button type="button" data-ks-axis="all" data-on="${state.axis === 'all' ? 1 : 0}">${esc(t('kornjeslov.tab_all'))} (${entries.length})</button>`,
      ...axes.map((a) =>
        `<button type="button" data-ks-axis="${esc(a.id)}" data-on="${state.axis === a.id ? 1 : 0}">${esc(a.title_qru)} (${axisCounts.get(a.id) || 0})</button>`
      ),
      `<button type="button" data-ks-axis="empirical" data-on="${state.axis === 'empirical' ? 1 : 0}">${esc(t('kornjeslov.tab_empirical'))}</button>`,
    ].join('');
  }

  async function renderBody() {
    if (state.axis === 'empirical') {
      descEl.hidden = true;
      if (!basisCache) {
        bodyEl.innerHTML = `<div class="dim">${esc(t('rail.loading'))}</div>`;
        basisCache = await ctx.data.loadStation('kornjeslov_basis').catch(() => null);
      }
      bodyEl.innerHTML = renderEmpiricalHtml(basisCache, ctx);
      return;
    }

    const activeAxis = axes.find((a) => a.id === state.axis);
    if (activeAxis) {
      descEl.textContent = activeAxis.desc_qru;
      descEl.hidden = false;
    } else {
      descEl.hidden = true;
    }

    const filtered = entries.filter((e) => {
      if (state.axis !== 'all' && e.axis !== state.axis) return false;
      if (state.verdictFilter !== 'all') {
        const st = state.verdicts[e.id]?.status || '';
        if (st !== state.verdictFilter) return false;
      }
      return true;
    });

    bodyEl.innerHTML = `<div class="ks-list">${filtered.map((e) => renderCardHtml(e, state, esc)).join('')}</div>`;
  }

  function rerenderSingleCard(id) {
    const entry = byId.get(id);
    const oldEl = bodyEl.querySelector(`article[data-root-id="${id}"]`);
    if (!entry || !oldEl) return;
    const tmp = document.createElement('div');
    tmp.innerHTML = renderCardHtml(entry, state, esc);
    const fresh = tmp.firstElementChild;
    if (fresh) oldEl.replaceWith(fresh);
  }

  toolbarEl.addEventListener('click', (e) => {
    const btn = e.target.closest('button');
    if (!btn) return;
    if (btn.dataset.ksScript) {
      state.script = btn.dataset.ksScript;
      renderToolbar();
      renderBody();
    } else if (btn.dataset.ksVfilter) {
      state.verdictFilter = btn.dataset.ksVfilter;
      if (state.axis === 'empirical') state.axis = 'all';
      renderToolbar();
      renderAxisTabs();
      renderBody();
    } else if (btn.dataset.ksExport === 'md') {
      const md = buildMarkdownExport(entries, state.verdicts);
      triggerDownload('kornjeslov-decisions.md', 'text/markdown;charset=utf-8', md);
      navigator.clipboard?.writeText?.(md).catch(() => {});
      renderToolbar(t('kornjeslov.exported'));
    } else if (btn.dataset.ksExport === 'json') {
      const js = buildJsonExport(entries, state.verdicts);
      triggerDownload('kornjeslov-decisions.json', 'application/json', js);
      navigator.clipboard?.writeText?.(js).catch(() => {});
      renderToolbar(t('kornjeslov.exported'));
    } else if (btn.dataset.ksClear) {
      state.verdicts = {};
      saveVerdicts(state.verdicts);
      renderToolbar();
      renderBody();
    }
  });

  tabsEl.addEventListener('click', (e) => {
    const btn = e.target.closest('button[data-ks-axis]');
    if (!btn) return;
    state.axis = btn.dataset.ksAxis;
    renderAxisTabs();
    renderBody();
  });

  bodyEl.addEventListener('click', async (e) => {
    const card = e.target.closest('article[data-root-id]');
    if (!card) return;
    const id = card.dataset.rootId;

    const skipBtn = e.target.closest('button[data-ks-skip]');
    if (skipBtn) {
      const rule = skipBtn.dataset.ksSkip;
      const set = state.skips.get(id) || new Set();
      if (set.has(rule)) set.delete(rule);
      else set.add(rule);
      state.skips.set(id, set);
      if (set.size === 0) {
        state.ablations.delete(id);
        rerenderSingleCard(id);
      } else {
        try {
          const abl = await ctx.wasm.call('kornjeslov_ablate', { id, skip: [...set] });
          state.ablations.set(id, abl);
        } catch {
          state.ablations.delete(id);
        }
        rerenderSingleCard(id);
      }
      return;
    }

    if (e.target.closest('button[data-ks-reset]')) {
      state.skips.delete(id);
      state.ablations.delete(id);
      rerenderSingleCard(id);
      return;
    }

    if (e.target.closest('button[data-ks-tree]')) {
      if (state.expanded.has(id)) state.expanded.delete(id);
      else state.expanded.add(id);
      rerenderSingleCard(id);
      return;
    }

    const vBtn = e.target.closest('button[data-ks-verdict]');
    if (vBtn) {
      const next = vBtn.dataset.ksVerdict;
      const cur = state.verdicts[id] || { status: '', note: '' };
      cur.status = cur.status === next ? '' : next;
      if (!cur.status && !cur.note) delete state.verdicts[id];
      else state.verdicts[id] = cur;
      saveVerdicts(state.verdicts);
      renderToolbar();
      if (state.verdictFilter !== 'all') renderBody();
      else rerenderSingleCard(id);
    }
  });

  bodyEl.addEventListener('input', (e) => {
    const inp = e.target.closest('input[data-ks-note]');
    if (!inp) return;
    const card = inp.closest('article[data-root-id]');
    if (!card) return;
    const id = card.dataset.rootId;
    const cur = state.verdicts[id] || { status: '', note: '' };
    cur.note = inp.value;
    if (!cur.status && !cur.note) delete state.verdicts[id];
    else state.verdicts[id] = cur;
    saveVerdicts(state.verdicts);
  });

  renderToolbar();
  renderAxisTabs();
  await renderBody();
}
