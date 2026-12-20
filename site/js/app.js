// Slovnik SPA router, sidebar shell, global keyboard shortcuts, and shared `ctx` provider

import { createWasmClient } from './wasm.js';
import { createDataClient } from './data.js';

export const STATION_GROUPS = [
  {
    label: 'Dictionary',
    items: [
      { id: 'lexicography', num: '01', title: 'Lexicography · Slovnik' },
    ],
  },
  {
    label: 'Phonology & Script',
    items: [
      { id: 'historical', num: '02', title: 'Historical Phonology' },
      { id: 'phonetics', num: '05', title: 'Phonology & Phonetics' },
      { id: 'orthography', num: '06', title: 'Orthography' },
    ],
  },
  {
    label: 'Morphology & Derivation',
    items: [
      { id: 'morphology', num: '03', title: 'Inflectional Morphology' },
      { id: 'derivation', num: '04', title: 'Derivational Morphology' },
      { id: 'infotheory', num: '10', title: 'Info-Theoretic Morphology' },
      { id: 'fst', num: '15', title: 'FST Complexity' },
    ],
  },
  {
    label: 'Syntax, MT & Corpus',
    items: [
      { id: 'mt', num: '07', title: 'Rule-Based MT & Bible' },
      { id: 'syntax', num: '08', title: 'Syntax & Clitics' },
      { id: 'corpus', num: '09', title: 'Corpus & Zipf/Heaps' },
      { id: 'prost_slovo', num: '14', title: 'Prost Slovo' },
    ],
  },
  {
    label: 'Comparative & Provenance',
    items: [
      { id: 'dialectometry', num: '11', title: 'Lexicostatistics & Dialectometry' },
      { id: 'semantics', num: '12', title: 'Lexical Semantics' },
      { id: 'typology', num: '13', title: 'Typology' },
      { id: 'pie', num: '16', title: 'PIE & Balto-Slavic Roots' },
      { id: 'colophon', num: '17', title: 'Colophon & Proof' },
    ],
  },
];

const ALL_STATION_IDS = new Set(
  STATION_GROUPS.flatMap((g) => g.items.map((item) => item.id))
);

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
  return Number(n).toLocaleString('en-US');
}

export function fmtPct(n, digits = 1) {
  if (n === null || n === undefined || Number.isNaN(Number(n))) return '—';
  const v = Number(n);
  const pct = Math.abs(v) <= 1 ? v * 100 : v;
  return `${pct.toFixed(digits)}%`;
}

const wasm = createWasmClient('./wasm/slovnik_wasm.wasm');
const data = createDataClient('./data');
const moduleCache = new Map();

let renderSeq = 0;

