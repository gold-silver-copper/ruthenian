// Slovnik zagruzcik staticzeskih dannyh (iskljuczitjeljno rusinskij korpus)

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

export function normalizeLookupKey(word) {
  if (!word) return '';
  const s = String(word).trim().replace(COMBINING_STRIP, '');
  let out = '';
  for (const ch of s) {
    if (ch === '’' || ch === '\u02BC') {
      out += "'";
    } else {
      out += ch.toLowerCase();
    }
  }
  return out;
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

export function createDataClient(baseUrl = './data') {
  const jsonCache = new Map();

  async function fetchJson(relPath) {
    const url = `${baseUrl}/${relPath}`;
    if (jsonCache.has(url)) return jsonCache.get(url);

    const promise = fetch(url).then(async (res) => {
      if (!res.ok) {
        throw new Error(`Oszibka zagruzki dannyh: HTTP ${res.status} (${url})`);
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
    return ui.languages?.[code] || 'Inoj jazyk';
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
      pos_qru: ui.pos?.[raw.pos] || 'slovo',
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
   * Poisk po rusinskim zaglavnym slovam (`search/qru/`).
   * Poddjerzzivajet search(query, limit) i search('qru', query, limit).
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
    if (shardKeys.length === 0) return [];

    const chunks = await Promise.all(
      shardKeys.map((sk) =>
        fetchJson(`search/qru/${encodeURIComponent(sk)}.json`).catch(() => [])
      )
    );

    const matches = [];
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
        matches.push({ row, score, rqLen: rq.length });
      }
    }

    // An exact match first; then inherited words before derived and learned
    // ones, those before words of one Slavic language, respelled English last;
    // within a group, words with a definition, then the shorter.
    matches.sort((a, b) => {
      if (a.score !== b.score) return a.score - b.score;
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

    return matches.slice(0, limit).map((m) => m.row);
  }

  async function loadEntry(lemma) {
    const trimmed = String(lemma || '').trim();
    if (!trimmed) return [];

    const [manifest, legend] = await Promise.all([loadEntriesManifest(), loadLegend()]);
    const shardKey = shardFor(manifest, trimmed);
    if (!shardKey) return [];

    const raw = await fetchJson(`entries/${encodeURIComponent(shardKey)}.json`);
    if (!Array.isArray(raw)) return [];
    const bucket = raw.map((e) => inflateEntry(e, legend));

    const exact = bucket.filter((e) => e.word === trimmed);
    if (exact.length > 0) return exact;

    const lower = trimmed.toLowerCase();
    const ci = bucket.filter((e) => (e.word || '').toLowerCase() === lower);
    if (ci.length > 0) return ci;

    const bare = lower.replace(/'$/, '');
    return bucket.filter((e) => (e.word || '').toLowerCase().replace(/'$/, '') === bare);
  }

  return {
    loadUi,
    loadColophon,
    loadStation,
    search,
    loadEntry,
    normalizeLookupKey,
    shardPrefix,
  };
}
