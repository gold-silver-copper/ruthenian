# The Missing East Slavic Language

Three independent attempts to generate a Ruthenian dictionary, grammar and
interactive programming demo from a Wiktextract Proto-Slavic dump. The target
is a small deterministic program, not a stored dictionary. Entries are
experimental; none replaces the normative Rust engine.

## Common brief

RUTHENIAN: The Missing East Slavic Language — demoscene hackathon. Independent contestant. Build a working deterministic executable generator, not a proposal. Given original linguistic observations, synthesize a historically defensible pure ASCII East Slavic language optimized for humans and programming. Aim for the richest consequences of the smallest program. Every primitive grounded, show derivations; prefer discovery from evidence over exceptions. Produce dictionary, inflection, derivation, analysis, syntax, connected text, generated grammar, and a runnable program in Ruthenian plus interactive exhibit to the extent possible in budget. Respect actual language rulings (idti, priidti, poidti, naidti, jisti, jakyj, invariant stems, preserve homonyms). No IPA, Ruthenian ASCII in demo output. No neural net at runtime. No copying ready-made outputs.
Common protocol: create ONLY demo/ in this cwd. Python 3 stdlib only, no network, no build tools, no delegating, no commits. `python3 demo/main.py DUMP` reads a Wiktextract ProtoSlavic.jsonl UTF8 file supplied as path; print one JSON object on stdout: {"entries":[{"source":<exact raw word string>,"pos":<raw pos>,"lemma":<ASCII>,"forms":{...},"trace":...}],"grammar":...,"text":...,"program":...}. For noun entries include keys "Nominative.Singular", "Genitive.Singular", "Dative.Plural" etc (Case.Number); for verbs "First.Singular", "Third.Plural" etc (Person.Number). Include any extra keys desired. Preserve raw source as metadata only. `python3 demo/main.py DUMP --play` for an interactive demo (support EOF). `demo/README.md` describe solution, sources, limitations, usage in English. Judge weights 20 historical fidelity, 20 generative compression, 20 mathematical regularity, 15 expressiveness/completeness, 10 naturalness, 10 programming, 5 presentation. Tested on fresh subsets, unseen stems, reproducibility. Read local code (including sound laws, paradigms.tsv, Flexion) as reference, but generator must stand alone, only demo/ + DUMP. Data available read-only at ~/.cache/slovnik-dumps/ProtoSlavic.jsonl. No other external paths. Work solo; no access to competitors. Budget 12 minutes from launch, 40 tool calls max, no retries of session. Finish earlier when verified. Return concise report and limitations. Use only assigned model; if switched, stop.

## Evaluation

Use Python 3, Node 22, and the WebAssembly build in `site/wasm/`. To reproduce
one entry from the repository root, set `DUMP` to `ProtoSlavic.jsonl` and
`ENTRY` to its directory:

```sh
python3 "$ENTRY/main.py" "$DUMP" > result.json
node hackathon/score.mjs "$DUMP" result.json
python3 "$ENTRY/main.py" "$DUMP" --play
```

The score script measures **agreement with the reference implementation**,
not historical truth. It derives the base lemma from `derive_psl`, ignores
capitalization and the terminal citation apostrophe in lemma comparisons,
and scores the exact surface forms returned by the noun and verb APIs for
that base. Only unique `(source, pos)` noun/verb records yielding alphabetic
ASCII or apostrophes are included. All 24 noun and nine non-past verb cells
count when the API accepts the input. Missing entries and missing cells
count as misses. A complete table requires every scored cell to match.
The simple reference does not recover animacy, gender or hidden stems from
the dump, so an evidence-backed reading may legitimately disagree. A trace
count measures presence only. The dump and code were available to all
contestants: this is not a held-out estimate of linguistic generalization.

Rubric: 20 points for source fidelity (lemma match rate), 20 for compression
(10 for compactness relative to the smallest compressed entry, 10 for reuse
of a shared mechanism and minimal exceptions), 20 for regularity (cell match
rate), 15 for breadth (three each for analysis, derivation, syntax, generated
grammar and connected text), 10 for naturalness (qualitative inspection of
output), 10 for an executable Ruthenian program, five for the interactive
exhibit. Compression uses gzip -9n over concatenated runtime source/data in
sorted relative path order; documentation and tests are excluded. Qualitative
scores are engineering judgments, not native-speaker ratings.

