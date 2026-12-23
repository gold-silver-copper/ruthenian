#!/usr/bin/env python3
"""Emits the root list of `crates/ruthenian` and its coverage words from a built dictionary.

    tools/roots.py OUT_DIR DUMPS_DIR [BUILT]

OUT_DIR is an output of `slovnik-compile`, DUMPS_DIR has `ProtoSlavic.jsonl`. Tier 1 is an inherited
word alive in Russian, Ukrainian and Belarusian and in West and South Slavic; tier 2 in the three;
tier 3 in two of them; tier 5 a word that is not inherited, shared by the three and by two more.
BUILT is the output of the example `reduce`: words the library builds from other roots. Such a word
leaves the list if its own etymology names that root, or if a shorter root of four letters or more
gives it in one or two steps: letters agree by chance only in short words.
"""
import json, os, re, sys

out, dumps = sys.argv[1], sys.argv[2]
crate = os.path.join(os.path.dirname(os.path.abspath(__file__)), "../crates/ruthenian")
EAST, WEST, SOUTH = {"ru", "uk", "be"}, {"pl", "cs"}, {"sh", "bg"}
POS = {"noun", "verb", "adj", "adv"}

def tier(langs):
    if EAST <= langs and langs & WEST and langs & SOUTH: return 1
    if EAST <= langs: return 2
    return 3 if len(langs & EAST) == 2 else 4

entries, inherited, loans = {}, {}, []
for line in open(f"{out}/slovnik-qru.jsonl"):
    e = json.loads(line); p = e["provenance"]
    if " " in e["word"]: continue
    if e["pos"] == "verb" and not re.search(r"t[ij](sja)?'?$", e["word"]): continue
    row = (e["word"], e["pos"], set(p["attested_sources"]), p["attested_sources"].get("en", []))
    entries.setdefault((e["word"], e["pos"]), []).append(row)
    if p["layer"] != "Layer1ProtoSlavic" and e["pos"] in POS and tier(row[2]) < 3 and len(row[2] & (WEST | SOUTH)) >= 2:
        loans.append((*row, p["layer"][5] in "34"))
    if p["layer"] == "Layer1ProtoSlavic" and e["pos"] in POS:
        inherited.setdefault(p.get("source_etymon"), []).append(row)

concepts, lesser, names = {}, {}, set()
for c in json.load(open(f"{out}/site-data/stations/core.json"))["concepts"]:
    names.add(c["e"])
    for place, (word, _, count) in enumerate(c["w"]):
        lesser.setdefault((word, c["p"]), set()).add(c["e"])
        if place and count < c["w"][0][2] / 2: continue
        concepts.setdefault((word, c["p"]), []).append((count, c["e"]))

def meaning(word, gloss, english, pos):
    """The first sense of the etymon that is also an English translation of the word; but the sense
    of today where most languages share it, or where it has replaced the old one."""
    today = sorted(concepts.get((word, pos), []), reverse=True)
    text = re.sub(r"\([^)]*\)", "", re.sub(r"^alternative form of.*?“|”", "", gloss))
    senses = [re.sub(r"^(to|a|an|the) ", "", s.strip()) for s in re.split(r"[,;/→]| or ", text)]
    senses = [s for s in senses if s and re.fullmatch(r"[a-z][a-z -]*", s) and len(s.split()) <= 3]
    both = [s for s in senses if s in english and s in names] or [s for s in senses if s in english]
    plain = [e for e in english if e.islower() and re.fullmatch(r"[a-z][a-z -]*", e)]
    basic = [e for e in plain if e in names]
    # An agent is named by its trade: `teacher` before `guru`.
    trade = [e for e in plain if word[0].isupper() and re.search(r"(er|or|ist|man)$", e)]
    # The etymon's own sense in plain English comes before any translation of today.
    clear = [e for e in senses if e in names]
    old = (both or clear or senses or basic or trade or sorted(plain, key=len) or [""])[0]
    if today and (today[0][0] >= 7 or today[0][0] >= 4 and old not in both or today[0][0] >= 4 and today[0][1] != old and old in lesser[word, pos]):
        return today[0][1]
    return old

def also(word, etymon, gloss, english, pos):
    """The other plain senses of a word: `svjet` is light and world."""
    old = re.sub(r"\([^)]*\)", "", pages.get(etymon.strip("*"), pages.get(re.sub(r"#.*", "", etymon).strip("*"), "")))
    senses = [re.sub(r"^(to|a|an|the) ", "", s.strip()) for s in re.split(r"[,;/→]| or ", old)]
    today = [e for n, e in sorted(concepts.get((word, pos), []), reverse=True) if n >= 3]
    found = dict.fromkeys([*today, *(s for s in senses if s in names and s in english)])
    return ";".join([e for e in found if e != gloss][:3])

