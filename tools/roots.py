#!/usr/bin/env python3
"""Emits the root list of `crates/ruthenian` and its coverage words from a built dictionary.

    tools/roots.py OUT_DIR DUMPS_DIR [BUILT]

OUT_DIR is an output of `slovnik-compile`, DUMPS_DIR has `ProtoSlavic.jsonl`. Tier 1 is an inherited
word alive in Russian, Ukrainian and Belarusian and in West and South Slavic; tier 2 in the three;
tier 3 in two of them. BUILT is the output of the example `reduce`: words the library builds from
other roots. Such a word leaves the list if its own etymology names that root as its base.
"""
import json, os, re, sys

out, dumps = sys.argv[1], sys.argv[2]
crate = os.path.join(os.path.dirname(os.path.abspath(__file__)), "../crates/ruthenian")
EAST, WEST, SOUTH = {"ru", "uk", "be"}, {"pl", "cs"}, {"sh", "bg"}
POS = {"noun", "verb", "adj"}

def tier(langs):
    if EAST <= langs and langs & WEST and langs & SOUTH: return 1
    if EAST <= langs: return 2
    return 3 if len(langs & EAST) == 2 else 4

entries, inherited = {}, {}
for line in open(f"{out}/slovnik-qru.jsonl"):
    e = json.loads(line); p = e["provenance"]
    if " " in e["word"]: continue
    row = (e["word"], e["pos"], set(p["attested_sources"]), p["attested_sources"].get("en", []))
    entries.setdefault((e["word"], e["pos"]), []).append(row)
    if p["layer"] == "Layer1ProtoSlavic" and e["pos"] in POS:
        inherited.setdefault(p.get("source_etymon"), []).append(row)

concepts = {}
for c in json.load(open(f"{out}/site-data/stations/core.json"))["concepts"]:
    for word, _, count in c["w"]: concepts.setdefault((word, c["p"]), []).append((count, c["e"]))

def meaning(word, gloss, english, pos):
    """The first sense of the etymon that is also an English translation of the word; but the sense
    of today where most languages share it, or where it has replaced the old one."""
    today = sorted(concepts.get((word, pos), []), reverse=True)
    text = re.sub(r"\([^)]*\)", "", re.sub(r"^alternative form of.*?“|”", "", gloss))
    senses = [re.sub(r"^(to|a|an|the) ", "", s.strip()) for s in re.split(r"[,;/→]| or ", text)]
    senses = [s for s in senses if s and re.fullmatch(r"[a-z][a-z -]*", s) and len(s.split()) <= 3]
    both = [s for s in senses if s in english]
    old = (both or senses or [e for e in english if e.islower()] or [""])[0]
    if today and (today[0][0] >= 7 or today[0][0] >= 4 and old in [e for _, e in today[1:]]):
        return today[0][1]
    return old

pages, bases = {}, {}
for line in open(f"{dumps}/ProtoSlavic.jsonl"):
    d = json.loads(line); name = d["word"].strip("*")
    gloss = next((g for sense in d.get("senses", []) for g in sense.get("glosses", [])), "")
    pages.setdefault(name, gloss)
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
        form, pos, etymon, roots = line.rstrip("\n").split("\t")
        built[form, pos, etymon] = set(roots.split())

rows, dropped = [], []
for etymon, found in inherited.items():
    if not etymon: continue
    word, pos, langs, english = found[0]
    level, name = tier(langs), re.sub(r"#.*", "", etymon).strip("*")
    if level > 3 or word.startswith("-") or word.endswith("-"): continue
    gloss = meaning(word, pages.get(name, ""), english, pos)
    if not gloss: continue
    if built.get((word, pos, etymon), set()) & {f"*{b}" for b in above(name)}:
        dropped.append(word); continue
    rows.append((level, word.lower(), word, pos, gloss, etymon))
rows.sort()
with open(f"{crate}/src/roots.tsv", "w") as f:
    for level, _, word, pos, gloss, etymon in rows: f.write(f"{word}\t{pos}\t{gloss}\t{level}\t{etymon}\n")
print(f"{len(rows)} roots, {len(dropped)} built from others: {' '.join(dropped[:60])}")

# The words these roots must rebuild: attested in all of East Slavic, with their family.
kin = {}
for name in os.listdir(f"{out}/site-data/stations/etymons"):
    for key, page in json.load(open(f"{out}/site-data/stations/etymons/{name}")).items():
        if key.startswith("sla-pro:"):
            for w in page.get("w", []): kin.setdefault(page["f"].strip("*"), set()).add((w["w"], w["p"]))
family = {}
for r in rows:
    name = re.sub(r"#.*", "", r[5]).strip("*")
    for w in kin.get(name, set()) | {(r[2], r[3])}: family.setdefault(w, []).append(r[5])
with open(f"{crate}/tests/words.tsv", "w") as f:
    for (word, pos), found in sorted(entries.items()):
        langs = set().union(*(row[2] for row in found))
        if not EAST <= langs or pos not in POS | {"adv"}: continue
        english = sorted({e for row in found for e in row[3]})[:6]
        f.write(f"{word}\t{pos}\t{' '.join(family.get((word, pos), []))}\t{', '.join(english)}\n")