## Results

**C (Astra) wins overall. A (Neon) wins paradigm agreement. B (Opus) wins size.**
Each ran once from `93e1ab5` in an isolated worktree, with the same brief,
720 s and 40 calls maximum. Rig recorded only the assigned model in each
session. A (`antigravity/gemini-4-neon-high`, 628 s) and C
(`codex/gpt-6.3-astra`, 568 s) hit 40 calls; B (`claude-code/claude-opus-5-5`,
323 s) finished in 13. A lacked its requested README. These are results for
three artifacts, not estimates of average model performance. Use `ENTRY=hackathon/C`
(or A or B) above; `demo/` in contestant instructions refers to that directory.

| Entry | gzip bytes | Lemmas /4029 | Cells /78009 | Tables /3981 | Traces /4029 | Points /100 |
|---|---:|---:|---:|---:|---:|---:|
| C | 11976 | 3999 | 68877 | 3153 | 4029 | 90.37 |
| A | 33355 | 3953 | 71755 | 3520 | 3711 | 84.12 |
| B | 7019 | 2593 | 39158 | 821 | 3604 | 67.91 |

Points use unrounded full-dump rates and `10 * 7019 / bytes`, plus the
following judgments (reuse, breadth, naturalness, programming, exhibit):

- **C: 9, 15, 8, 10, 5.** A shared clause realizer drives both story and
  stack language. Try `= 2 3 slozzi "kniga" sczitaj piszi` in `--play`:
  arithmetic feeds numeral government (`pjatj knigov`). The reversal from
  writer reading book to book reading writer is intelligible, though the
  syntax and semantic selection are limited. `? padu` preserves multiple readings.
- **A: 8, 15, 7, 10, 4.** Rich inflection, derivational families, interlinear
  syntax and a recursive language with morphology primitives. Try `analyze padu`
  and `run`. More dedicated machinery and hand-composed narrative scaffolding;
  the prose includes awkward transitions and lowercase sentence starts.
- **B: 8, 9, 7, 7, 4.** Compact shared laws and endings; partial adjective
  tables. Breadth 1/2/1/2/3: citation lookup rather than reverse inflection,
  some derivations, sentence templates, static rule summary, connected sentences.
  `prog` executes Fibonacci but does not use morphology. `text` worked on the
  full dump but was empty on the subset. Full-dump `imenogo` violates the
  invariant-stem ruling; `jim` diverges from `jidu`.

### Checks and counterexamples

The input was the Wiktextract Proto-Slavic Wiktionary dump (Wiktionary
contributors), SHA-256 `270c9509e4ea16b0a58ce11bbfee217d80ab39c307460272d1a2f2d05b227a00`.
Use the WASM from release `site-data-c86fa7f421b2`. All three ran standalone,
produced 5473 records, handled interactive EOF and reproduced identical stdout
with `PYTHONHASHSEED=13` and `71` on both full and shuffled subset inputs.
`subset.txt` gives zero-based line indices in order. On that 317-row subset,
A/B/C matched 252/160/249 of 255 lemmas and 4469/2289/4214 of 4872 cells.
The subset tests dependence on context, not unseen vocabulary.

Run `python3 "$ENTRY/main.py" hackathon/probes.jsonl` for the separate probes.
The first six synthetic stems were absent from the dump. A and C matched all
six reference lemmas (`glim brina glimo nabratj vidovatj pridoidti`); B matched
two, retaining `je` for medial yat. All three split `pasu` and `padu` on the
full dump. **Only A** still split them when given just `padlъ` vs `paslъ`.
C's present evidence and B's third-person evidence were missing. No entry
needed Slovnik at runtime, but all could study its rules. No independent
historical or held-out Flexion accuracy is claimed.

C's most useful result is a limit on decoding. Independently comparing every
same-lemma pair within each POS confirmed that first singular alone separates
all six verb pairs whose generated tables differ. Accusative plural plus
vocative singular separate all 21 distinguishable noun pairs; no single cell
works. For another 308 verb and 104 noun pairs the entire generated tables
are identical. These are record pairs, not necessarily distinct senses.
Even perfect morphology cannot recover their identity: retain provenance.
