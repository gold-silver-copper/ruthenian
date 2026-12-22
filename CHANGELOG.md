# Changelog

## Unreleased

### Added

- **One stem per word.** A noun is cited on the stem of its other cases:
  `imjeno`, `vrjemjeno`, `pustynja`, `Matjerj'`. An ending that mispredicts the
  gender takes `'` (`Batko'`).

- **`*ь` before `j` is `i`** (`tense_jer_front`): `sudija'`, `kopije`, `pijan`,
  like `zmija` and `znanije`. `jj` no longer exists; the instrumental of the
  third declension is `notcziju`. It replaces `tense_jer_onset` and
  `weak_soft_jer_before_j`.

- **`*tj` is `tcz` at the end of a word too**: `notczj'` like `notczljeg`.

- **A weak jer stays where an onset needs it** (`jer_*`): `bloha`, `sljeza`,
  `sosud`, `pjepjerj`, `tjeszcza`. Initial obstruents agree in voice (`onset_*`):
  `zdorov`, `gdje`, `pczela`. Known cost: `*šьvьcь` gives `Szevjec`.

- **`*ě-` is `*ja-` when every East Slavic reflex has `я`**: `jasn`, but `jesti`.

- **One law for loans.** `e` is `je` after a consonant (`univjersitjet`). A case
  ending is no part of the stem, and a stem in `i` or `e` closes with `j`
  (`cjentr`, `aluminij`, `muzjej`). Greek `-η` is `-a`. `cc ff gg hh kk ll mm pp
  rr` are single (`programa`). A classical etymon must show every consonant of
  its word, so `грамота` is no longer `gramma`. Entries of one donor word that
  differ only in borrowers' spelling are one entry.

- **Root pages by depth of time.** `Osobnoje:Korjenj` lists 921 Proto-Slavic
  roots, and each has a page. A root is the set of words the rules of one stage
  connect: Ruthenian, Proto-Slavic, Balto-Slavic or Indo-European. Each word
  keeps its derivation (affix, vowel grade, sound changes at the join, source),
  and relatives are kept apart from loans. A link needs a source: a word that
  merely has the predicted form (`*nosъ` "nose" beside `*nesti`) stays out.
  Words claimed by unrelated roots are listed for review.
  The list is filtered by old form, meaning or any word of the family.

- **Initial `*a-` takes `j`** (`prothetic_j_a`): `*aviti` gives `javitj` and
  `*agoda` gives `jagoda`. The conjunction `*a`, the words fused with it and the
  exclamation `*ax` stay bare.

- **All equivalents are listed.** A definition named at most three words for a
  sense, in at most four senses; now it names every word and every sense that
  passes the rules.

- **A second `-ova-` is the imperfective `-yva-`.** Ukrainian `організовувати`
  gives `organizovyvatj`, where it gave `organizovovatj`. A stressed suffix is
  the first one: `головува́ти` stays `golovovatj`.

- **`j` after a vowel belongs to the stem.** `jajovyj`, `koljejka`,
  `konstrukcijnyj`, `zmijka`, where the join used to lose it.

- **The prefix is `roz-`** (`*orz-`, by the law that gives `robota`): `rozum`,
  `rozgovor`, `rozdjelitj`. `raz-` is its South Slavic form, or Belarusian
  akanje. Source words in `раз-`, `рас-` are read so too. The family of `*razъ`
  "once" (`raz`, `raznyj`), `razitj` and loans (`rasa`) keep `ra-`. The
  doubled words are now one (`razum`, `rozum`).

- **Compiler repairs.** Suffixes replayed from a source obey the spelling laws
  (`stojanije`, not `stojjanije`). A root pointer means the strongest homonym,
  so `tok` is its own root and `vodka` belongs to `voda`.

