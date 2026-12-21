#!/usr/bin/env python3
"""RUTHENIAN: The Missing East Slavic Language — Executable Generator.

Usage:
  python3 demo/main.py PATH/TO/ProtoSlavic.jsonl
  python3 demo/main.py PATH/TO/ProtoSlavic.jsonl --play

Pure Python 3 stdlib, zero network, deterministic, standalone (only demo/ + DUMP).
"""

from __future__ import annotations

import json
import sys
from collections import Counter, defaultdict
from pathlib import Path

# Allow running as `python3 demo/main.py` from repo root or inside demo/
_DEMO_DIR = str(Path(__file__).resolve().parent)
if _DEMO_DIR not in sys.path:
    sys.path.insert(0, _DEMO_DIR)

import morphology as mo
import phonology as ph
import ruthenian_lang as rlang
import syntax_text as stx

# ---------------------------------------------------------------------------
# Evidence-driven discovery from Wiktextract ProtoSlavic.jsonl
# ---------------------------------------------------------------------------

_ADJECTIVAL_DETS = frozenset(("jakъ", "kakъ", "takъ", "kotorъ", "koterъ", "jьnъ"))
_POSSESSIVE_DETS = frozenset(("mojь", "tvojь", "svojь", "našь", "vašь", "čьjь"))
_NUM_WORDS = {
    "edinъ": 1, "dъva": 2, "trьje": 3, "četyre": 4, "pętь": 5,
    "šestь": 6, "sedmь": 7, "osmь": 8, "devętь": 9, "desętь": 10,
}


def _extract_noun_hints(rec: dict) -> dict[str, bool]:
    masc = fem = neut = anim = inan = False
    for f in rec.get("forms") or ():
        tags = f.get("tags") or ()
        if "canonical" in tags:
            if "masculine" in tags:
                masc = True
            if "feminine" in tags:
                fem = True
            if "neuter" in tags:
                neut = True
            if any(t in tags for t in ("animate", "animal-not-person", "person")):
                anim = True
            if "inanimate" in tags:
                inan = True
    for s in rec.get("senses") or ():
        for t in s.get("tags") or ():
            if t == "masculine":
                masc = True
            elif t == "feminine":
                fem = True
            elif t == "neuter":
                neut = True
            elif t in ("animate", "animal-not-person", "person"):
                anim = True
            elif t == "inanimate":
                inan = True
    cats = list(rec.get("categories") or ())
    for s in rec.get("senses") or ():
        cats.extend(s.get("categories") or ())
    for c in cats:
        cl = c.lower()
        if "masculine" in cl:
            masc = True
        if "feminine" in cl:
            fem = True
        if "neuter" in cl:
            neut = True
        if "animate" in cl and "inanimate" not in cl:
            anim = True
        if "inanimate" in cl:
            inan = True
    return {
        "masculine": masc and not fem,
        "feminine": fem and not masc,
        "neuter": neut and not masc and not fem,
        "animate": anim and not inan,
    }


def _discover_sti_consonant(rec: dict, lemma: str) -> str | None:
    """Discover hidden d/t/s stem for -sti verbs directly from dump l-participle or present."""
    if not lemma.endswith("sti"):
        return None
    for f in rec.get("forms") or ():
        tags = f.get("tags") or ()
        if "l-participle" in tags:
            nf = ph.normalize_psl(f.get("form", ""))
            if nf.endswith("lъ") and len(nf) >= 3 and nf[-3] in ("s", "d", "t"):
                return nf[-3]
    for f in rec.get("forms") or ():
        tags = f.get("tags") or ()
        if "first-person" in tags and "singular" in tags and "present" in tags:
            nf = ph.normalize_psl(f.get("form", ""))
            if nf.endswith("ǫ") and len(nf) >= 2 and nf[-2] in ("s", "d", "t"):
                return nf[-2]
    return None


