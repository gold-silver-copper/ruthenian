// Slovnik — the root and the way of a word.
//
// Every entry carries its root and the steps that lead to it: `rel|lang|form|affixes`
// (`af|la|vīsus|-tiō`). A root page gathers all ways into Ruthenian: inherited
// words, borrowings by the languages they came through, and kin under the same
// Indo-European root. The compiler (`families.rs`) computes all of it.

import { articleHash, articleLabel } from './data.js';
import { specialHash, t } from './strings.js';

const SHARDS = 1024;
const KIND = { i: 'root.kind.inherited', b: 'root.kind.borrowed', u: 'root.kind.unknown' };
const REL = { inh: 'root.rel.inh', bor: 'root.rel.bor', der: 'root.rel.der', af: 'root.rel.af', var: 'root.rel.var', cog: 'root.rel.cog' };

export const isEtymonId = (id) => /^[A-Za-z-]+:./.test(String(id || ''));
export const etymonHash = (id) => specialHash('korjenj', id);

// Names the compiler derives for the languages the interface itself does not name.
let langNames = {};
export async function loadLangNames(ctx) {
  langNames = await ctx.data.loadStation('langs').catch(() => null) || {};
}

export function langLabel(code) {
  const label = t(`ui.lang.${code}`);
  return label.startsWith('ui.lang.') ? langNames[code] || code : label;
}

// FNV-1a over UTF-8, as `families::shard` does.
function shard(id) {
  let h = 0x811c9dc5;
  for (const b of new TextEncoder().encode(id)) h = Math.imul(h ^ b, 0x01000193) >>> 0;
  return h % SHARDS;
}

export async function loadEtymon(ctx, id) {
  const file = await ctx.data.loadStation(`etymons/${shard(id)}`).catch(() => null);
  return file?.[id] || null;
}

const rootText = (id) => {
  const at = id.indexOf(':');
  const lang = id.slice(0, at);
  return { lang, form: `${lang.endsWith('-pro') ? '*' : ''}${id.slice(at + 1)}` };
};

function formLink(id, esc, linked = true) {
  const { lang, form } = rootText(id);
  const body = `<b lang="${esc(lang)}">${esc(form)}</b>`;
  return linked ? `<a class="wikilink" href="${etymonHash(id)}">${body}</a>` : body;
}

export function rootLink(id, esc, linked = true) {
  const { lang } = rootText(id);
  return `${formLink(id, esc, linked)} <span class="dim">${esc(langLabel(lang))}</span>`;
}

function stepHtml(step, esc) {
  const [rel, lang, form, affixes] = step.split('|');
  return `<li><span class="dim">${esc(t(REL[rel] || REL.der))}</span>
    <span class="dim">${esc(langLabel(lang))}:</span> <b lang="${esc(lang)}">${esc(form)}</b>${affixes ? ` <b class="mono gold">${esc(affixes)}</b>` : ''}</li>`;
}

const pathHtml = (path, esc) => `<ol class="root-steps">${path.map((s) => stepHtml(s, esc)).join('')}</ol>`;

// The etymology of one entry: kind of root, the root itself, the way to it.
export function originHtml(entry, esc, fmtNum) {
  const o = entry.origin;
  if (!o) return '';
  const roots = o.r || [];
  const guess = o.w ? ` · <span class="gold">${esc(t('root.by_rule'))} ${o.w}%</span>${o.law ? ` <span class="mono dim">${esc(o.law)}</span>` : ''}` : '';
  const doubtful = o.k === 'u' && o.w;
  return `<div class="origin" data-kind="${esc(o.k)}">
    <p><b>${esc(t(KIND[o.k]))}</b>${guess}</p>
    ${roots.map(([id, n], i) => `
      <p>${doubtful ? '? ' : ''}${rootLink(id, esc, !doubtful && (n > 1 || id.startsWith('sla-pro:')))}${n > 1 ? ` <span class="dim">(${fmtNum(n)})</span>` : ''}</p>
      ${pathHtml(o.p?.[i] || [], esc)}`).join('')}
    ${o.d?.length ? `<p><span class="dim">${esc(langLabel('ine-pro'))}:</span> ${o.d.map((d) => formLink(`ine-pro:${d}`, esc)).join(', ')}</p>` : ''}
    ${o.v?.length ? `<p>? <span class="dim">${esc(t('root.rivals'))}:</span> ${o.v.map((id) => rootLink(id, esc, false)).join(', ')}</p>` : ''}
  </div>`;
}