- **`ruthenian-core`, and every noun in the language.** `noun(word, case,
  number)` resolves all 24 cells of all three declensions, hard and soft, and
  the lemma is the only thing it is told: gender, animacy, declension, hardness
  and stem are derived per call from the citation form and never stored. 264
  corpus cells, 11 paradigms, all conforming; 12 guards, each verified to fail
  under its named mutation; zero third-party dependencies.

  `src/spelling.rs` is §3.8 and §2.4 in one module, used by every part of
  speech, because a second copy of a seam rule is a second rule. Its
  `ends_with_letter` is the crate's most bug-prone operation: every hushing
  consonant is a digraph whose second character is also a letter, so `sz` must
  not be found to end in the letter `z`.

  The conformance corpus is a committed artifact and `tools/extract_paradigms.py`
  **transcribes** rather than parses, then verifies every form against the
  specification. Parsing the spec inside the test was tried in an earlier
  attempt and failed silently; the script's own first draft reproduced the same
  class of bug, scanning the whole file for backticked spans so that one
  unbalanced backtick flipped the parity of every span after it.

- **The language specification.** [`docs/RUTHENIAN.md`](docs/RUTHENIAN.md) is
  now in the repository and is **normative**: eight cases, three numbers, three
  declensions, six conjugation classes, three past tenses, with the etymology of
  each restored category. It now carries the alphabet itself (§2.1) rather than
  deferring to a separate orthography document.
- [`docs/OPEN_QUESTIONS.md`](docs/OPEN_QUESTIONS.md) — what the specification
  still owes, each entry naming what it blocks. The sound correspondences (§A)
  are the largest gap and block the lexicon entirely; §E records two places where
  the spec currently contradicts itself.
- `tools/` — the source-language measurement scripts every published figure about
  Russian, Ukrainian, Belarusian, OCS and Polish is generated by.

### Changed

- **One root, every word (§8).** `derive_root("pjek-", n)` gives every noun, verb
  and adjective the grammar allows from a bare root in up to three steps, attested
  or not; illegal seams (hiatus, new geminates, five consonants) are refused.
  Verbs are built on their stem, not on the spelling of the infinitive: `pjekti`
  gives `pjeczenije`, `Pjeczitjelj`, `pjeklo` (it gave `pjektczenije`), `vjesti`
  gives `vjelo`. Verbs now also give adjectives and participles. The grammar page
  stars the words that are possible but not in the dictionary.
- **Prefixed verbs join their root.** Czech `dopéct` and Polish `dopiec` are
  `do-` + `pjekti`. One table maps every language's spelling of a prefix to its
  §8.5 form, so `od-`, `від-`, `ад-` are `ot-` and no longer found separate
  headwords. A base is accepted only if its consonants, vowels and theme match.
- **No verb is cited in `-czj`,** and the compiler refuses to build one. A word's
  own forms show its root: Serbo-Croatian `podići` is `podigti` by `podignem` and
  `podoidti` by `podiđem`.
- **Root yat is `je`; only endings keep `-i` (§2.6, §3.2).** `*lěsъ` → `ljes`,
  `*světъ` → `svjet`, `*ěsti` → `jesti`, while the endings stay `domi`, `polji`,
  `ruci`. The case system needs yat apart from `e` only in the endings, where
  `domi` (locative) faces `domje` (vocative); in roots Russian is followed like
  everywhere else. `svjetcza` now follows from the law, so its override is gone.
- **Velar infinitives keep their consonant (§7.3).** `pjekti`, `mogti`, `tjekti`,
  `bjerjegti` replace `pjeczj`, `moczj`…, which hid whether the stem ends in `k`
  or `g` and needed a table. Nouns keep `-czj` (`noczj`).
- **Sanskrit final `-a` stays (§12.3).** `dharma` → `darma`, declension I;
  masculine animates carry the citation mark (`Deva'`).
- **Sister forms are attested, not projected.** Entries quote the reflexes listed
  by the etymon itself (`*vьlkъ` → Ukrainian `вовк`); a form the sound laws only
  predict is starred.