function parseHash() {
  const raw = (window.location.hash || '').replace(/^#\/?/, '');
  if (!raw) return { stationId: 'lexicography', param: null };
  const slash = raw.indexOf('/');
  const stationId = slash === -1 ? raw : raw.slice(0, slash);
  const param = slash === -1 ? null : decodeURIComponent(raw.slice(slash + 1));
  if (!ALL_STATION_IDS.has(stationId)) {
    return { stationId: 'lexicography', param: null };
  }
  return { stationId, param: param || null };
}

function navigate(stationId, param = null) {
  const target = ALL_STATION_IDS.has(stationId) ? stationId : 'lexicography';
  const nextHash = param
    ? `#/${target}/${encodeURIComponent(param)}`
    : `#/${target}`;
  if (window.location.hash === nextHash) {
    renderCurrentRoute();
  } else {
    window.location.hash = nextHash;
  }
}

function openEntry(lemma) {
  if (!lemma) return;
  navigate('lexicography', lemma);
}

function buildSidebar() {
  const nav = document.getElementById('station-nav');
  if (!nav) return;
  nav.innerHTML = STATION_GROUPS.map((group) => `
    <div class="nav-group">
      <div class="nav-group-label">${esc(group.label)}</div>
      ${group.items.map((item) => `
        <a class="nav-item" href="#/${esc(item.id)}" data-station="${esc(item.id)}">
          <span class="nav-num">${esc(item.num)}</span>
          <span class="nav-title">${esc(item.title)}</span>
        </a>
      `).join('')}
    </div>
  `).join('');

  nav.addEventListener('click', (e) => {
    if (e.target.closest('.nav-item')) {
      document.getElementById('sidebar')?.classList.remove('open');
    }
  });
}

function updateActiveNav(stationId) {
  const links = document.querySelectorAll('#station-nav .nav-item');
  for (const el of links) {
    el.classList.toggle('active', el.dataset.station === stationId);
  }
}

function updateWasmPill(state, label) {
  const pill = document.getElementById('wasm-status');
  if (!pill) return;
  pill.className = `wasm-pill wasm-${state}`;
  const txt = pill.querySelector('.wasm-pill-text');
  if (txt) txt.textContent = label;
}

async function hydrateHeader() {
  wasm.init().then((meta) => {
    const count = meta.ops.length || 28;
    updateWasmPill('ready', `WASM Ready · ${count} ops`);
  }).catch((err) => {
    updateWasmPill('error', 'WASM Unavailable');
    console.error('WASM init failed:', err);
  });

  try {
    const colophon = await data.loadColophon();
    const el = document.getElementById('header-metrics');
    if (!el || !colophon) return;
    const audit = colophon.superset_audit || {};
    const totalEntries = audit.total_qru_entries;
    const uniqueWords = audit.total_qru_unique_headwords;
    const verified = audit.totality_verified;

    el.innerHTML = `
      <span class="metric-chip">Entries <strong>${esc(fmtNum(totalEntries))}</strong></span>
      <span class="metric-chip">Headwords <strong>${esc(fmtNum(uniqueWords))}</strong></span>
      <span class="metric-chip ${verified ? 'metric-chip-ok' : ''}">
        ${verified ? '✓ Superset Verified' : 'Audit Pending'}
      </span>
    `;
  } catch (err) {
    const el = document.getElementById('header-metrics');
    if (el) {
      el.innerHTML = `<span class="metric-chip muted">Offline dataset not loaded</span>`;
    }
    console.warn('Colophon load failed:', err);
  }
}

async function loadStationModule(stationId) {
  if (moduleCache.has(stationId)) return moduleCache.get(stationId);
  const mod = await import(`./stations/${stationId}.js`);
  moduleCache.set(stationId, mod);
  return mod;
}

async function renderCurrentRoute() {
  const seq = ++renderSeq;
  const { stationId, param } = parseHash();
  updateActiveNav(stationId);

  const root = document.getElementById('station-root');
  if (!root) return;
  root.innerHTML = `<div class="loading-box">Loading station <span class="mono">${esc(stationId)}</span>…</div>`;

  const ctx = {
    wasm,
    data,
    openEntry,
    navigate,
    esc,
    fmtNum,
    fmtPct,
    param,
  };

  try {
    const mod = await loadStationModule(stationId);
    if (seq !== renderSeq) return;
    if (typeof mod.render !== 'function') {
      throw new Error(`Station module "${stationId}.js" does not export render(container, ctx)`);
    }
    root.innerHTML = '';
    await mod.render(root, ctx);
    if (seq === renderSeq) {
      document.getElementById('main-stage')?.scrollTo?.(0, 0);
      window.scrollTo(0, 0);
    }
  } catch (err) {
    if (seq !== renderSeq) return;
    console.error(`Failed to render station "${stationId}":`, err);
    root.innerHTML = `
      <div class="station-header">
        <h1>Station: <span class="mono">${esc(stationId)}</span></h1>
      </div>
      <div class="error-box">
        <strong>Unable to load station "${esc(stationId)}":</strong> ${esc(err.message || String(err))}
      </div>
      <button class="btn btn-primary" type="button" id="back-lex-btn">Return to Lexicography</button>
    `;
    root.querySelector('#back-lex-btn')?.addEventListener('click', () => navigate('lexicography'));
  }
}

function focusDictionarySearch() {
  const existing = document.getElementById('lex-search-input');
  if (existing) {
    existing.focus();
    existing.select();
    return;
  }
  navigate('lexicography');
  setTimeout(() => {
    const input = document.getElementById('lex-search-input');
    if (input) {
      input.focus();
      input.select();
    }
  }, 80);
}

function initGlobalControls() {
  const toggleBtn = document.getElementById('sidebar-toggle');
  const sidebar = document.getElementById('sidebar');
  toggleBtn?.addEventListener('click', () => {
    sidebar?.classList.toggle('open');
  });

  document.getElementById('quick-search-btn')?.addEventListener('click', focusDictionarySearch);

  window.addEventListener('keydown', (e) => {
    if (e.key !== '/' || e.ctrlKey || e.metaKey || e.altKey) return;
    const tag = (document.activeElement?.tagName || '').toLowerCase();
    if (tag === 'input' || tag === 'textarea' || tag === 'select' || document.activeElement?.isContentEditable) {
      return;
    }
    e.preventDefault();
    focusDictionarySearch();
  });

  window.addEventListener('hashchange', renderCurrentRoute);
}

buildSidebar();
initGlobalControls();
hydrateHeader();
renderCurrentRoute();