export function coreMark(entry, esc) {
  return entry.core?.length
    ? ` <a class="layer-tag l-core" href="${specialHash('jadro', entry.core[0] + 1)}">${esc(t('core.mark'))}</a>`
    : '';
}

const wordLink = (w, esc) => `<a class="wikilink" href="${articleHash(w.w, w.h)}">${esc(articleLabel(w.w, w.h))}</a>${w.q ? '<sup class="gold">?</sup>' : ''}`;

// Words in groups by the languages they came through, the largest first.
function waysHtml(words, esc, fmtNum) {
  const groups = new Map();
  for (const w of words) {
    if (!groups.has(w.r)) groups.set(w.r, []);
    groups.get(w.r).push(w);
  }
  return [...groups].sort((a, b) => b[1].length - a[1].length).map(([way, list], i) => `
    <details class="wiki-box"${i < 4 ? ' open' : ''}><summary>${esc(way.split(' ').reverse().map(langLabel).join(' → '))} → ${esc(langLabel('qru'))} (${fmtNum(list.length)})</summary>
      <p class="box-body">${list.map((w) => wordLink(w, esc)).join(' · ')}</p></details>`).join('');
}

/** The body of a root page: all ways, laws, kin. */
export function etymonHtml(ctx, id, page) {
  const { esc, fmtNum } = ctx;
  const own = page.w.filter((w) => w.k === 'i');
  const loans = page.w.filter((w) => w.k === 'b');
  const rest = page.w.filter((w) => w.k === 'u');
  const section = (key, list, body) => (list.length ? `<h2 class="wiki-h2">${esc(t(key))} (${fmtNum(list.length)})</h2>${body}` : '');
  const kin = new Map();
  for (const z of page.z || []) {
    if (!kin.has(z.l)) kin.set(z.l, new Map());
    const words = kin.get(z.l);
    if (!words.has(z.w)) words.set(z.w, z.g || '');
  }
  return `
    ${page.a?.length ? `<h2 class="wiki-h2">${esc(t('root.origin'))}</h2>${pathHtml(page.a, esc)}` : ''}
    ${page.s?.length ? `<h2 class="wiki-h2">${esc(t('root.laws'))}</h2><ol class="root-steps">${page.s.map((s) => `<li class="mono">${esc(s)}</li>`).join('')}</ol>` : ''}
    ${section('root.kind.inherited', own, waysHtml(own, esc, fmtNum))}
    ${section('root.loans', loans, waysHtml(loans, esc, fmtNum))}
    ${section('root.words', rest, waysHtml(rest, esc, fmtNum))}
    ${page.c?.length ? `<h2 class="wiki-h2">${esc(t('root.kin'))} (${fmtNum(page.c.length)})</h2>
      <ul class="root-relatives">${[...page.c].sort((a, b) => b[2] - a[2]).map(([other, gloss, n]) => `<li>${rootLink(other, esc, n > 1 || other.startsWith('sla-pro:'))} <span lang="en">${esc(gloss)}</span> <span class="dim">(${fmtNum(n)})</span></li>`).join('')}</ul>` : ''}
    ${kin.size ? `<h2 class="wiki-h2">${esc(t('root.relatives'))}</h2>
      <ul class="root-relatives">${[...kin].map(([lang, words]) => `<li><span class="dim">${esc(langLabel(lang))}:</span> ${[...words].map(([w, g]) => `<b lang="${esc(lang)}"${g ? ` title="${esc(g)}"` : ''}>${esc(w)}</b>`).join(', ')}</li>`).join('')}</ul>` : ''}`;
}