- **`DIRECTION.md` is rewritten, and is now purely about `ruthenian-core`.** The
  old document described an eight-crate workspace — an extraction pipeline, a
  lexicon schema, a facade, an evaluator, a CLI and an xtask — six of which do not
  exist, specified in a phase order written before the language was settled. It
  was outdated in the way a plan is outdated when the thing it plans has changed
  shape.

  The new document describes one crate with one job: **word plus grammar, in;
  form, out.** `noun("dom", Masculine, Inanimate, Genitive, Singular)` →
  `"domogo"`. Typed enums for every category, a `paradigm()` that enumerates a
  complete table, and no dictionary, no data files, no I/O, no analysis
  direction. The goal is stated as complete coverage: every form of every word,
  computed from rules.

  Three things it settles that the old one did not:

  - **The argument lists are the specification of what a lemma cannot tell you.**
    Gender is required because `konj` "horse" (masculine, declension II) and
    `noczj` "night" (feminine, declension III) both end in `j` and no rule
    separates them; animacy because the accusative depends on it; verb class
    because `-atj` is class 1 or class 6; aspect because a closed class is
    inherently perfective. Everything else — declension, hardness, the stem, the
    palatalizations, the gaps — is derived, and storing any of it is a bug.
  - **Every function is total.** No `Option`, no `Result`, no panic. Six of the
    seven apparent gaps turned out to be artifacts of how the enums were named
    rather than facts about the language, and the principle that separates them
    is that **the crate generates forms, not meanings**: a cell is missing only
    when the morphology has nothing to produce, not when the result would be
    semantically odd.

    A perfective's "missing present" is `poczitaju`, a real form whose sense is
    future — so the slot is `NonPast`, and **aspect leaves the verb signature
    entirely**, since it changes what a form means and never what it looks like.
    The intransitive passive participle is morphologically fine and only
    semantically odd. Pronouns use the nominative for the vocative, as §3.1
    already does for the vocative plural.

    Two cells genuinely have no form, and both are **filled with a declared
    substitute** rather than excluded by a narrower type: a third-person or
    first-singular imperative returns the present indicative, which is exactly
    what §7.10's periphrastic `da idjet` is built from, and `reflexive` in the
    nominative returns `sjebja`, the form the pronoun is cited by. The cost is
    stated once in the document: a caller can ask a question the language has no
    answer to and get a plausible string back. That is the deliberate trade —
    those combinations do not arise in real use, and paying for them with
    `Option` at every call site, or with three extra enums to learn, is worse
    than paying with a documented fallback.

    The periphrastic tenses are out of scope, being two words; the crate supplies
    `l_participle`, `infinitive`, `byti` and `future_auxiliary`, and the caller
    composes. `byti` is a function of its own rather than a
    `VerbClass::Irregular` variant every other call site would have to handle and
    could never hit, and `budu` is separate from it because `bǫd-` and `jes-` are
    different roots — suppletion, not a tense of one stem.

  The seventeen laws reduce to eight, keeping those a rules engine can actually
  break: the spec decides, one generation path, derive don't store, `None` means
  absent, no droppable arguments, pure functions, zero dependencies, and every
  guard verified against its witness.

  The **no-sampling rule** moves to `ruthenian_core::design`,
  where the measured claims actually live, and takes its evidence with it — the
  117-versus-226 class census, the 670-versus-1 977 labial stems, and the reason
  a full-file `grep` is not a full scan.

- **Every open question in the specification is answered.** `OPEN_QUESTIONS.md`
  goes from twenty-odd decisions to four items, none of which blocks the grammar.
  The reasoning for each is below; the settled list is `RUTHENIAN.md` §13.

#### What "conservative" means (§1)

The prior question the spec had never answered, and it decides the rest.
Ruthenian is **not uniformly conservative or uniformly regular**: grammar follows
**OCS**, phonology follows **Russian**, and vocabulary is East Slavic with an OCS
learned layer. Yat and the second palatalization are the two exceptions to
"follow Russian", because Russian merged both and the OCS-shaped grammar needs
them to keep eight cases distinguishable.

#### The language

- **§2.6 — the sound correspondences**, stated for the first time: pleophony
  (`golova`), `*tj`/`*dj` → `cz`/`zz`, nasals → `u`/`ja`, `*dl` simplified,
  initial `o-`. Marked citation-based, since historical sound laws cannot be
  counted from a synchronic corpus.
- **§2.6a — the OCS learned layer is productive.** Any eligible root forms its
  doublet by rule (`golova`/`glava`, `gorozzanin`/`grazzdanin`,
  `odin`/`jedinyj`), generalizing what Russian does lexically. Two costs stated:
  the rule produces both members even where Russian attests one, and it treats
  drifted pairs like `storona`/`strana` as one lexeme in two registers.
- **§2.4 — the first palatalization extends to `c`**: `otjec` → `otjecze`, as OCS
  `otьče`. This governs the whole `-jec` class. `dz → zz` is **not** added, since
  Ruthenian has no `dz` — its second palatalization gives `z` (`druzi`).
