// Slovnik VASM klijent — tocznoje sootvjetstvije ABI crates/slovnik-wasm
// Eksportirujet createWasmClient() s asinhronnym call(op, payload)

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
        throw new Error(`Oszibka zagruzki VASM: HTTP ${response.status} (${wasmUrl})`);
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
      throw new Error('VASM modujl nje inicializirovan');
    }
    const { memory, alloc, dealloc, dispatch } = exportsObj;
    const buffers = [];

    function write(text) {
      const bytes = encoder.encode(text);
      const ptr = alloc(bytes.length) >>> 0;
      if (!ptr) {
        throw new RangeError('Vhodnyje dannyje VASM prjevyszajut prjedjel 4 MiB');
      }
      const pair = [ptr, bytes.length];
      buffers.push(pair);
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
      const msg = parsed && parsed.error ? parsed.error : `Opjeracija VASM "${op}" nje udalasj`;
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

  async function translateEnToQru(text) {
    const res = await call('translate_en_to_qru', { text: String(text || '') });
    if (res && typeof res.output === 'string') return res.output;
    if (res && typeof res.ruthenian === 'string') return res.ruthenian;
    return '';
  }

  return {
    init,
    call,
    translateEnToQru,
    get status() {
      return meta;
    },
  };
}
