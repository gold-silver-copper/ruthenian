#!/usr/bin/env node
// The Ruthenian engine at the command line, for writing Ruthenian by rule
// instead of by ear. Needs site/wasm/slovnik_wasm.wasm (see tools/README.md).
//
//   node tools/qru.mjs noun dom            every case and number of a noun
//   node tools/qru.mjs adj dobryj          long and short adjective
//   node tools/qru.mjs verb "pisatj'"      present, past, imperative, participles
//   node tools/qru.mjs num 12              a numeral and its ordinal
//   node tools/qru.mjs pron personal Third Dual Feminine
//   node tools/qru.mjs psl '*gordъ'        a Proto-Slavic form by the sound laws
//   node tools/qru.mjs check "dva doma"    agreement and government of a phrase
//   node tools/qru.mjs lemma дом город     the headword for a Russian (or other Slavic) word
import fs from 'node:fs';
import path from 'node:path';
import os from 'node:os';
import { fileURLToPath } from 'node:url';

const here = path.dirname(fileURLToPath(import.meta.url));
const [op, ...args] = process.argv.slice(2);

if (op === 'lemma') {
  const file = process.env.QRU_LEMMAS || path.join(os.homedir(), '.cache/slovnik-lemmas.tsv');
  const want = new Set(args.map((a) => a.toLowerCase()));
  for (const line of fs.readFileSync(file, 'utf8').split('\n')) {
    const [src] = line.split('\t', 1);
    if (want.has(src)) console.log(line);
  }
  process.exit(0);
}

const bytes = fs.readFileSync(path.join(here, '../site/wasm/slovnik_wasm.wasm'));
const { instance } = await WebAssembly.instantiate(bytes);
const { memory, alloc, dealloc, dispatch } = instance.exports;
const enc = new TextEncoder();
const dec = new TextDecoder();
function call(name, payload) {
  const put = (t) => { const b = enc.encode(t); const p = alloc(b.length) >>> 0; new Uint8Array(memory.buffer, p, b.length).set(b); return [p, b.length]; };
  const a = put(name), r = put(JSON.stringify(payload));
  const res = dispatch(a[0], a[1], r[0], r[1]);
  const ptr = Number(BigInt.asUintN(64, res) >> 32n), len = Number(res & 0xffffffffn);
  const out = JSON.parse(dec.decode(new Uint8Array(memory.buffer, ptr, len)));
  dealloc(a[0], a[1]); dealloc(r[0], r[1]); dealloc(ptr, len);
  if (!out.ok) { console.error(out.error); process.exit(1); }
  return out.data;
}
const CASES = ['Nominative', 'Vocative', 'Accusative', 'Genitive', 'Ablative', 'Dative', 'Instrumental', 'Locative'];
const grid = (cells, rows, rowKey, cols, colKey) => rows
  .map((r) => `${r.padEnd(13)}${cols.map((c) => (cells.find((x) => x[rowKey] === r && x[colKey] === c)?.form || '-').padEnd(18)).join('')}`).join('\n');
const NUM = ['Singular', 'Dual', 'Plural'], GEN = ['Masculine', 'Feminine', 'Neuter'], PER = ['First', 'Second', 'Third'];

if (op === 'noun') {
  const d = call('inflect_noun', { lemma: args[0] });
  console.log(`${d.gender} ${d.animacy} declension ${d.declension} stem ${d.stem}\n${''.padEnd(13)}${NUM.map((n) => n.padEnd(18)).join('')}\n${grid(d.paradigm, CASES, 'case', NUM, 'number')}`);
} else if (op === 'adj') {
  const d = call('inflect_adj', { lemma: args[0] });
  console.log(`comparative ${d.comparative} superlative ${d.superlative}`);
  for (const style of ['long', 'short']) for (const g of GEN) {
    console.log(`\n${style} ${g} (inanimate)\n${grid(d[style].filter((c) => c.animacy === 'Inanimate' && c.gender === g), CASES, 'case', NUM, 'number')}`);
  }
} else if (op === 'verb') {
  const d = call('inflect_verb', { lemma: args[0] });
  console.log(`present\n${grid(d.non_past, PER, 'person', NUM, 'number')}\n\nl-participle\n${grid(d.l_participle, GEN, 'gender', NUM, 'number')}\n\nimperative\n${grid(d.imperative, PER, 'person', NUM, 'number')}\n\n${JSON.stringify(d.participles)}\n${JSON.stringify(d.examples)}`);
} else if (op === 'num') {
  const d = call('inflect_numeral', { value: Number(args[0]) });
  console.log(`${d.cardinal} / ${d.ordinal}\n${grid(d.paradigm.filter((c) => c.animacy === 'Inanimate'), CASES, 'case', GEN, 'gender')}`);
} else if (op === 'pron') {
  const d = call('inflect_pronoun', { kind: args[0], person: args[1], number: args[2], gender: args[3] });
  console.log(d.paradigm.map((c) => `${c.case.padEnd(13)}${c.animacy || ''} ${c.form}`).join('\n'));
} else if (op === 'psl') {
  const d = call('derive_psl', { proto: args[0] });
  console.log(`${d.trace.output}${d.doublet ? ` (doublet ${d.doublet.learned})` : ''}\n${d.steps.map((s) => `  ${s.law}: ${s.before} -> ${s.after}`).join('\n')}`);
} else if (op === 'check') {
  const d = call('syntax_check', { sentence: args.join(' ') });
  console.log(d.issues.length ? d.issues.map((i) => `${d.tokens[i.index]}: ${i.message}`).join('\n') : 'ok');
} else {
  console.error('usage: node tools/qru.mjs noun|adj|verb|num|pron|psl|check|lemma …');
  process.exit(2);
}