def _discover_class6_verb(rec: dict, norm_psl: str, lemma: str) -> bool:
    """Discover Class 6 (-atj') verbs from dump present-stem jotation evidence."""
    if not (norm_psl.endswith("ati") and not norm_psl.endswith("ovati") and lemma.endswith("atj")):
        return False
    for f in rec.get("forms") or ():
        tags = f.get("tags") or ()
        is_1sg = "first-person" in tags and "singular" in tags and "present" in tags
        is_pap = "active" in tags and "participle" in tags and "present" in tags
        if not (is_1sg or is_pap):
            continue
        nf = ph.normalize_psl(f.get("form", ""))
        if not nf or nf == "-":
            continue
        if is_1sg and nf.endswith("ǫ") and not nf.endswith("ajǫ"):
            stem_end = nf[:-1]
            if stem_end and stem_end[-1] in "šžčľňřŝ":
                return True
        if is_pap and nf.endswith("ę") and not nf.endswith("aję"):
            stem_end = nf[:-1]
            if stem_end and stem_end[-1] in "šžčľňřŝ":
                return True
    return False


def _apply_citation_norm(word: str, raw_pos: str, norm_psl: str, hints: dict[str, bool], is_c6: bool) -> str:
    """Apply section 2.1 citation-form conventions cleanly."""
    if not word or " " in word or word.startswith("-") or word.endswith("-"):
        return word
    pos = raw_pos.strip().lower()
    if pos in ("noun", "name", "proper noun"):
        form = word
        if hints["masculine"]:
            bare = form.rstrip("'")
            if bare.endswith(("szczj", "czj", "szj", "zzj")):
                form = bare[:-1]
        if hints["feminine"] and not form.endswith("'"):
            low = form.lower()
            if not low.endswith(("a", "o", "e", "u", "y", "i")):
                form = (form + "'") if low.endswith("j") else (form + "j'")
        if hints["masculine"] and form.lower().endswith("a") and not form.endswith("'"):
            form = form + "'"
        if hints["animate"] and form and form[0].isalpha():
            form = form[0].upper() + form[1:]
        return form
    if pos == "verb":
        if is_c6 and word.endswith("atj") and not word.endswith("'"):
            return word + "'"
        return word
    if pos == "adj" or (pos == "det" and norm_psl in _ADJECTIVAL_DETS):
        if not word.endswith(("yj", "ij")) and mo.adj_stem(word) is not None:
            long_form = mo.adjective(word, "Nominative", "Singular", "Masculine")
            if long_form != "?":
                return long_form
    return word


