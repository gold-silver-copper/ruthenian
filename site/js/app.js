// Slovnik — Wiktionary Monobook × grift.rs router, Main Page, live search,
// smart query routing, inline inspection, and Grift's Great Schema cloth.

import { renderQuery, inspectClick } from './inspect.js';
import { speakRuthenian } from './voice.js';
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

let uiCatalog = null;
let featuredCache = null;
let colophonCache = null;
let renderSeq = 0;
let activeCtx = null;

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

function setTabs(items) {
  const host = document.getElementById('wiki-tabs');
  if (!host) return;
  host.innerHTML = items.map((it) =>
    `<a class="wiki-tab ${it.active ? 'active' : ''}" href="${esc(it.hash)}">${esc(it.label)}</a>`
  ).join('');
}

function setActiveRail(routeKey) {
  document.querySelectorAll('#rail-nav a[data-route]').forEach((el) => {
    el.classList.toggle('active', el.dataset.route === routeKey);
  });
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
  kornjeslov: (p) => ({ kind: 'special', tool: 'kornjeslov', param: p, canonical: specialHash('kornjeslov', p), redirected: true }),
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
  const f = featuredCache || await data.loadStation('featured_entries').catch(() => []);
  return articleHash(f.length ? f[Math.floor(Math.random() * f.length)].word : t('example.golova'));
}

