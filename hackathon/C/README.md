# Slovo rodit slovo

An executable proposal for a constructed East Slavic standard, not a claim that historical Ruthenian sounded precisely like this. Python 3.9+ standard library. Nothing is downloaded, trained or read from the repository at runtime.

```sh
D=~/.cache/slovnik-dumps/ProtoSlavic.jsonl
python3 demo/main.py "$D" > demo/result.json
python3 demo/main.py "$D" --play
python3 demo/check.py "$D"
echo '0 1 9 [ udvoj "dom" sczitaj piszi udvoj povjerni slozzi ] povtori' | python3 demo/main.py "$D" --run
```

`program` is executable source, `output` its actual stdout without the last newline. `text` is a little story about a writer who becomes the object of his book. Both are generated even on an empty dictionary. The dictionary preserves input order, all homonyms, exact `source` and `pos`. Only source metadata needs Unicode; glosses are abbreviated English search hints. Lemmas are unmarked surface words; instead of overloading capitalization and final apostrophes, `reading` carries animacy, agreement gender, series and principal parts. Indices are zero-based except for explicit `#` selections in sentences.

## Try this in --play

```
? domu
! pasti
+ ja pasti#1
+ ja pasti#2
+ ona czitatj nov:kniga bylo
+ 2:dobr:+drug idti
* gord noun
= 2 3 slozzi "kniga" sczitaj piszi
pravila
kod
konjec
```

`?` inverts the generated relation, including syncretic cells and derivations, without ranking away alternatives. `!` opens all entries of a lemma. `*` accepts an original Proto-Slavic spelling and POS, bypassing the dictionary. `+` takes subject, infinitive, optional object and optional `bylo` (perfect), `budjet` (future) or `by` (conditional). A noun phrase is `[count:][adjective-stem:]*noun`; `+` on the noun forces animate, `#2` selects the second entry of that POS. Anonymous stems work; mark a class-six infinitive with a trailing apostrophe if the dictionary cannot decide. `pravila` prints teaching paradigms; `kod` shows and runs the program. EOF exits.

## Where the machinery comes from

* Observations: the supplied Wiktextract Proto-Slavic Wiktionary JSONL (Wiktionary contributors; retain the applicable attribution/share-alike terms when redistributing extracted material). No generated dictionary or third-party package is bundled. `lexicon.py` uses the head, sense tags, semantic categories, form-of links and conjugation witnesses of **that row only**. Removing every other row cannot change its inflection.
* `sound.py`: independent ordered implementation informed by `crates/slovnik-phonology/src/psl.rs` and its sound-law tests. Trace capitals are ASCII notation for historical tokens, not the modern alphabet: B/Y back/front jer, E yat, A/N front/back nasal, C/S/Z hushes, T/D/L/N/R softened consonants, s~ soft s (N is contextually ambiguous). Normalization removes pitch, keeps carons and ogoneks, takes optional letters except final prepositional n. Velars before front vowels, jotation, liquid expansion, nasal loss, reduced vowels, yat and rendering operate before modern inflection. Only changed stages are logged. `gordB -> gorodB -> gorod`; `dYnY -> denj -> djenj`. Havlik needs one bit scanning right to left: a jer is strong exactly when the next syllable was weak. Full vowels reset it. Never run it again across a modern suffix: `son + ogo = sonogo`. Candle retains the normative exceptional vowel. Go is a complete prefix parse plus `id-ti`, never substring replacement; `piti` is not a motion verb. Initial yat takes j, hence `jisti`, distinct even in `jidu` versus `idu`.
* `flex.py`: reconstructed from the rules in `crates/ruthenian-core/src/{noun,adjective,spelling,verb,pronoun,numeral}.rs`, checked against `crates/ruthenian-core/tests/corpus/paradigms.tsv`. No paradigm file is loaded. One resolver identifies non-singular ablative with dative, dual accusative with nominative and animate plural accusative with genitive. M/N are the two branches of declension II; A and I denote declensions I and III. Soft endings are transformations of hard endings. Long adjectives use pronominal endings; short ones reuse noun morphology. Distinguish historical yat from **written** i: `knig + y -> knigi` but `knig + @i -> knizi`. `jakyj` keeps y in this cell only. First, second and present mutations are emitted in `grammar.mutations`.
* Verbs: retain theme plus j, contract ova to uj, drop u of nu, drop i or je in the second conjugation, or drop a and jotate (six classes in order). The present witness chooses between competing analyses, not a pasted paradigm. For `pYsati`, projected `piszu` licenses replacing the reduced vowel by i only if replaying class six predicts that **whole form**; sparse inputs use the normative principal part. For `pasti`, `pasu` and `padu` reveal different consonants behind the same infinitive. Third plural can expose a dental lost in athematic first singular. The copula is suppletive. Adjectival degrees, deverbal nouns and participles reuse the same roots and spelling seam; `derived` lists productive possibilities, not attested meanings.
* Inspired by the cell comparisons in `crates/slovnik-flexion-eval/src/{lib,corpus}.rs`, `main.py` asks a different, exact question of each supplied dictionary: **which smallest set of cells distinguishes every distinguishable same-lemma pair within a POS?** Encode each cell by the bitset of pairs it separates. Quotient equal bitsets and enumerate subsets by increasing size until their union is complete. Full-table ties are counted separately, never merged. `diagnosticCells` is a checkable minimum for these generated tables, not a universal prediction. `principalParts` counts agreement with projected training witnesses, not held-out accuracy. Grammar model rows run in number order across cases or persons; adjectives run in gender order across singular cases.

## The language inside the language

`voice.py` implements a bounded postfix machine. Imperatives are operations, double-quoted strings are data, brackets quote nested programs. `udvoj` duplicates, `povjerni` rotates `a b c -> b c a`, `zamjeni` swaps, `brosi` drops. `slozzi`, `otnimi`, `umnozzi`, `ravno` are arithmetic and equality. `n [body] povtori` repeats; `flag [yes] [no] jesli` branches. `piszi` emits one value. The Fibonacci step `udvoj povjerni slozzi` transforms `a b -> b (b+a)`. The interesting instructions are morphological: `number "noun" sczitaj` spells 0..999 and selects singular, dual, plural or genitive plural by the last numeral word. `"subject" "verb" "object" skazzi` realizes a clause. Subject projects person and number; modifiers inherit case, gender, number and animacy. The program and the story share this syntax. No Python evaluation.

## Limits

The model deliberately levels irregularities. Accent, aspect selection, discourse, semantic compatibility and productive stress are not solved. Some conjugations diverge from the historical witness; these remain inspectable. Animacy is heuristic, source gender can be reclassified by the ending, optional segments are not exhaustively branched. Several source verbs are actually nouns: unresolved ones get a conjectural denominal reading marked in the trace. Multiword predicates can lose their complement. Most particles, nonpersonal pronoun fragments, numerals and affixes have citation only. The analyzer is exact over generated forms, not an unrestricted parser. Syntax is a small controlled fragment, especially for counted objects, clitics and word order. The executable language is an experimental notation, not unrestricted natural language.