export async function renderEtymonPage(container, ctx, id) {
  const { esc, fmtNum } = ctx;
  const page = await loadEtymon(ctx, id);
  const { lang, form } = rootText(id);
  if (!page) {
    container.innerHTML = `<h1 class="article-title"><span>${esc(form)}</span></h1>
      <p>${esc(langLabel(lang))}. ${esc(t('root.kind.unknown'))}.</p>
      <div class="chips"><a class="btn" href="${specialHash('korjenj')}">${esc(t('route.special.korjenj'))}</a></div>`;
    return;
  }
  const made = page.q && lang !== 'sla-pro' && ctx.wasm && ['noun', 'verb', 'adj'].includes(page.p)
    ? await ctx.wasm.call('derive_children', { word: page.q, pos: page.p === 'adj' ? 'adjective' : page.p, path: [] }).catch(() => [])
    : [];
  const known = new Set(page.w.map((w) => w.w.toLowerCase()));
  container.innerHTML = `
    <h1 class="article-title"><span lang="${esc(lang)}">${esc(lang.endsWith('-pro') ? form : page.f)}</span></h1>
    <div class="article-sub">${esc(langLabel(lang))}${page.q ? ` · ${esc(langLabel('qru'))}: <b>${esc(page.q)}</b>` : ''}${page.g ? ` · <span lang="en">${esc(page.g)}</span>` : ''}</div>
    <div class="chips"><a class="btn" href="${specialHash('korjenj')}">${esc(t('route.special.korjenj'))}</a>
      ${(page.d || []).map((d) => `<a class="btn" href="${etymonHash(`ine-pro:${d}`)}">*${esc(d)}</a>`).join('')}</div>
    ${etymonHtml(ctx, id, page)}
    ${made.length ? `<h2 class="wiki-h2">${esc(t('root.predicted'))} (${fmtNum(made.length)})</h2>
      <p class="dim">* ${esc(t('morph.derive_possible'))}</p>
      <p>${made.map((d) => `${known.has(d.word.toLowerCase()) ? '' : '*'}<a class="wikilink" href="${articleHash(d.word)}">${esc(d.word)}</a> <span class="mono dim">${esc(d.rule)}</span>`).join(' · ')}</p>` : ''}`;
}

/** Every root with more than one word, filtered by form, meaning or sound. */
export async function renderEtymonList(container, ctx, query = '') {
  const { esc, fmtNum } = ctx;
  const file = await ctx.data.loadStation('etymons');
  const plain = (text) => text.normalize('NFD').replace(/[\u0300-\u036f*]/g, '').toLowerCase();
  const rows = file.roots.map(([id, word, gloss, n]) => ({ id, word, gloss, n, text: plain(`${id} ${word} ${gloss}`) }));
  const langs = [...new Set(rows.map((r) => r.id.slice(0, r.id.indexOf(':'))))];
  const count = (key) => file.counts[key] || 0;
  const withheld = Object.values(file.withheld).reduce((a, b) => a + b, 0);
  container.innerHTML = `
    <h1 class="article-title"><span>${esc(t('route.special.korjenj'))}</span><span class="layer-tag">${fmtNum(rows.length)}</span></h1>
    <ul class="root-relatives">
      <li>${esc(t('root.kind.inherited'))}: <b>${fmtNum(count('inherited_source') + count('inherited_rule'))}</b> <span class="dim">(${esc(t('root.by_rule'))} ${fmtNum(count('inherited_rule'))})</span></li>
      <li>${esc(t('root.kind.borrowed'))}: <b>${fmtNum(count('borrowed_source') + count('borrowed_rule'))}</b> <span class="dim">(${esc(t('root.by_rule'))} ${fmtNum(count('borrowed_rule'))})</span></li>
      <li>${esc(t('root.kind.unknown'))}: <b>${fmtNum(count('own_base') + count('unknown'))}</b></li>
    </ul>
    <div class="form-row"><input id="root-filter" type="text" style="flex:1;min-width:200px" value="${esc(query)}" placeholder="${esc(t('search.placeholder'))}" aria-label="${esc(t('search.placeholder'))}">
      <select id="root-lang" aria-label="${esc(t('root.source'))}"><option value="">${esc(t('root.source'))}</option>${langs.map((l) => `<option value="${esc(l)}">${esc(langLabel(l))}</option>`).join('')}</select></div>
    <p class="dim" id="root-found" aria-live="polite"></p>
    <ul class="root-relatives" id="root-list"></ul>
    <h2 class="wiki-h2">${esc(t('root.withheld'))} (${fmtNum(withheld)})</h2>
    ${Object.entries(file.samples).map(([kind, list]) => `<details class="wiki-box"><summary>${esc(t(`root.withheld.${kind}`))} (${fmtNum(file.withheld[kind])})</summary>
      <p class="box-body" lang="en">${list.map(([w, base]) => `${esc(w)}${base ? ` <span class="dim">← ${esc(base)}</span>` : ''}`).join(' · ')}</p></details>`).join('')}
    <details class="wiki-box" id="root-doubts"><summary>${esc(t('root.review'))}</summary><div class="box-body"></div></details>
    <div id="root-old"></div>`;
  const input = container.querySelector('#root-filter');
  const select = container.querySelector('#root-lang');
  const draw = () => {
    const wanted = plain(input.value.trim());
    const found = rows.filter((r) => (!select.value || r.id.startsWith(`${select.value}:`)) && r.text.includes(wanted));
    const exact = (r) => Number(plain(r.word) === wanted || plain(r.id.slice(r.id.indexOf(':') + 1)) === wanted);
    if (wanted) found.sort((a, b) => exact(b) - exact(a) || b.n - a.n);
    container.querySelector('#root-found').textContent = `${fmtNum(found.length)} / ${fmtNum(rows.length)}`;
    container.querySelector('#root-list').innerHTML = found.slice(0, 200).map((r) => `<li>${rootLink(r.id, esc)}${r.word ? ` · <b>${esc(r.word)}</b>` : ''} <span lang="en">${esc(r.gloss)}</span> <span class="dim">(${fmtNum(r.n)})</span></li>`).join('');
  };
  input.oninput = draw;
  select.onchange = draw;
  draw();
  const doubts = container.querySelector('#root-doubts');
  doubts.ontoggle = async () => {
    const body = doubts.querySelector('.box-body');
    if (!doubts.open || body.innerHTML) return;
    const list = await ctx.data.loadStation('doubts');
    let shown = 0;
    const more = () => {
      const next = list.slice(shown, shown + 300);
      shown += next.length;
      body.querySelector('button')?.remove();
      body.insertAdjacentHTML('beforeend', `<ul class="root-relatives">${next.map((d) => `<li><a class="wikilink" href="${articleHash(d.w, d.h)}">${esc(articleLabel(d.w, d.h))}</a> ${d.r.map((id) => rootLink(id, esc, false)).join(' / ')}${d.n ? ` <span class="gold">${d.n}%</span>` : ''}</li>`).join('')}</ul>
        ${shown < list.length ? `<button type="button" class="btn">+ ${fmtNum(list.length - shown)}</button>` : ''}`);
      body.querySelector('button')?.addEventListener('click', more);
    };
    more();
  };
  return container.querySelector('#root-old');
}