async function renderMainPage(container, ctx) {
  setTabs([
    { label: t('route.glavnaja'), hash: mainHash(), active: true },
    { label: t('route.special.poisk'), hash: specialHash('poisk'), active: false },
    { label: t('route.appendix.grammatika'), hash: appendixHash('grammatika'), active: false },
    { label: t('route.appendix.kolofon'), hash: appendixHash('kolofon'), active: false },
  ]);

  const [featured, colophon] = await Promise.all([
    featuredCache ? Promise.resolve(featuredCache) : data.loadStation('featured_entries').catch(() => []),
    colophonCache ? Promise.resolve(colophonCache) : data.loadColophon().catch(() => null),
  ]);
  featuredCache = featured;
  colophonCache = colophon;

  const audit = colophon?.superset_audit || {};
  const dayIdx = Math.floor(Date.now() / 86400000) % Math.max(1, featured.length);
  const wotd = featured[dayIdx] || { word: t('example.golova'), pos: 'noun', gloss: '', provenance: { layer_short: 'S1' } };
  const wotdLink = document.getElementById('wotd-link');
  if (wotdLink) wotdLink.href = articleHash(wotd.word);

  container.innerHTML = `
    <h1 class="article-title">
      <span>${esc(t('home.welcome'))}</span>
      <span class="layer-tag">${esc(t('home.entries_tag', { n: fmtNum(audit.total_qru_entries || 0) }))}</span>
    </h1>
    <div class="article-sub">${esc(t('home.sub'))}</div>

    <div class="form-row">
      <input id="home-search" type="text" placeholder="${esc(t('home.search_placeholder'))}" style="flex:1;min-width:220px" />
      <button type="button" class="btn" id="home-go">${esc(t('home.open_btn'))}</button>
      <a class="btn" href="${specialHash('random')}">${esc(t('route.special.random'))}</a>
    </div>

    <div class="portal-grid">
      <div class="portal-box">
        <h3>╬ ${esc(t('rail.wotd'))}</h3>
        <p>
          <a class="wikilink" href="${articleHash(wotd.word)}"><b style="font-size:17px">${esc(wotd.word)}</b></a>
          <button type="button" class="mini-btn speak-btn" data-speak="${esc(wotd.word)}" aria-pressed="false" aria-label="${esc(wotd.word)}">♪</button>
          <span class="layer-tag ${layerBadgeClass(wotd.provenance?.layer)}">${esc(wotd.provenance?.layer_short || 'S1')}</span>
          <span class="dim">(${esc(wotd.pos_qru || posLabel(wotd.pos))})</span>
        </p>
        ${wotd.syllables?.length ? `<p class="dim">${esc(wotd.syllables.join('·'))}</p>` : ''}
        <p>${esc(wotd.gloss || '—')}</p>
        <p class="dim"><a href="${articleHash(wotd.word)}">${esc(t('home.read_full'))}</a></p>
      </div>

      <div class="portal-box">
        <h3>╬ ${esc(t('home.corpus_heading'))}</h3>
        <p><b>${fmtNum(audit.total_qru_entries)}</b> ${esc(t('home.corpus_counts_entries'))} · <b>${fmtNum(audit.total_qru_unique_headwords)}</b> ${esc(t('home.corpus_counts_words'))}.</p>
        <p class="dim">${t('home.corpus_meta', { status: `<b class="gold">${esc(audit.totality_verified ? t('home.verified_yes') : '—')}</b>` })}</p>
        <p>
          <a href="${specialHash('kornjeslov')}">${esc(t('route.special.kornjeslov'))}</a> ·
          <a href="${specialHash('sklonjenije')}">${esc(t('route.special.sklonjenije'))}</a> ·
          <a href="${specialHash('fonologija')}">${esc(t('route.special.fonologija'))}</a> ·
          <a href="${specialHash('sintaksis')}">${esc(t('route.special.sintaksis'))}</a> ·
          <a href="${appendixHash('biblija')}">${esc(t('route.appendix.biblija'))}</a> ·
          <a href="${appendixHash('kolofon')}">${esc(t('route.appendix.kolofon'))}</a>
        </p>
      </div>
    </div>

    <h2 class="wiki-h2">${esc(t('home.featured_heading'))}</h2>
    <div class="scroll-x"><table class="wikitable">
      <thead><tr><th>${esc(t('common.word'))}</th><th>${esc(t('common.pos'))}</th><th>${esc(t('common.layer'))}</th><th>${esc(t('common.meaning'))}</th></tr></thead>
      <tbody>${featured.slice(0, 24).map((e) => `
        <tr>
          <td><a class="wikilink" href="${articleHash(e.word, e.h)}"><b>${esc(articleLabel(e.word, e.h))}</b></a></td>
          <td class="dim">${esc(e.pos_qru || posLabel(e.pos))}</td>
          <td><span class="layer-tag ${layerBadgeClass(e.provenance?.layer)}">${esc(e.provenance?.layer_short || 'S1')}</span></td>
          <td>${esc(e.gloss || '—')}</td>
        </tr>`).join('')}
      </tbody>
    </table></div>

    <div class="portal-grid">
      <div class="portal-box">
        <h3>${esc(t('home.tools_heading'))}</h3>
        <p><a href="${specialHash('kornjeslov')}"><b>${esc(t('rail.kornjeslov'))}</b></a> — ${esc(t('kornjeslov.home_desc'))}</p>
        <p><a href="${specialHash('sklonjenije')}"><b>${esc(t('rail.inflection_analysis'))}</b></a> — ${esc(t('home.tools_morph_desc'))}</p>
        <p><a href="${specialHash('fonologija')}"><b>${esc(t('rail.phonology_script'))}</b></a> — ${esc(t('home.tools_phon_desc'))}</p>
        <p><a href="${specialHash('sintaksis')}"><b>${esc(t('rail.syntax'))}</b></a> — ${esc(t('home.tools_syntax_desc'))}</p>
      </div>
      <div class="portal-box">
        <h3>${esc(t('home.app_heading'))}</h3>
        <p><a href="${appendixHash('grammatika')}"><b>${esc(t('rail.grammar'))}</b></a> — ${esc(t('home.app_gram_desc'))}</p>
        <p><a href="${appendixHash('biblija')}"><b>${esc(t('rail.bible_corpus'))}</b></a> — ${esc(t('home.app_bible_desc'))}</p>
        <p><a href="${appendixHash('sravnjenije')}"><b>${esc(t('rail.roots_dialects'))}</b></a> — ${esc(t('home.app_cmp_desc'))}</p>
        <p><a href="${appendixHash('kolofon')}"><b>${esc(t('rail.colophon_metrics'))}</b></a> — ${esc(t('home.app_col_desc'))}</p>
      </div>
    </div>
  `;

  const inp = container.querySelector('#home-search');
  const go = () => {
    const q = inp.value.trim();
    if (q) window.location.hash = articleHash(q);
  };
  container.querySelector('#home-go').onclick = go;
  inp.onkeydown = (e) => { if (e.key === 'Enter') go(); };
}