- **§3.9 — the fleeting vowel is abolished entirely**, not just in the genitive
  plural. Stems are invariant (`son`, `sona`, `sonu`), so the citation form is
  always the stem and no entry needs a reducibility flag.
- **§3.7 — the animate accusative takes the ablative in the singular** and the
  genitive in the plural. The prose said "genitive" throughout while every
  paradigm table showed the ablative; the tables were right, because OCS forms it
  with `raba` and that `-a` continues PIE `*-ōd`, which §3.1's whole argument
  identifies as the ablative. `konjego` would be a form no Slavic language has.
  Scope is unchanged: all animates, both numbers.
- **§4 — the predicate takes either adjective form**, and the definiteness
  contrast survives there: `on jest dobr` "he is good" against `on jest dobryj`
  "he is the good one". OCS and Russian both state a *positional* rule; Ruthenian
  has made the contrast semantic, so banning a form in a position would discard a
  distinction the system already encodes.
- **§7.9 — `byti`'s aorist corrected to `byh`.** It had been `bjeh`, which
  continues OCS's *imperfect* stem `bě-`; the attested OCS aorist is `byxъ, by,
  by, byxově, bysta, byste, byxomъ, byste, byšę`. The correction is worth more
  than a form fix: §7.5's regular endings on the infinitive stem `by-` produce
  exactly that paradigm, so **the aorist stops being irregular** — as does the
  l-participle `byl`, on the same stem. `byti` keeps four irregular stems instead
  of six, and §7.7's pluperfect becomes `byh czital`.

  §7.9 now also records that **splitting `byti` into two verbs was considered and
  declined.** `*h₁es-` supplies only the present, so the paradigm could be read as
  a stative copula beside a dynamic "be, become" — a real distinction, and one
  that would motivate §7.7's two auxiliaries. It was declined because the split
  does not remove the suppletion: the `*bʰuH-` verb is itself `by-` against
  `bud-`, so paying for it means regularizing onto one, and either choice loses
  material every Slavic speaker knows on sight — `budjel` for the past of "to be",
  or the loss of `budu`. One suppletive verb is cheaper than either, and it is now
  the language's only one.

- **The supine is dropped, and with it the last open question.** OCS
  distinguished `idǫ lovitъ` "I go in order to hunt" from the infinitive `idǫ
  loviti`, governing the genitive; Ruthenian does not keep it. It is the one
  category the language declines that OCS had and the brief would otherwise want,
  so §13 states the reason: purpose after a verb of motion is already expressible
  two ways (§10.5), no living Slavic language maintains the distinction, and a
  second infinitive-like form differing by one letter buys a contrast inaudible
  in speech.

- **`docs/OPEN_QUESTIONS.md` is deleted.** With the supine closed it held no open
  questions, only a list of prose the specification is missing — which is
  `RUTHENIAN.md`'s own business and now lives in its "Still to write". That list
  was itself stale, naming a fleeting-vowel rule since abolished and Wackernagel
  placement since written into §10.1a. Three documents remain, plus the record.

- **The etymological alphabet is dropped.** It was a deferred second,
  diacritic-bearing notation for dictionaries, and two decisions had already
  hollowed it out: §2.6 fixes the sound correspondences as rules, so nothing
  needs an etymology to inflect a word, and §3.9 abolished the fleeting vowel,
  which was the jers' only grammatical job. **Ruthenian has one orthography.**
  Vowel quantity loses its last possible home with it, which is consistent —
  Russian has none and pure ASCII cannot write it.

- **§4 — both adjective forms mark animacy, and the long form's animate
  accusative is corrected.** §4.1's short table showed no animate variant, and
  §4.2's long table gave `dobrogo` — the **genitive** — where §3.7 puts an animate
  noun in the **ablative**. Together those made `vizzu dobrogo druga` put the
  adjective and its head in different cases.

  Both are fixed by the same principle: an adjective agrees with its head, and
  the animate accusative is a syncretism **of the nominal declension** rather
  than a property of nouns as a word class. So anything declining nominally
  inherits it — which is what `ruthenian_core::design` §2 records for OCS, whose
  short adjective "declines like a noun". Both forms now read `dobra` in the
  animate accusative singular and the genitive in the plural:
  `vizzu dobra druga`, `vizzu dobrov drugov`.

  A pleasant consequence: the two forms **coincide** in the animate accusative
  singular, since they already coincide in the ablative. The definiteness
  contrast is neutralized in exactly that cell — which is what case systems do,
  not a defect. `short_adjective()` therefore keeps its `animacy` parameter, and
  the two adjective functions keep identical signatures.

- **§7.12 — the past passive participle's `n` is single, not doubled.** Russian
  writes `-nnyj` long against `-n` short (`прочитанный` / `прочитан`), which gives
  the two forms **different stems**. Ruthenian writes one `n` throughout —
  `poczitan` → `poczitanyj` / `poczitan` — so the participle is a plain adjective
  stem and one derivation feeds both declension functions.

  This was load-bearing rather than cosmetic: the participle-as-derivation design
  assumes `past_passive_participle()` returns exactly one lemma, which the
  doubling would have made impossible. The doubling is orthographic convention in
  Russian — nothing is told apart by it — so removing it costs no contrast.
  Which of `-n-`, `-jon-` and `-t-` applies stays decided by the conjugation
  class.

- **Seven enums removed from the API**, by one rule: *an enum that selects a
  paradigm becomes a function; an enum that indexes within one stays a
  parameter.*
  - `AdjectiveForm` → `adjective()` and `short_adjective()`; `PronounStyle` →
    `pronoun()`/`clitic_pronoun()` and `reflexive()`/`clitic_reflexive()`. Long
    and short are two declensions, full and clitic two series — different tables,
    not cells of one.
  - `Degree`, `ParticipleKind` and `Voice` became **derivations**, because they
    build new *words*: `comparative("dobr")` → `"dobrjejsz"` and
    `past_passive_participle("poczitatj")` hand their result back to the
    declension functions. §7.12 says participles "decline as adjectives and have
    both long and short forms", so this follows the spec rather than working
    around it. It is also what keeps the adjective API at two entry points
    instead of the twenty-four `form × degree × kind × voice` would produce, and
    `Voice` had no other use, Ruthenian's passive being participle + copula.
  - `Mood` and `Aspect` were already unused — the imperative is its own function,
    the conditional is periphrastic, and aspect changes what a form means rather
    than what it looks like.

  Seven types survive, each a genuine paradigm dimension: `Case`, `Number`,
  `Gender`, `Animacy`, `Person`, `FiniteTense`, `Pronoun`. `FiniteTense` stays a
  parameter deliberately: person × number × tense is one table, and splitting it
  would force the same split on `byti` and lose the ability to walk the tenses
  when building a paradigm.

- **A noun's gender and animacy move into its lemma**, so `noun` takes a word, a
  case and a number — nothing else. `noun("Drug", Locative, Singular)` is
  `druzi`.

  **Gender** rides the same word-final `'` the verb class uses, and one bit is
  enough because gender is never three-way *given the ending*: `-o`/`-je` is
  always neuter, a non-`j` consonant always masculine, and only `-j` (masculine
  `konj` against feminine `noczj'`) and `-a` (feminine `zzena` against masculine
  `sluga'`) are open — each of them binary. So the mark's meaning is uniform
  across parts of speech: *this lemma is not what its ending predicts*.

  **Animacy** is marked by a capital first letter — `Drug` animate, `drug` not —
  since nothing in a word's shape distinguishes `dom` from `drug`. Inflected
  output is always lowercase; sentence capitalisation is not the inflector's
  concern.

  Two costs, stated in §2.1 rather than left implicit. A lemma list is **not**
  running text: in a lemma a capital means animate, in text it means
  sentence-initial, and the two conventions cannot share a string. And
  transliteration does not produce lemmas — `друг` is lowercase and animate in
  Cyrillic, so the extractor must supply the capital.

  `ruthenian-orthography`'s `is_class_marked` becomes `is_marked`, since the mark
  is no longer about class alone; the crate reports it and leaves the
  interpretation to morphology.

