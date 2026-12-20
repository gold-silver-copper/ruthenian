// Slovnik marshrutizator, bokovaja panjelj, gorjaczije klaviszi i obszczij kontekst `ctx`
// Vjesj intjerfjejs proczedurno gjenerirujetsja iz `site-data/ui_qru.json`.

import { createWasmClient } from './wasm.js';
import { createDataClient } from './data.js';

export const STATION_GROUP_DEFS = [
  {
    key: 'dictionary',
    fallback: 'Slovarj',
    items: [
      { id: 'lexicography', num: '01', fallback: 'Slovnik · Rusinskij slovarj' },
    ],
  },
  {
    key: 'phonology',
    fallback: 'Fonologija i pismo',
    items: [
      { id: 'historical', num: '02', fallback: 'Istoriczeskaja fonologija' },
      { id: 'phonetics', num: '05', fallback: 'Fonologija i fonjetika' },
      { id: 'orthography', num: '06', fallback: 'Normativnaja orfografija' },
    ],
  },
  {
    key: 'morphology',
    fallback: 'Morfologija i slovoobrazovanije',
    items: [
      { id: 'morphology', num: '03', fallback: 'Slovoizmjenjenije' },
      { id: 'derivation', num: '04', fallback: 'Slovoobrazovanije' },
      { id: 'infotheory', num: '10', fallback: 'Informacionnaja morfologija' },
      { id: 'fst', num: '15', fallback: 'Konjecznyje avtomaty' },
    ],
  },
  {
    key: 'syntax',
    fallback: 'Sintaksis i korpus',
    items: [
      { id: 'mt', num: '07', fallback: 'Diglossija i cztenije Bibliji' },
      { id: 'syntax', num: '08', fallback: 'Sintaksis i klitiki' },
      { id: 'corpus', num: '09', fallback: 'Korpus i zakony czastot' },
      { id: 'prost_slovo', num: '14', fallback: 'Prostoje Slovo' },
    ],
  },
  {
    key: 'comparative',
    fallback: 'Sravnjenije i dokazatjeljstvo',
    items: [
      { id: 'dialectometry', num: '11', fallback: 'Leksikostatistika i dialjektomjetrija' },
      { id: 'semantics', num: '12', fallback: 'Leksiczeskaja sjemantika' },
      { id: 'typology', num: '13', fallback: 'Tipologija jazykov' },
      { id: 'pie', num: '16', fallback: 'Praindojevropjejskije korni' },
      { id: 'colophon', num: '17', fallback: 'Kolofon i dokazatjeljstvo' },
    ],
  },
];

