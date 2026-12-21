#!/usr/bin/env python3
"""RUTHENIAN generator: Proto-Slavic (Wiktextract) -> pure-ASCII East Slavic.

Whole language = SOUND LAWS (ordered rewrite rules, applied to every PSl string,
including the present-tense forms the dump attests) + ONE ending table per
declension/conjugation + a hard/soft vowel switch.  Stems are invariant: the
inflection never alters the stem, it only appends.  Deterministic, stdlib only.
"""
import sys, json, re, unicodedata

# ---------------------------------------------------------------- sound laws
C = "bcdfghklmnprstvzxčšžťďśźjľňŕ"          # PSl consonant letters
V = "aeiouyěęǫъь"
LAWS = []                                   # (name, function) -- the trace

def law(name):
    def deco(f):
        LAWS.append((name, f)); return f
    return deco

@law("strip prosody (accent marks carry no segmental contrast in ASCII)")
def strip(w):
    w = unicodedata.normalize("NFD", w.strip("*-").lower())
    w = "".join(ch for ch in w if not unicodedata.combining(ch) or ch in "\u030c\u0328")
    return unicodedata.normalize("NFC", w)

@law("East Slavic prothesis: initial ě > jě (ěsti > jěsti)")
def prothesis(w):
    return re.sub("^ě", "jě", w)

@law("jь before consonant > i (jьmę > imja, jьdetь > idet)")
def jer_i(w):
    return re.sub("jь(?=[%s])" % C, "i", w)

@law("pleophony: CorC>CoroC, ColC>ColoC, CerC>CereC, CelC>ColoC")
def pleophony(w):
    w = re.sub(r"(?<=[%s])or(?=[%s])" % (C, C), "oro", w)
    w = re.sub(r"(?<=[%s])ol(?=[%s])" % (C, C), "olo", w)
    w = re.sub(r"(?<=[%s])er(?=[%s])" % (C, C), "ere", w)
    w = re.sub(r"(?<=[%s])el(?=[%s])" % (C, C), "olo", w)
    return w

@law("yer + liquid between consonants vocalizes (tъrgъ > torg, vьrxъ > verx)")
def liquid_yer(w):
    w = re.sub(r"(?<=[%s])ъ(?=[rl][%s])" % (C, C), "o", w)
    return re.sub(r"(?<=[%s])ь(?=[rl][%s])" % (C, C), "e", w)

@law("Havlik's law: count yers from the right; weak lost, strong ъ>o ь>e")
def havlik(w):
    out, nextweak = [], False
    for i in range(len(w) - 1, -1, -1):
        ch = w[i]
        if ch in "ъь":
            weak = not nextweak
            if weak:
                prev = w[i - 1] if i else ""
                final = i == len(w) - 1
                # a weak front yer leaves palatality on a plain consonant word-finally
                out.append("'" if ch == "ь" and final and prev and prev in "lnrtdszmpbvkgx" else "")
            else:
                out.append("o" if ch == "ъ" else "e")
            nextweak = weak
        else:
            if ch in V: nextweak = False
            out.append(ch)
    return "".join(reversed(out))

@law("ť>cz, ď>zz (East Slavic reflex of *tj, *dj); šč stays szcz")
def tj(w):
    return w.replace("ť", "cz").replace("ď", "zz")

@law("ASCII spelling: č cz, š sz, ž zz, x h, ě je, ę ja, ǫ u, ľ lj, ň nj, ŕ rj")
def ascii_(w):
    for a, b in (("č", "cz"), ("š", "sz"), ("ž", "zz"), ("x", "h"), ("ě", "je"),
                 ("ę", "ja"), ("ǫ", "u"), ("ľ", "lj"), ("ň", "nj"), ("ŕ", "rj"),
                 ("ś", "s"), ("ź", "z"), ("'", "j")):
        w = w.replace(a, b)
    return w

@law("contraction: j+je > ji (jěsti > jisti), jj > j")
def contract(w):
    w = re.sub("^jje", "ji", w)
    w = re.sub("jje", "ji", w)
    return re.sub("jj+", "j", w)

@law("softness mark after hushing/c is redundant (otьcь > otec, not otecj)")
def redundant(w):
    return re.sub(r"(cz|sz|zz|c|j)j$", r"\1", w)

def sound(w, trace=None):
    for name, f in LAWS:
        n = f(w)
        if trace is not None and n != w: trace.append("%s -> %s  [%s]" % (w, n, name))
        w = n
    return re.sub("[^a-z]", "", w)

