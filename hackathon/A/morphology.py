"""Minimal orthogonal morphology, derivation, and inverse analysis for Ruthenian.

Every paradigm is computed from small declarative tables and three ordered seam
rules (section 3.8). Soft noun endings are derived from hard ones by `soften()`,
short adjectives share the noun tables, and the morphological analyzer inverts
the exact same rules so grammar, inflection, and analysis cannot drift.
"""

from __future__ import annotations

from dataclasses import dataclass

VOWELS = frozenset("aeiouy")
HUSHING = ("szcz", "cz", "sz", "zz")

CASES = (
    "Nominative", "Vocative", "Accusative", "Genitive",
    "Ablative", "Dative", "Instrumental", "Locative",
)
NUMBERS = ("Singular", "Dual", "Plural")
GENDERS = ("Masculine", "Neuter", "Feminine")
PERSONS = ("First", "Second", "Third")

# ---------------------------------------------------------------------------
# Seam spelling & palatalization laws (sections 2.4, 3.8, 7.11)
# ---------------------------------------------------------------------------

# Ordered seam rewrites: (from_str, to_str, after_letters, only_before_vowel, desc)
SEAM_LAWS: tuple[tuple[str, str, tuple[str, ...], bool, str], ...] = (
    ("j", "", ("zz", "sz", "cz", "szcz"), True,
     "Rule 2: glide j is unwritable after hushing consonants before a vowel"),
    ("y", "i", ("k", "g", "h", "zz", "sz", "cz", "szcz"), False,
     "Rule 1: y is written i after velars and hushing consonants (after Rule 2)"),
    ("j", "", ("j",), False,
     "Rule 3b: double j across a morphological seam collapses to single j"),
)

FIRST_PALATALIZATION: tuple[tuple[str, str], ...] = (
    ("k", "cz"), ("g", "zz"), ("h", "sz"), ("c", "cz"),
)
SECOND_PALATALIZATION: tuple[tuple[str, str], ...] = (
    ("k", "c"), ("g", "z"), ("h", "s"),
)
MUTATIONS: tuple[tuple[str, str], ...] = (
    ("t", "tcz"), ("d", "dzz"), ("k", "kcz"), ("g", "gzz"),
    ("p", "plj"), ("b", "blj"), ("v", "vlj"), ("m", "mlj"),
    ("s", "sz"), ("z", "zz"), ("h", "sz"),
)


def parse_citation(word: str) -> tuple[str, bool] | None:
    """Validate pure Ruthenian ASCII citation and strip trailing class/gender mark `'`.

    Returns (bare_word, is_marked) or None if invalid.
    """
    if not word:
        return None
    marked = word.endswith("'")
    bare = word[:-1] if marked else word
    if not bare:
        return None
    has_vowel = False
    for ch in bare:
        if ch == "'":
            continue
        if not (ch.isascii() and ch.isalpha()):
            return None
        lc = ch.lower()
        if lc in "qwx":
            return None
        if lc in VOWELS:
            has_vowel = True
    return (bare, marked) if has_vowel else None


def ends_with_letter(stem: str, letter: str) -> bool:
    if not stem.endswith(letter):
        return False
    before = stem[:-len(letter)]
    if letter == "z":
        return not (before.endswith("z") or before.endswith("s") or before.endswith("c"))
    if letter == "s":
        return not stem.endswith("sz")
    if letter == "c":
        return not stem.endswith("cz")
    return True


def ends_with_hushing(stem: str) -> bool:
    return any(ends_with_letter(stem, h) for h in HUSHING)


def apply_letter_map(stem: str, table: tuple[tuple[str, str], ...]) -> str:
    for src, dst in table:
        if ends_with_letter(stem, src):
            return stem[:-len(src)] + dst
    return stem


def palatalize(stem: str, which: str) -> str:
    if which == "First":
        return apply_letter_map(stem, FIRST_PALATALIZATION)
    if which == "Second":
        return apply_letter_map(stem, SECOND_PALATALIZATION)
    return stem


def mutate_present_stem(stem: str) -> str:
    return apply_letter_map(stem, MUTATIONS)


def spell_ending(stem: str, ending: str) -> str:
    out = ending
    for src, dst, after, before_v, _ in SEAM_LAWS:
        if not out.startswith(src):
            continue
        if not any(ends_with_letter(stem, l) for l in after):
            continue
        if before_v:
            rest = out[len(src):]
            if not rest or rest[0] not in VOWELS:
                continue
        out = dst + out[len(src):]
    return out


def join(stem: str, ending: str) -> str:
    return stem + spell_ending(stem, ending)


def soften(hard: str) -> str:
    """Derive soft-series ending from hard-series ending (section 3.2)."""
    if not hard:
        return "j"
    if hard.startswith("o"):
        return "je" + hard[1:]
    return "j" + hard


# ---------------------------------------------------------------------------
# Nouns (sections 3.1 - 3.8): 4 hard tables, 8 cases x 3 numbers
# ---------------------------------------------------------------------------

# Each cell: None (unreachable after resolve) or (ending, palatal_kind)
_P = lambda e, p="None": (e, p)