pages, bases = {}, {}
for line in open(f"{dumps}/ProtoSlavic.jsonl"):
    d = json.loads(line); name = d["word"].strip("*")
    gloss = next((g for sense in d.get("senses", []) for g in sense.get("glosses", [])), "")
    pages.setdefault(name, gloss)
    pages[f"{name}#{d.get('etymology_number', 1)}"] = gloss
    for t in d.get("etymology_templates", []):
        if t["name"] in {"af", "affix", "suffix", "suf", "prefix", "pre", "surf", "deverbal"}:
            for k, v in t["args"].items():
                if k.isdigit() and k != "1" and not v.strip("*").startswith("-") and not v.endswith("-"):
                    bases.setdefault(name, set()).add(v.strip("*"))

def above(name, seen=()):
    """Every base an etymon names, and the bases of those."""
    found = set()
    for base in bases.get(name, ()):
        if base not in seen: found |= {base} | above(base, (*seen, base))
    return found

built = {}
if len(sys.argv) > 3:
    for line in open(sys.argv[3]):
        if not line.strip(): continue
        form, pos, etymon, roots = line.rstrip("\n").split("\t")
        built[form, pos, etymon] = [tuple(r.split("|")) for r in roots.split()]

rows, dropped = [], []
for etymon, found in inherited.items():
    if not etymon: continue
    word, pos, langs, english = found[0]
    level, name = tier(langs), re.sub(r"#.*", "", etymon).strip("*")
    if level > 3 or word.startswith("-") or word.endswith("-"): continue
    gloss = meaning(word, pages.get(etymon.strip("*"), pages.get(name, "")), english, pos)
    if not gloss: continue
    rows.append((level, word.lower(), word, pos, gloss, etymon, {f"*{b}" for b in above(name)}))
known = {(r[2], r[3]) for r in rows}
for word, pos, langs, english, foreign in loans:
    if (word, pos) in known or not english or "-" in word: continue
    known.add((word, pos))
    alike = [e for e in english if foreign and e.lower()[:3] == word.lower()[:3]]
    gloss = min(alike, key=len) if alike else meaning(word, "", english, pos) or english[0]
    rows.append((5, word.lower(), word, pos, gloss, f"loan:{word}", None if not foreign else set()))
letters = lambda form: len(re.sub(r"(ovatj|nutj|atj|itj|jetj|[aeiouyj]+)$", "", form.rstrip("'").lower()))
gone, kept, drifted = set(), [], []
for row in sorted(rows, key=lambda r: (len(r[2]), r[:2])):
    level, _, word, pos, gloss, etymon, named = row
    # A word that is neither inherited nor foreign was built in Slavic: three letters are enough.
    least, named = (3, set()) if named is None else (4, named)
    # A root of one consonant proves nothing, even where the etymology guesses at it: `ryba`, `ryti`.
    if any((root in named and letters(form) >= 2 or letters(form) >= least and letters(form) < letters(word) and int(steps) <= 2 and int(seen))
           and (form, root) not in gone for form, root, steps, seen in built.get((word, pos, etymon), [])):
        gone.add((word, etymon)); dropped.append(word); drifted.append(row)
    else: kept.append(row)
rows = sorted(kept, key=lambda r: r[:5])
# The words these roots must rebuild: attested in all of East Slavic, with their family.
kin = {}
for name in os.listdir(f"{out}/site-data/stations/etymons"):
    for key, page in json.load(open(f"{out}/site-data/stations/etymons/{name}")).items():
        if key.startswith("sla-pro:"):
            for w in page.get("w", []): kin.setdefault(page["f"].strip("*"), set()).add((w["w"], w["p"]))
size = lambda r: len(kin.get(re.sub(r"#.*", "", r[5]).strip("*"), ()))
# The largest family of a tier first: of two words with one meaning the common one leads.
rows.sort(key=lambda r: (r[0], -size(r), r[1]))
with open(f"{crate}/src/roots.tsv", "w") as f:
    for level, _, word, pos, gloss, etymon, _ in rows:
        english = next((r[3] for r in entries.get((word, pos), []) if r[3]), [])
        f.write(f"{word}\t{pos}\t{gloss}\t{level}\t{etymon}\t{also(word, etymon, gloss, english, pos)}\n")
# The meaning of today for the words the list no longer holds. It is no part of the grammar: the
# library builds and explains them without it.
with open(f"{crate}/src/today.tsv", "w") as f:
    for level, _, word, pos, gloss, *_ in sorted(drifted, key=lambda r: r[:3]): f.write(f"{word}\t{pos}\t{gloss}\n")
tiers = {t: sum(r[0] == t for r in rows) for t in (1, 2, 3, 5)}
print(f"{len(rows)} roots {tiers}, {len(dropped)} built from others: {' '.join(dropped[::max(1, len(dropped) // 80)])}")

family = {}
for r in rows:
    name = re.sub(r"#.*", "", r[5]).strip("*")
    for w in kin.get(name, set()) | {(r[2], r[3])}: family.setdefault(w, []).append(r[5])
with open(f"{crate}/tests/words.tsv", "w") as f:
    for (word, pos), found in sorted(entries.items()):
        langs = set().union(*(row[2] for row in found))
        if not EAST <= langs or pos not in POS: continue
        english = sorted({e for row in found for e in row[3]})[:6]
        f.write(f"{word}\t{pos}\t{' '.join(family.get((word, pos), []))}\t{', '.join(english)}\n")
