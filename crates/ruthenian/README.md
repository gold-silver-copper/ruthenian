# ruthenian

The language as a library. It stores roots; words, forms, meanings and sentences are computed.

```sh
cargo run --release -p ruthenian --example sentences -- "(vidjetj ja (zvjezda mal))"
cargo run --release -p ruthenian --example understand -- "Vidzzu malu zvjezdu."
cargo run --release -p ruthenian --example define -- czitatj molodostj
cargo run --release -p ruthenian --example small_words
cargo run --release -p ruthenian --example aspect -- "pisatj'" priidti
cargo run --release -p ruthenian --example coverage -- all show
```

A sentence is a tree of roots and grammar (`Clause`). It belongs to no language. `solve` writes it in Ruthenian and
`parse` reads it back. People write it in one of two notations: the Ruthenian one, where a word is one root, or the
English one, where `(know I truth)` first has to ask which Ruthenian word is meant.

| | |
|---|---|
| `roots.tsv` | about 3,500 roots: form, part of speech, English meaning, tier, etymon |
| `today.tsv` | today's meaning of the words the library builds itself; the grammar does not need it |
| `Word` | a tree of root and affixes; spelling, grammar and English meaning are three readings of it |
| `read` | the trees that spell a word |
| `closed` | question words and pronouns from a grid |
| `Word::aspect`, `Word::partner` | finished or ongoing, and the other verb of the pair |
| `Clause` | a sentence as a tree of roots and grammar |
| `solve` | the text of a tree, from little input, with reasons and open questions |
| `notation` | the tree as text for people, in Ruthenian or English |
| `parse` | the meanings of a text, each proven by writing it again |

Tiers, by rule: 1 is inherited and alive in Russian, Ukrainian, Belarusian, and in West and South Slavic; 2 in the
three; 3 in two of them; 5 is a loan the three share with two more. `tools/roots.py` writes both lists from a
dictionary build. They are never edited by hand.

Coverage: of 4,048 words that Russian, Ukrainian and Belarusian share, 89% are roots or built from them. Of the words
that are not roots, 69% are built. 3% of scrambled words get a reading by chance.
