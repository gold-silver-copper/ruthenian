// One addressable document per query. Legacy tools remain directly linkable.
import { renderQuery, inspectClick } from './inspect.js';
import { createWasmClient } from './wasm.js';
import { articleHash, articleLabel, createDataClient } from './data.js';
import { layerBadgeClass } from './article.js';
import { renderSpecial } from './special.js';
import { renderAppendix } from './appendix.js';
import {
  ROUTES,
  appendixHash,
  appendixRouteId,
  mainHash,
  resolveNamespaceHead,
  specialHash,
  specialRouteId,
  t,
} from './strings.js';

const wasm = createWasmClient('./wasm/slovnik_wasm.wasm');
const data = createDataClient('./data');

// Use the very same stitch planner, palette and WebGL/Canvas fallback as Grift.
// Load independently: even an offline dictionary must not wait for embroidery.
async function initCloth() {
  const { startCloth } = await import(new URL('https://grift.rs/cloth.js').href);
  startCloth(null);
  const canvas = document.getElementById('fx');
  if (canvas.hidden) return;
  const toggle = document.getElementById('cloth-toggle');
  toggle.hidden = false;
  toggle.onclick = () => {
    const cloth = document.getElementById('fx');
    cloth.hidden = !cloth.hidden;
    toggle.textContent = t(cloth.hidden ? 'rail.bg_off' : 'rail.bg_on');
  };
}

let uiCatalog = null;
let renderSeq = 0;