def _inflect_entry(lemma: str, raw_pos: str, norm_psl: str, sti_c: str | None) -> tuple[dict[str, str], dict[str, object]]:
    """Generate complete paradigm `forms` and grammatical `reading` for an entry."""
    pos = raw_pos.strip().lower()
    if not lemma or " " in lemma or lemma.startswith("-") or lemma.endswith("-"):
        return {}, {}

    if pos in ("noun", "name", "proper noun"):
        rd = mo.read_noun(lemma)
        if rd is None:
            return {}, {}
        return mo.noun_paradigm(lemma), {
            "stem": rd.stem, "gender": rd.gender,
            "declension": rd.declension, "soft": rd.soft, "animate": rd.animate,
        }

    if pos == "verb":
        vr = mo.read_verb(lemma, sti_c)
        if vr is None:
            return {}, {}
        reading: dict[str, object] = {
            "class": vr.vclass, "conjugation": 2 if vr.second_conj else 1,
            "infinitive_stem": vr.infinitive, "present_stem": vr.present,
        }
        if sti_c is not None:
            reading["discovered_sti_stem"] = sti_c
        return mo.verb_paradigm(lemma, sti_c), reading

    if pos == "adj" or (pos == "det" and (norm_psl in _ADJECTIVAL_DETS or norm_psl in _POSSESSIVE_DETS)):
        s = mo.adj_stem(lemma)
        if s is None:
            return {}, {}
        forms: dict[str, str] = {}
        for g in mo.GENDERS:
            for c in mo.CASES:
                forms[f"Long.{c}.Singular.{g}"] = mo.adjective(lemma, c, "Singular", g)
            forms[f"Short.Nominative.Singular.{g}"] = mo.short_adjective(lemma, "Nominative", "Singular", g)
        for c in ("Nominative", "Genitive", "Dative", "Instrumental", "Locative"):
            forms[f"Long.{c}.Dual"] = mo.adjective(lemma, c, "Dual", "Masculine")
            forms[f"Long.{c}.Plural"] = mo.adjective(lemma, c, "Plural", "Masculine")
        forms["Comparative"] = mo.comparative(lemma)
        forms["Superlative"] = mo.superlative(lemma)
        return forms, {"stem": s, "type": "adjectival"}

    if pos == "det":
        if norm_psl in ("tъ", "ta", "to"):
            forms = {f"{c}.Singular.{g}": mo.demonstrative_that(c, "Singular", g)
                     for g in mo.GENDERS for c in mo.CASES}
            return forms, {"stem": "t", "type": "demonstrative"}
        if norm_psl in ("sь", "ovъ", "ova", "ovo"):
            st = "sj" if norm_psl == "sь" else "ov"
            forms = {f"{c}.Singular.{g}": mo.pronominal(st, c, "Singular", g)
                     for g in mo.GENDERS for c in mo.CASES}
            return forms, {"stem": st, "type": "demonstrative"}
        if norm_psl in ("onъ", "ona", "ono"):
            g = {"onъ": "Masculine", "ona": "Feminine", "ono": "Neuter"}[norm_psl]
            forms = {f"{c}.Singular": mo.pronoun("Third", "Singular", g, c) for c in mo.CASES}
            return forms, {"person": "Third", "number": "Singular", "gender": g}
        return {}, {}

    if pos == "pron":
        pmap = {
            "azъ": ("First", "Singular", "Masculine"),
            "ty": ("Second", "Singular", "Masculine"),
            "vě": ("First", "Dual", "Masculine"),
            "va": ("Second", "Dual", "Masculine"),
            "my": ("First", "Plural", "Masculine"),
            "vy": ("Second", "Plural", "Masculine"),
        }
        if norm_psl in pmap:
            p, n, g = pmap[norm_psl]
            return {f"{c}.{n}": mo.pronoun(p, n, g, c) for c in mo.CASES}, {"person": p, "number": n}
        if norm_psl == "čьto":
            return {c: mo.interrogative_what(c) for c in mo.CASES}, {"type": "interrogative"}
        if norm_psl == "kъto":
            return {c: mo.interrogative_who(c) for c in mo.CASES}, {"type": "interrogative"}
        if norm_psl in ("sę", "sebe"):
            return {c: mo.reflexive(c) for c in mo.CASES if c != "Nominative"}, {"type": "reflexive"}
        return {}, {}

    if pos == "num" and norm_psl in _NUM_WORDS:
        val = _NUM_WORDS[norm_psl]
        forms = {f"Cardinal.{c}": mo.numeral(val, c) for c in mo.CASES}
        forms["Ordinal"] = mo.adjective(mo.ordinal(val), "Nominative", "Singular", "Masculine")
        return forms, {"value": val}

    return {}, {}


def _ascii_gloss(rec: dict) -> str:
    """Extract a concise pure-ASCII English gloss (no IPA, no non-ASCII)."""
    for s in rec.get("senses") or ():
        for g in s.get("glosses") or ():
            clean = "".join(ch for ch in g if 0x20 <= ord(ch) < 0x7F).strip()
            if clean:
                return clean[:120]
    return ""


def _collect_desc_langs(nodes: list[dict], out: set[str]) -> None:
    for node in nodes:
        lc = node.get("lang_code")
        if lc:
            out.add(lc)
        sub = node.get("descendants")
        if sub:
            _collect_desc_langs(sub, out)


# ---------------------------------------------------------------------------
# Full DUMP Pipeline
# ---------------------------------------------------------------------------