const ALL_STATION_IDS = new Set(
  STATION_GROUP_DEFS.flatMap((g) => g.items.map((item) => item.id))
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
  return Number(n).toLocaleString('en-US').replace(/,/g, ' ');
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

let uiCatalog = null;
let renderSeq = 0;

function t(key, fallback = '') {
  return uiCatalog?.strings?.[key] || fallback || key;
}

function stationMeta(id) {
  const fromUi = uiCatalog?.stations?.[id];
  if (fromUi) return fromUi;
  for (const g of STATION_GROUP_DEFS) {
    const found = g.items.find((i) => i.id === id);
    if (found) return { num: found.num, title: found.fallback, subtitle: '' };
  }
  return { num: '00', title: id, subtitle: '' };
}

function posLabel(pos) {
  if (!pos) return 'slovo';
  const k = String(pos).toLowerCase();
  return uiCatalog?.pos?.[k] || k;
}

function layerLabel(layer) {
  if (!layer) return 'Sloj';
  return uiCatalog?.layers?.[layer] || uiCatalog?.layer_short?.[layer] || layer;
}

function layerShort(layer) {
  if (!layer) return 'S1';
  const s = uiCatalog?.layer_short?.[layer];
  if (s && s.length <= 4) return s;
  return layer.length <= 4 ? layer : 'S1';
}

function caseLabel(c) {
  return uiCatalog?.cases?.[c] || c;
}

function numLabel(n) {
  return uiCatalog?.numbers?.[n] || n;
}

function genderLabel(g) {
  return uiCatalog?.genders?.[g] || g;
}

function langLabel(code) {
  if (!code) return '';
  return uiCatalog?.languages?.[String(code).toLowerCase()] || code;
}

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
  nav.innerHTML = STATION_GROUP_DEFS.map((group) => {
    const gLabel = uiCatalog?.nav_groups?.[group.key] || group.fallback;
    return `
    <div class="nav-group">
      <div class="nav-group-label">${esc(gLabel)}</div>
      ${group.items.map((item) => {
        const meta = stationMeta(item.id);
        return `
        <a class="nav-item" href="#/${esc(item.id)}" data-station="${esc(item.id)}">
          <span class="nav-num">${esc(item.num)}</span>
          <span class="nav-title">${esc(meta.title)}</span>
        </a>`;
      }).join('')}
    </div>`;
  }).join('');

  if (!nav.dataset.bound) {
    nav.dataset.bound = '1';
    nav.addEventListener('click', (e) => {
      if (e.target.closest('.nav-item')) {
        document.getElementById('sidebar')?.classList.remove('open');
      }
    });
  }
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

async function hydrateShell() {
  try {
    uiCatalog = await data.loadUi();
    if (uiCatalog?.strings?.site_title) {
      document.title = `SLOVNIK · ${uiCatalog.strings.site_title}`;
    }
    const sub = document.getElementById('brand-subtitle');
    if (sub && uiCatalog?.strings?.brand_subtitle) {
      sub.textContent = `${uiCatalog.strings.brand_subtitle} · 17`;
    }
    buildSidebar();
  } catch (err) {
    console.warn('Katalog ui_qru.json nje zagruzzen:', err);
  }

  wasm.init().then((meta) => {
    const count = meta.ops.length || 29;
    updateWasmPill('ready', `VASM ${t('wasm_ready', 'gotov')} · ${count} ${t('ops_unit', 'opjeracij')}`);
  }).catch((err) => {
    updateWasmPill('error', t('wasm_error', 'VASM njedostupjen'));
    console.error('Oszibka zapuska VASM:', err);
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
      <span class="metric-chip">${esc(t('entries_label', 'Statji'))} <strong>${esc(fmtNum(totalEntries))}</strong></span>
      <span class="metric-chip">${esc(t('headwords_label', 'Slova'))} <strong>${esc(fmtNum(uniqueWords))}</strong></span>
      <span class="metric-chip ${verified ? 'metric-chip-ok' : ''}">
        ${verified ? `✓ ${esc(t('superset_verified', 'Polnota provjerjena'))}` : 'Provjerka'}
      </span>
    `;
  } catch (err) {
    const el = document.getElementById('header-metrics');
    if (el) {
      el.innerHTML = `<span class="metric-chip muted">Dannyje nje zagruzzeny</span>`;
    }
    console.warn('Oszibka zagruzki kolofona:', err);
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
  if (!uiCatalog) {
    try {
      uiCatalog = await data.loadUi();
      buildSidebar();
    } catch {
      // Fallback labels remain active
    }
  }
  const { stationId, param } = parseHash();
  updateActiveNav(stationId);

  const root = document.getElementById('station-root');
  if (!root) return;
  const meta = stationMeta(stationId);
  root.innerHTML = `<div class="loading-box">${esc(t('loading_station', 'Zagruzka stanciji'))} <span class="mono">${esc(meta.title)}</span>…</div>`;

  const ctx = {
    wasm,
    data,
    ui: uiCatalog,
    t,
    stationMeta,
    posLabel,
    layerLabel,
    layerShort,
    caseLabel,
    numLabel,
    genderLabel,
    langLabel,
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
      throw new Error(`Modulj stanciji "${stationId}" nje eksportirujet funkciju render`);
    }
    root.innerHTML = '';
    await mod.render(root, ctx);
    if (seq === renderSeq) {
      document.getElementById('main-stage')?.scrollTo?.(0, 0);
      window.scrollTo(0, 0);
    }
  } catch (err) {
    if (seq !== renderSeq) return;
    console.error(`Oszibka otrisovki stanciji "${stationId}":`, err);
    root.innerHTML = `
      <div class="station-header">
        <h1>${esc(meta.num)} · ${esc(meta.title)}</h1>
      </div>
      <div class="error-box">
        <strong>${esc(t('error_title', 'Oszibka'))}:</strong> ${esc(err.message || String(err))}
      </div>
      <button class="btn btn-primary" type="button" id="back-lex-btn">V Slovarj</button>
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
  if (toggleBtn && sidebar) {
    toggleBtn.addEventListener('click', () => sidebar.classList.toggle('open'));
  }

  const quickBtn = document.getElementById('quick-search-btn');
  if (quickBtn) {
    quickBtn.addEventListener('click', focusDictionarySearch);
  }

  document.addEventListener('keydown', (e) => {
    const tag = (e.target?.tagName || '').toUpperCase();
    const isEditing = tag === 'INPUT' || tag === 'TEXTAREA' || tag === 'SELECT' || e.target?.isContentEditable;
    if (e.key === '/' && !isEditing && !e.ctrlKey && !e.metaKey && !e.altKey) {
      e.preventDefault();
      focusDictionarySearch();
    } else if (e.key === 'Escape') {
      sidebar?.classList.remove('open');
    }
  });
}

buildSidebar();
initGlobalControls();
hydrateShell();
window.addEventListener('hashchange', renderCurrentRoute);
renderCurrentRoute();
