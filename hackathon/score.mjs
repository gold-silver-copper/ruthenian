// Usage: node hackathon/score.mjs ProtoSlavic.jsonl submission.json [...]
// The project WASM is a comparison target, NOT an independent historical oracle.
import fs from 'node:fs';
const [dump, ...files] = process.argv.slice(2);
const wasm = fs.readFileSync(new URL('../site/wasm/slovnik_wasm.wasm', import.meta.url));
const { instance } = await WebAssembly.instantiate(wasm);
const { memory, alloc, dealloc, dispatch } = instance.exports;
function call(op, payload) {
  const put = s => {
    const bytes = Buffer.from(s);
    const ptr = alloc(bytes.length) >>> 0;
    new Uint8Array(memory.buffer, ptr, bytes.length).set(bytes);
    return [ptr, bytes.length];
  };
  const a = put(op), b = put(JSON.stringify(payload));
  const result = dispatch(...a, ...b);
  const ptr = Number(result >> 32n) >>> 0, len = Number(result & 0xffffffffn);
  const out = JSON.parse(Buffer.from(memory.buffer, ptr, len).toString());
  dealloc(...a); dealloc(...b); dealloc(ptr, len);
  return out.ok ? out.data : null;
}
const key = (word, pos) => JSON.stringify([word, pos]);
const rows = new Map();
for (const line of fs.readFileSync(dump, 'utf8').split('\n')) {
  if (!line.trim()) continue;
  const {word, pos} = JSON.parse(line);
  if (!['noun','verb'].includes(pos)) continue;
  const k = key(word, pos);
  // No etymon identifier in the shared protocol: never grade a guessed sense.
  rows.set(k, rows.has(k) ? null : {word, pos});
}
const reference = new Map();
for (const [k, row] of rows) {
  if (!row) continue;
  const {word, pos} = row;
  const lemma = call('derive_psl', {proto:word})?.trace.output;
  if (!lemma || !/^[a-z']+$/.test(lemma)) continue;
  const table = call(`inflect_${pos}`, {lemma});
  const forms = (table?.paradigm ?? table?.non_past ?? []).map(cell =>
    [`${cell.case ?? cell.person}.${cell.number}`, cell.form]);
  reference.set(k,{lemma,forms});
}
for (const file of files) {
  const output = JSON.parse(fs.readFileSync(file,'utf8'));
  const entries = new Map(output.entries.map(e => [key(e.source,e.pos),e]));
  let covered=0, exact=0, cells=0, hits=0, complete=0, paradigms=0, traces=0;
  for (const [k,{lemma,forms}] of reference) {
    const e = entries.get(k);
    if (e) covered++;
    if (e?.trace?.length || (e?.trace && Object.keys(e.trace).length)) traces++;
    if (e?.lemma?.toLowerCase().replace(/'$/, '') === lemma.replace(/'$/, '')) exact++;
    cells += forms.length;
    const n = forms.filter(([feature,form]) => e?.forms?.[feature] === form).length;
    hits += n;
    if (forms.length) {paradigms++; if (n===forms.length) complete++;}
  }
  console.log(JSON.stringify({file,rows:reference.size,covered,exact,traces,cells,hits,paradigms,complete}));
}
