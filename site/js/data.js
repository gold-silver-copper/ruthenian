// Slovnik sharded static JSON loader
// Mirrors exact prefix normalization & 2-char/3-char sub-sharding logic from:
//   - crates/slovnik-compile/src/emit.rs (`shard_prefix`, `write_sharded_bucket`)
//   - crates/slovnik-compile/src/ortho.rs (`normalize_lookup_key`)

const LAYER_ORDER = {
  L1: 1,
  OCS: 2,
  L2d: 3,
  L2s: 4,
  L3: 5,
  L4i: 6,
  L4s: 7,
  L5a: 8,
  L5o: 9,
};

const COMBINING_STRIP = /[\u0300\u0301\u0302\u0304\u0306\u0308\u030F\u0311]/g;
const UNICODE_ALPHA = /\p{L}/u;

/**
 * Normalize lookup key identically to `crates/slovnik-compile/src/ortho.rs::normalize_lookup_key`.
 */
export function normalizeLookupKey(lang, word) {
  if (!word) return '';
  let s = String(word).trim().replace(COMBINING_STRIP, '');
  let out = '';
  for (const ch of s) {
    if (ch === 'ё' || ch === 'Ё') {
      out += 'е';
    } else if (ch === 'ґ' || ch === 'Ґ') {
      out += 'г';
    } else if (ch === '’' || ch === '\u02BC') {
      out += "'";
    } else {
      out += ch.toLowerCase();
    }
  }
  return out;
}

/**
 * Exact JS port of `crates/slovnik-compile/src/emit.rs::shard_prefix(s, len, ascii_only)`.
 */
export function shardPrefix(str, len, asciiOnly) {
  const chars = [];
  for (const c of String(str || '')) {
    const lc = c.toLowerCase();
    const first = lc[0] || c;
    if (asciiOnly) {
      if (first >= 'a' && first <= 'z') {
        chars.push(first);
      }
    } else if (UNICODE_ALPHA.test(first)) {
      chars.push(first);
    }
    if (chars.length >= len) break;
  }
  if (chars.length === 0) return '_other';
  const exact = chars.slice(0, len).join('');
  if (chars.length < 2) return `${exact}_`;
  return exact;
}

function countAlphaChars(str, asciiOnly) {
  let n = 0;
  for (const c of String(str || '')) {
    const first = (c.toLowerCase())[0] || c;
    if (asciiOnly ? (first >= 'a' && first <= 'z') : UNICODE_ALPHA.test(first)) {
      n += 1;
    }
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
        throw new Error(`Data fetch failed: HTTP ${res.status} (${url})`);
      }
      return res.json();
    }).catch((err) => {
      jsonCache.delete(url);
      throw err;
    });

    jsonCache.set(url, promise);
    return promise;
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

  /**
   * Resolve which shard keys to load for a query under a ShardManifest.
   */
  function resolveShardKeys(manifest, rawQuery, asciiOnly, maxMulti = 8) {
    if (!manifest || !manifest.shards) return [];
    const shards = manifest.shards;
    const subsharded = new Set(manifest.subsharded_2char_prefixes || []);
    const alphaCount = countAlphaChars(rawQuery, asciiOnly);

    if (alphaCount === 0) {
      return shards._other ? ['_other'] : [];
    }

    if (alphaCount === 1) {
      const p1 = shardPrefix(rawQuery, 2, asciiOnly); // e.g. "a_"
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

    const p2 = shardPrefix(rawQuery, 2, asciiOnly);
    if (subsharded.has(p2)) {
      if (alphaCount >= 3) {
        const p3 = shardPrefix(rawQuery, 3, asciiOnly);
        return shards[p3] ? [p3] : [];
      }
      // User typed 2 chars of a subsharded prefix: include exact 2-char shard (if any) + matching 3-char shards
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

    if (shards[p2]) {
      return [p2];
    }

    return [];
  }

  /**
   * Search across sharded search indexes (`qru`, `ru`, `uk`, `pl`, `en`).
   * Returns ranked matching SearchIndexRow objects: `{ q, w, p, l, g }`.
   */
  async function search(lang, query, limit = 40) {
    const trimmed = String(query || '').trim();
    if (!trimmed) return [];

    const manifestAll = await loadSearchManifest();
    const langManifest = manifestAll?.languages?.[lang];
    if (!langManifest) return [];

    const asciiOnly = lang === 'qru' || lang === 'en';
    const normQuery = normalizeLookupKey(lang, trimmed);
    const shardKeys = resolveShardKeys(langManifest, normQuery, asciiOnly, 8);
    if (shardKeys.length === 0) return [];

    const chunks = await Promise.all(
      shardKeys.map((sk) =>
        fetchJson(`search/${lang}/${encodeURIComponent(sk)}.json`).catch(() => [])
      )
    );

    const matches = [];
    for (const rows of chunks) {
      if (!Array.isArray(rows)) continue;
      for (const row of rows) {
        const rq = normalizeLookupKey(lang, row.q);
        const rw = (row.w || '').toLowerCase();
        let score = 99;
        if (rq === normQuery || (lang === 'qru' && rw === normQuery)) {
          score = 0;
        } else if (rq.startsWith(normQuery) || (lang === 'qru' && rw.startsWith(normQuery))) {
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

  /**
   * Load full EntryDetailOut records matching `lemma` from sharded `entries/<prefix>.json`.
   * Exact case match first, falling back to case-insensitive and mark-insensitive match.
   */
  async function loadEntry(lemma) {
    const trimmed = String(lemma || '').trim();
    if (!trimmed) return [];

    const manifest = await loadEntriesManifest();
    const subsharded = new Set(manifest?.subsharded_2char_prefixes || []);
    const p2 = shardPrefix(trimmed, 2, true);
    let shardKey = p2;
    if (subsharded.has(p2)) {
      shardKey = shardPrefix(trimmed, 3, true);
    }

    if (!manifest?.shards?.[shardKey]) {
      // Fallback: if 2-char wasn't found directly, try exact shard lookup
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
    loadColophon,
    loadStation,
    search,
    loadEntry,
    normalizeLookupKey,
    shardPrefix,
  };
}