NOUN_TABLES: dict[str, dict[str, tuple[tuple[str, str] | None, ...]]] = {
    "II_MASC": {
        "Nominative":   (_P(""),           _P("a"),          _P("y")),
        "Vocative":     (_P("je", "First"), None,            None),
        "Accusative":   (None,             None,             None),
        "Genitive":     (_P("ogo"),        _P("u"),          _P("ov")),
        "Ablative":     (_P("a"),          None,             None),
        "Dative":       (_P("u"),          _P("oma"),        _P("om")),
        "Instrumental": (_P("om"),         _P("oma"),        _P("ami")),
        "Locative":     (_P("i", "Second"), _P("u"),         _P("ah")),
    },
    "II_NEUT": {
        "Nominative":   (_P("o"),          _P("i", "Second"), _P("a")),
        "Vocative":     (_P("o"),          None,              None),
        "Accusative":   (None,             None,              None),
        "Genitive":     (_P("ogo"),        _P("u"),           _P("ov")),
        "Ablative":     (_P("a"),          None,              None),
        "Dative":       (_P("u"),          _P("oma"),         _P("om")),
        "Instrumental": (_P("om"),         _P("oma"),         _P("ami")),
        "Locative":     (_P("i", "Second"), _P("u"),          _P("ah")),
    },
    "I": {
        "Nominative":   (_P("a"),          _P("i", "Second"), _P("y")),
        "Vocative":     (_P("o"),          None,              None),
        "Accusative":   (_P("u"),          None,              None),
        "Genitive":     (_P("y"),          _P("u"),           _P("ov")),
        "Ablative":     (_P("y"),          None,              None),
        "Dative":       (_P("i", "Second"), _P("ama"),        _P("am")),
        "Instrumental": (_P("oj"),         _P("ama"),         _P("ami")),
        "Locative":     (_P("i", "Second"), _P("u"),          _P("ah")),
    },
    "III": {
        "Nominative":   (_P("j"),          _P("i", "Second"), _P("i")),
        "Vocative":     (_P("i"),          None,              None),
        "Accusative":   (None,             None,              None),
        "Genitive":     (_P("i"),          _P("ju"),          _P("jev")),
        "Ablative":     (_P("i"),          None,              None),
        "Dative":       (_P("i", "Second"), _P("jma"),        _P("jam")),
        "Instrumental": (_P("jju"),        _P("jma"),         _P("jami")),
        "Locative":     (_P("i", "Second"), _P("ju"),         _P("jah")),
    },
}

_NUM_IDX = {"Singular": 0, "Dual": 1, "Plural": 2}


@dataclass(frozen=True)
class NounReading:
    stem: str
    gender: str
    declension: int
    soft: bool
    bare_nom: bool
    animate: bool

    @property
    def table_key(self) -> str:
        if self.declension == 1:
            return "I"
        if self.declension == 3:
            return "III"
        return "II_NEUT" if self.gender == "Neuter" else "II_MASC"


def read_noun(word: str) -> NounReading | None:
    parsed = parse_citation(word)
    if parsed is None:
        return None
    bare, marked = parsed
    animate = bare[0].isupper()
    lower = bare.lower()
    if marked and lower.endswith("ja"):
        cut, gender, decl, soft, bare_nom = 2, "Masculine", 1, True, False
    elif marked and lower.endswith("a"):
        cut, gender, decl, soft, bare_nom = 1, "Masculine", 1, False, False
    elif marked and lower.endswith("j"):
        cut, gender, decl, soft, bare_nom = 1, "Feminine", 3, False, False
    elif lower.endswith("ja"):
        cut, gender, decl, soft, bare_nom = 2, "Feminine", 1, True, False
    elif lower.endswith("a"):
        cut, gender, decl, soft, bare_nom = 1, "Feminine", 1, False, False
    elif lower.endswith("je"):
        cut, gender, decl, soft, bare_nom = 2, "Neuter", 2, True, False
    elif lower.endswith("e") and ends_with_hushing(lower[:-1]):
        cut, gender, decl, soft, bare_nom = 1, "Neuter", 2, True, False
    elif lower.endswith("o"):
        cut, gender, decl, soft, bare_nom = 1, "Neuter", 2, False, False
    elif lower.endswith(("i", "u", "e")):
        if len(lower) <= 1:
            return None
        cut, gender, decl, soft, bare_nom = 0, "Neuter", 2, True, True
    elif lower.endswith("j"):
        cut, gender, decl, soft, bare_nom = 1, "Masculine", 2, True, False
    else:
        cut, gender, decl, soft, bare_nom = 0, "Masculine", 2, False, False
    stem = lower[:-cut] if cut else lower
    if not stem:
        return None
    return NounReading(stem, gender, decl, soft, bare_nom, animate)


def _resolve_noun_case(tkey: str, case: str, number: str, animate: bool) -> str:
    if case == "Vocative" and number != "Singular":
        return "Nominative"
    if case == "Ablative" and number != "Singular":
        return "Dative"
    if case == "Accusative":
        if number == "Dual":
            return "Nominative"
        if tkey == "I" and number == "Singular":
            return "Accusative"
        if tkey in ("II_NEUT", "III") and number == "Singular":
            return "Nominative"
        if tkey == "II_MASC" and number == "Singular" and animate:
            return "Ablative"
        if number == "Plural" and animate:
            return "Genitive"
        return "Nominative"
    return case


def noun(word: str, case: str, number: str) -> str:
    rd = read_noun(word)
    if rd is None:
        return "?"
    tkey = rd.table_key
    rcase = _resolve_noun_case(tkey, case, number, rd.animate)
    cell = NOUN_TABLES[tkey][rcase][_NUM_IDX[number]]
    if cell is None:
        return "?"
    hard, pal = cell
    if rd.bare_nom and number == "Singular" and rcase in ("Nominative", "Vocative"):
        end, pal = "", "None"
    elif not rd.soft or tkey == "III":
        end = hard
    elif rcase == "Vocative" and number == "Singular":
        if tkey == "II_MASC":
            end, pal = "ju", "None"
        elif tkey == "I":
            end, pal = "jo", "None"
        else:
            end = soften(hard)
    else:
        end = soften(hard)
    return join(palatalize(rd.stem, pal), end)


def noun_paradigm(word: str) -> dict[str, str]:
    if read_noun(word) is None:
        return {}
    return {f"{c}.{n}": noun(word, c, n) for n in NUMBERS for c in CASES}


# ---------------------------------------------------------------------------
# Adjectives (section 4): long pronominal + short nominal + degree
# ---------------------------------------------------------------------------

# Columns: 0=Masc.Sg, 1=Neut.Sg, 2=Fem.Sg, 3=Dual, 4=Plural
LONG_ADJECTIVE: dict[str, tuple[str | None, ...]] = {
    "Nominative":   ("yj",  "oje", "aja", "aja", "yje"),
    "Accusative":   (None,  None,  "uju", None,  None),
    "Genitive":     ("ogo", "ogo", "oj",  "oju", "yh"),
    "Ablative":     ("a",   "a",   "oj",  None,  None),
    "Dative":       ("omu", "omu", "oj",  "yma", "ym"),
    "Instrumental": ("ym",  "ym",  "oj",  "yma", "ymi"),
    "Locative":     ("om",  "om",  "oj",  "oju", "yh"),
}

