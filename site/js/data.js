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

function countAlphaChars(str) {
  let n = 0;
  for (const c of String(str || '')) {
    const first = (c.toLowerCase())[0] || c;
    if (first >= 'a' && first <= 'z') n += 1;
  }
  return n;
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

  function resolveShardKeys(manifest, rawQuery, maxMulti = 8) {
    if (!manifest || !manifest.shards) return [];
    const shards = manifest.shards;
    const subsharded = new Set(manifest.subsharded_2char_prefixes || []);
    const alphaCount = countAlphaChars(rawQuery);

    if (alphaCount === 0) {
      return shards._other ? ['_other'] : [];
    }

    if (alphaCount === 1) {
      const p1 = shardPrefix(rawQuery, 2);
      const letter = p1[0];
      const keys = [];
      if (shards[p1]) keys.push(p1);
      for (const k of Object.keys(shards)) {
        if (k !== p1 && k.startsWith(letter)) {
          keys.push(k);
          if (keys.length >= maxMulti) break;
        }
      }
      return keys;
    }

    const p2 = shardPrefix(rawQuery, 2);
    if (subsharded.has(p2)) {
      if (alphaCount >= 3) {
        const p3 = shardPrefix(rawQuery, 3);
        return shards[p3] ? [p3] : [];
      }
      const keys = [];
      if (shards[p2]) keys.push(p2);
      for (const k of Object.keys(shards)) {
        if (k !== p2 && k.startsWith(p2)) {
          keys.push(k);
          if (keys.length >= maxMulti) break;
        }
      }
      return keys;
    }

    return shards[p2] ? [p2] : [];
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
        const rq = normalizeLookupKey(row.q);
        const rw = (row.w || '').toLowerCase();
        let score = 99;
        if (rq === normQuery || rw === normQuery) {
          score = 0;
        } else if (rq.startsWith(normQuery) || rw.startsWith(normQuery)) {
          score = 1;
        } else if (rq.includes(normQuery)) {
          score = 2;
        } else {
          continue;
        }
        matches.push({ row, score, rqLen: rq.length });
      }
    }

    matches.sort((a, b) => {
      if (a.score !== b.score) return a.score - b.score;
      if (a.rqLen !== b.rqLen) return a.rqLen - b.rqLen;
      const la = LAYER_ORDER[a.row.l] ?? 99;
      const lb = LAYER_ORDER[b.row.l] ?? 99;
      if (la !== lb) return la - lb;
      return (a.row.w || '').localeCompare(b.row.w || '');
    });

    return matches.slice(0, limit).map((m) => m.row);
  }

  async function loadEntry(lemma) {
    const trimmed = String(lemma || '').trim();
    if (!trimmed) return [];

    const manifest = await loadEntriesManifest();
    const subsharded = new Set(manifest?.subsharded_2char_prefixes || []);
    const p2 = shardPrefix(trimmed, 2);
    let shardKey = p2;
    if (subsharded.has(p2)) {
      shardKey = shardPrefix(trimmed, 3);
    }

    if (!manifest?.shards?.[shardKey]) {
      if (manifest?.shards?.[p2]) {
        shardKey = p2;
      } else {
        return [];
      }
    }

    const bucket = await fetchJson(`entries/${encodeURIComponent(shardKey)}.json`);
    if (!Array.isArray(bucket)) return [];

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
