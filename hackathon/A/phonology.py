"""Declarative phonological rule engine for Ruthenian.

One compact SPE-style rewrite interpreter drives:
  1. Proto-Slavic -> Ruthenian East Slavic sound laws (section 2.6)
  2. Ruthenian -> Old Church Slavonic learned doublets (section 2.6a)
All external traces render purely in ASCII (no IPA, no Unicode diacritics).
"""

from __future__ import annotations

import re
import unicodedata
from dataclasses import dataclass

# ---------------------------------------------------------------------------
# Proto-Slavic input normalization
# ---------------------------------------------------------------------------

_STRIP_COMBINING = {
    0x0300, 0x0301, 0x0302, 0x0303, 0x0304,
    0x0306, 0x030B, 0x030F, 0x0311,
}

_CHAR_NORM = {
    # Cyrillic homoglyphs present in Wiktionary Proto-Slavic entries
    "\u0430": "a", "\u0410": "a", "\u0435": "e", "\u0415": "e",
    "\u043e": "o", "\u041e": "o", "\u0440": "p", "\u0420": "p",
    "\u0441": "s", "\u0421": "s", "\u0445": "x", "\u0425": "x",
    "\u0456": "i", "\u0406": "i",
    # Accented vowels -> plain phonemic vowels
    **{c: "a" for c in "áàâãāăȁȃÁÀÂÃĀ"},
    **{c: "e" for c in "éèêẽēĕȅȇÉÈÊẼĒ"},
    **{c: "i" for c in "íìîĩīĭȉȋÍÌÎĨĪ"},
    **{c: "o" for c in "óòôõōŏőȍȏÓÒÔÕŌ"},
    **{c: "u" for c in "úùûũūŭűȕȗÚÙÛŨŪ"},
    **{c: "y" for c in "ýỳŷỹȳÝỲŶỸȲ"},
    # Nasals, yat, palatals, sonorants, jers
    "ǭ": "ǫ", "Ǭ": "ǫ", "Ǫ": "ǫ", "Ę": "ę", "Ě": "ě",
    "Č": "č", "Š": "š", "Ž": "ž", "Ť": "ť", "Ď": "ď",
    "Ľ": "ľ", "Ň": "ň", "Ř": "ř", "Ś": "ś",
    "ŕ": "r", "Ŕ": "r", "ĺ": "l", "Ĺ": "l", "ǹ": "n", "Ǹ": "n",
    "Ъ": "ъ", "Ь": "ь",
}

# Pure-ASCII phonetic rendering for intermediate derivation traces (no IPA)
_ASCII_STAGE_MAP = {
    "č": "ch", "š": "sh", "ž": "zh", "ŝ": "shch",
    "ć": "tch", "đ": "dzh", "Ž": "zhdzh",
    "ť": "t'", "ď": "d'", "ľ": "l'", "ň": "n'", "ř": "r'", "ś": "s'",
    "ě": "E", "ǫ": "oN", "ę": "eN", "Ä": "ja",
    "ъ": "U", "ь": "I", "Ъ": "U+", "Ь": "I+",
    "ᵂ": "u0", "ᵽ": "i0", "ᵴ": "i0",
    "\u0325": "0",
}


def render_ascii_stage(s: str) -> str:
    """Render an internal phonemic string into clean printable ASCII."""
    out = []
    for ch in s:
        if ch in _ASCII_STAGE_MAP:
            out.append(_ASCII_STAGE_MAP[ch])
        elif 0x20 <= ord(ch) < 0x7F:
            out.append(ch)
    return "".join(out)


def normalize_psl(proto: str) -> str:
    """Normalize a Wiktionary Proto-Slavic headword into phonemic form."""
    s = proto.strip().lstrip("*")
    if s.endswith("(n)"):
        s = s[:-3]
    s = unicodedata.normalize("NFC", s)
    out = []
    for ch in s:
        if ord(ch) in _STRIP_COMBINING:
            continue
        if ch == "\u0325":
            out.append(ch)
            continue
        mapped = _CHAR_NORM.get(ch)
        if mapped is not None:
            out.append(mapped)
        elif ch.isascii() and ch.isupper():
            out.append(ch.lower())
        else:
            out.append(ch)
    return "".join(out)