def infinitive(psl, trace):
    """Infinitive: the verb of going restores present stem id- (idti, priidti,
    poidti, naidti); -ti after a vowel is reduced to -tj, after a consonant kept
    (nesti, jisti); -kti/-gti > -czj."""
    raw = strip(psl)
    if raw.endswith("jьti"):
        stem = sound(raw[:-4], trace) if raw[:-4] else ""
        r = stem + "idti"; trace.append("jьti -> idti [suppletive stem id- of the verb of going]")
        return r
    w = sound(psl, trace)
    if re.search("(k|g)ti$", w): return re.sub("(k|g)ti$", "czj", w)
    if re.search("[aeiouy]ti$", w): return w[:-2] + "tj"
    return w

# ---------------------------------------------------------------- inflection
CASES = ["Nominative", "Vocative", "Accusative", "Genitive", "Ablative", "Dative", "Instrumental", "Locative"]
NUMS = ["Singular", "Dual", "Plural"]
# one row per case, columns Sg/Du/Pl; endings are written HARD, softened by soft()
NOUN = {
 "o": ["|a|y", "je|a|y", "|a|y", "ogo|u|ov", "a|oma|om", "u|oma|om", "om|oma|ami", "i|u|ah"],
 "on": ["o|a|a", "o|a|a", "o|a|a", "ogo|u|ov", "a|oma|om", "u|oma|om", "om|oma|ami", "i|u|ah"],
 "a": ["a|y|y", "o|y|y", "u|y|y", "y|u|ov", "y|ama|am", "i|ama|am", "oj|ama|ami", "i|u|ah"],
 "i": ["|i|i", "i|i|i", "|i|i", "i|u|ov", "i|ama|am", "i|ama|am", "ju|ama|ami", "i|u|ah"],
}
SOFT_END = ("j", "cz", "sz", "zz", "c", "szcz")

def soft(stem, end):
    if stem.endswith(SOFT_END):
        if end.startswith("y"): end = "i" + end[1:]
        elif end.startswith("o") and end not in ("o",): end = "e" + end[1:]
        elif end == "o": end = "e"
        if end.startswith("je"): end = "u"          # soft vocative (konju)
    if stem.endswith("j") and end.startswith("j"): end = end[1:]
    return stem + end

def decline(lemma, gender, psl_cat):
    """Classify by the *Ruthenian* lemma shape alone (so unseen stems work);
    PSl metadata only supplies gender and the n-stem flag."""
    # n-stem detected from shape: neuter -ja (< -ę), masculine -y (< -y)
    nstem = (gender == "n" and lemma.endswith("ja")) or (gender == "m" and lemma.endswith("y"))
    if lemma.endswith(("a", "ja")) and not (gender == "n" and nstem):
        cls, stem = "a", lemma[:-1]
    elif gender == "n" and nstem and lemma.endswith("ja"):
        cls, stem = "on", lemma[:-2] + "en"                    # imja : imeni
    elif lemma.endswith(("o", "e")):
        cls, stem = "on", lemma[:-1]
    elif gender == "f":
        cls, stem = "i", lemma
    else:
        cls, stem = "o", lemma
    if nstem and gender == "m" and lemma.endswith("y"):        # kamy > kamen
        lemma = stem = lemma[:-1] + "en"
    f = {}
    for ci, c in enumerate(CASES):
        for ni, end in enumerate(NOUN[cls][ci].split("|")):
            key = "%s.%s" % (c, NUMS[ni])
            if cls == "on" and key in ("Nominative.Singular", "Vocative.Singular", "Accusative.Singular"):
                f[key] = lemma; continue
            if cls == "i" and end == "" : f[key] = lemma; continue
            f[key] = soft(stem, end)
    return cls, f

PERS = [("First", "Singular"), ("Second", "Singular"), ("Third", "Singular"),
        ("First", "Dual"), ("Second", "Dual"), ("Third", "Dual"),
        ("First", "Plural"), ("Second", "Plural"), ("Third", "Plural")]
CONJ = {"e": "u esz et evje eta etje emy etje ut".split(),
        "i": "u isz it ivje ita itje imy itje at".split()}
ATHEMATIC = "m si st vje sta stje my stje djat".split()