def compile_dump(dump_path: Path) -> dict[str, object]:
    entries: list[dict[str, object]] = []
    pos_counts: Counter[str] = Counter()
    rule_fires: Counter[str] = Counter()
    discovered_sti = 0
    discovered_c6 = 0
    ocs_doublets = 0
    valid_ascii = 0
    ru_attested = 0
    uk_attested = 0
    lemma_pos_counts: Counter[tuple[str, str]] = Counter()
    surface_index: dict[str, list[tuple[str, str]]] = defaultdict(list)

    with dump_path.open("r", encoding="utf-8") as fh:
        for line in fh:
            line = line.strip()
            if not line:
                continue
            rec = json.loads(line)
            raw_word = rec.get("word", "")
            raw_pos = rec.get("pos", "")
            pos_counts[raw_pos] += 1

            res = ph.derive_psl(raw_word)
            for st in res.steps:
                rule_fires[st.rule] += 1
            trace = res.trace_ascii()

            hints = _extract_noun_hints(rec) if raw_pos in ("noun", "name", "proper noun") else {
                "masculine": False, "feminine": False, "neuter": False, "animate": False,
            }
            sti_c = _discover_sti_consonant(rec, res.output) if raw_pos == "verb" else None
            if sti_c is not None:
                discovered_sti += 1
            is_c6 = _discover_class6_verb(rec, res.normalized, res.output) if raw_pos == "verb" else False
            if is_c6:
                discovered_c6 += 1

            lemma = _apply_citation_norm(res.output, raw_pos, res.normalized, hints, is_c6)
            if lemma != res.output:
                trace.append({"rule": "citation_norm", "before": res.output, "after": lemma})

            # Special pronoun mapping: Proto-Slavic *azъ -> Ruthenian ja
            if raw_pos == "pron" and res.normalized == "azъ":
                trace.append({"rule": "pronoun_1sg", "before": lemma, "after": "ja"})
                lemma = "ja"

            if ph.is_valid_ruthenian_ascii(lemma):
                valid_ascii += 1

            forms, reading = _inflect_entry(lemma, raw_pos, res.normalized, sti_c)
            doublet = ph.generate_ocs_doublet(lemma)
            if doublet is not None:
                ocs_doublets += 1

            desc_langs: set[str] = set()
            if rec.get("descendants"):
                _collect_desc_langs(rec["descendants"], desc_langs)
            if "ru" in desc_langs:
                ru_attested += 1
            if "uk" in desc_langs:
                uk_attested += 1

            entry: dict[str, object] = {
                "source": raw_word,
                "pos": raw_pos,
                "lemma": lemma,
                "forms": forms,
                "trace": trace,
            }
            if reading:
                entry["reading"] = reading
            if doublet is not None:
                entry["ocs_doublet"] = doublet[0]
            gloss = _ascii_gloss(rec)
            if gloss:
                entry["gloss"] = gloss

            entries.append(entry)
            lemma_pos_counts[(lemma, raw_pos)] += 1

            # Index inflected forms for reverse morphological analysis
            for fk, fv in forms.items():
                if fv and " " not in fv and len(surface_index[fv]) < 6:
                    surface_index[fv].append((lemma, f"{raw_pos}:{fk}"))

    # Annotate homonyms without collapsing any entry
    homonym_seen: Counter[tuple[str, str]] = Counter()
    homonym_groups = sum(1 for c in lemma_pos_counts.values() if c > 1)
    homonym_entries = 0
    for e in entries:
        key = (str(e["lemma"]), str(e["pos"]))
        if lemma_pos_counts[key] > 1:
            homonym_seen[key] += 1
            e["homonym"] = homonym_seen[key]
            homonym_entries += 1

    corpus_stats = {
        "total_entries": len(entries),
        "valid_ruthenian_ascii": valid_ascii,
        "pos_distribution": dict(pos_counts.most_common()),
        "homonym_groups_preserved": homonym_groups,
        "homonym_entries_preserved": homonym_entries,
        "evidence_discovered_sti_stems": discovered_sti,
        "evidence_discovered_class6_verbs": discovered_c6,
        "ocs_doublets_derived": ocs_doublets,
        "attested_east_slavic_descendants": {"ru": ru_attested, "uk": uk_attested},
        "top_sound_laws_fired": dict(rule_fires.most_common(12)),
    }

    # Showcase inverse morphological analysis (lexicon + unseen nonce stems!)
    analysis_samples = [
        "domogo", "doma", "domi", "druzze", "druzi", "noczjju",
        "piszesz", "jidu", "priidjet", "jakyj", "jakim", "jesut",
        # Unseen nonce stems proving rule-based generalization
        "kibjerogo", "kibjeri", "programirujet", "kodonov",
    ]
    analysis_showcase = {
        w: mo.analyze(w, surface_index) for w in analysis_samples
    }

    # Showcase productive derivation & compounding from live entries
    derivation_showcase = [
        {"lemma": lem, "pos": pos, "family": mo.derive_family(lem, pos)}
        for lem, pos in (("dom", "noun"), ("Drug", "noun"), ("dobryj", "adj"), ("czitatj", "verb"))
    ]
    derivation_showcase.append({
        "compounds": {
            "lis + dom": mo.compound("lis", "dom"),
            "dobryj + slovo": mo.compound("dobryj", "slovo"),
            "voda + nositj": mo.compound("voda", "nos"),
            "zjemlja + pisatj'": mo.compound("zjemlja", "pis"),
        }
    })

    return {
        "entries": entries,
        "grammar": stx.generate_grammar(corpus_stats),
        "text": stx.generate_connected_text(),
        "program": rlang.run_showcase(),
        "syntax": stx.generate_syntax_examples(),
        "analysis": analysis_showcase,
        "derivation": derivation_showcase,
    }