def sanitize_ruthenian_ascii(s: str) -> str:
    """Ensure pure Ruthenian ASCII alphabet (no q/w/x, no doubled separators)."""
    out = []
    for c in s:
        if c in "' -":
            out.append(c)
        elif c.isascii() and c.isalpha():
            lc = c.lower()
            if lc == "q":
                out.append("k")
            elif lc == "w":
                out.append("v")
            elif lc == "x":
                out.append("ks")
            else:
                out.append(c)
    cleaned = []
    prev_sep = False
    for c in "".join(out):
        if c == "'":
            if not prev_sep and cleaned:
                cleaned.append(c)
                prev_sep = True
        else:
            cleaned.append(c)
            prev_sep = False
    return "".join(cleaned)


def is_valid_ruthenian_ascii(s: str) -> bool:
    """Check whether s uses only the pure Ruthenian ASCII alphabet."""
    if not s:
        return False
    for c in s:
        if c in "' -":
            continue
        if not (c.isascii() and c.isalpha()):
            return False
        if c.lower() in "qwx":
            return False
    return True


# ---------------------------------------------------------------------------
# Declarative sound-law engine
# ---------------------------------------------------------------------------

@dataclass(frozen=True)
class SoundLaw:
    name: str
    desc: str
    pattern: re.Pattern[str] | None
    repl: object  # str | callable(Match) -> str
    custom: object = None  # optional callable(str) -> str for rtl/iterative rules

    def apply(self, text: str) -> str:
        if self.custom is not None:
            return self.custom(text)
        assert self.pattern is not None
        return self.pattern.sub(self.repl, text)


def _alt(items: list[str]) -> str:
    # Longest first so multi-char sequences match before prefixes
    return "(?:" + "|".join(re.escape(x) for x in sorted(items, key=len, reverse=True)) + ")"


def _cc(items: list[str]) -> str:
    if all(len(x) == 1 for x in items):
        return "[" + "".join(re.escape(x) for x in items) + "]"
    return _alt(items)


def _rule(name: str, desc: str, pat: str, repl) -> SoundLaw:
    return SoundLaw(name=name, desc=desc, pattern=re.compile(pat), repl=repl)


# Phoneme classes
C = list("pbtdkgfvszcxmnlrjčšžŝćđŽľňřś")
C_NO_J = [x for x in C if x != "j"]
HUSH = list("čšžŝćđŽ")
C_NOT_HUSH = [x for x in C_NO_J if x not in HUSH]
HUSH_OR_J = HUSH + ["j"]
LABIAL = list("pbvm")
LIQUID = list("lr")
SOFT_SON = list("ľňřś")
V_FULL = list("aeiouyěǫęÄ")
V_FRONT = list("eiěę")
V_PLAIN = list("aeiouyÄ")
V_BACK = list("aou")
NON_V_SET = set(C)
SOFT_KEEP_BEFORE = list("kgbmnpstvzčšžc")
PALATALIZABLE_OR_HUSH = list("pbtdkgfvszxmnlrčšžŝćđŽ")

GO_PREFIX = [
    "do", "za", "na", "po", "pri", "pro", "vy", "u", "o", "pere", "vo", "so",
    "obo", "oto", "podo", "nado", "izo", "razo", "vozo", "nizo",
]
GO_FULL = {
    "per": "pere", "vъ": "vo", "vъn": "vo", "sъ": "so",
    "obъ": "obo", "otъ": "oto", "podъ": "podo", "nadъ": "nado", "izъ": "izo",
    "ob(o)": "obo", "niz(o)": "nizo", "vъz(o)": "vozo",
}
GO_SHORT = list(GO_FULL.keys())
SOFT_BASE = {"ľ": "l", "ň": "n", "ř": "r", "ś": "s"}
SON_J = {"n": "ň", "l": "ľ", "r": "ř"}
FRIC_J = {"s": "š", "z": "ž", "x": "š"}
RENDER_HUSH = {
    "č": "cz", "š": "sz", "ž": "zz", "ŝ": "szcz",
    "ć": "tcz", "đ": "dzz", "Ž": "zzdzz", "x": "h",
}

_WEAK_FOLLOWERS = {"ᵂ", "ᵽ", "ᵴ"}
_STRONG_OR_FULL = set("aeiouyěÄЪЬ")


