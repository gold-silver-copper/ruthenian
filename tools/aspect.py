#!/usr/bin/env python3
"""Emits `aspect.tsv` of `crates/ruthenian`: what the laws of aspect cannot know.

    tools/aspect.py key OUT_DIR DUMPS_DIR > KEY
    example `aspect law KEY` > LAW
    tools/aspect.py table KEY LAW [SKIP] > crates/ruthenian/src/aspect.tsv

KEY has a line for each verb: its aspect by the vote of seven languages, the votes, the partners and
in how many languages each is one. SKIP names verbs that must not teach, for a test on unseen ones.
A line of the table: verb, own aspect, aspect of the verb under a prefix, finished or ongoing partner
of the bare verb, and the form that repeats it under a prefix (`idti`, `-hoditj`).
"""
import collections, json, os, re, sys, unicodedata

LIVING = {"ru": "Russian", "uk": "Ukrainian", "be": "Belarusian", "pl": "Polish", "cs": "Czech", "sh": "SerboCroatian", "bg": "Bulgarian"}
bare = lambda w: re.sub(r"sja$", "", w.lower()).rstrip("'")

def unstressed(word, lang):
    if lang in {"pl", "cs"}: return word
    kept = ""
    for c in unicodedata.normalize("NFD", word):
        if c in "\u0300\u0304\u030f\u0311" or c == "\u0301" and kept[-1:].lower() in set("aeiourаеиоуыэюяіїєѣ"): continue
        kept += c
    return unicodedata.normalize("NFC", kept)

def key(out, dumps):
    own, mates = {}, {}
    for lang, name in LIVING.items():
        for line in open(f"{dumps}/{name}.jsonl"):
            d = json.loads(line)
            if d.get("pos") != "verb" or all(s.get("form_of") or s.get("alt_of") for s in d.get("senses", [{}])): continue
            word = unstressed(d["word"], lang)
            head = " ".join(h.get("expansion", "") for h in d.get("head_templates", [])[:1])
            found = set(re.findall(r"\b(impf|pf)\b", re.sub(r"\((?:im)?perfective.*", "", head)))
            if found: own.setdefault((lang, word), set()).update(found)
            for kind, rest in re.findall(r"\b(imperfective|perfective) ([^,)]+)", head):
                if len(found) != 1 or ("impf" if kind[0] == "i" else "pf") in found: continue
                for mate in re.split(r" or |/", rest):
                    mate = unstressed(re.sub(r"\(.*|\s+$", "", mate).strip(), lang)
                    if mate and " " not in mate: mates.setdefault((lang, word), set()).add(mate)
    back, verbs = {}, {}
    for line in open(f"{out}/slovnik-qru.jsonl"):
        e = json.loads(line)
        if e["pos"] != "verb" or " " in e["word"] or not re.search(r"t[ij](sja)?'?$", e["word"]): continue
        for lang in LIVING:
            for form in e["provenance"]["attested_sources"].get(lang, []):
                back.setdefault((lang, unstressed(form, lang)), set()).add(e["word"])
                verbs.setdefault(e["word"], {}).setdefault(lang, set()).add(unstressed(form, lang))
    for word, forms in sorted(verbs.items()):
        votes, pairs = collections.Counter(), {}
        for lang, all_forms in forms.items():
            found = set().union(*(own.get((lang, f), set()) for f in all_forms))
            if found: votes["both" if len(found) > 1 else min(found)] += 1
            for form in all_forms:
                for mate in mates.get((lang, form), ()):
                    for other in back.get((lang, mate), ()):
                        if other != word: pairs.setdefault(other, set()).add(lang)
        if not votes: continue
        top = max(("pf", "impf", "both"), key=lambda k: votes[k])
        if votes[top] * 2 <= sum(votes.values()): top = "both"
        ranked = sorted(pairs.items(), key=lambda p: (-len(p[1]), p[0]))
        print(word, top, f"{votes['pf']}/{votes['impf']}/{votes['both']}", " ".join(f"{w}:{len(l)}" for w, l in ranked), sep="\t")

