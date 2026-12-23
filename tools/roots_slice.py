#!/usr/bin/env python3
"""Emits the root list of `crates/ruthenian` and its coverage words from a built dictionary.

    tools/roots_slice.py OUT_DIR N

OUT_DIR is an output of `slovnik-compile`. Tier 1 is an inherited word alive in Russian, Ukrainian
and Belarusian and in West and South Slavic. The N largest families are taken, by a rule only.
"""
import json, os, re, sys

out, limit = sys.argv[1], int(sys.argv[2])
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

rows = []
for r in json.load(open(f"{out}/site-data/stations/roots.json"))["roots"]:
    page = json.load(open(f"{out}/site-data/stations/roots/{r['file']}.json"))
    page = page if page.get("root", {}).get("id") == r["id"] else None
    for word, pos, langs, english in inherited.get(r["id"], []) + inherited.get(r["citation"], []):
        rows.append((tier(langs), -r["words"], word, pos, meaning(word, r["gloss"], english, pos), r, page))
        break
rows.sort(key=lambda x: x[:3])
rows = [r for r in rows if r[4]][:limit]
with open(f"{crate}/src/roots.tsv", "w") as f:
    for t, _, word, pos, gloss, r, _ in rows: f.write(f"{word}\t{pos}\t{gloss}\t{t}\t{r['citation']}\n")

# The words these roots must rebuild: attested in all of East Slavic, with their family.
kin = {}
for name in os.listdir(f"{out}/site-data/stations/etymons"):
    for key, page in json.load(open(f"{out}/site-data/stations/etymons/{name}")).items():
        if key.startswith("sla-pro:"):
            for w in page.get("w", []): kin.setdefault(page["f"].strip("*"), set()).add((w["w"], w["p"]))
mine = {(r[2], r[3]): r[5]["citation"] for r in rows}
family = {}
for r in rows:
    for w in kin.get(r[5]["citation"].strip("*"), ()): family.setdefault(w, []).append(r[5]["citation"])
with open(f"{crate}/tests/words.tsv", "w") as f:
    for (word, pos), found in sorted(entries.items()):
        langs = set().union(*(row[2] for row in found))
        if not EAST <= langs or pos not in POS | {"adv"}: continue
        english = sorted({e for row in found for e in row[3]})[:6]
        f.write(f"{word}\t{pos}\t{' '.join(family.get((word, pos), []))}\t{', '.join(english)}\n")