def _apply_havlik(word: str) -> str:
    """Havlik's law (right-to-left iterative strong/weak jer resolution)."""
    chars = list(word)
    changed = True
    while changed:
        changed = False
        for i in range(len(chars) - 1, -1, -1):
            ch = chars[i]
            if ch not in ("ъ", "ь"):
                continue
            j = i + 1
            while j < len(chars) and chars[j] in NON_V_SET:
                j += 1
            nxt = chars[j] if j < len(chars) else ""
            if nxt in _WEAK_FOLLOWERS:
                chars[i] = "Ъ" if ch == "ъ" else "Ь"
                changed = True
            elif nxt == "" or nxt in _STRONG_OR_FULL:
                chars[i] = "ᵂ" if ch == "ъ" else "ᵽ"
                changed = True
    return "".join(chars)


def _build_psl_laws() -> tuple[SoundLaw, ...]:
    c = _cc(C)
    c_no_j = _cc(C_NO_J)
    c_not_hush = _cc(C_NOT_HUSH)
    hush = _cc(HUSH)
    hush_or_j = _cc(HUSH_OR_J)
    labial = _cc(LABIAL)
    liquid = _cc(LIQUID)
    soft_son = _cc(SOFT_SON)
    v_full = _cc(V_FULL)
    v_front = _cc(V_FRONT)
    v_plain = _cc(V_PLAIN)
    v_back = _cc(V_BACK)
    soft_keep = _cc(SOFT_KEEP_BEFORE)
    pal_or_hush = _cc(PALATALIZABLE_OR_HUSH)
    go_any = _alt(GO_PREFIX + GO_SHORT)
    go_short_alt = _alt(GO_SHORT)

    return (
        _rule("ch_to_x", "Normalize ch to x", r"ch", "x"),
        _rule("syllabic_r", "Syllabic r -> jer+r", "r\u0325", "ьr"),
        _rule("syllabic_l", "Syllabic l -> jer+l", "l\u0325", "ьl"),
        _rule("syllabic_n", "Syllabic n -> jer+n", "n\u0325", "ьn"),
        _rule("kv_front", "2nd palatalization *kv before front V", rf"kv(?={v_front})", "cv"),
        _rule("gv_front", "2nd palatalization *gv before front V", rf"gv(?={v_front})", "zv"),
        _rule("dz_to_z", "East Slavic *dz -> z", r"dz", "z"),
        _rule("go_stem_id", "Go-stem id- survives prefixation (*jIti/*iti -> idti)",
              rf"^({go_any}*)(?:jьti|iti)$", r"\1idti"),
        _rule("go_prefix", "Normalize short prefix before idti",
              rf"({go_short_alt})(?=idti$)", lambda m: GO_FULL[m.group(1)]),
        _rule("cluster_stj", "Cluster *stj/*skj/*st'/*shch -> szcz", r"stj|skj|sť|šč", "ŝ"),
        _rule("cluster_zdj", "Cluster *zdj/*zgj/*zd'/*zhdzh -> zzdzz", r"zdj|zgj|zď|ždž", "Ž"),
        _rule("velar_infinitive", "Velar infinitive *-kti/*-gti/*-t'i -> -czj", r"(?:kti|gti|ťi)$", "čᵴ"),
        _rule("final_kt_tj_jer", "Final *-ktI/*-t'I/*-tjI -> -czj", r"(?:kt|ť|tj)(?=ь$)", "č"),
        _rule("additive_tj", "Additive reflex *tj/*t' -> tcz (root visibility)", r"tj|ť", "ć"),
        _rule("additive_dj", "Additive reflex *dj/*d' -> dzz (root visibility)", r"dj|ď", "đ"),
        _rule("kt_front", "Cluster *kt before front V -> tcz", rf"kt(?={v_front})", "ć"),
        _rule("labial_j", "Epenthetic l after labial + j", rf"({labial})j", r"\1ľ"),
        _rule("sonorant_j", "Sonorant palatalization before j", r"([nlr])j", lambda m: SON_J[m.group(1)]),
        _rule("fricative_j", "Fricative jotation *sj/*zj/*xj", r"([szx])j", lambda m: FRIC_J[m.group(1)]),
        _rule("init_ji_to_i", "Word-initial *jI -> i before C", rf"^jь(?={c})", "i"),
        _rule("init_je_to_o", "East Slavic initial *je-/*e- -> o-",
              rf"^(?:je|e)(?={c_not_hush}{v_front})", "o"),
        _rule("init_or_metathesis", "Word-initial *orC -> roC", rf"^or(?={c})", "ro"),
        _rule("init_ol_metathesis", "Word-initial *olC -> loC", rf"^ol(?={c})", "lo"),
        _rule("pleophony_tort", "East Slavic pleophony *TorT/*TolT -> ToroT/ToloT",
              rf"(?<={c})o({liquid})(?={c})", r"o\1o"),
        _rule("pleophony_telt_hush", "East Slavic pleophony after hushing *CelT -> CeloT",
              rf"(?<={hush})el(?={c})", "elo"),
        _rule("pleophony_telt", "East Slavic pleophony *TelT -> ToloT",
              rf"(?<={c_not_hush})el(?={c})", "olo"),
        _rule("pleophony_tert", "East Slavic pleophony *TerT -> TereT",
              rf"(?<={c})er(?={c})", "ere"),
        _rule("liquid_jer_v", "Liquid jer before v+V", rf"ľьv(?={v_full})", "ľev"),
        _rule("tautosyllabic_hush_il", "Tautosyllabic *Il after hushing -> el",
              rf"(?<={hush})ьl(?={c})", "el"),
        _rule("tautosyllabic_ul", "Tautosyllabic *Ul/*Il -> ol",
              rf"(?<={c})(?:ъl|ьl)(?={c})", "ol"),
        _rule("tautosyllabic_ur", "Tautosyllabic *Ur -> or", rf"(?<={c})ъr(?={c})", "or"),
        _rule("tautosyllabic_ir", "Tautosyllabic *Ir -> er", rf"(?<={c})ьr(?={c})", "er"),
        _rule("dl_tl_to_l", "East Slavic cluster simplification *dl/*tl -> l", r"dl|tl", "l"),
        _rule("nasal_o", "Denasalization *oN -> u", r"ǫ", "u"),
        _rule("nasal_e_after_hush", "Denasalization *eN after hushing/j -> a",
              rf"(?<={hush_or_j})ę", "a"),
        _rule("nasal_e_after_soft", "Denasalization *eN after soft sonorant -> a",
              rf"(?<={soft_son})ę", "a"),
        _rule("nasal_e", "Denasalization *eN -> ja", r"ę", "Ä"),
        _rule("yat_after_hush", "Yat after hushing -> a", rf"(?<={hush})ě", "a"),
        _rule("tense_jer_back", "Tense hard jer before j+jer -> y", r"ъ(?=j[ъь])", "y"),
        _rule("tense_jer_front", "Tense soft jer before j+jer -> i", r"ь(?=j[ъь])", "i"),
        SoundLaw("havlik", "Havlik's law (right-to-left strong/weak jer alternation)",
                 None, None, custom=_apply_havlik),
        _rule("strong_hard_jer", "Strong hard jer -> o", r"Ъ", "o"),
        _rule("strong_soft_jer", "Strong soft jer -> e", r"Ь", "e"),
        _rule("weak_hard_jer_before_j", "Weak hard jer before j -> separator '",
              rf"(?<={c_no_j})ᵂ(?=j)", "'"),
        _rule("weak_hard_jer", "Weak hard jer drops", r"ᵂ", ""),
        _rule("infinitive_eti", "Infinitive *-Eti -> -etj (preserves Class 5)", r"ěti$", "etᵽ"),
        _rule("infinitive_ti", "Vocalic infinitive *-Vti -> -Vtj", rf"(?<={v_full})ti$", "tᵽ"),
        _rule("prothetic_j_yat", "Prothetic j before initial yat (*Esti -> jisti)", r"^ě", "jě"),
        _rule("yat_to_i", "Ukrainian yat reflex *E -> i (preserves Loc vs Voc)", r"ě", "i"),
        _rule("s_voicing_zdorov", "Voicing in *sUdorvU -> zdorov", r"^s(?=dorov)", "z"),
        _rule("weak_soft_jer_before_j", "Weak soft jer before j -> j", rf"(?<={c_no_j})ᵽ(?=j)", "j"),
        _rule("weak_soft_jer_after_v", "Weak soft jer after vowel drops", rf"(?<={v_plain})ᵽ", ""),
        _rule("weak_soft_jer_after_c_j", "Weak soft jer after c/j drops", r"(?<=[cj])ᵽ", ""),
        _rule("weak_soft_jer_final", "Word-final soft jer -> j", rf"(?<={pal_or_hush})ᵽ$", "j"),
        _rule("weak_soft_jer_after_hush_medial", "Medial weak soft jer after hushing drops",
              rf"(?<={hush})ᵽ", ""),
        _rule("weak_soft_jer_medial_l", "Medial soft l before consonant keeps j",
              rf"(?<=[lľ])ᵽ(?={soft_keep})", "j"),
        _rule("weak_soft_jer_medial_drop", "Remaining medial weak soft jer drops", r"ᵽ", ""),
        _rule("soft_son_before_front", "Soft sonorant before front vowel",
              rf"({soft_son})(?=[eiÄ])", lambda m: SOFT_BASE[m.group(1)]),
        _rule("soft_son_before_back", "Soft sonorant before back vowel -> CjV",
              rf"({soft_son})({v_back})", lambda m: SOFT_BASE[m.group(1)] + "j" + m.group(2)),
        _rule("soft_son_before_y", "Soft sonorant + y -> Ci",
              rf"({soft_son})y", lambda m: SOFT_BASE[m.group(1)] + "i"),
        _rule("soft_son_final", "Word-final soft sonorant -> Cj",
              rf"({soft_son})$", lambda m: SOFT_BASE[m.group(1)] + "j"),
        _rule("soft_son_before_j", "Soft sonorant before j",
              rf"({soft_son})(?=j)", lambda m: SOFT_BASE[m.group(1)]),
        _rule("soft_son_before_c", "Soft sonorant before C",
              rf"({soft_son})(?={c})", lambda m: SOFT_BASE[m.group(1)]),
        _rule("render_je", "Render palatalizing e as je (except after hushing/j)",
              rf"(?<!{hush_or_j})e", "je"),
        _rule("render_ja", "Render nasal reflex as ja", r"Ä", "ja"),
        _rule("render_hush_and_x", "Render hushing/velar phonemes in Ruthenian ASCII",
              r"[čšžŝćđŽx]", lambda m: RENDER_HUSH[m.group(0)]),
        _rule("render_inf_soft_j", "Render velar infinitive soft sign", r"ᵴ", "j"),
        _rule("clean_hush_jv", "Drop glide j after hushing before vowel (section 3.8)",
              r"(?<=szcz)j(?=[aeiouy])|(?<=cz)j(?=[aeiouy])|(?<=sz)j(?=[aeiouy])|(?<=zz)j(?=[aeiouy])", ""),
        _rule("clean_c_j_final", "Drop final j after c", r"(?<=c)j$", ""),
        _rule("clean_jjj", "Collapse jjj -> jj", r"jjj", "jj"),
        _rule("clean_jj_end", "Collapse final jj -> j", r"jj$", "j"),
        _rule("clean_jj_before_c", "Collapse jj before consonant -> j",
              r"jj(?=[pbtdkgfvszchmnlr])", "j"),
        _rule("clean_jj_after_v", "Collapse jj after vowel -> j", r"(?<=[aeiouy])jj", "j"),
    )