def conjugate(inf, pres3):
    """pres3 = Ruthenian 3sg present derived by the same sound laws from the
    attested PSl 3sg (nesetь > neset); missing -> predicted from infinitive."""
    forms, cls = {}, None
    if pres3 and pres3.endswith("t"):
        th = pres3[:-1]
        if th.endswith("e"): cls, stem = "e", th[:-1]
        elif th.endswith("i"): cls, stem = "i", th[:-1]
        elif th.endswith("s"): cls, stem = "ath", th[:-1]       # dastь > da-, jěstь > ji-
    if cls is None:                                             # prediction from shape
        base = re.sub("(tj|ti|czj)$", "", inf)
        if base.endswith("ova"): cls, stem = "e", base[:-3] + "uj"
        elif base.endswith("nu"): cls, stem = "e", base[:-1]
        elif base.endswith(("i", "je")): cls, stem = "i", re.sub("(i|je)$", "", base)
        elif base.endswith(("cza", "sza", "zza")): cls, stem = "i", base[:-1]
        elif base.endswith("a"): cls, stem = "e", base + "j"
        elif re.fullmatch("[^aeiouy]*[iyu]", base): cls, stem = "e", base + "j"
        else: cls, stem = "e", base
    if inf == "bytj":                                           # copula: PSl jesmь
        tab = "jesm jesi jest jesvje jesta jestje jesmy jestje sut".split()
        return "athematic", {"%s.%s" % pn: t for pn, t in zip(PERS, tab)}, "jes"
    if cls == "ath":
        tab = [stem + e for e in ATHEMATIC]
    else:
        tab = []
        for e in CONJ[cls]:
            if cls == "i" and e in ("u", "at") and not stem.endswith(SOFT_END): e = "j" + e
            if stem.endswith("j") and e.startswith("j"): e = e[1:]
            tab.append(stem + e)
    for pn, t in zip(PERS, tab): forms["%s.%s" % pn] = t
    return {"e": "e-conjugation", "i": "i-conjugation", "ath": "athematic"}[cls], forms, stem

def verb_extra(inf, stem, cls):
    base = re.sub("(tj|ti|czj)$", "", inf)
    if base.endswith(("d", "t")): base = base[:-1]             # vedl > vel? keep: idti > sz(e)l suppletive below
    x = {}
    if inf.endswith("idti"): lp = inf[:-4] + "szel"; lps = inf[:-4] + "szl"
    else: lp = lps = base + "l"
    x["Past.Masculine.Singular"] = lp
    for g, e in (("Feminine", "a"), ("Neuter", "o")): x["Past.%s.Singular" % g] = lps + e
    x["Past.Plural"] = lps + "i"
    imp = stem + ("i" if cls != "e" or not re.search("[aeiouy]j$", stem) else "")
    if re.search("[aeiouy]j$", stem): imp = stem
    x["Imperative.Second.Singular"] = imp
    x["Imperative.Second.Plural"] = imp + ("tje" if imp.endswith("j") else "tje")
    x["Future.First.Singular"] = "budu " + inf
    x["Conditional.Masculine.Singular"] = lp + " by"
    return x

ADJ = {"Nominative.Singular.Masculine": "yj", "Nominative.Singular.Feminine": "aja",
       "Nominative.Singular.Neuter": "oje", "Genitive.Singular.Masculine": "ogo",
       "Genitive.Singular.Feminine": "oj", "Dative.Singular.Masculine": "omu",
       "Accusative.Singular.Feminine": "uju", "Instrumental.Singular.Masculine": "ym",
       "Locative.Singular.Masculine": "om", "Nominative.Plural": "yje",
       "Genitive.Plural": "yh", "Dative.Plural": "ym", "Instrumental.Plural": "ymi"}

def adjective(short):
    stem = short
    f = {k: soft(stem, e) for k, e in ADJ.items()}
    f["Short.Masculine"] = short
    f["Comparative"] = soft(stem, "jejsz") + "yj" if not stem.endswith(SOFT_END) else stem + "ejszij"
    f["Superlative"] = "naj" + f["Comparative"]
    f["Adverb"] = soft(stem, "o")
    f["Abstract.Noun"] = soft(stem, "ostj")
    return soft(stem, "yj"), f

# ---------------------------------------------------------------- driver
def gloss(d):
    for s in d.get("senses", []):
        if s.get("glosses"): return s["glosses"][0]
    return ""

def gender(d):
    for t in d.get("head_templates", []):
        g = t.get("args", {}).get("1", "") or t.get("args", {}).get("g", "")
        if g[:1] in "mfn" and g: return g[:1]
    cats = " ".join(d.get("categories", []))
    for g, w in (("f", "feminine"), ("n", "neuter"), ("m", "masculine")):
        if w + " " in cats: return g
    return "m"

def attested(d, *tags):
    for f in d.get("forms", []):
        t = f.get("tags", [])
        if all(x in t for x in tags) and "participle" not in t and f["form"] not in ("-", "?"):
            return f["form"]
    return None

