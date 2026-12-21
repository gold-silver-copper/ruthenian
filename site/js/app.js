// Slovnik — Wiktionary namespace router, Main Page, live search, random article,
// and understated 90s demoscene geometric weave canvas.

import { createWasmClient } from './wasm.js';
import { articleHash, articleLabel, createDataClient } from './data.js';
import { renderArticle, layerBadgeClass } from './article.js';
import { renderSpecial } from './special.js';
import { renderAppendix } from './appendix.js';

const wasm = createWasmClient('./wasm/slovnik_wasm.wasm');
const data = createDataClient('./data');

let uiCatalog = null;
let featuredCache = null;
let colophonCache = null;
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
  return uiCatalog?.pos?.[k] || k || 'slovo';
}
function layerLabel(layer) {
  return uiCatalog?.layers?.[layer] || uiCatalog?.layer_short?.[layer] || layer || 'Sloj';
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

// Backwards-compatible aliases from legacy station hashes -> Wiktionary namespaces
const LEGACY_MAP = {
  lexicography: (p) => (p ? { kind: 'slovo', word: p, sub: 'statja' } : { kind: 'glavnaja' }),
  morphology: (p) => ({ kind: 'special', tool: 'Sklonjenije', param: p }),
  historical: (p) => ({ kind: 'special', tool: 'Fonologija', param: p }),
  phonetics: (p) => ({ kind: 'special', tool: 'Fonologija', param: p }),
  orthography: (p) => ({ kind: 'special', tool: 'Fonologija', param: p }),
  derivation: (p) => ({ kind: 'special', tool: 'Sklonjenije', param: p }),
  syntax: (p) => ({ kind: 'special', tool: 'Sintaksis', param: p }),
  mt: (p) => ({ kind: 'special', tool: 'Sintaksis', param: p }),
  corpus: () => ({ kind: 'appendix', name: 'Biblija' }),
  dialectometry: () => ({ kind: 'appendix', name: 'Sravnjenije' }),
  semantics: () => ({ kind: 'appendix', name: 'Sravnjenije' }),
  pie: () => ({ kind: 'appendix', name: 'Sravnjenije' }),
  typology: () => ({ kind: 'appendix', name: 'Tipologija' }),
  fst: () => ({ kind: 'appendix', name: 'Tipologija' }),
  infotheory: () => ({ kind: 'appendix', name: 'Kolofon' }),
  colophon: () => ({ kind: 'appendix', name: 'Kolofon' }),
};

function parseRoute() {
  const raw = (window.location.hash || '').replace(/^#\/?/, '').trim();
  if (!raw || raw === 'Glavnaja') return { kind: 'glavnaja' };

  const parts = raw.split('/').map((s) => {
    try { return decodeURIComponent(s); } catch { return s; }
  });
  const head = parts[0];

  if (head === 'slovo') {
    return { kind: 'slovo', word: parts[1] || 'golova', sub: parts[2] || 'statja', h: Number(parts[3]) || null };
  }
  if (head.startsWith('Spjecialjnoje:')) {
    const tool = head.slice('Spjecialjnoje:'.length) || 'Poisk';
    return { kind: 'special', tool, param: parts[1] || null };
  }
  if (head.startsWith('Prilozzjenije:')) {
    const name = head.slice('Prilozzjenije:'.length) || 'Grammatika';
    return { kind: 'appendix', name, param: parts.slice(1).join('/') || null };
  }
  if (LEGACY_MAP[head]) {
    return LEGACY_MAP[head](parts[1] || null);
  }
  return { kind: 'slovo', word: head, sub: 'statja' };
}

async function pickRandomArticleHash() {
  // Draw from the search index, where every row carries its short definition,
  // so a random article is always one that actually defines its headword.
  try {
    const manifest = await fetch('./data/search/manifest.json').then((r) => r.json());
    const keys = Object.keys(manifest.languages?.qru?.shards || {});
    for (let attempt = 0; attempt < 6 && keys.length; attempt += 1) {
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
  const f = featuredCache || [];
  return articleHash(f.length ? f[Math.floor(Math.random() * f.length)].word : 'golova');
}

async function renderMainPage(container, ctx) {
  setTabs([
    { label: 'Glavnaja', hash: '#/Glavnaja', active: true },
    { label: 'Poisk', hash: '#/Spjecialjnoje:Poisk', active: false },
    { label: 'Grammatika', hash: '#/Prilozzjenije:Grammatika', active: false },
    { label: 'Kolofon', hash: '#/Prilozzjenije:Kolofon', active: false },
  ]);

  const [col, featured] = await Promise.all([
    colophonCache ? Promise.resolve(colophonCache) : data.loadColophon().catch(() => ({})),
    featuredCache ? Promise.resolve(featuredCache) : data.loadStation('featured_entries').catch(() => []),
  ]);
  colophonCache = col;
  featuredCache = featured;

  const audit = col.superset_audit || {};
  const dayIdx = Math.floor(Date.now() / 86400000) % Math.max(1, featured.length);
  const wotd = featured[dayIdx] || { word: 'svjetcza', pos_qru: 'suszczestvitjeljnoje', gloss: 'svjetcza', provenance: { layer: 'Layer1ProtoSlavic', layer_short: 'S1' } };

  const wotdLink = document.getElementById('wotd-link');
  if (wotdLink) wotdLink.href = `#/slovo/${encodeURIComponent(wotd.word)}`;

  container.innerHTML = `
    <h1 class="article-title">
      <span>Dobro pozzalovatj v Slovnik</span>
      <span class="layer-tag">${fmtNum(audit.total_qru_entries || 0)} statjej</span>
    </h1>
    <div class="article-sub">Svobodnyj pjatislojnyj rusinskij slovarj · normativnaja orfografija ASKII §2 · 100% avtonomno</div>

    <div class="form-row">
      <input id="home-search" type="text" placeholder="Otkrytj statju ili najti slovo (napr. golova, svjetcza, Drug)…" style="flex:1;min-width:220px" />
      <button type="button" class="btn" id="home-go">Otkrytj</button>
      <a class="btn" href="#/Spjecialjnoje:Sluczajnaja">Sluczajnaja</a>
    </div>

    <div class="portal-grid">
      <div class="portal-box">
        <h3>╬ Slovo dnja</h3>
        <p>
          <a class="wikilink" href="#/slovo/${encodeURIComponent(wotd.word)}"><b style="font-size:17px">${esc(wotd.word)}</b></a>
          <span class="layer-tag ${layerBadgeClass(wotd.provenance?.layer)}">${esc(wotd.provenance?.layer_short || 'S1')}</span>
          <span class="dim">(${esc(wotd.pos_qru || posLabel(wotd.pos))})</span>
        </p>
        ${wotd.syllables?.length ? `<p class="dim">${esc(wotd.syllables.join('·'))}</p>` : ''}
        <p>${esc(wotd.gloss || '—')}</p>
        <p class="dim"><a href="#/slovo/${encodeURIComponent(wotd.word)}">Czitatj polnuju statju →</a></p>
      </div>

      <div class="portal-box">
        <h3>╬ Svodka korpusa</h3>
        <p><b>${fmtNum(audit.total_qru_entries)}</b> slovarnyh statjej · <b>${fmtNum(audit.total_qru_unique_headwords)}</b> unikaljnyh slov.</p>
        <p class="dim">Polnota ohvata: <b class="gold">${audit.totality_verified ? '✓ Provjerjena (100%)' : '—'}</b> · 8 padjezzej × 3 czisla · 27 opjeracij VASM.</p>
        <p>
          <a href="#/Spjecialjnoje:Sklonjenije">Sklonjenije</a> ·
          <a href="#/Spjecialjnoje:Fonologija">Fonologija</a> ·
          <a href="#/Spjecialjnoje:Sintaksis">Sintaksis</a> ·
          <a href="#/Prilozzjenije:Biblija">Biblija</a> ·
          <a href="#/Prilozzjenije:Kolofon">Kolofon</a>
        </p>
      </div>
    </div>

    <h2 class="wiki-h2">Izbrannyje statji Slovnika</h2>
    <div class="scroll-x"><table class="wikitable">
      <thead><tr><th>Slovo</th><th>Czastj rjeczi</th><th>Sloj</th><th>Znaczenije</th></tr></thead>
      <tbody>${featured.slice(0, 24).map((e) => `
        <tr>
          <td><a class="wikilink" href="#/slovo/${encodeURIComponent(e.word)}"><b>${esc(e.word)}</b></a></td>
          <td class="dim">${esc(e.pos_qru || posLabel(e.pos))}</td>
          <td><span class="layer-tag ${layerBadgeClass(e.provenance?.layer)}">${esc(e.provenance?.layer_short || 'S1')}</span></td>
          <td>${esc(e.gloss || '—')}</td>
        </tr>`).join('')}
      </tbody>
    </table></div>

    <div class="portal-grid">
      <div class="portal-box">
        <h3>╬ Instrumjenty (Spjecialjnoje)</h3>
        <p><a href="#/Spjecialjnoje:Sklonjenije"><b>Sklonjenije i razbor</b></a> — sklonjenije suszczestvitjeljnyh, prilagatjeljnyh, glagolov, mjestoimjenij i czislitjeljnyh v VASM.</p>
        <p><a href="#/Spjecialjnoje:Fonologija"><b>Fonologija i pismo</b></a> — praslavjanskije zvukovyje zakony, normativnaja orfografija §2 ASKII i razdjeljenije na grafjemy.</p>
        <p><a href="#/Spjecialjnoje:Sintaksis"><b>Sintaksis</b></a> — provjerka soglasovanija i upravljenija padjezzami §9.2.</p>
      </div>
      <div class="portal-box">
        <h3>╬ Prilozzjenija</h3>
        <p><a href="#/Prilozzjenije:Grammatika"><b>Grammatika</b></a> — pravila jazyka i ih objasnjenija, proczitannyje iz koda.</p>
        <p><a href="#/Prilozzjenije:Biblija"><b>Biblija i korpus</b></a> — paralljeljnyje rusinskije pjerjevody, zakony Cipfa/Hipsa i poisk KWIC.</p>
        <p><a href="#/Prilozzjenije:Sravnjenije"><b>Korjeni i dialjekty</b></a> — praindojevropjejskije korni, karta MDS, izoglossy i koljeksifikacija.</p>
        <p><a href="#/Prilozzjenije:Kolofon"><b>Kolofon i mjetriki</b></a> — entropija paradigmy PCFP, kontroljnaja tocznostj i hjeszy SHA-256.</p>
      </div>
    </div>
  `;

  const inp = container.querySelector('#home-search');
  const go = () => {
    const q = inp.value.trim();
    if (q) window.location.hash = `#/slovo/${encodeURIComponent(q)}`;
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

  if (route.kind === 'special' && route.tool === 'Sluczajnaja') {
    window.location.hash = await pickRandomArticleHash();
    return;
  }

  // As on the rest of the site, opening another page sews another cloth.
  const page = `${route.kind}:${route.tool || route.name || ''}`;
  if (page !== clothPage) {
    clothPage = page;
    clothIndex = [...page].reduce((h, c) => (h * 31 + c.charCodeAt(0)) % 9973, 7);
    clothPart?.(clothIndex);
  }

  // Trigger coarse-row demoscene decrunch animation on page switch
  paper.classList.remove('enter');
  void paper.offsetWidth;
  paper.classList.add('enter');

  const ctx = {
    wasm, data, ui: uiCatalog, esc, fmtNum, fmtPct,
    posLabel, layerLabel, layerShort, setTabs,
  };

  try {
    if (route.kind === 'glavnaja') {
      setActiveRail('Glavnaja');
      document.title = 'SLOVNIK — Svobodnyj rusinskij slovarj';
      await renderMainPage(paper, ctx);
    } else if (route.kind === 'slovo') {
      setActiveRail('');
      document.title = `${route.word} — SLOVNIK`;
      await renderArticle(paper, ctx, route.word, route.sub, route.h);
    } else if (route.kind === 'special') {
      setActiveRail(`Spjecialjnoje:${route.tool}`);
      document.title = `Spjecialjnoje:${route.tool} — SLOVNIK`;
      await renderSpecial(paper, ctx, route.tool, route.param);
    } else if (route.kind === 'appendix') {
      setActiveRail(`Prilozzjenije:${route.name}`);
      document.title = `Prilozzjenije:${route.name} — SLOVNIK`;
      await renderAppendix(paper, ctx, route.name, route.param);
    }
    if (seq !== renderSeq) return;
    const target = route.h && document.getElementById(`sec-pos-${route.h}`);
    if (target) target.scrollIntoView();
    else window.scrollTo(0, 0);
  } catch (err) {
    if (seq !== renderSeq) return;
    paper.innerHTML = `<div class="err-box"><strong>Oszibka zagruzki:</strong> ${esc(err.message || String(err))}</div>
      <p><a class="btn" href="#/Glavnaja">Na glavnuju</a></p>`;
  }
}

function initSearchBox() {
  const form = document.getElementById('wiki-search-form');
  const inp = document.getElementById('wiki-search-input');
  const drop = document.getElementById('wiki-search-drop');
  if (!form || !inp || !drop) return;

  let timer = null;
  inp.addEventListener('input', () => {
    clearTimeout(timer);
    const q = inp.value.trim();
    if (!q) { drop.hidden = true; drop.innerHTML = ''; return; }
    timer = setTimeout(async () => {
      const rows = await data.search(q, 14).catch(() => []);
      if (!rows.length) {
        drop.innerHTML = `<a class="search-row" href="#/slovo/${encodeURIComponent(q)}"><span class="s-word">${esc(q)}</span><span class="layer-tag l-l5">VASM</span><span class="dim s-gloss">Otkrytj zzivuju paradigmu</span></a>`;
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
    }, 90);
  });

  form.addEventListener('submit', (e) => {
    e.preventDefault();
    const q = inp.value.trim();
    drop.hidden = true;
    if (q) window.location.hash = `#/slovo/${encodeURIComponent(q)}`;
  });

  drop.addEventListener('click', () => { drop.hidden = true; });
  document.addEventListener('click', (e) => {
    if (!form.contains(e.target)) drop.hidden = true;
  });

  document.addEventListener('keydown', (e) => {
    const tag = (e.target?.tagName || '').toUpperCase();
    const editing = tag === 'INPUT' || tag === 'TEXTAREA' || tag === 'SELECT';
    if (e.key === '/' && !editing && !e.ctrlKey && !e.metaKey && !e.altKey) {
      e.preventDefault();
      inp.focus();
      inp.select();
    } else if (e.key === 'Escape') {
      drop.hidden = true;
      document.getElementById('wiki-rail')?.classList.remove('open');
    }
  });
}

// The background. Under the site's roof it is the site's own cloth (the
// great-schema robe of cloth.js, two directories up); served alone, or where
// the cloth cannot start, it is a plain woven grid.
let clothPart = null;
let clothPage = '';
let clothIndex = 2;

async function initBackground() {
  const toggle = document.getElementById('fx-toggle');
  let enabled = true;
  let weave = null;
  try {
    const { startCloth } = await import(new URL('../../cloth.js', import.meta.url).href);
    clothPart = startCloth(null);
    clothPart(clothIndex);
  } catch {
    weave = startWeave(document.getElementById('fx'));
  }
  const sync = () => {
    // The cloth may have replaced the canvas, so it is looked up each time.
    const canvas = document.getElementById('fx');
    if (canvas) canvas.hidden = !enabled;
    weave?.setEnabled(enabled);
    toggle?.setAttribute('aria-pressed', String(enabled));
    if (toggle) toggle.textContent = enabled ? 'Fon: vkl.' : 'Fon: vykl.';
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

  function draw(t) {
    const w = canvas.width, h = canvas.height;
    ctx2d.fillStyle = '#050404';
    ctx2d.fillRect(0, 0, w, h);
    if (!enabled) return;

    const step = 36;
    const phase = (t || 0) * 0.00025;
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

    // Subtle shifting woven crosses (gold & copper stitches along the dark cloth)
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
      el.textContent = `VASM: gotov (${meta.ops.length || 27} op.)`;
    }
  }).catch(() => {
    const el = document.getElementById('wasm-pill');
    if (el) {
      el.className = 'wasm-line error';
      el.textContent = 'VASM: oszibka';
    }
  });

  const col = await data.loadColophon().catch(() => null);
  if (col) {
    colophonCache = col;
    const audit = col.superset_audit || {};
    const rs = document.getElementById('rail-stats');
    const fs = document.getElementById('footer-stats');
    if (rs) rs.textContent = `${fmtNum(audit.total_qru_entries)} statjej · ${fmtNum(audit.total_qru_unique_headwords)} slov`;
    if (fs) fs.textContent = `${fmtNum(audit.total_qru_entries)} statjej`;
  }
}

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