async function renderCurrentRoute() {
  const seq = ++renderSeq;
  if (!uiCatalog) {
    uiCatalog = await data.loadUi().catch(() => null);
  }
  const route = parseRoute();
  const paper = document.getElementById('wiki-content');
  if (!paper) return;

  if (route.redirected && route.canonical && window.location.hash !== route.canonical) {
    window.location.replace(route.canonical);
    return;
  }

  if (route.kind === 'special' && route.tool === 'random') {
    const hash = await pickRandomArticleHash();
    if (seq === renderSeq) window.location.replace(hash);
    return;
  }

  paper.classList.remove('enter');
  void paper.offsetWidth;
  paper.classList.add('enter');

  const ctx = {
    wasm, data, ui: uiCatalog, esc, fmtNum, fmtPct,
    posLabel, layerLabel, layerShort, setTabs,
  };
  activeCtx = ctx;

  try {
    if (route.kind === 'glavnaja') {
      setActiveRail(ROUTES.glavnaja);
      document.title = t('site.title');
      await renderMainPage(paper, ctx);
    } else if (route.kind === 'slovo') {
      setActiveRail('');
      document.title = t('site.title_page', { page: route.word });
      await renderQuery(paper, ctx, route.word, route.sub, route.h);
    } else if (route.kind === 'special') {
      const id = specialRouteId(route.tool);
      setActiveRail(id);
      document.title = t('site.title_page', { page: id });
      await renderSpecial(paper, ctx, route.tool, route.param);
    } else if (route.kind === 'appendix') {
      const id = appendixRouteId(route.name);
      setActiveRail(id);
      document.title = t('site.title_page', { page: id });
      await renderAppendix(paper, ctx, route.name, route.param);
    }
    if (seq !== renderSeq) return;
    const drop = document.getElementById('wiki-search-drop');
    if (drop) drop.hidden = true;
    const input = document.getElementById('wiki-search-input');
    if (input) input.value = route.kind === 'slovo' ? route.word : '';
    const target = paper.querySelector('[data-target]') || (route.h && document.getElementById(`sec-pos-${route.h}`));
    if (target) target.scrollIntoView();
    else window.scrollTo(0, 0);
  } catch (err) {
    if (seq !== renderSeq) return;
    paper.innerHTML = `<div class="err-box"><strong>${esc(t('err.load_prefix'))}</strong> ${esc(err.message || String(err))}</div>
      <p><a class="btn" href="${mainHash()}">${esc(t('err.to_main'))}</a></p>`;
  }
}

function initSearchBox() {
  const form = document.getElementById('wiki-search-form');
  const inp = document.getElementById('wiki-search-input');
  const drop = document.getElementById('wiki-search-drop');
  if (!form || !inp || !drop) return;

  function suggestions() {
    const examples = [
      ['*golvà', t('phon.psl_heading')],
      ['iz doma', t('rail.syntax')],
      [`${t('example.golova')}, ${t('example.ljes')}`, t('route.appendix.sravnjenije')],
    ];
    drop.innerHTML = examples.map(([word, label]) =>
      `<a class="search-row" href="${articleHash(word)}"><span class="s-word">${esc(word)}</span><span></span><span class="dim s-gloss">${esc(label)}</span></a>`
    ).join('');
    drop.hidden = false;
    drop.scrollTop = 0;
  }

  inp.addEventListener('focus', () => {
    if (inp.value) inp.select();
    else suggestions();
  });

  let timer = null;
  inp.addEventListener('input', () => {
    clearTimeout(timer);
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
    inp.blur();
    if (q && window.location.hash === articleHash(q)) renderCurrentRoute();
    else if (q) window.location.hash = articleHash(q);
  });

  drop.addEventListener('click', () => { drop.hidden = true; });
  document.addEventListener('click', (e) => {
    if (!form.contains(e.target)) drop.hidden = true;
  });

  document.addEventListener('keydown', (e) => {
    if (e.defaultPrevented || e.ctrlKey || e.metaKey || e.altKey || e.isComposing) return;
    const tag = (e.target?.tagName || '').toUpperCase();
    const editing = tag === 'INPUT' || tag === 'TEXTAREA' || tag === 'SELECT';
    if (!drop.hidden && form.contains(e.target) && (e.key === 'ArrowDown' || e.key === 'ArrowUp')) {
      e.preventDefault();
      const links = [inp, ...drop.children];
      links[(links.indexOf(e.target) + (e.key === 'ArrowDown' ? 1 : -1) + links.length) % links.length].focus();
    } else if (e.key === '/' && !editing) {
      e.preventDefault();
      inp.focus();
      inp.select();
    } else if (e.key === 'Escape') {
      if (!drop.hidden) {
        drop.hidden = true;
        clearTimeout(timer);
        if (form.contains(e.target)) inp.blur();
        return;
      }
      const insp = e.target.closest?.('.inspection');
      if (insp) {
        insp.firstChild.click();
        return;
      }
      document.getElementById('wiki-rail')?.classList.remove('open');
    }
  });
}