def entry(d):
    src, pos = d.get("word", ""), d.get("pos", "")
    tr = []
    cats = " ".join(d.get("categories", []))
    e = {"source": src, "pos": pos, "gloss": gloss(d)}
    if pos == "verb":
        lemma = infinitive(src, tr)
        p3 = attested(d, "present", "singular", "third-person")
        r3 = None
        if p3:
            r3 = sound(re.sub("ь$", "", strip(p3)))
            tr.append("present 3sg evidence %s -> %s" % (p3, r3))
        cls, forms, stem = conjugate(lemma, r3)
        forms["Infinitive"] = lemma
        forms.update(verb_extra(lemma, stem, cls))
        vb = re.sub("(tj|ti|czj)$", "", lemma)
        forms["Verbal.Noun"] = vb + ("nje" if vb[-1:] in "aeiouy" else "enje")   # nesenьje > nesenje
        forms["Agent.Noun"] = re.sub("(tj|ti|czj)$", "", lemma) + "telj"
        e.update(lemma=lemma, paradigm=cls, forms=forms)
    elif pos in ("noun", "name"):
        lemma = sound(src, tr)
        g = gender(d)
        cls, forms = decline(lemma, g, cats)
        lemma = forms["Nominative.Singular"]
        forms["Diminutive"] = soft(re.sub("[aoe]$", "", lemma), {"m": "ok", "f": "ka", "n": "ko"}[g])
        e.update(lemma=lemma, gender=g, paradigm=cls + "-declension", forms=forms)
    elif pos == "adj" or (pos in ("det", "pron") and re.search("[^j]ъ$", strip(src)) and strip(src).startswith(("jak", "kak", "tak", "kotor", "inak", "ves"))):
        pos = e["pos"]
        short = sound(re.sub("(ъ|ь|jь)$", "", strip(src)) if not strip(src).endswith("jь") else strip(src)[:-2], tr)
        lemma, forms = adjective(short)
        e.update(lemma=lemma, paradigm="pronominal adjective", forms=forms)
    else:
        lemma = sound(src, tr)
        e.update(lemma=lemma, paradigm="invariable", forms={"Base": lemma})
    if not e["lemma"]:                      # affixes: yers kept as o/e so the morpheme stays visible
        e["lemma"] = re.sub("[^a-z]", "", ascii_(strip(src).replace("ъ", "o").replace("ь", "e"))) or "-"
        e["forms"] = {"Base": e["lemma"]}
    e["trace"] = tr
    return e

def load(path):
    out = []
    with open(path, encoding="utf-8") as fh:
        for line in fh:
            line = line.strip()
            if line:
                try: out.append(json.loads(line))
                except ValueError: pass
    return out

def grammar():
    return {"orthography": "ASCII; cz sz zz = hushing, h = velar fricative, j after consonant = softness",
            "sound_laws": [n for n, _ in LAWS],
            "noun_declensions": {k: dict(zip(CASES, v)) for k, v in NOUN.items()},
            "soft_switch": "after j/cz/sz/zz/c: y>i, o>e, hard vocative -je > -u",
            "conjugations": {**CONJ, "athematic": ATHEMATIC},
            "adjective": ADJ,
            "invariants": ["stems never alternate", "homonymous sources stay separate entries",
                           "every cell = stem + ending"],
            "derivation": {"-nje": "verbal noun", "-telj": "agent", "-ok/-ka/-ko": "diminutive",
                           "-ostj": "abstract", "-jejsz-": "comparative", "naj-": "superlative"},
            "syntax": "SVO default, free order by case; adjective precedes noun; ne before verb; li = yes/no question clitic"}

def find(entries, pos, *words):
    for w in words:
        for e in entries:
            if e["pos"] == pos and re.search(r"\b%s\b" % w, e["gloss"]) and e["lemma"]:
                return e
    return None