- **§3.5 — masculine nouns in `-a` are part of the language.** `sluga'`,
  `vojevoda'`, `junosza'`: pan-Slavic, present in OCS, and exactly the case the
  `-a` mark exists for. They **decline as declension I and agree as masculine**,
  which is the whole point of the split — `moj sluga'` takes a masculine
  adjective, while `vizzu slugu` takes declension I's own accusative `-u` rather
  than the masculine ablative. Form follows the declension, agreement follows the
  gender; nothing else is special, so `sluga'` is `zzena`'s paradigm throughout,
  including the second palatalization in `sluzi`. §3.2's declension I is
  correspondingly "nouns in `-a`, of either gender".

- **The conjugation class and the declension are now derived, and both enums are
  gone from the API.** `noun` and `verb` take a word and grammar, nothing else.

  Declension was free: it is a function of gender plus ending (feminine `-a` → I,
  feminine consonant → III, masculine and neuter → II), and hardness is "the
  citation form ends in `j`, `ja` or `je`". It was never a parameter, only a
  public type.

  The verb class needed one bit. After restating the classes by operation (below)
  the only undecidable ending is `-atj`, class 1 against class 6 — a binary
  choice. **§2.1 puts that bit in the word:** a word-final `'` marks a lemma whose
  class is not the one its ending predicts, so `czitatj` is class 1 and `pisatj'`
  is class 6, and the citation form alone determines the paradigm.

  Word-finally the separator rule is vacuous — there is no next character — so
  the position was genuinely free, and no Cyrillic input can produce a trailing
  `'` because `ъ` may only stand before `е ё ю я и`. The round-trip contract is
  therefore **narrowed rather than abandoned**: it quantifies over Cyrillic
  strings, which is where the guarantee is actually needed, and a marked lemma is
  outside its domain rather than a violation of it.

  Two costs, both stated in the spec: `'` now has two jobs rather than one,
  acceptable only because they are in complementary distribution; and the
  unmarked spelling of a class-6 verb is a well-formed lemma of a different verb,
  so `pisatj` yields `pisaju`. A lemma is written with its mark or it is a
  different word.

  **`ruthenian-orthography` implements this**, and doing so corrected two claims
  made about it from reading the wrong function. `Ruthenian::parse` never
  rejected a trailing `'` — the end-of-input hard-sign check is on the *Cyrillic*
  side, and the Ruthenian side is a character-set test — so the mark was already
  accepted. And `to_cyrillic` did not emit `писатьъ`; the reader discards a
  word-final separator, so it silently produced `писать`.
  - `Ruthenian::is_class_marked()` and `word()` are added, so the mark is a
    queryable property rather than a character a caller might not notice.
  - `to_cyrillic` converts `word()`, making the drop deliberate. Two lemmas
    differing only in the mark share a Cyrillic form, which is not a round-trip
    failure: the contract quantifies over Cyrillic strings and `to_latin` can
    never emit a mark.
  - `parse` rejects a doubled `''`, which is neither separator nor mark.
  - Two guards, 11 → 13. One of them documents a mutation that does **not**
    break it — reading `as_str()` instead of `word()` — because the reader
    already discarded the mark, so that assertion states an intent rather than
    holding a witness, and the guard says so instead of implying otherwise.