PSL_LAWS: tuple[SoundLaw, ...] = _build_psl_laws()

# Minimal grounded lexical rulings (section 2.6)
PSL_OVERRIDES: dict[str, tuple[str, str]] = {
    "světja": ("svjetcza", "Established section 2.6/2.6a citation form (je vs mechanical svitcza)"),
    "svěťa": ("svjetcza", "Established section 2.6/2.6a citation form (je vs mechanical svitcza)"),
    "pьsati": ("pisatj'", "Class 6 verb (present pisz-, East Slavic root vowel i vs mechanical psatj)"),
}


@dataclass(frozen=True)
class DerivationStep:
    rule: str
    before: str
    after: str


@dataclass(frozen=True)
class DerivationResult:
    source: str
    normalized: str
    output: str
    steps: tuple[DerivationStep, ...]
    override_reason: str | None = None

    def trace_ascii(self) -> list[dict[str, str]]:
        return [
            {"rule": st.rule, "before": render_ascii_stage(st.before), "after": render_ascii_stage(st.after)}
            for st in self.steps
        ]


def derive_psl(proto: str, apply_overrides: bool = True) -> DerivationResult:
    """Derive a pure-ASCII Ruthenian form from a Proto-Slavic etymon with full trace."""
    norm = normalize_psl(proto)
    cur = norm
    steps: list[DerivationStep] = []
    for law in PSL_LAWS:
        nxt = law.apply(cur)
        if nxt != cur:
            steps.append(DerivationStep(law.name, cur, nxt))
            cur = nxt
    out = sanitize_ruthenian_ascii(cur)
    reason = None
    if apply_overrides and norm in PSL_OVERRIDES:
        ov_word, reason = PSL_OVERRIDES[norm]
        if out != ov_word:
            steps.append(DerivationStep("override", out, ov_word))
        out = ov_word
    return DerivationResult(proto, norm, out, tuple(steps), reason)