# Language ruling: `jakyj`, `nijakyj`, `njejakyj` preserve `-yj` after `k`
JAKYJ_STEMS = frozenset(("jak", "nijak", "njejak"))


def adj_stem(word: str) -> str | None:
    parsed = parse_citation(word)
    if parsed is None:
        return None
    lower = parsed[0].lower()
    if len(lower) > 2 and (lower.endswith("yj") or lower.endswith("ij")):
        lower = lower[:-2]
    return lower or None


def _soften_after_j(stem: str, ending: str) -> str:
    if stem.endswith("j") and ending.startswith("o"):
        return "e" + ending[1:]
    return ending


def adjective(word: str, case: str, number: str, gender: str, animate: bool = False) -> str:
    s = adj_stem(word)
    if s is None:
        return "?"
    if number == "Singular":
        col = {"Masculine": 0, "Neuter": 1, "Feminine": 2}[gender]
    elif number == "Dual":
        col = 3
    else:
        col = 4
    rcase = case
    if rcase == "Vocative":
        rcase = "Nominative"
    elif rcase == "Ablative" and number != "Singular":
        rcase = "Dative"
    elif rcase == "Accusative":
        if number == "Singular" and gender == "Feminine":
            rcase = "Accusative"
        elif number == "Singular" and gender == "Neuter":
            rcase = "Nominative"
        elif number == "Dual":
            rcase = "Nominative"
        elif number == "Singular" and gender == "Masculine" and animate:
            rcase = "Ablative"
        elif number == "Plural" and animate:
            rcase = "Genitive"
        else:
            rcase = "Nominative"
    ending = LONG_ADJECTIVE[rcase][col]
    if ending is None:
        return "?"
    if ending == "yj" and s in JAKYJ_STEMS:
        return s + ending
    return join(s, _soften_after_j(s, ending))


def short_adjective(word: str, case: str, number: str, gender: str, animate: bool = False) -> str:
    s = adj_stem(word)
    if s is None:
        return "?"
    tkey = {"Masculine": "II_MASC", "Neuter": "II_NEUT", "Feminine": "I"}[gender]
    rcase = _resolve_noun_case(tkey, case, number, animate)
    cell = NOUN_TABLES[tkey][rcase][_NUM_IDX[number]]
    if cell is None:
        return "?"
    end, pal = cell
    ps = palatalize(s, pal)
    return join(ps, _soften_after_j(ps, end))


def comparative(word: str) -> str:
    s = adj_stem(word)
    if s is None:
        return "?"
    return join(palatalize(s, "First"), "jejsz")


def superlative(word: str) -> str:
    c = comparative(word)
    return "?" if c == "?" else "naj" + c


# ---------------------------------------------------------------------------
# Verbs (section 7): 6 classes from citation shape, 1 synthetic tense
# ---------------------------------------------------------------------------

VERB_PREFIXES = (
    "pjerje", "pod", "nad", "pri", "raz", "pro", "po", "na", "za",
    "vy", "do", "ot", "iz", "u", "s", "v",
)
HIDDEN_STEMS: dict[str, tuple[str, str]] = {
    "zzitj": ("zzi", "zziv"),
    "plytj": ("ply", "plyv"),
    "moczj": ("mog", "mog"),
    "pjeczj": ("pjek", "pjek"),
    "tjeczj": ("tjek", "tjek"),
}
STI_DEFAULTS: dict[str, str] = {
    "vjesti": "d", "jisti": "d", "sisti": "d",
    "mjesti": "t", "klasti": "d", "pljesti": "t", "krasti": "d",
}

# (person, number) -> (conj1_ending, conj2_ending)
NON_PAST: dict[tuple[str, str], tuple[str, str]] = {
    ("Second", "Singular"): ("jesz",  "isz"),
    ("Third",  "Singular"): ("jet",   "it"),
    ("First",  "Dual"):     ("jevje", "ivje"),
    ("Second", "Dual"):     ("jeta",  "ita"),
    ("Third",  "Dual"):     ("jetje", "itje"),
    ("First",  "Plural"):   ("jemy",  "imy"),
    ("Second", "Plural"):   ("jetje", "itje"),
    ("Third",  "Plural"):   ("ut",    "jat"),
}

IMPERATIVE_ENDINGS: dict[tuple[str, str], str] = {
    ("Second", "Singular"): "",
    ("Second", "Dual"):     "ta",
    ("Second", "Plural"):   "tje",
    ("First",  "Dual"):     "vje",
    ("First",  "Plural"):   "my",
}

BYTJ_TABLE: dict[tuple[str, str], str] = {
    ("First", "Singular"): "jesm",   ("Second", "Singular"): "jesi",  ("Third", "Singular"): "jest",
    ("First", "Dual"):     "jesvje", ("Second", "Dual"):     "jesta", ("Third", "Dual"):     "jestje",
    ("First", "Plural"):   "jesmy",  ("Second", "Plural"):   "jestje", ("Third", "Plural"):  "jesut",
}

BUDU_TABLE: dict[tuple[str, str], str] = {
    ("First", "Singular"): "budu",    ("Second", "Singular"): "budjesz", ("Third", "Singular"): "budjet",
    ("First", "Dual"):     "budjevje", ("Second", "Dual"):    "budjeta", ("Third", "Dual"):     "budjetje",
    ("First", "Plural"):   "budjemy", ("Second", "Plural"):   "budjetje", ("Third", "Plural"):  "budut",
}


def _count_vowels(s: str) -> int:
    return sum(1 for c in s if c in VOWELS)


def _unprefixed(stem: str) -> str:
    if stem.endswith("id"):
        return "id"
    cnt = _count_vowels(stem)
    while True:
        matched = False
        for p in VERB_PREFIXES:
            if stem.startswith(p):
                rest = stem[len(p):]
                pv = _count_vowels(p)
                if cnt > pv and (p not in ("s", "v") or (rest and rest[0] not in "aeiouyj")):
                    cnt -= pv
                    stem = rest
                    matched = True
                    break
        if not matched:
            return stem