- **§7.3 — the conjugation classes are restated by operation**, closing a gap
  that left monosyllabic vowel stems in no class at all. `mytj`, `pitj`, `bitj`,
  `krytj`, `grjetj` matched none of the six: class 1 was written as `-atj`, class
  4 as `-itj`, and reading `pitj` as class 4 would drop its theme vowel and leave
  `*p-`, a stem of one consonant.

  The fix is that a class is defined by **what it does to the stem**, not by how
  the infinitive ends — which the section already implied, since classes 1 and 6
  share `-atj` and differ only in operation. A monosyllabic stem has no theme
  vowel to drop, the vowel being the root itself, so it takes class 1's operation:
  `mytj` → `myj-`, `pitj` → `pij-`, exactly OCS `myti, myjǫ` and `piti, pijǫ`.
  The count stays at six.

  This also narrows what the class parameter is for. Stated by operation, every
  ending determines its own class — `-itj` and `-jetj` by whether the stem is
  monosyllabic — **except `-atj`**, which is genuinely undecidable between 1 and
  6. A small residue remains: verbs whose root-final consonant the infinitive
  hides (`zzitj` → `zziv-`, `plytj` → `plyv-`) take a listed present stem, the
  same treatment §7.2 gives the inherently perfective verbs.

- **§5.1 — the post-prepositional `n-` prefix is dropped**: `u jego`, not
  `u njego`. This is the one regularization with **no Slavic precedent** — OCS,
  Russian, Ukrainian, Belarusian, Polish and Interslavic all carry it — and the
  spec says so rather than folding it in with the others. Its precedent is PIE
  and Sanskrit, which have nothing corresponding, because the `n-` is not
  inherited but reanalysed: `vъn`, `sъn`, `kъn` once ended in a nasal, and when
  it was lost the boundary was misparsed (`vъn jego` → `vъ njego`). Dropping it
  restores the pre-Slavic shape on the same logic as the ablative and the dual,
  and removes a purely positional allomorph. `PronounStyle` reduces to full vs
  clitic.
