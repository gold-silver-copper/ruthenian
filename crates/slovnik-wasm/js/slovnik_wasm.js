// await initWasm(new URL('./slovnik_wasm.wasm', import.meta.url));
// const { ok, data, error } = call('inflect_noun', { lemma: 'dom' });
let wasm;
const encoder = new TextEncoder();
const decoder = new TextDecoder('utf-8', { fatal: true });

export async function initWasm(url) {
    const response = await fetch(url);
    if (!response.ok) throw new Error(`Slovnik WASM: HTTP ${response.status}`);
    const { instance } = await WebAssembly.instantiate(await response.arrayBuffer());
    wasm = instance.exports;
}

export function call(op, payload = {}) {
    if (!wasm) throw new Error('Await initWasm(url) before calling Slovnik');
    const { memory, alloc, dealloc, dispatch } = wasm;
    const buffers = [];
    function write(text) {
        const bytes = encoder.encode(text);
        const ptr = alloc(bytes.length) >>> 0;
        if (!ptr) throw new RangeError('Slovnik input exceeds 4 MiB');
        const pair = [ptr, bytes.length];
        buffers.push(pair);
        // Any allocation can grow memory, invalidating previous views.
        new Uint8Array(memory.buffer, ...pair).set(bytes);
        return pair;
    }
    try {
        const result = dispatch(...write(op), ...write(JSON.stringify(payload)));
        const pair = [Number(BigInt.asUintN(64, result) >> 32n), Number(result & 0xffffffffn)];
        buffers.push(pair);
        return JSON.parse(decoder.decode(new Uint8Array(memory.buffer, ...pair)));
    } finally {
        for (const pair of buffers) dealloc(...pair);
    }
}
