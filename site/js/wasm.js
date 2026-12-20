// Slovnik WASM client — exact ABI matching crates/slovnik-wasm/js/slovnik_wasm.js
// Exports createWasmClient() with async call(op, payload) -> data (throws on {ok:false, error})

const encoder = new TextEncoder();
const decoder = new TextDecoder('utf-8', { fatal: true });

export function createWasmClient(wasmUrl = './wasm/slovnik_wasm.wasm') {
  let exportsObj = null;
  let initPromise = null;
  let meta = { ready: false, version: null, ops: [], error: null };

  async function init() {
    if (exportsObj) return meta;
    if (initPromise) return initPromise;

    initPromise = (async () => {
      const response = await fetch(wasmUrl);
      if (!response.ok) {
        throw new Error(`Slovnik WASM fetch failed: HTTP ${response.status} (${wasmUrl})`);
      }
      const bytes = await response.arrayBuffer();
      const { instance } = await WebAssembly.instantiate(bytes);
      exportsObj = instance.exports;

      const ping = invokeRaw('ping', {});
      meta = {
        ready: true,
        version: ping.version || '0.1.0',
        ops: Array.isArray(ping.ops) ? ping.ops : [],
        error: null,
      };
      return meta;
    })().catch((err) => {
      initPromise = null;
      meta = { ready: false, version: null, ops: [], error: err.message || String(err) };
      throw err;
    });

    return initPromise;
  }

  function invokeRaw(op, payload = {}) {
    if (!exportsObj) {
      throw new Error('Slovnik WASM not initialized');
    }
    const { memory, alloc, dealloc, dispatch } = exportsObj;
    const buffers = [];

    function write(text) {
      const bytes = encoder.encode(text);
      const ptr = alloc(bytes.length) >>> 0;
      if (!ptr) {
        throw new RangeError('Slovnik WASM input exceeds 4 MiB allocation limit');
      }
      const pair = [ptr, bytes.length];
      buffers.push(pair);
      // Any allocation can grow linear memory, invalidating previous views.
      new Uint8Array(memory.buffer, pair[0], pair[1]).set(bytes);
      return pair;
    }

    let parsed;
    try {
      const opPair = write(op);
      const reqPair = write(JSON.stringify(payload ?? {}));
      const result = dispatch(opPair[0], opPair[1], reqPair[0], reqPair[1]);
      const ptr = Number(BigInt.asUintN(64, result) >> 32n);
      const len = Number(result & 0xffffffffn);
      const resPair = [ptr, len];
      buffers.push(resPair);
      const text = decoder.decode(new Uint8Array(memory.buffer, ptr, len));
      parsed = JSON.parse(text);
    } finally {
      for (const pair of buffers) {
        dealloc(pair[0], pair[1]);
      }
    }

    if (!parsed || parsed.ok !== true) {
      const msg = parsed && parsed.error ? parsed.error : `WASM op "${op}" failed`;
      throw new Error(msg);
    }
    return parsed.data;
  }

  async function call(op, payload = {}) {
    if (!exportsObj) {
      await init();
    }
    return invokeRaw(op, payload);
  }

  return {
    init,
    call,
    get status() {
      return meta;
    },
  };
}
