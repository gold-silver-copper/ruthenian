// Slovnik static data loader (qru corpus).

import { ROUTES, t } from './strings.js';

const LAYER_ORDER = {
  S1: 1,
  S1a: 2,
  S2: 3,
  S2m: 4,
  S3: 5,
  S4f: 6,
  S4o: 7,
  S5v: 8,
  S5o: 9,
};

const LAYER_GROUP = { S1: 0, S1a: 0, S2: 1, S2m: 1, S3: 1, S5v: 2, S5o: 2, S4f: 3, S4o: 3 };
const POS_ORDER = { noun: 1, verb: 2, adj: 3, adv: 4, pron: 5, num: 6, prep: 7, conj: 8, particle: 9 };

const COMBINING_STRIP = /[\u0300\u0301\u0302\u0304\u0306\u0308\u030F\u0311]/g;

// The hash belongs to the router, so section links must include the article.
export function articleHash(word, h, tab = ROUTES.sub.statja) {
  const base = `#/${ROUTES.slovo}/${encodeURIComponent(word)}`;
  return h ? `${base}/${tab}/${h}` : tab === ROUTES.sub.statja ? base : `${base}/${tab}`;
}

export function articleLabel(word, h) {
  return h ? `${word} (${h})` : word;
}

export function normalizeLookupKey(word) {
  if (!word) return '';
  const s = String(word).trim().replace(COMBINING_STRIP, '');
  // Case belongs to the headword (Lis vs lis), not to the shard name.
  return s.replace(/[’\u02BC]/g, "'");
}

export function shardPrefix(str, len) {
  const chars = [];
  for (const c of String(str || '')) {
    const first = (c.toLowerCase())[0] || c;
    if (first >= 'a' && first <= 'z') {
      chars.push(first);
    }
    if (chars.length >= len) break;
  }
  if (chars.length === 0) return '_other';
  const exact = chars.slice(0, len).join('');
  if (chars.length < 2) return `${exact}_`;
  return exact;
}

function alphaChars(str) {
  let out = '';
  for (const c of String(str || '')) {
    const first = (c.toLowerCase())[0] || c;
    if (first >= 'a' && first <= 'z') out += first;
  }
  return out;
}

// A word lives in the shard named by its longest letter prefix (at most
// `max_depth` letters) that the manifest lists.
function shardFor(manifest, word) {
  const shards = manifest?.shards;
  if (!shards) return null;
  for (let len = manifest.max_depth || 3; len >= 2; len -= 1) {
    const key = shardPrefix(word, len);
    if (shards[key]) return key;
  }
  return null;
}