- **§5.1a — the clitic pronoun series is restored**, with §10.1a placing it in
  Wackernagel second position. This also explains the reflexive: `sja` is the
  accusative clitic OCS had, which Russian fused to the verb. **§5.2 makes it a
  free clitic** (`on sja myjet`), so one morph no longer has two grammars.
- **§7.7 — two pluperfects**, distinguished by their auxiliary as in OCS:
  `byh czital` "I had read" against `bjah czital` "I had been reading". Both
  auxiliaries already exist in §7.9.
- **§7.10 — the third-person imperative** is particle + present. `da`, `nehaj`
  and `pustj` are all permitted; `da` is listed first and is the generation
  default.
- **§7.5 — one aorist formation**, the productive OCS new sigmatic. Not all three:
  the root and sigmatic types are stem-specific and partly irregular.
- **§12.1 — seven lexical sources.** Czech and Serbo-Croatian added as secondary,
  for lexical breadth only; the arguments that once justified them (vowel length,
  pitch accent, a living aorist) are all moot. Their lemma counts are marked *not
  yet measured*.
- **§12.2 — reconstruction is Russian-anchored.** Take the Russian lemma, consult
  the other six only at Russian's known mergers, apply §2.6. This turns n-way
  cognate clustering into a lookup on a fixed list, which is what makes the
  lexicon buildable; the fallback for words Russian lacks remains open.
- **§12.4 — tiers break ties** within the inherited layers, keeping a
  seven-source lexicon East Slavic in character.

#### Aspect: the headline claim is withdrawn

§7.2 claimed aspect was fully computable and that `po-` was an empty
perfectivizer forming every pair. Neither survives the data, and the section now
says so:

- **A closed class of simplex verbs is inherently perfective** — `datj`,
  `statj`, `sjestj`, and much of class 4 (`kupitj`, `brositj`, `rjeszitj`). No
  surface property identifies them: `datj` is perfective while `pitj`, `mytj`,
  `bitj`, `bytj` are identically shaped and imperfective, and `kupitj` and
  `govoritj` are both class 4. It is stored.
- **`po-` is delimitative, not empty.** `poczitatj` "read for a while"
  re-imperfectivizes to `poczityvatj`, which would be pointless if `po-`
  contributed nothing.
- **The aspect partner is therefore stored**, since which prefix bleaches is
  unpredictable per verb (`proczitatj`, `napisatj`, `sdjelatj`).
- **§7.2a — determinate/indeterminate motion pairs are kept** (`idti`/`hoditj`),
  a third axis inherited from OCS. Suppletive, and the one place §1's removal of
  suppletion does not reach.

§1's "Removed: lexical aspect pairing" is gone. What Ruthenian removes is lexical
*irregularity* around aspect, not aspect as a lexical fact.

#### Closed against restoration

The **middle voice** (lost in all Slavic; would roughly double the verb paradigm
for a category no Slavic language attests), **vowel quantity** (Russian has none,
and pure ASCII cannot write it), and a **distinct ablative plural** — PIE does
not have one either, ablative and dative being syncretic in the plural
throughout, so `OPEN_QUESTIONS.md`'s suggestion to revive PIE `*-i̯os` was struck
as an error rather than left as a live option.

The **supine** was specified in §7.10a and has been **withdrawn**; §10.5 now uses
the infinitive or a `da` clause for purpose. It remains open rather than rejected.