@dataclass(frozen=True)
class VerbReading:
    citation: str
    infinitive: str
    present: str
    mono: bool
    vclass: int  # 1..6

    @property
    def second_conj(self) -> bool:
        return self.vclass in (4, 5)

    def join_present(self, ending: str) -> str:
        if (
            self.vclass == 1
            and self.present
            and self.present[-1] in "kgh"
            and ending
            and ending[0] in "jie"
        ):
            return join(palatalize(self.present, "First"), ending)
        return join(self.present, ending)


def read_verb(word: str, sti_consonant: str | None = None) -> VerbReading | None:
    parsed = parse_citation(word)
    if parsed is None:
        return None
    bare, marked = parsed
    lower = bare.lower()
    if lower.endswith("czj"):
        stem, ending = lower[:-3], "czj"
    elif lower.endswith("tj"):
        stem, ending = lower[:-2], "tj"
        if not stem or stem[-1] not in VOWELS:
            ending = "ti"
    elif lower.endswith("ti"):
        stem, ending = lower[:-2], "ti"
        if stem and stem[-1] in VOWELS:
            return None
    else:
        return None
    if _count_vowels(stem) == 0:
        return None
    root = _unprefixed(stem)
    prefix = stem[:len(stem) - len(root)]
    mono = _count_vowels(root) == 1
    if ending == "ti" and (stem[-1] in "jt" or (stem[-1] == "d" and root != "id")):
        return None
    citation = stem + ending
    bare_root = citation[len(prefix):]
    if citation.endswith("sti"):
        base = citation[:-3]
        c = sti_consonant or STI_DEFAULTS.get(bare_root, "s")
        if c not in ("s", "d", "t"):
            c = "s"
        inf = base + c
        return VerbReading(citation, inf, inf, mono, 1)
    if sti_consonant is not None:
        return None
    if bare_root in HIDDEN_STEMS:
        past, pres = HIDDEN_STEMS[bare_root]
        return VerbReading(citation, prefix + past, prefix + pres, mono, 1)
    if ending == "czj":
        return None
    inf = stem
    if inf.endswith("ova"):
        vc = 2
    elif inf.endswith("nu"):
        vc = 3
    elif inf.endswith("i"):
        vc = 1 if mono else 4
    elif inf.endswith("je"):
        vc = 1 if mono else 5
    elif inf.endswith("y"):
        vc = 1
    elif inf.endswith("a"):
        vc = 6 if marked else 1
    else:
        vc = 1
    if vc == 1:
        pres = inf if ending == "ti" else stem + "j"
    elif vc == 2:
        pres = stem[:-3] + "uj"
    elif vc == 5:
        pres = stem[:-2]
    elif vc in (3, 4):
        pres = stem[:-1]
    else:
        pres = mutate_present_stem(stem[:-1])
    return VerbReading(citation, inf, pres, mono, vc)


def bytj(person: str, number: str) -> str:
    return BYTJ_TABLE[(person, number)]


def future_auxiliary(person: str, number: str) -> str:
    return BUDU_TABLE[(person, number)]


def verb(word: str, person: str, number: str, sti: str | None = None) -> str:
    v = read_verb(word, sti)
    if v is None:
        return "?"
    if v.citation == "bytj":
        return bytj(person, number)
    if person == "First" and number == "Singular":
        if not v.second_conj:
            return join(v.present, "u")
        mut = mutate_present_stem(v.present)
        if mut != v.present:
            return join(mut, "u")
        return join(v.present, "ju")
    end = NON_PAST[(person, number)][1 if v.second_conj else 0]
    return v.join_present(end)


def imperative(word: str, person: str, number: str, sti: str | None = None) -> str:
    v = read_verb(word, sti)
    if v is None:
        return "?"
    if v.infinitive == "by":
        imp_by = {
            ("Second", "Singular"): "budj", ("Second", "Dual"): "budjta",
            ("Second", "Plural"): "budjtje", ("First", "Dual"): "budjvje",
            ("First", "Plural"): "budjmy",
        }
        return imp_by.get((person, number), bytj(person, number))
    if person == "Third" or (person == "First" and number == "Singular"):
        return verb(word, person, number, sti)
    base = v.present if v.present.endswith("j") else v.join_present("i")
    return base + IMPERATIVE_ENDINGS[(person, number)]


def infinitive(word: str, sti: str | None = None) -> str:
    v = read_verb(word, sti)
    return v.citation if v else "?"


def l_participle(word: str, gender: str, number: str, sti: str | None = None) -> str:
    v = read_verb(word, sti)
    if v is None:
        return "?"
    if number == "Dual":
        end = "la"
    elif number == "Plural":
        end = "li"
    else:
        end = {"Masculine": "l", "Feminine": "la", "Neuter": "lo"}[gender]
    base = v.infinitive[:-1] if v.infinitive and v.infinitive[-1] in "dt" else v.infinitive
    return join(base, end)


def perfect(word: str, person: str, number: str, gender: str, sti: str | None = None) -> str:
    lp = l_participle(word, gender, number, sti)
    return "?" if lp == "?" else f"{bytj(person, number)} {lp}"


def pluperfect(word: str, person: str, number: str, gender: str, sti: str | None = None) -> str:
    lp = l_participle(word, gender, number, sti)
    return "?" if lp == "?" else f"{bytj(person, number)} {l_participle('bytj', gender, number)} {lp}"


def future(word: str, person: str, number: str, sti: str | None = None) -> str:
    inf = infinitive(word, sti)
    if inf == "?":
        return "?"
    if inf == "bytj":
        return future_auxiliary(person, number)
    return f"{future_auxiliary(person, number)} {inf}"


def conditional(word: str, gender: str, number: str, sti: str | None = None) -> str:
    lp = l_participle(word, gender, number, sti)
    return "?" if lp == "?" else f"{lp} by"