# ---------------------------------------------------------------------------
# Interactive Exhibit (`--play`, EOF-safe, pure ASCII)
# ---------------------------------------------------------------------------

def run_play(dump_path: Path) -> None:
    data = compile_dump(dump_path)
    entries = data["entries"]
    assert isinstance(entries, list)
    by_lemma: dict[str, list[dict]] = defaultdict(list)
    by_source: dict[str, list[dict]] = defaultdict(list)
    surface_idx: dict[str, list[tuple[str, str]]] = defaultdict(list)
    for e in entries:
        by_lemma[str(e["lemma"]).lower()].append(e)
        by_source[str(e["source"]).lstrip("*").lower()].append(e)
        for fk, fv in e["forms"].items():
            if fv and " " not in fv and len(surface_idx[fv]) < 6:
                surface_idx[fv].append((str(e["lemma"]), f"{e['pos']}:{fk}"))

    stats = data["grammar"]["corpus_evidence"]
    print("=== RUTHENIAN: The Missing East Slavic Language (Interactive Exhibit) ===")
    print(f"Loaded {stats['total_entries']} Proto-Slavic entries | "
          f"{stats['homonym_groups_preserved']} homonym groups preserved | "
          f"{stats['ocs_doublets_derived']} OCS doublets | "
          f"{stats['evidence_discovered_sti_stems']} -sti & {stats['evidence_discovered_class6_verbs']} Class-6 verbs discovered")
    print("Commands: lookup <w> | derive <psl> | inflect <noun|verb|adj|num> <w> | analyze <w>")
    print("          family <noun|verb|adj> <w> | syntax <N> <A> <V> [case] [num] [tense]")
    print("          text | grammar | run | eval <code> | stats | help | quit")

    while True:
        try:
            raw = input("ruthenian> ")
        except (EOFError, KeyboardInterrupt):
            print("\nDo svidanija!")
            break
        line = raw.strip()
        if not line:
            continue
        parts = line.split()
        cmd = parts[0].lower()
        args = parts[1:]

        if cmd in ("quit", "exit", "q"):
            print("Do svidanija!")
            break
        elif cmd == "help":
            print("  lookup <word>              Lookup lemma or Proto-Slavic word in loaded DUMP")
            print("  derive <psl>               Derive any Proto-Slavic form step-by-step")
            print("  inflect <pos> <word>       Inflect any (even unseen!) noun/verb/adj/num")
            print("  analyze <surface>          Reverse-analyze any inflected Ruthenian word")
            print("  family <pos> <word>        Productive derivational family + OCS doublet")
            print("  syntax <N> <A> <V> [c n t] Build syntax tree & interlinear gloss")
            print("  text | grammar | stats     Display generated text, grammar, or corpus stats")
            print("  run                        Run the Rusin-Kod showcase program")
            print("  eval <rusin-kod>           Execute a custom Rusin-Kod snippet")
        elif cmd == "lookup" and args:
            q = " ".join(args).lstrip("*").lower()
            hits = by_lemma.get(q) or by_source.get(q) or []
            if not hits:
                print(f"No entry found for '{q}'. Try `derive {q}` or `inflect noun {q}`.")
            for i, h in enumerate(hits[:5], 1):
                hom = f" [homonym #{h['homonym']}]" if "homonym" in h else ""
                print(f"[{i}] {h['lemma']} ({h['pos']}){hom}  gloss={h.get('gloss', '-')}")
                if "ocs_doublet" in h:
                    print(f"    OCS doublet: {h['ocs_doublet']}")
                if h["trace"]:
                    chain = " -> ".join(f"{t['after']}({t['rule']})" for t in h["trace"])
                    print(f"    trace: {h['trace'][0]['before']} -> {chain}")
                if h["forms"]:
                    sample = list(h["forms"].items())[:8]
                    print("    forms: " + ", ".join(f"{k}={v}" for k, v in sample))
        elif cmd == "derive" and args:
            res = ph.derive_psl(" ".join(args))
            print(f"output: {res.output}")
            for st in res.trace_ascii():
                print(f"  [{st['rule']}] {st['before']} -> {st['after']}")
            dbl = ph.generate_ocs_doublet(res.output)
            if dbl:
                print(f"  OCS doublet: {dbl[0]}")
        elif cmd == "inflect" and len(args) >= 2:
            pos, w = args[0].lower(), args[1]
            if pos == "noun":
                for k, v in mo.noun_paradigm(w).items():
                    print(f"  {k:24s} {v}")
            elif pos == "verb":
                sti = args[2] if len(args) > 2 else None
                for k, v in mo.verb_paradigm(w, sti).items():
                    print(f"  {k:30s} {v}")
            elif pos == "adj":
                for g in mo.GENDERS:
                    print(f"  Long.Nom.Sg.{g:10s} {mo.adjective(w, 'Nominative', 'Singular', g)}")
                print(f"  Long.Gen.Sg.Masculine  {mo.adjective(w, 'Genitive', 'Singular', 'Masculine')}")
                print(f"  Long.Ins.Sg.Masculine  {mo.adjective(w, 'Instrumental', 'Singular', 'Masculine')}")
                print(f"  Long.Nom.Plural        {mo.adjective(w, 'Nominative', 'Plural', 'Masculine')}")
                print(f"  Comparative            {mo.comparative(w)}")
                print(f"  Superlative            {mo.superlative(w)}")
            elif pos == "num":
                n = int(w)
                c, num = mo.governs(n)
                print(f"  Cardinal: {mo.numeral(n)}  |  Ordinal: {mo.adjective(mo.ordinal(n), 'Nominative', 'Singular', 'Masculine')}")
                print(f"  With dom: {mo.numeral(n)} {mo.noun('dom', c, num)}")
            else:
                print("Supported pos: noun, verb, adj, num")
        elif cmd == "analyze" and args:
            hits = mo.analyze(args[0], surface_idx)
            if not hits:
                print("No analysis found.")
            for h in hits:
                print(f"  lemma={h['lemma']:14s} pos={h['pos']:5s} features={h['features']:28s} ({h['method']})")
        elif cmd == "family" and len(args) >= 2:
            for item in mo.derive_family(args[1], args[0].lower()):
                print(f"  {item['word']:20s} ({item['pos']})  {item['rule']}")
            dbl = ph.generate_ocs_doublet(args[1])
            if dbl:
                print(f"  {dbl[0]:20s} (OCS doublet)")
        elif cmd == "syntax" and len(args) >= 3:
            c = args[3] if len(args) > 3 else "Nominative"
            n = args[4] if len(args) > 4 else "Dual"
            t = args[5] if len(args) > 5 else "present"
            cl = stx.build_clause(args[0], args[1], args[2], c, n, t)
            print(f"  {cl['ruthenian']}")
            print(f"  gloss: {cl['gloss']}")
            print(f"  tree:  {cl['syntax_tree']}")
        elif cmd == "text":
            txt = data["text"]
            print(f"=== {txt['title']} ({txt['title_english']}) ===")
            for s in txt["sentences"]:
                print(f"  RU: {s['ruthenian']}")
                print(f"  EN: {s['english']}")
        elif cmd == "grammar":
            for sec in data["grammar"]["sections"]:
                print(f"--- {sec['section']} ---")
                print(f"  {sec['ruthenian']}")
                print(f"  {sec['english']}")
        elif cmd == "run":
            prog = rlang.run_showcase()
            for out_line in prog["execution"]["stdout"]:
                print("  " + out_line)
        elif cmd == "eval" and args:
            code = line[len(parts[0]):].strip()
            try:
                res = rlang.Interpreter().run(code)
                for out_line in res["stdout"]:
                    print("  " + out_line)
            except Exception as exc:
                print(f"  Error: {exc}")
        elif cmd == "stats":
            print(json.dumps(stats, indent=2))
        else:
            print("Unknown command or missing args. Type `help`.")


def main() -> int:
    if len(sys.argv) < 2:
        sys.stderr.write("Usage: python3 demo/main.py DUMP [--play]\n")
        return 2
    dump_path = Path(sys.argv[1])
    if not dump_path.is_file():
        sys.stderr.write(f"Error: dump file not found: {dump_path}\n")
        return 1
    if "--play" in sys.argv[2:]:
        run_play(dump_path)
        return 0
    result = compile_dump(dump_path)
    sys.stdout.write(json.dumps(result, ensure_ascii=False) + "\n")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