async function initBackground() {
  const toggle = document.getElementById('fx-toggle');
  const canvas = document.getElementById('fx');
  let enabled = true;
  let weave = null;
  try {
    const mod = await import(new URL('../../cloth.js?v=5', import.meta.url).href)
      .catch(() => import(new URL('https://grift.rs/cloth.js?v=5').href));
    const setPart = mod.startCloth(null);
    setPart(2); // Grift reserves part 2 for Slovnik; cloth.js applies the visit seed.
    if (canvas?.hidden) enabled = false;
  } catch {
    weave = startWeave(canvas);
  }
  const sync = () => {
    if (canvas) canvas.hidden = !enabled;
    weave?.setEnabled(enabled);
    toggle?.setAttribute('aria-pressed', String(enabled));
    if (toggle) toggle.textContent = enabled ? t('rail.bg_on') : t('rail.bg_off');
  };
  toggle?.addEventListener('click', () => { enabled = !enabled; sync(); });
  sync();
}

function startWeave(canvas) {
  const ctx2d = canvas?.getContext('2d');
  if (!ctx2d) return null;

  const moving = !window.matchMedia('(prefers-reduced-motion: reduce)').matches;
  let enabled = true;
  let rafId = 0;

  function resize() {
    canvas.width = window.innerWidth;
    canvas.height = window.innerHeight;
  }
  resize();
  window.addEventListener('resize', resize);

  function draw(now) {
    const w = canvas.width, h = canvas.height;
    ctx2d.fillStyle = '#050404';
    ctx2d.fillRect(0, 0, w, h);
    if (!enabled) return;

    const step = 36;
    const phase = (now || 0) * 0.00025;
    ctx2d.strokeStyle = 'rgba(61, 59, 56, 0.24)';
    ctx2d.lineWidth = 1;
    ctx2d.beginPath();
    for (let x = 0; x < w; x += step) {
      ctx2d.moveTo(x + 0.5, 0);
      ctx2d.lineTo(x + 0.5, h);
    }
    for (let y = 0; y < h; y += step) {
      ctx2d.moveTo(0, y + 0.5);
      ctx2d.lineTo(w, y + 0.5);
    }
    ctx2d.stroke();

    for (let gx = step; gx < w; gx += step * 2) {
      for (let gy = step; gy < h; gy += step * 2) {
        const wave = Math.sin(gx * 0.012 + phase * 3.0) * Math.cos(gy * 0.012 - phase * 2.2);
        if (wave > 0.62) {
          ctx2d.fillStyle = wave > 0.84 ? 'rgba(207, 181, 59, 0.28)' : 'rgba(184, 115, 51, 0.18)';
          ctx2d.fillRect(gx - 1, gy - 1, 3, 3);
        }
      }
    }
    if (moving) rafId = requestAnimationFrame(draw);
  }

  draw(0);
  return {
    setEnabled(on) {
      enabled = on;
      cancelAnimationFrame(rafId);
      draw(performance.now());
    },
  };
}

async function hydrateChrome() {
  wasm.init().then((meta) => {
    const el = document.getElementById('wasm-pill');
    if (el) {
      el.className = 'wasm-line ready';
      el.textContent = t('rail.wasm_ready', { n: meta.ops.length || 27 });
    }
  }).catch(() => {
    const el = document.getElementById('wasm-pill');
    if (el) {
      el.className = 'wasm-line error';
      el.textContent = t('rail.wasm_error');
    }
  });

  const col = await data.loadColophon().catch(() => null);
  if (col) {
    colophonCache = col;
    const audit = col.superset_audit || {};
    const rs = document.getElementById('rail-stats');
    const fs = document.getElementById('footer-stats');
    if (rs) {
      rs.textContent = t('footer.stats_rail', {
        entries: fmtNum(audit.total_qru_entries),
        words: fmtNum(audit.total_qru_unique_headwords),
      });
    }
    if (fs) {
      fs.textContent = t('footer.stats_footer', {
        entries: fmtNum(audit.total_qru_entries),
      });
    }
  }
}

document.addEventListener('click', (event) => {
  const speakBtn = event.target.closest('button[data-speak]');
  if (speakBtn) speakRuthenian(speakBtn.dataset.speak, speakBtn);
});
document.getElementById('wiki-content')?.addEventListener('click', (event) => {
  if (activeCtx) inspectClick(event, activeCtx);
});
document.getElementById('rail-toggle')?.addEventListener('click', () => {
  document.getElementById('wiki-rail')?.classList.toggle('open');
});
document.getElementById('rail-nav')?.addEventListener('click', (e) => {
  if (e.target.closest('a')) document.getElementById('wiki-rail')?.classList.remove('open');
});

initSearchBox();
initBackground();
hydrateChrome();
window.addEventListener('hashchange', renderCurrentRoute);
renderCurrentRoute();