def present_active_participle(word: str, sti: str | None = None) -> str:
    v = read_verb(word, sti)
    if v is None or v.citation == "bytj":
        return "-"
    return v.join_present("jaszcz" if v.second_conj else "uszcz")


def past_active_participle(word: str, sti: str | None = None) -> str:
    v = read_verb(word, sti)
    return join(v.infinitive, "vsz") if v else "?"


def present_passive_participle(word: str, sti: str | None = None) -> str:
    v = read_verb(word, sti)
    if v is None or v.citation == "bytj":
        return "-"
    return v.join_present("im" if v.second_conj else "jem")


def past_passive_participle(word: str, sti: str | None = None) -> str:
    v = read_verb(word, sti)
    if v is None or v.citation == "bytj":
        return "-"
    if v.vclass in (4, 5):
        if v.present and v.present[-1] in "pbmv":
            return join(mutate_present_stem(v.present), "jen")
        return v.join_present("jen")
    if v.vclass == 1 and v.infinitive and v.infinitive[-1] not in VOWELS:
        return v.join_present("jen")
    if v.vclass == 3 or (v.vclass == 1 and v.mono):
        return join(v.infinitive, "t")
    return join(v.infinitive, "n")


def present_gerund(word: str, sti: str | None = None) -> str:
    v = read_verb(word, sti)
    if v is None or v.citation == "bytj":
        return "-"
    return v.join_present("ja")


def past_gerund(word: str, sti: str | None = None) -> str:
    v = read_verb(word, sti)
    return join(v.infinitive, "v") if v else "?"


def verb_paradigm(word: str, sti: str | None = None) -> dict[str, str]:
    v = read_verb(word, sti)
    if v is None:
        return {}
    out = {f"{p}.{n}": verb(word, p, n, sti) for n in NUMBERS for p in PERSONS}
    out["Infinitive"] = v.citation
    out["Imperative.Second.Singular"] = imperative(word, "Second", "Singular", sti)
    out["Imperative.First.Plural"] = imperative(word, "First", "Plural", sti)
    out["Imperative.Second.Plural"] = imperative(word, "Second", "Plural", sti)
    out["LParticiple.Masculine.Singular"] = l_participle(word, "Masculine", "Singular", sti)
    out["LParticiple.Feminine.Singular"] = l_participle(word, "Feminine", "Singular", sti)
    out["LParticiple.Neuter.Singular"] = l_participle(word, "Neuter", "Singular", sti)
    out["LParticiple.Plural"] = l_participle(word, "Masculine", "Plural", sti)
    out["Perfect.First.Singular.Masculine"] = perfect(word, "First", "Singular", "Masculine", sti)
    out["Future.First.Singular"] = future(word, "First", "Singular", sti)
    out["Conditional.Masculine.Singular"] = conditional(word, "Masculine", "Singular", sti)
    for key, fn in (
        ("PresentActiveParticiple", present_active_participle),
        ("PastActiveParticiple", past_active_participle),
        ("PresentPassiveParticiple", present_passive_participle),
        ("PastPassiveParticiple", past_passive_participle),
        ("PresentGerund", present_gerund),
        ("PastGerund", past_gerund),
    ):
        val = fn(word, sti)
        if val not in ("?", "-"):
            out[key] = val
    return out


# ---------------------------------------------------------------------------
# Pronouns & Numerals (sections 5 & 6)
# ---------------------------------------------------------------------------

def pronoun(person: str, number: str, gender: str, case: str) -> str:
    c = "Nominative" if case == "Vocative" else case
    if c == "Ablative" and number != "Singular":
        c = "Dative"
    if (person, number) == ("First", "Singular"):
        return {"Nominative": "ja", "Accusative": "mjenja", "Ablative": "mjenja",
                "Genitive": "mjenjego", "Dative": "mnje", "Locative": "mnje"}.get(c, "mnoj")
    if (person, number) == ("Second", "Singular"):
        return {"Nominative": "ty", "Accusative": "tjebja", "Ablative": "tjebja",
                "Genitive": "tjebjego", "Dative": "tjebje", "Locative": "tjebje"}.get(c, "toboj")
    if (person, number) == ("First", "Dual"):
        return {"Nominative": "vje", "Accusative": "na", "Genitive": "naju", "Locative": "naju"}.get(c, "nama")
    if (person, number) == ("Second", "Dual"):
        return {"Nominative": "va", "Accusative": "va", "Genitive": "vaju", "Locative": "vaju"}.get(c, "vama")
    if (person, number) == ("First", "Plural"):
        return {"Nominative": "my", "Accusative": "nas", "Genitive": "nas", "Locative": "nas", "Dative": "nam"}.get(c, "nami")
    if (person, number) == ("Second", "Plural"):
        return {"Nominative": "vy", "Accusative": "vas", "Genitive": "vas", "Locative": "vas", "Dative": "vam"}.get(c, "vami")
    if (person, number) == ("Third", "Singular"):
        if gender == "Feminine":
            return {"Nominative": "ona", "Accusative": "ju", "Genitive": "jeje",
                    "Ablative": "jeje", "Instrumental": "jeju"}.get(c, "jej")
        nom = "ono" if gender == "Neuter" else "on"
        return {"Nominative": nom, "Accusative": "jego", "Genitive": "jego",
                "Ablative": "jego", "Dative": "jemu", "Instrumental": "jim"}.get(c, "jem")
    if (person, number) == ("Third", "Dual"):
        return {"Nominative": "ona", "Accusative": "ja", "Genitive": "jeju", "Locative": "jeju"}.get(c, "jima")
    return {"Nominative": "oni", "Accusative": "jih", "Genitive": "jih", "Locative": "jih", "Dative": "jim"}.get(c, "jimi")


def clitic_pronoun(person: str, number: str, gender: str, case: str) -> str:
    tbl = {
        ("First", "Singular", "Accusative"): "mja", ("First", "Singular", "Dative"): "mi",
        ("Second", "Singular", "Accusative"): "tja", ("Second", "Singular", "Dative"): "ti",
        ("Third", "Singular", "Accusative"): "ju" if gender == "Feminine" else "go",
        ("Third", "Singular", "Dative"): "ji" if gender == "Feminine" else "mu",
        ("First", "Plural", "Accusative"): "ny", ("First", "Plural", "Dative"): "ni",
        ("Second", "Plural", "Accusative"): "vy", ("Second", "Plural", "Dative"): "vi",
        ("Third", "Plural", "Accusative"): "jih", ("Third", "Plural", "Dative"): "jim",
    }
    return tbl.get((person, number, case), pronoun(person, number, gender, case))