def table(keys, laws, skip=None):
    skipped = {l.split("\t")[0] for l in open(skip)} if skip else set()
    law = {}
    for line in open(laws):
        cells = line.rstrip("\n").split("\t")
        if len(cells) == 6: law[cells[0]] = cells[1:]
    names = {"pf": "finished", "impf": "ongoing", "both": "both"}
    rows, under, repeats, guess = {}, {}, {}, {}
    source = os.path.join(os.path.dirname(os.path.abspath(__file__)), "../crates/ruthenian/src/")
    stored = {c[0] for f in ("roots", "today") for c in (l.split("\t") for l in open(f"{source}{f}.tsv")) if c[1] == "verb"}
    cell = lambda verb: rows.setdefault(verb, ["", "", "", ""])
    data = [l.rstrip("\n").split("\t") for l in open(keys)]
    aspect = {r[0]: r[1] for r in data}
    named = {r[0]: [(m.rsplit(":", 1)[0], int(m.rsplit(":", 1)[1])) for m in r[3].split()] for r in data}
    def mutual(word, mate):
        """No pair is a verb that two languages pair with others only: `umjerjetj'` has `umiratj`."""
        back = named.get(mate, [])
        return not back or back[0][1] < 2 or word in {m for m, _ in back}
    for word, top, votes, mates in data:
        if word not in law or word in skipped: continue
        base, prefixes, own, again, quick = law[word]
        count = [int(v) for v in votes.split("/")]
        # A stored verb that is ongoing has no hidden prefix: `skakatj'` is not `s-`.
        if prefixes and word in stored and names[top] == "ongoing" and own == "finished": prefixes = ""
        pairs = [(m.rsplit(":", 1)[0], int(m.rsplit(":", 1)[1])) for m in mates.split()]
        # The reader knows a stored verb by its spelling only.
        if word in stored and "sja" not in word and names[top] != quick: cell(bare(word))[0] = names[top]
        if not prefixes:
            if bare(word) != word.lower().rstrip("'"): continue
            if sum(count) > 1 and names[top] != own: cell(bare(word))[0] = names[top]
            # A partner made with a prefix or a suffix; of equals the shortest, then `po-`, `s-`.
            other = "impf" if top == "pf" else "pf"
            pairs = [p for p in pairs if aspect.get(p[0]) == other and mutual(word, p[0])]
            if pairs and top != "both":
                cell(bare(word))[2] = min(pairs, key=lambda p: (-p[1], len(bare(p[0])), not p[0].startswith(("po", "s")), p[0]))[0]
        else:
            if top != "both" and not min(count[:2]):
                under.setdefault(base, collections.Counter())[names[top]] += sum(count)
                under[base]["law " + own] += 1
            if top == "pf":
                guess[base] = bare(again)
                for other, n in pairs:
                    b = law.get(other)
                    # The same prefixes on both sides leave the pair of the bare verbs.
                    if b and b[1] == prefixes and b[0] != base and aspect.get(other) == "impf":
                        repeats.setdefault(base, collections.Counter())[b[0]] += n
    for base, c in under.items():
        top, own = (max(("finished", "ongoing"), key=lambda k: c[p + k]) for p in ("", "law "))
        if top != own and abs(c["finished"] - c["ongoing"]) > 1: cell(base)[1] = top
    for base, c in repeats.items():
        best = min(c, key=lambda f: (-c[f], f))
        # The form of the law wins if a language has it: `ubivatj`, not `ubyvatj`.
        if not c[guess.get(base)] and c[best] > 1: cell(base)[3] = best
    # `vzjatj'` is paired with `bratj'`: two languages overrule the law for a stored verb.
    for word, top, votes, mates in data:
        if word not in law or word in skipped or word not in stored or top != "pf" or not mates: continue
        base, prefixes = law[word][:2]
        mate, n = mates.split()[0].rsplit(":", 1)
        other = law.get(mate)
        usual = {base, guess.get(base), bare(rows.get(base, [""] * 4)[3])}
        if int(n) < 2 or not prefixes or aspect.get(mate) != "impf": continue
        if not other or other[0] not in usual or other[1] not in ("", prefixes): cell(bare(word))[2] = mate
    for verb, r in sorted(rows.items()):
        if any(r): print(verb, *r, sep="\t")

{"key": key, "table": table}[sys.argv[1]](*sys.argv[2:])