def text(entries):
    N = lambda *w: find(entries, "noun", *w)
    Vb = lambda *w: find(entries, "verb", *w)
    A = lambda *w: find(entries, "adj", *w)
    man, house, water, word = N("man", "person"), N("house", "home"), N("water"), N("word")
    see, carry, give = Vb("see"), Vb("carry"), Vb("give")
    good, new = A("good"), A("new")
    s = []
    try:
        s.append("%s %s %s %s." % (man["forms"]["Nominative.Singular"], carry["forms"]["Third.Singular"],
                                   water["forms"]["Accusative.Singular"], house["forms"]["Dative.Singular"]))
        s.append("%s %s %s." % (good["forms"]["Nominative.Singular.Masculine"], man["forms"]["Nominative.Singular"],
                               see["forms"]["Third.Singular"] + " " + word["forms"]["Accusative.Plural"]))
        s.append("My %s %s %s." % (give["forms"]["First.Plural"], man["forms"]["Dative.Plural"], word["forms"]["Accusative.Singular"]))
        s.append("Ty ne %s li %s %s?" % (see["forms"]["Second.Singular"], new["forms"]["Nominative.Singular.Neuter"] if new else "", word["forms"]["Accusative.Singular"]))
    except (TypeError, KeyError):
        pass
    return " ".join(x[0].upper() + x[1:] for x in s)

# ------------- a programming language in Ruthenian: words are real lemmas/forms
PROGRAM = """\
nehaj n budje 10
nehaj a budje 0
nehaj b budje 1
poki n bolsze 0 rob
  piszi a
  nehaj c budje a pljus b
  nehaj a budje b
  nehaj b budje c
  nehaj n budje n minus 1
konjec
"""
def run(src, out):
    env, lines, pc, stack = {}, [l.split() for l in src.splitlines() if l.strip()], 0, []
    val = lambda t: env[t] if t in env else int(t)
    def ex(t):
        if len(t) == 1: return val(t[0])
        a, op, b = val(t[0]), t[1], val(t[2])
        return {"pljus": a + b, "minus": a - b, "krat": a * b, "bolsze": a > b, "menjsze": a < b, "rovno": a == b}[op]
    while pc < len(lines):
        t = lines[pc]
        if t[0] == "nehaj": env[t[1]] = ex(t[3:])
        elif t[0] == "piszi": out.append(str(ex(t[1:])))
        elif t[0] == "poki":
            if ex(t[1:-1]): stack.append(pc)
            else:
                depth = 1
                while depth:
                    pc += 1; depth += {"poki": 1, "konjec": -1}.get(lines[pc][0], 0)
        elif t[0] == "konjec":
            pc = stack.pop(); continue
        pc += 1
    return out

def main():
    if len(sys.argv) < 2:
        print("usage: main.py ProtoSlavic.jsonl [--play]", file=sys.stderr); sys.exit(2)
    data = load(sys.argv[1])
    entries = [entry(d) for d in data if d.get("word")]
    if "--play" in sys.argv: return play(entries)
    print(json.dumps({"entries": entries, "grammar": grammar(), "text": text(entries),
                      "program": {"source": PROGRAM, "output": run(PROGRAM, []),
                                  "keywords": {"nehaj": "let (imperative of nehati)", "budje": "be (=)",
                                               "poki": "while", "rob": "do (imperative of robiti)",
                                               "piszi": "write (imperative of pisati)", "konjec": "end"}}},
                     ensure_ascii=True))

def play(entries):
    idx = {}
    for e in entries:
        for k in {e["lemma"], strip(e["source"])}: idx.setdefault(k, []).append(e)
    print("RUTHENIAN exhibit. Type a word (Ruthenian or Proto-Slavic), 'en <english>', "
          "'psl <*form>' to derive an unseen word, 'prog' to run the program, 'text', 'quit'.")
    while True:
        try: line = input("> ").strip()
        except EOFError: print(); break
        if not line: continue
        if line in ("quit", "konjec"): break
        if line == "prog": print("\n".join(run(PROGRAM, []))); continue
        if line == "text": print(text(entries)); continue
        if line.startswith("en "):
            q = line[3:]
            hits = [e for e in entries if re.search(r"\b%s\b" % re.escape(q), e["gloss"])][:8]
            for e in hits: print("  %-14s %-5s %s" % (e["lemma"], e["pos"], e["gloss"][:60]))
            if not hits: print("  ne najdeno")
            continue
        if line.startswith("psl "):
            w = line[4:].strip()
            pos = "verb" if strip(w).endswith("ti") else ("adj" if strip(w).endswith("jь") else "noun")
            hits = [entry({"word": w, "pos": pos, "senses": [{"glosses": ["(unseen)"]}]})]
        else:
            hits = idx.get(line) or idx.get(strip(line))
        if not hits: print("  ne najdeno (try 'psl %s')" % line); continue
        for e in hits:
            print("  %s (%s, %s) <- *%s  '%s'" % (e["lemma"], e["pos"], e["paradigm"], e["source"], e["gloss"][:50]))
            for t in e["trace"]: print("     " + t)
            for k, v in e["forms"].items(): print("     %-34s %s" % (k, v))

if __name__ == "__main__":
    main()