def reflexive(case: str) -> str:
    return {
        "Genitive": "sjebjego",
        "Dative": "sjebje",
        "Locative": "sjebje",
        "Instrumental": "soboj",
    }.get(case, "sjebja")


def clitic_reflexive(case: str) -> str:
    if case == "Accusative":
        return "sja"
    if case == "Dative":
        return "si"
    return reflexive(case)


def demonstrative_that(case: str, number: str, gender: str, animate: bool = False) -> str:
    if number == "Singular" and gender == "Masculine" and (
        case in ("Nominative", "Vocative") or (case == "Accusative" and not animate)
    ):
        return "tot"
    return pronominal("t", case, number, gender, animate)


def interrogative_who(case: str) -> str:
    return {
        "Nominative": "kto", "Vocative": "kto",
        "Accusative": "koga", "Ablative": "koga",
        "Genitive": "kogo", "Dative": "komu",
        "Instrumental": "kjem", "Locative": "kom",
    }.get(case, "kto")


def interrogative_what(case: str) -> str:
    return {
        "Nominative": "czto", "Vocative": "czto",
        "Accusative": "czto", "Genitive": "czego",
        "Ablative": "czega", "Dative": "czemu",
        "Instrumental": "czem", "Locative": "czem",
    }.get(case, "czto")


def pronominal(stem: str, case: str, number: str, gender: str, animate: bool = False) -> str:
    s = stem.lower().rstrip("'")
    if not s:
        return "?"
    soft = s.endswith("j")
    c = "Nominative" if case == "Vocative" else case
    if c == "Ablative" and number != "Singular":
        c = "Dative"
    if number == "Dual":
        hard = "a" if c in ("Nominative", "Accusative") else ("oju" if c in ("Genitive", "Locative") else "jema")
    elif number == "Plural":
        if c == "Accusative" and animate:
            hard = "jeh"
        elif c in ("Nominative", "Accusative"):
            hard = "je"
        elif c in ("Genitive", "Locative"):
            hard = "jeh"
        elif c == "Instrumental":
            hard = "jemi"
        else:
            hard = "jem"
    else:
        if gender == "Feminine":
            hard = "a" if c == "Nominative" else ("u" if c == "Accusative" else "oj")
        else:
            if c == "Accusative" and animate and gender == "Masculine":
                hard = "oga"
            elif c in ("Nominative", "Accusative"):
                hard = "o" if gender == "Neuter" else "oj"
            elif c == "Genitive":
                hard = "ogo"
            elif c == "Ablative":
                hard = "oga"
            elif c == "Dative":
                hard = "omu"
            elif c == "Instrumental":
                hard = "jem"
            else:
                hard = "om"
    if soft:
        if hard.startswith("o"):
            end = "e" + hard[1:]
        elif hard.startswith("je"):
            end = "i" + hard[2:]
        else:
            end = hard
    else:
        end = hard
    return join(s, end)


UNITS = ("nolj", "odin", "dva", "tri", "czetyrje", "pjatj", "szestj", "sjedmj", "osmj", "djevjatj", "djesjatj")
SCALES = ((1_000_000_000, "biljon"), (1_000_000, "miljon"), (1_000, "tysjacza"))
ORDINAL_UNITS = {"odin": "pjerv", "dva": "vtor", "tri": "trjet", "czetyrje": "czetvjert"}


def governs(count: int) -> tuple[str, str]:
    """Numeral-noun case/number government (section 6.3): 1=Nom.Sg, 2=Nom.Du, 3-4=Nom.Pl, else Gen.Pl."""
    m100, m10 = count % 100, count % 10
    if 11 <= m100 <= 19:
        return ("Genitive", "Plural")
    if m10 == 1:
        return ("Nominative", "Singular")
    if m10 == 2:
        return ("Nominative", "Dual")
    if m10 in (3, 4):
        return ("Nominative", "Plural")
    return ("Genitive", "Plural")


def _decline_num(w: str, case: str, gender: str, animate: bool) -> str:
    if w == "odin":
        if gender == "Masculine" and (case in ("Nominative", "Vocative") or (case == "Accusative" and not animate)):
            return "odin"
        return pronominal("odin", case, "Singular", gender, animate)
    if w == "dva":
        if case in ("Nominative", "Vocative", "Accusative"):
            return "dvje" if gender == "Feminine" else "dva"
        return "dvu" if case in ("Genitive", "Locative") else "dvoma"
    if w in ("tri", "czetyrje"):
        st = "trj" if w == "tri" else "czetyrj"
        if case in ("Nominative", "Vocative") or (case == "Accusative" and not animate):
            return w
        if case in ("Genitive", "Locative", "Accusative"):
            return st + "eh"
        if case in ("Dative", "Ablative"):
            return st + "em"
        return "czetyrjmi" if st == "czetyrj" else st + "emi"
    if w.endswith("sto"):
        return noun(w, case, "Singular")
    st = w[:-1] if w.endswith("j") else w
    if case in ("Nominative", "Accusative"):
        return w
    return st + "jju" if case == "Instrumental" else st + "i"


def _under_thousand(n: int, case: str, gender: str, animate: bool, is_ord: bool) -> list[str]:
    out: list[str] = []
    h, rest = divmod(n, 100)
    if h:
        out.append("sto" if h == 1 else ("dvjesto" if h == 2 else UNITS[h] + "sto"))
    t, u = divmod(rest, 10)
    if t == 1:
        if u == 0:
            out.append(UNITS[10])
        else:
            us = UNITS[u]
            us = us[:-2] if us.endswith("je") else (us[:-1] if us.endswith("j") else us)
            out.append(us + "nadjesjat")
    elif t > 1:
        out.append(UNITS[t] + "djesjat")
    if u and t != 1:
        out.append(UNITS[u])
    if out:
        last = out[-1]
        if is_ord:
            if last in ORDINAL_UNITS:
                out[-1] = ORDINAL_UNITS[last]
            elif last.endswith("sto"):
                out[-1] = last[:-3] + "sot"
            else:
                out[-1] = last[:-1] if last.endswith("j") else last
        else:
            out[-1] = _decline_num(last, case, gender, animate)
    return out