export function createDataClient(baseUrl = './data', library = null) {
  const jsonCache = new Map();

  async function fetchJson(relPath) {
    const url = `${baseUrl}/${relPath}`;
    if (jsonCache.has(url)) return jsonCache.get(url);

    const promise = fetch(url).then(async (res) => {
      if (!res.ok) {
        throw new Error(t('data.err_http', { status: res.status, url }));
      }
      return res.json();
    }).catch((err) => {
      jsonCache.delete(url);
      throw err;
    });

    jsonCache.set(url, promise);
    return promise;
  }

  function loadUi() {
    return fetchJson('ui_qru.json');
  }

  function loadColophon() {
    return fetchJson('colophon.json');
  }

  function loadStation(name) {
    const clean = String(name).replace(/\.json$/i, '');
    return fetchJson(`stations/${clean}.json`);
  }

  function loadSearchManifest() {
    return fetchJson('search/manifest.json');
  }

  function loadEntriesManifest() {
    return fetchJson('entries/manifest.json');
  }

  async function loadCorpusMatches(form) {
    const key = String(form || '').trim().toLowerCase();
    if (!key || key.length < 2) return [];
    const shardKey = shardPrefix(key, 2);
    const shard = await fetchJson(`corpus/idx/${encodeURIComponent(shardKey)}.json`).catch(() => null);
    const rows = shard?.[key];
    return Array.isArray(rows) ? rows : [];
  }

  // Shards a typed prefix can match: its own shard, then every shard below it.
  function resolveShardKeys(manifest, rawQuery, maxMulti = 8) {
    const shards = manifest?.shards;
    if (!shards) return [];
    const alpha = alphaChars(rawQuery);
    if (!alpha) return shards._other ? ['_other'] : [];
    const own = shardFor(manifest, rawQuery);
    const keys = own ? [own] : [];
    for (const k of Object.keys(shards)) {
      if (keys.length >= maxMulti) break;
      if (k !== own && k.startsWith(alpha)) keys.push(k);
    }
    return keys;
  }

  // Entry shards store codes and indices; the labels live once in the UI catalog.
  let legendPromise = null;
  function loadLegend() {
    legendPromise ||= loadUi().then((ui) => {
      const layerOfShort = {};
      for (const [k, v] of Object.entries(ui.layer_short || {})) {
        if (k.startsWith('Layer')) layerOfShort[v] = k;
      }
      return { ui, layerOfShort };
    });
    return legendPromise;
  }

  function langName(ui, code) {
    return ui.languages?.[code] || t('data.other_lang');
  }

  function inflateEntry(raw, { ui, layerOfShort }) {
    const p = raw.provenance || {};
    const layer = layerOfShort[p.layer] || p.layer;
    const counts = {};
    for (const [code, n] of Object.entries(p.source_counts || {})) {
      const name = langName(ui, code);
      counts[name] = (counts[name] || 0) + n;
    }
    const sortedCounts = Object.fromEntries(Object.entries(counts).sort(([a], [b]) => (a < b ? -1 : a > b ? 1 : 0)));
    return {
      ...raw,
      pos_qru: ui.pos?.[raw.pos] || t('common.word_lower'),
      senses: (raw.senses || []).map((s) => ({
        ...s,
        source_langs: [...new Set((s.source_langs || []).map((c) => langName(ui, c)))].sort(),
      })),
      provenance: {
        ...p,
        layer,
        layer_short: p.layer,
        layer_qru: ui.layers?.[layer] || p.layer,
        tier_qru: ui.tiers?.[p.tier] || '',
        confidence_qru: ui.confidence?.[p.confidence] || '',
        source_counts: sortedCounts,
      },
    };
  }

  /**
   * Search across qru headwords (`search/qru/`).
   * Supports search(query, limit) and search('qru', query, limit).
   */
  async function search(arg1, arg2, arg3) {
    let query;
    let limit;
    if (arg1 === 'qru' && typeof arg2 === 'string') {
      query = arg2;
      limit = typeof arg3 === 'number' ? arg3 : 40;
    } else {
      query = arg1;
      limit = typeof arg2 === 'number' ? arg2 : 40;
    }

    const trimmed = String(query || '').trim();
    if (!trimmed) return [];

    const manifestAll = await loadSearchManifest();
    const langManifest = manifestAll?.languages?.qru;
    if (!langManifest) return [];

    const normQuery = normalizeLookupKey(trimmed);
    const shardKeys = resolveShardKeys(langManifest, normQuery, 8);
    const revManifest = manifestAll?.languages?.rev;
    const revNorm = trimmed.replace(/\u0301/g, '').toLowerCase();
    const revFold = Array.from(revNorm, (c) => String.fromCharCode(97 + (c.codePointAt(0) % 26))).join('');
    const revKey = revManifest && revNorm.length >= 2 ? shardPrefix(revFold, 2) : null;
    const hasRev = Boolean(revKey && revManifest?.shards?.[revKey]);

    const [chunks, revRows, legend] = await Promise.all([
      Promise.all(
        shardKeys.map((sk) =>
          fetchJson(`search/qru/${encodeURIComponent(sk)}.json`).catch(() => [])
        )
      ),
      hasRev ? fetchJson(`search/rev/${encodeURIComponent(revKey)}.json`).catch(() => []) : [],
      hasRev ? loadLegend().catch(() => null) : null,
    ]);

    const matches = [];
    const [stored, meant] = library ? await Promise.all([library.has(), library.byMeaning(trimmed)]) : [new Set(), []];
    for (const rows of chunks) {
      if (!Array.isArray(rows)) continue;
      for (const row of rows) {
        const rq = normalizeLookupKey(row.w);
        let score = 99;
        if (rq === normQuery) {
          score = 0;
        } else if (rq.startsWith(normQuery)) {
          score = 1;
        } else if (rq.includes(normQuery)) {
          score = 2;
        } else {
          continue;
        }
        matches.push({ row, score, rqLen: rq.length, own: stored.has(`${row.w}\0${row.p}`) });
      }
    }

    if (Array.isArray(revRows) && revRows.length) {
      const ui = legend?.ui;
      for (const row of revRows) {
        const rq = String(row.q || '');
        let score = 99;
        if (rq === revNorm) {
          score = 0;
        } else if (revNorm.length >= 3 && rq.startsWith(revNorm)) {
          score = 1;
        } else {
          continue;
        }
        const srcLang = ui ? langName(ui, row.s) : row.s;
        matches.push({
          row: { w: row.w, h: row.h, p: '', l: row.l, g: `${row.q} (${srcLang})` },
          score,
          rqLen: rq.length,
        });
      }
    }

    // Words the library means by this English word, with the section and layer of their entry.
    const meantRows = await Promise.all(meant.slice(0, limit).map(async (m) => {
      const key = shardFor(langManifest, m.w);
      const rows = key ? await fetchJson(`search/qru/${encodeURIComponent(key)}.json`).catch(() => []) : [];
      const row = rows.find((r) => r.w === m.w && r.p === m.p);
      return row && { ...row, g: m.g };
    }));
    meantRows.filter(Boolean).forEach((row, rank) => matches.push({ row, score: 0, rqLen: 0, own: true, rank }));

    // An exact match first; words of the library before others; then inherited
    // words before derived and learned ones, those before words of one Slavic language, respelled English last;
    // within a group, words with a definition, then the shorter.
    matches.sort((a, b) => {
      if (a.score !== b.score) return a.score - b.score;
      if (Boolean(a.own) !== Boolean(b.own)) return a.own ? -1 : 1;
      // A word by its own form, then words by their English meaning in the order of the library.
      if (a.rank !== b.rank) return (a.rank ?? -1) - (b.rank ?? -1);
      const ga = LAYER_GROUP[a.row.l] ?? 9;
      const gb = LAYER_GROUP[b.row.l] ?? 9;
      if (ga !== gb) return ga - gb;
      const da = a.row.g ? 0 : 1;
      const db = b.row.g ? 0 : 1;
      if (da !== db) return da - db;
      if (a.rqLen !== b.rqLen) return a.rqLen - b.rqLen;
      const la = LAYER_ORDER[a.row.l] ?? 99;
      const lb = LAYER_ORDER[b.row.l] ?? 99;
      if (la !== lb) return la - lb;
      const pa = POS_ORDER[a.row.p] ?? 50;
      const pb = POS_ORDER[b.row.p] ?? 50;
      if (pa !== pb) return pa - pb;
      return (a.row.w || '').localeCompare(b.row.w || '');
    });

    const out = [];
    const seen = new Set();
    for (const m of matches) {
      const key = `${m.row.w}\0${m.row.h || 0}`;
      if (seen.has(key)) continue;
      seen.add(key);
      out.push(m.row);
      if (out.length >= limit) break;
    }
    return out;
  }

  async function loadEntry(lemma) {
    const trimmed = String(lemma || '').trim();
    if (!trimmed) return [];

    const [manifest, legend] = await Promise.all([loadEntriesManifest(), loadLegend()]);
    const shardKey = shardFor(manifest, trimmed);
    if (!shardKey) return [];

    const raw = await fetchJson(`entries/${encodeURIComponent(shardKey)}.json`);
    if (!Array.isArray(raw)) return [];
    return raw.filter((e) => e.word === trimmed).map((e) => inflateEntry(e, legend));
  }

  return {
    loadUi,
    loadSearchManifest,
    loadColophon,
    loadStation,
    loadCorpusMatches,
    search,
    loadEntry,
    normalizeLookupKey,
    shardPrefix,
  };
}