- **The project is a constructed language, not a Russian NLP tool.**
  `DIRECTION.md` had opened by denying the specification — "Ruthenian is Russian
  written in a Latin alphabet", "every lemma comes from attested Russian", "not a
  conlang" — while contradicting itself two sections later. That framing made the
  evaluator incoherent: the baseline was specified as reproducing standard
  Russian, but `domogo`, `doma` (abl), `domje` (voc), `druzi` and the whole dual
  column have no Russian counterpart to score against. The baseline is now the
  specification; attested cognates are evidence for reconstruction; comparison
  with Russian is reported as a distance and never as accuracy.
- **No configuration axis.** Generation is `(entry, slot) → Option<Form>`. An
  earlier design proposed a `Variant` switching `RUTHENIAN.md` §13's open
  questions; it was wrong mechanically (every such rule is permanently disabled
  while the question is open, so every affected rule grows a dead branch) and
  categorically (§13's entries are decisions awaiting an answer, not options a
  caller picks). An open question now blocks the paradigm it affects rather than
  parameterizing it. Provenance survives as the trace, which describes an answer
  rather than selecting one.
- **The conformance corpus is a committed artifact**, extracted from
  `RUTHENIAN.md` once and reviewed, not parsed live inside a test assertion.
  Fusing the two was tried and failed silently — a heading match compared one
  paradigm's forms against another's while reporting a clean run — so extraction
  and assertion are separate steps with a currency check between them.
- Source-language classifications (Zaliznyak classes, accent letters, Russian
  stem classes) are extraction-time input and appear in no public type.

### Removed

- **Twelve documents, ~3 900 lines.** The repository had 25 markdown files of
  which only 30 % concerned the language; `english`, the crate this project
  models itself on, has three in total. What went, and why:
  - `docs/specs/*.md` (8 files, 2 313 lines) — API-level specifications for a
    dump-extraction pipeline, six of whose crates do not exist, written before
    the language was settled. Their decisions are preserved in `DIRECTION.md`'s
    closed-decisions table. **A crate's documentation now lives in the crate**,
    written when the crate is.
  - `docs/sources/RUSSIAN_GRAMMAR.md` — compressed into
    `ruthenian_core::design` §12.1, which now carries the measured Russian
    irregularity each Ruthenian removal is justified against, and is regenerable
    from `tools/measure.py`.
  - `INVARIANTS.md` and `LESSONS.md` — merged into `DIRECTION.md`'s laws, which
    now carry their own checks and the failures that motivated them. A law
    without a check was an aspiration; a lessons file was a retrospective on
    other projects.
  - `docs/ORTHOGRAPHY.md` — the alphabet moved to `RUTHENIAN.md` §2.1 where it is
    normative; the reader/writer mechanisms, decision record and findings moved
    to `crates/ruthenian-orthography/README.md` where they are implementation.
  - `docs/README.md` — a document map that existed only because there were too
    many documents.
  - `PROMPT_DIRECTION.md`, `PROMPT_PHASE1.md`, `PROMPT_SPEC_COMPLETION.md` —
    executed task briefs. The last one's substance became
    `docs/OPEN_QUESTIONS.md`.

- **`ruthenian-orthography` 0.1.0** — bijective Cyrillic↔Latin conversion, the
  workspace's first crate. Zero dependencies.
  - The round-trip contract holds by construction: a greedy longest-match reader
    defines how Ruthenian is read, and the writer inserts the separator `'`
    exactly where re-reading its own output would diverge.
  - The alphabet is declared, and includes four context rules — the environments
    of `ъ`, `ь` and `й`, and hard-sign case agreement — which let the reverse
    direction decide rather than guess. Each was validated against 41 462 lines
    of Russian prose before being declared.
  - Case is a separate layer: ALL-CAPS tokens get ALL-CAPS digraphs
    (`ЩУКА` → `SZCZUKA`), everything else Title-case ones, and mixed case
    round-trips without a special path.
  - Stress is carried as a combining acute on the Latin vowel (`pisátj`).
    Stressed and unstressed spellings are different strings.
  - `to_latin` is strict; `to_latin_mixed` transliterates declared runs only and
    reports skipped spans, returning `String` rather than `Ruthenian` because its
    output does not participate in the contract.
  - 11 guards, each verified to fail under its stated mutation.

Measured against the reference implementation
(gold-silver-copper/ruthenian@49d3af7) on the same corpus: **0 round-trip
failures against its 3** (lines 12695, 13444, 31725).