def numeral(value: int, case: str = "Nominative", gender: str = "Masculine", animate: bool = False) -> str:
    if value == 0:
        return noun("nolj", case, "Singular")
    words: list[str] = []
    rest = value
    for unit, name in SCALES:
        cnt, rest = divmod(rest, unit)
        if not cnt:
            continue
        if cnt > 1:
            g = "Feminine" if name == "tysjacza" else "Masculine"
            words.extend(_under_thousand(cnt, "Nominative", g, False, False))
        gov_c, gov_n = governs(cnt)
        if rest == 0 and case not in ("Nominative", "Vocative", "Accusative"):
            words.append(noun(name, case, gov_n))
        else:
            words.append(noun(name, gov_c, gov_n))
    if rest:
        words.extend(_under_thousand(rest, case, gender, animate, False))
    return " ".join(words)


def ordinal(value: int) -> str:
    if value == 0:
        return "noljev"
    words: list[str] = []
    rest = value
    for unit, name in SCALES:
        cnt, rest = divmod(rest, unit)
        if not cnt:
            continue
        if cnt > 1:
            g = "Feminine" if name == "tysjacza" else "Masculine"
            words.extend(_under_thousand(cnt, "Nominative", g, False, False))
        gov_c, gov_n = governs(cnt)
        if rest == 0:
            words.append(name.rstrip("a") + "n")
        else:
            words.append(noun(name, gov_c, gov_n))
    if rest:
        words.extend(_under_thousand(rest, "Nominative", "Masculine", False, True))
    return " ".join(words)


# ---------------------------------------------------------------------------
# Productive Derivation & Compounding
# ---------------------------------------------------------------------------

def compound(left: str, right: str) -> str:
    """Interfix compounding: left_stem + -o-/-je- + right."""
    if not left or not right:
        return left or right
    lb = left.rstrip("'-").lower()
    st = lb[:-2] if lb.endswith(("yj", "ij")) else lb
    for end in ("ja", "je", "a", "o", "j"):
        if st.endswith(end) and len(st) > len(end):
            st = st[:-len(end)]
            break
    soft = lb.endswith(("j", "je", "ja")) or ends_with_hushing(st)
    return join(st, "je" if soft else "o") + right.lower()


def derive_family(lemma: str, pos: str) -> list[dict[str, str]]:
    """Generate productive derived words for a Ruthenian lemma."""
    parsed = parse_citation(lemma)
    if parsed is None:
        return []
    bare, _ = parsed
    low = bare.lower()
    out: list[dict[str, str]] = []
    if pos == "noun":
        rd = read_noun(lemma)
        if rd is None:
            return []
        s = rd.stem
        out.append({"word": join(palatalize(s, "First"), "nik"), "pos": "noun", "rule": "-nik (agent)"})
        out.append({"word": join(palatalize(s, "First"), "stvo"), "pos": "noun", "rule": "-stvo (abstract)"})
        out.append({"word": join(join(s, "n"), "yj"), "pos": "adj", "rule": "-nyj (relational)"})
        out.append({"word": join(palatalize(s, "First"), "k") + "a", "pos": "noun", "rule": "-ka (diminutive)"})
        out.append({"word": "nje" + low, "pos": "noun", "rule": "nje- (negation)"})
    elif pos == "adj":
        s = adj_stem(lemma)
        if s is None:
            return []
        out.append({"word": comparative(lemma), "pos": "adj", "rule": "-jejsz (comparative)"})
        out.append({"word": superlative(lemma), "pos": "adj", "rule": "naj-..-jejsz (superlative)"})
        out.append({"word": join(s, "ostj'"), "pos": "noun", "rule": "-ostj' (quality noun)"})
        out.append({"word": join(s, "o"), "pos": "adv", "rule": "-o (adverb)"})
        out.append({"word": "nje" + low, "pos": "adj", "rule": "nje- (antonym)"})
    elif pos == "verb":
        v = read_verb(lemma)
        if v is None:
            return []
        root = v.infinitive[:-1] if v.infinitive.endswith(("a", "i", "e")) else v.infinitive
        out.append({"word": join(v.infinitive, "tjelj"), "pos": "noun", "rule": "-tjelj (agent)"})
        out.append({"word": join(v.infinitive, "nije"), "pos": "noun", "rule": "-nije (verbal noun)"})
        for pre, lbl in (("po", "perfective"), ("pri", "approach"), ("za", "inchoative")):
            if not low.startswith(pre):
                out.append({"word": pre + lemma, "pos": "verb", "rule": f"{pre}- ({lbl})"})
        if root and len(root) > 1:
            out.append({"word": join(root, "ok"), "pos": "noun", "rule": "-ok (result)"})
    return out


# ---------------------------------------------------------------------------
# Inverse Morphological Analyzer (inverts the exact rules above)
# ---------------------------------------------------------------------------

def _unpalatalize(stem: str, which: str) -> list[str]:
    cands = [stem]
    tbl = FIRST_PALATALIZATION if which == "First" else SECOND_PALATALIZATION
    for orig, mut in tbl:
        if stem.endswith(mut):
            cands.append(stem[:-len(mut)] + orig)
    return cands