export function esc(str) {
  if (str === null || str === undefined) return '';
  return String(str)
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;')
    .replace(/'/g, '&#39;');
}

export function fmtNum(n) {
  if (n === null || n === undefined || Number.isNaN(Number(n))) return '—';
  return Number(n).toLocaleString('en-US').replace(/,/g, ' ');
}

export function fmtPct(n, digits = 1) {
  if (n === null || n === undefined || Number.isNaN(Number(n))) return '—';
  const v = Number(n);
  const pct = Math.abs(v) <= 1 ? v * 100 : v;
  return `${pct.toFixed(digits)}%`;
}

function posLabel(pos) {
  const k = String(pos || '').toLowerCase();
  return uiCatalog?.pos?.[k] || k || t('common.word_lower');
}
function layerLabel(layer) {
  return uiCatalog?.layers?.[layer] || uiCatalog?.layer_short?.[layer] || layer || t('common.layer');
}
function layerShort(layer) {
  const s = uiCatalog?.layer_short?.[layer];
  if (s && s.length <= 4) return s;
  return String(layer || 'S1').slice(0, 3);
}

// Backwards-compatible aliases from legacy station hashes -> canonical namespaces.
const LEGACY_MAP = {
  lexicography: (p) => (p ? { kind: 'slovo', word: p, sub: ROUTES.sub.statja } : { kind: 'glavnaja' }),
  morphology: (p) => ({ kind: 'special', tool: 'sklonjenije', param: p, canonical: specialHash('sklonjenije', p), redirected: true }),
  historical: (p) => ({ kind: 'special', tool: 'fonologija', param: p, canonical: specialHash('fonologija', p), redirected: true }),
  phonetics: (p) => ({ kind: 'special', tool: 'fonologija', param: p, canonical: specialHash('fonologija', p), redirected: true }),
  orthography: (p) => ({ kind: 'special', tool: 'fonologija', param: p, canonical: specialHash('fonologija', p), redirected: true }),
  derivation: (p) => ({ kind: 'special', tool: 'sklonjenije', param: p, canonical: specialHash('sklonjenije', p), redirected: true }),
  syntax: (p) => ({ kind: 'special', tool: 'sintaksis', param: p, canonical: specialHash('sintaksis', p), redirected: true }),
  mt: (p) => ({ kind: 'special', tool: 'sintaksis', param: p, canonical: specialHash('sintaksis', p), redirected: true }),
  corpus: () => ({ kind: 'appendix', name: 'biblija', canonical: appendixHash('biblija'), redirected: true }),
  dialectometry: () => ({ kind: 'appendix', name: 'sravnjenije', canonical: appendixHash('sravnjenije'), redirected: true }),
  semantics: () => ({ kind: 'appendix', name: 'sravnjenije', canonical: appendixHash('sravnjenije'), redirected: true }),
  pie: () => ({ kind: 'appendix', name: 'sravnjenije', canonical: appendixHash('sravnjenije'), redirected: true }),
  typology: () => ({ kind: 'appendix', name: 'tipologija', canonical: appendixHash('tipologija'), redirected: true }),
  fst: () => ({ kind: 'appendix', name: 'tipologija', canonical: appendixHash('tipologija'), redirected: true }),
  infotheory: () => ({ kind: 'appendix', name: 'kolofon', canonical: appendixHash('kolofon'), redirected: true }),
  colophon: () => ({ kind: 'appendix', name: 'kolofon', canonical: appendixHash('kolofon'), redirected: true }),
};

function parseRoute() {
  const raw = (window.location.hash || '').replace(/^#\/?/, '').trim();
  if (!raw || raw === ROUTES.glavnaja) return { kind: 'glavnaja' };

  const parts = raw.split('/').map((s) => {
    try { return decodeURIComponent(s); } catch { return s; }
  });
  const head = parts[0];

  if (head === ROUTES.slovo) {
    return {
      kind: 'slovo',
      word: parts[1] || t('example.golova'),
      sub: parts[2] || ROUTES.sub.statja,
      h: Number(parts[3]) || null,
    };
  }
  const ns = resolveNamespaceHead(head, parts.slice(1));
  if (ns) return ns;
  if (LEGACY_MAP[head]) {
    return LEGACY_MAP[head](parts[1] || null);
  }
  return { kind: 'slovo', word: head, sub: ROUTES.sub.statja };
}

async function pickRandomArticleHash() {
  // Draw from the search index, where every row carries its short definition,
  // so a random article is always one that actually defines its headword.
  try {
    const manifest = await data.loadSearchManifest();
    const keys = Object.keys(manifest?.languages?.qru?.shards || {});
    for (let tries = 0; tries < 6 && keys.length; tries += 1) {
      const shardKey = keys[Math.floor(Math.random() * keys.length)];
      const rows = await fetch(`./data/search/qru/${encodeURIComponent(shardKey)}.json`).then((r) => r.json());
      const defined = (Array.isArray(rows) ? rows : []).filter((r) => r.g && r.w && !r.w.includes(' ') && !r.w.includes('-'));
      if (defined.length) {
        const row = defined[Math.floor(Math.random() * defined.length)];
        return articleHash(row.w, row.h);
      }
    }
  } catch {
    // Fallback to featured list
  }
  const f = await data.loadStation('featured_entries').catch(() => []);
  return articleHash(f.length ? f[Math.floor(Math.random() * f.length)].word : t('example.golova'));
}

async function renderCurrentRoute() {
  const seq = ++renderSeq;
  if (!uiCatalog) {
    uiCatalog = await data.loadUi().catch(() => null);
  }
  const route = parseRoute();
  if (seq !== renderSeq) return;
  const paper = document.createElement('main');
  paper.id = 'wiki-content';
  paper.tabIndex = -1;

  if (route.redirected && route.canonical && window.location.hash !== route.canonical) {
    window.location.replace(route.canonical);
    return;
  }

  if (route.kind === 'special' && route.tool === 'random') {
    const hash = await pickRandomArticleHash();
    if (seq === renderSeq) window.location.replace(hash);
    return;
  }

  const ctx = {
    wasm, data, ui: uiCatalog, esc, fmtNum, fmtPct,
    posLabel, layerLabel, layerShort,
  };

  try {
    if (route.kind === 'glavnaja' || route.kind === 'slovo') {
      const home = route.kind === 'glavnaja';
      if (home) {
        const words = await data.loadStation('featured_entries').catch(() => []);
        route.word = words[Math.floor(Date.now() / 86400000) % words.length]?.word || t('example.golova');
      }
      await renderQuery(paper, ctx, route.word, route.sub, route.h);
      if (home) {
        const label = document.createElement('a');
        label.href = articleHash(route.word);
        label.textContent = t('rail.wotd');
        paper.prepend(label);
      }
    } else if (route.kind === 'special') {
      const id = specialRouteId(route.tool);
      route.word = id;
      await renderSpecial(paper, ctx, route.tool, route.param);
    } else if (route.kind === 'appendix') {
      const id = appendixRouteId(route.name);
      route.word = id;
      await renderAppendix(paper, ctx, route.name, route.param);
    }
  } catch (err) {
    paper.innerHTML = `<div class="err-box"><strong>${esc(t('err.load_prefix'))}</strong> ${esc(err.message || String(err))}</div>
      <p><a class="btn" href="${mainHash()}">${esc(t('err.to_main'))}</a></p>`;
  }
  if (seq !== renderSeq) return;
  document.title = route.word ? t('site.title_page', { page: route.word }) : t('site.title');
  const title = paper.querySelector(':scope > h1.article-title');
  if (title && (route.kind === 'slovo' || route.kind === 'glavnaja')) {
    const word = title.firstChild?.textContent || '';
    if (word.length > 10) title.style.setProperty('--word-size', `${180 / word.length}vw`);
    if (paper.querySelector(':scope > section[data-word]')) title.after(stitch(word));
  }
  document.getElementById('wiki-content').replaceWith(paper);
  paper.addEventListener('click', (event) => inspectClick(event, ctx));
  document.getElementById('wiki-search-drop').hidden = true;
  const input = document.getElementById('wiki-search-input');
  input.value = route.kind === 'slovo' ? route.word : '';
  if (seq > 1) paper.focus({ preventScroll: true });
  const target = paper.querySelector('[data-target]') || (route.h && document.getElementById(`sec-pos-${route.h}`));
  if (target) target.scrollIntoView();
  else window.scrollTo(0, 0);
}

// Reflect a quarter pattern across both axes. The spelling picks the
// stitches between the diamond outline and its small satellite motifs.
function stitch(word) {
  let seed = 1;
  for (const letter of word) seed = Math.imul(seed, 31) + letter.codePointAt(0);
  seed = Math.imul(seed ^ (seed >>> 16), 0x45d9f3b);
  let thread = '';
  for (let x = -15; x <= 15; x++) {
    for (let y = -4; y <= 4; y++) {
      const i = Math.abs(x), j = Math.abs(y);
      const radius = Math.abs(i - (i <= 5 ? 0 : i <= 11 ? 8 : 14)) + j;
      const edge = i <= 5 ? 4 : i <= 11 ? 2 : 1;
      if (radius === edge || (radius < edge && (seed >>> (i * 2 + j) & 1))) {
        thread += `M${4*x-1.5} ${4*y-1.5}l3 3m0 -3l-3 3`;
      }
    }
  }
  const seam = document.createElement('div');
  seam.className = 'seam';
  seam.setAttribute('aria-hidden', 'true');
  seam.innerHTML = `<svg viewBox="-64 -18 128 36" width="128" height="36"><path stroke="currentColor" stroke-width="1.4" d="${thread}"/></svg>`;
  return seam;
}

function initSearchBox() {
  const form = document.getElementById('wiki-search-form');
  const inp = document.getElementById('wiki-search-input');
  const drop = document.getElementById('wiki-search-drop');
  if (!form || !inp || !drop) return;

  // Safari pans the visual viewport instead of resizing the layout viewport.
  const viewport = window.visualViewport;
  if (viewport) {
    const fitSearch = () => {
      const inset = form.matches(':focus-within') && viewport.scale === 1
        ? Math.max(0, innerHeight - viewport.height - viewport.offsetTop) : 0;
      document.documentElement.style.setProperty('--keyboard', `${inset}px`);
      form.style.setProperty('--available', `${viewport.height}px`);
    };
    viewport.addEventListener('resize', fitSearch);
    viewport.addEventListener('scroll', fitSearch);
    form.addEventListener('focusin', fitSearch);
    form.addEventListener('focusout', () => requestAnimationFrame(fitSearch));
  }

  // Reveal query syntax only when the empty search field is in use.
  function suggestions() {
    const examples = [
      ['*golvà', t('phon.psl_heading')],
      ['iz doma', t('rail.syntax')],
      [`${t('example.golova')}, ${t('example.lis')}`, t('route.appendix.sravnjenije')],
    ];
    drop.innerHTML = examples.map(([word, label]) =>
      `<a class="search-row" href="${articleHash(word)}"><b>${esc(word)}</b><span></span><span class="dim s-gloss">${esc(label)}</span></a>`
    ).join('');
    drop.hidden = false;
    drop.scrollTop = 0;
  }
  inp.addEventListener('focus', () => {
    if (inp.value) inp.select();
    else suggestions();
  });
  let timer = null;
  let origin = null;
  inp.addEventListener('input', () => {
    clearTimeout(timer);
    drop.hidden = true;
    const q = inp.value.trim();
    if (!q) { suggestions(); return; }
    if (/[*,\s]/.test(q)) { drop.hidden = true; drop.innerHTML = ''; return; }
    timer = setTimeout(async () => {
      const rows = await data.search(q, 14).catch(() => []);
      if (inp.value.trim() !== q || document.activeElement !== inp) return;
      if (!rows.length) {
        drop.innerHTML = `<a class="search-row" href="${articleHash(q)}"><span class="s-word">${esc(q)}</span><span class="layer-tag l-l5">VASM</span><span class="dim s-gloss">${esc(t('search.open_live'))}</span></a>`;
      } else {
        drop.innerHTML = rows.map((r) =>
          `<a class="search-row" href="${articleHash(r.w, r.h)}">
            <span class="s-word">${esc(articleLabel(r.w, r.h))}</span>
            <span class="layer-tag ${layerBadgeClass(r.l)}">${esc(r.l)}</span>
            <span class="dim s-gloss">${esc(r.g || posLabel(r.p))}</span>
          </a>`
        ).join('');
      }
      drop.hidden = false;
      drop.scrollTop = 0;
    }, 90);
  });

  form.addEventListener('submit', (e) => {
    e.preventDefault();
    const q = inp.value.trim();
    drop.hidden = true;
    origin = null;
    inp.blur();
    if (q && window.location.hash === articleHash(q)) renderCurrentRoute();
    else if (q) window.location.hash = articleHash(q);
  });

  drop.addEventListener('click', () => { drop.hidden = true; });
  document.addEventListener('click', (e) => {
    if (!form.contains(e.target)) drop.hidden = true;
  });

  document.addEventListener('keydown', (e) => {
    if (document.body.classList.contains('watching') || e.defaultPrevented || e.ctrlKey || e.metaKey || e.altKey || e.isComposing || e.target.isContentEditable) return;
    const paper = document.getElementById('wiki-content');
    const tag = (e.target?.tagName || '').toUpperCase();
    const editing = tag === 'INPUT' || tag === 'TEXTAREA' || tag === 'SELECT';
    if (!drop.hidden && form.contains(e.target) && ['ArrowDown', 'ArrowUp'].includes(e.key)) {
      e.preventDefault();
      const links = [inp, ...drop.children];
      links[(links.indexOf(e.target) + (e.key === 'ArrowDown' ? 1 : -1) + links.length) % links.length].focus();
    } else if (e.key === '/' && !editing) {
      origin = e.target;
      e.preventDefault();
      inp.focus();
      inp.select();
    } else if (e.key === 'Escape') {
      if (form.contains(e.target)) {
        e.preventDefault();
        drop.hidden = true;
        clearTimeout(timer);
        (origin?.isConnected && origin !== document.body ? origin : paper).focus();
        origin = null;
        return;
      }
      const parent = e.target.closest('.inspection, details[open]');
      if (parent?.matches('.inspection')) parent.firstChild.click();
      else if (parent) {
        parent.open = false;
        parent.querySelector('summary').focus();
      } else if (!editing) paper.focus();
    } else if (!editing && !e.shiftKey && e.key.startsWith('Arrow')) {
      if (moveFocus(paper, e.target, e.key)) e.preventDefault();
    } else if (!editing && /^[\p{L}*]$/u.test(e.key)) {
      // Start a new search from the reading surface without stealing text
      // from editors, IMEs or modified browser shortcuts.
      e.preventDefault();
      origin = e.target;
      inp.focus();
      inp.value = e.key;
      inp.dispatchEvent(new Event('input'));
    }
  });
}

// Arrow keys walk the rendered rows, not a separate navigation tree. Hidden
// disclosures vanish from the walk; vertical movement preserves the column.
function visible(el) {
  // Firefox reports client rects even inside closed details.
  return el.checkVisibility ? el.checkVisibility() : el.getClientRects().length > 0;
}

function moveFocus(paper, current, key) {
  const items = [...paper.querySelectorAll('a[href], summary, button:enabled')]
    .filter(visible);
  if (!items.length) return false;
  const index = items.indexOf(current);
  const step = key === 'ArrowUp' || key === 'ArrowLeft' ? -1 : 1;
  let next = items[index + step];
  if (index < 0) {
    const top = parseFloat(getComputedStyle(document.documentElement).scrollPaddingTop);
    next = items.find(el => el.getBoundingClientRect().top >= top) || items.at(-1);
  } else if (key === 'ArrowUp' || key === 'ArrowDown') {
    const box = current.getBoundingClientRect();
    const x = box.left + box.width / 2;
    let distance = Infinity;
    next = null;
    for (const el of items) {
      const r = el.getBoundingClientRect();
      const dy = step * (r.top + r.height / 2 - box.top - box.height / 2);
      if (dy < 10) continue;
      const score = dy * 10 + Math.abs(r.left + r.width / 2 - x);
      if (score < distance) { distance = score; next = el; }
    }
  }
  if (!next) return false;
  next.focus({ preventScroll: true });
  next.scrollIntoView({ block: 'nearest', inline: 'nearest' });
  return true;
}

// Swipe between sections. Leave horizontal tables, text selection, the
// browser's edge gestures and pinch zoom entirely native.
function initTouch() {
  let start;
  document.addEventListener('touchstart', e => {
    const point = e.touches[0];
    start = e.touches.length === 1 && point.clientX > 28 && point.clientX < innerWidth - 28 &&
      e.target.closest('main') && !e.target.closest('.scroll-x, input, textarea, select') ? point : null;
  }, { passive: true });
  document.addEventListener('touchend', e => {
    if (!start || !window.getSelection().isCollapsed) return;
    const dx = e.changedTouches[0].clientX - start.clientX;
    const dy = e.changedTouches[0].clientY - start.clientY;
    start = null;
    if (Math.abs(dx) < Math.max(60, Math.abs(dy) * 2)) return;
    const sections = [...document.querySelectorAll('main h1, main details.wiki-box > summary')]
      .filter(visible);
    const top = parseFloat(getComputedStyle(document.documentElement).scrollPaddingTop);
    const next = dx < 0 ? sections.find(el => el.matches('summary') && el.getBoundingClientRect().top > top + 15)
      : sections.findLast(el => el.getBoundingClientRect().top < top - 15);
    if (!next) return;
    if (!next.matches('summary')) { window.scrollTo(0, 0); return; }
    next.parentElement.open = true;
    next.focus({ preventScroll: true });
    next.scrollIntoView();
  }, { passive: true });
}

initTouch();
initCloth().catch(() => { document.getElementById('fx').hidden = true; });

initSearchBox();
data.loadColophon().then((col) => {
  document.getElementById('footer-stats').textContent = t('footer.stats_footer', {
    entries: fmtNum(col.superset_audit.total_qru_entries),
  });
}).catch(() => {});
window.addEventListener('hashchange', renderCurrentRoute);
renderCurrentRoute();