# ---------------------------------------------------------------------------
# Old Church Slavonic learned doublets (section 2.6a)
# ---------------------------------------------------------------------------

_C_LAT = "[pbtdkgfvszchmnlrj]"
OCS_DOUBLET_LAWS: tuple[SoundLaw, ...] = (
    _rule("telt_molok", "OCS metathesis molok -> mljek", r"molok", "mljek"),
    _rule("telt_polon", "OCS metathesis polon -> pljen", r"polon", "pljen"),
    _rule("telt_volok", "OCS metathesis volok -> vljek", r"volok", "vljek"),
    _rule("telt_szolom", "OCS metathesis szolom -> szlem", r"szolom", "szlem"),
    _rule("pleophony_oro", "OCS metathesis CoroC -> CraC", rf"(?<={_C_LAT})oro(?={_C_LAT})", "ra"),
    _rule("pleophony_olo", "OCS metathesis ColoC -> ClaC", rf"(?<={_C_LAT})olo(?={_C_LAT})", "la"),
    _rule("pleophony_jerje", "OCS metathesis CjerjeC -> CrjeC", rf"(?<={_C_LAT})jerje(?={_C_LAT})", "rje"),
    _rule("pleophony_hush_ere", "OCS metathesis HUSH+ere+C -> HUSH+rje+C",
          rf"(?<=szcz)ere(?={_C_LAT})|(?<=cz)ere(?={_C_LAT})|(?<=sz)ere(?={_C_LAT})|(?<=zz)ere(?={_C_LAT})", "rje"),
    _rule("tcz_to_szcz", "OCS reflex *tj: tcz -> szcz", r"tcz", "szcz"),
    _rule("dzz_to_zzd", "OCS reflex *dj: dzz -> zzd", r"dzz", "zzd"),
    _rule("zzanin_to_zzdanin", "OCS gra-zzdanin", r"(?<=gra)zzanin", "zzdanin"),
    _rule("init_odin_exact", "OCS odin -> jedinyj", r"^odin$", "jedinyj"),
    _rule("init_odin_stem", "OCS odin- -> jedin-", r"^odin", "jedin"),
    _rule("init_oljen", "OCS oljen -> jeljen", r"^oljen", "jeljen"),
    _rule("init_ozjer", "OCS ozjer -> jezjer", r"^ozjer", "jezjer"),
    _rule("init_osjen", "OCS osjen -> jesjen", r"^osjen", "jesjen"),
    _rule("init_osjet", "OCS osjet -> jesjet", r"^osjet", "jesjet"),
    _rule("clean_hush_jv", "Drop j after hushing before vowel",
          r"(?<=szcz)j(?=[aeiouy])|(?<=cz)j(?=[aeiouy])|(?<=sz)j(?=[aeiouy])|(?<=zz)j(?=[aeiouy])", ""),
)


def generate_ocs_doublet(qru: str) -> tuple[str, list[dict[str, str]]] | None:
    """Derive an OCS learned doublet (section 2.6a) if eligible."""
    base = qru.strip().rstrip("'").lower()
    if not base or " " in base or "-" in base:
        return None
    cur = base
    steps = []
    for law in OCS_DOUBLET_LAWS:
        nxt = law.apply(cur)
        if nxt != cur:
            steps.append({"rule": law.name, "before": cur, "after": nxt})
            cur = nxt
    learned = sanitize_ruthenian_ascii(cur)
    if steps and learned != base:
        return learned, steps
    return None