def analyze(surface: str, known_lemmas: dict[str, list[tuple[str, str]]] | None = None) -> list[dict[str, str]]:
    """Analyze a surface Ruthenian word into (lemma, pos, features, rule).

    1. Checks exact surface index of lexicon entries (if supplied).
    2. Inverts noun, adjective, verb, and pronoun inflection tables directly,
       so even completely unseen stems are analyzed and round-trip verified!
    """
    w = surface.strip().lower()
    if not w:
        return []
    hits: list[dict[str, str]] = []
    seen: set[tuple[str, str, str]] = set()

    def add(lemma: str, pos: str, feats: str, method: str) -> None:
        key = (lemma, pos, feats)
        if key not in seen:
            seen.add(key)
            hits.append({"lemma": lemma, "pos": pos, "features": feats, "method": method})

    # 1. Exact inverted index hit from loaded DUMP lexicon
    if known_lemmas and w in known_lemmas:
        for lem, info in known_lemmas[w]:
            pos, feats = info.split(":", 1)
            add(lem, pos, feats, "lexicon_paradigm")

    # 2. Suppletive copula & future auxiliary
    for (p, n), form in BYTJ_TABLE.items():
        if form == w:
            add("bytj", "verb", f"{p}.{n}", "suppletive_table")
    for (p, n), form in BUDU_TABLE.items():
        if form == w:
            add("bytj", "verb", f"Future.{p}.{n}", "suppletive_table")

    # 3. Rule-based inverse noun analysis (verified by forward round-trip!)
    noun_suffixes = [
        ("ogo", "Genitive.Singular", ("", "o")),
        ("jego", "Genitive.Singular", ("j", "je")),
        ("ego", "Genitive.Singular", ("e", "j", "")),
        ("oma", "Dative/Instrumental/Ablative.Dual", ("", "o")),
        ("jema", "Dative/Instrumental/Ablative.Dual", ("j", "je")),
        ("ema", "Dative/Instrumental/Ablative.Dual", ("e",)),
        ("ami", "Instrumental.Plural", ("", "o", "a")),
        ("jami", "Instrumental.Plural", ("j", "je", "ja", "j'")),
        ("jma", "Dative/Instrumental/Ablative.Dual", ("j'",)),
        ("jju", "Instrumental.Singular", ("j'",)),
        ("jev", "Genitive.Plural", ("j", "je", "j'")),
        ("jah", "Locative.Plural", ("j", "je", "ja", "j'")),
        ("jam", "Dative.Plural", ("j'", "ja")),
        ("ah", "Locative.Plural", ("", "o", "a")),
        ("ov", "Genitive.Plural", ("", "o", "a")),
        ("om", "Instrumental.Singular/Dative.Plural", ("", "o")),
        ("jem", "Instrumental.Singular/Dative.Plural", ("j", "je")),
        ("oj", "Instrumental.Singular", ("a",)),
        ("jej", "Instrumental.Singular", ("ja",)),
        ("am", "Dative.Plural", ("a",)),
        ("a", "Ablative.Singular/Nominative.Dual", ("", "o")),
        ("u", "Dative.Singular/Accusative.Singular", ("", "o", "a")),
        ("y", "Nominative.Plural/Genitive.Singular", ("", "a")),
        ("i", "Locative.Singular/Nominative.Plural", ("", "o", "a", "j'")),
        ("je", "Vocative.Singular", ("",)),
        ("e", "Vocative.Singular", ("",)),
    ]
    for suf, feat_hint, lem_ends in noun_suffixes:
        if len(w) > len(suf) + 1 and w.endswith(suf):
            raw_stem = w[:-len(suf)]
            pal = "First" if suf in ("je", "e") else ("Second" if suf == "i" else "None")
            for cand_stem in _unpalatalize(raw_stem, pal):
                for lend in lem_ends:
                    cand_lem = cand_stem + lend
                    rd = read_noun(cand_lem)
                    if rd is None:
                        continue
                    for n in NUMBERS:
                        for c in CASES:
                            if noun(cand_lem, c, n) == w:
                                add(cand_lem, "noun", f"{c}.{n}", "inverse_rule")
                                break

    # 4. Rule-based inverse adjective analysis (round-trip verified)
    for suf in ("ogo", "omu", "oje", "aja", "uju", "yje", "ije", "ymi", "imi", "yma", "ima",
                "yj", "ij", "ym", "im", "om", "oj", "yh", "ih", "oju"):
        if len(w) > len(suf) + 1 and w.endswith(suf):
            st = w[:-len(suf)]
            if adjective(st, "Nominative", "Singular", "Masculine") == "?":
                continue
            cand_lem = adjective(st, "Nominative", "Singular", "Masculine")
            for g in GENDERS:
                for n in NUMBERS:
                    for c in CASES:
                        if adjective(st, c, n, g) == w:
                            add(cand_lem, "adj", f"Long.{c}.{n}.{g}", "inverse_rule")
                            break

    # 5. Rule-based inverse verb analysis (round-trip verified)
    verb_suffixes = (
        ("jevje", "First.Dual"), ("jeta", "Second.Dual"), ("jetje", "Second/Third.Plural"),
        ("jemy", "First.Plural"), ("jesz", "Second.Singular"), ("jet", "Third.Singular"),
        ("ivje", "First.Dual"), ("ita", "Second.Dual"), ("itje", "Second/Third.Plural"),
        ("imy", "First.Plural"), ("isz", "Second.Singular"), ("it", "Third.Singular"),
        ("evje", "First.Dual"), ("eta", "Second.Dual"), ("etje", "Second/Third.Plural"),
        ("emy", "First.Plural"), ("esz", "Second.Singular"), ("et", "Third.Singular"),
        ("ut", "Third.Plural"), ("jat", "Third.Plural"), ("ju", "First.Singular"), ("u", "First.Singular"),
    )
    for suf, _ in verb_suffixes:
        if len(w) > len(suf) + 1 and w.endswith(suf):
            st = w[:-len(suf)]
            cands = [st + "tj", st + "itj", st + "atj", st + "jetj", st + "nutj", st + "ti"]
            if st.endswith("j"):
                cands.append(st[:-1] + "tj")
            if st.endswith("uj"):
                cands.append(st[:-2] + "ovatj")
            for cand_lem in cands:
                if read_verb(cand_lem) is None:
                    continue
                for n in NUMBERS:
                    for p in PERSONS:
                        if verb(cand_lem, p, n) == w:
                            add(cand_lem, "verb", f"{p}.{n}", "inverse_rule")
                            break

    return hits[:12]
