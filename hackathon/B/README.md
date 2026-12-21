# RUTHENIAN generator (contestant B)

`python3 demo/main.py ProtoSlavic.jsonl` prints one JSON object: `entries`, `grammar`, `text`, `program`.
`python3 demo/main.py ProtoSlavic.jsonl --play` starts an interactive exhibit. Type a word in Ruthenian or Proto-Slavic,
`en <gloss>`, `psl <*unseen form>`, `prog`, `text` or `quit`. It handles EOF.
Python 3 stdlib only. Deterministic: two runs give byte-identical output. Takes about 0.7 s for 5473 entries.

## Design: sound laws + one ending table per class
* **Sound laws.** An ordered list of rewrite laws, with the PSl source of each in its name. They apply to the lemma and also to the
  *attested* PSl present forms in the dump: prosody stripping, East Slavic prothesis ě>jě, jь+C>i, pleophony
  (gordъ>gorod, golva>golova, berza>bereza), yer+liquid, Havlík's law (dьnь>denj, otьcь>otec, sъto>sto),
  ť/ď>cz/zz, ASCII spelling (cz sz zz h je ja u; `j` after a consonant marks softness), and the contraction jje>ji (ěsti>jisti).
  Every entry's `trace` lists each law that fired.
* **Infinitive.** -ti after a vowel becomes -tj (datj, hvalitj). After a consonant it stays -ti (nesti, jisti).
  *jьti* takes the present stem id- (idti, priidti, poidti, naidti). The l-participle is suppletive sz(e)l.
* **Verbs.** The conjugation class (e/i/athematic) and the stem come from the attested PSl 3sg present after the same
  laws (nesetь>nes-e-, xvalitь>hval-i-, dastь>da-). Without that evidence they are predicted from the infinitive's shape
  (-ovati>-uj-, -nuti, -iti/-ěti, -ati>-aj-). There are 9 person/number cells plus past, imperative, future, conditional,
  verbal noun and agent noun. The only stored paradigm is the copula (jesm ... sut, from PSl *jesmь).
* **Nouns.** The class comes from the Ruthenian lemma's shape plus gender: o (m), on (n), a, i (f).
  The n-stems are found by shape (jьmę>imja:imenogo, kamy>kamen). There are 8 cases × 3 numbers, plus a diminutive.
  A soft switch (y>i, o>e after j/cz/sz/zz/c) produces the soft declensions without any extra tables.
* **Adjectives, and pronominals such as jakъ>jakyj.** Long forms, short form, comparative -jejsz-, superlative naj-,
  adverb -o, abstract noun -ostj.
* **Invariants.** Stems never alternate: every cell is the stem plus an ending. Homonyms stay separate entries
  (bogъ the noun and bogъ the adjective).
* `text`: a few connected sentences built from dictionary entries found by their glosses. `program`: a small
  imperative language whose keywords are Ruthenian (nehaj, budje, poki, rob, piszi, konjec). It is interpreted in Python;
  the demo prints Fibonacci numbers.

## Sources
The supplied Wiktextract dump. The local ruthenian-core corpus (paradigms.tsv) served only as an orthographic and
paradigm reference: 8 cases including the ablative, -ogo, -tj. None of its outputs are copied.

## Limitations
* There is no present-stem evidence for some verbs. For them the shape prediction is used, so vesti gives *vesu.
* There are no r-stems or t-stems (mati, telę), and animacy is not modeled (accusative = nominative).
* Yer alternation is deliberately suppressed by the invariant-stem rule (otec : otecego).
* Some liquid metathesis cases are wrong: initial orC stays orC (orbъ>orb).
* The connected text and the programming language are small.