/** The core: concepts with every word for each, and a passage made of them. */
export async function renderCore(container, ctx, param) {
  const { esc, fmtNum } = ctx;
  const core = await ctx.data.loadStation('core');
  const chosen = Number(param) || 0;
  container.innerHTML = `
    <h1 class="article-title"><span>${esc(t('core.title'))}</span><span class="layer-tag">${fmtNum(core.concepts.length)}</span></h1>
    <div class="form-row"><input id="core-filter" type="text" style="flex:1;min-width:200px" placeholder="${esc(t('search.placeholder'))}" aria-label="${esc(t('search.placeholder'))}"></div>
    <ol class="def-list" id="core-list">${core.concepts.map((c, i) => `<li id="core-${i + 1}" data-text="${esc(`${c.e} ${(c.a || []).join(' ')} ${c.w.map((w) => w[0]).join(' ')}`.toLowerCase())}"${i + 1 === chosen ? ' class="gold"' : ''}>
      ${c.w.map(([w, h, n], at) => `<a class="wikilink" href="${articleHash(w, h)}">${at ? esc(articleLabel(w, h)) : `<b>${esc(articleLabel(w, h))}</b>`}</a> <span class="dim">${n}</span>`).join(', ')}
      <span class="dim" lang="en">${esc(c.e)}${c.g ? `: ${esc(c.g)}` : ''}${c.a ? ` · ${esc(c.a.join(', '))}` : ''}</span></li>`).join('')}</ol>
    ${core.text.length ? `<h2 class="wiki-h2">${esc(t('core.text'))} (${core.covered}%)</h2>
      ${core.text.map((v) => `<p><span class="dim">${esc(v.r)}</span> ${esc(v.t)}</p>`).join('')}` : ''}`;
  const input = container.querySelector('#core-filter');
  input.oninput = () => {
    const wanted = input.value.trim().toLowerCase();
    container.querySelectorAll('#core-list li').forEach((li) => { li.hidden = !li.dataset.text.includes(wanted); });
  };
  if (chosen) container.querySelector(`#core-${chosen}`)?.scrollIntoView({ block: 'center' });
}
