//! Slova odinogo korjenjego s tolkovanijem: `cargo run -p ruthenian --example family -- bitj`.
use ruthenian::{read, roots};

fn main() {
    let names: Vec<String> = std::env::args().skip(1).collect();
    for name in names {
        for root in roots().iter().filter(|r| r.form == name) {
            println!(
                "{}  \"{}\"  {}  tier {}",
                root.form, root.gloss, root.etymon, root.tier
            );
            for line in include_str!("../tests/words.tsv").lines() {
                let cells: Vec<&str> = line.split('\t').collect();
                let [word, _, family, english] = cells[..] else {
                    continue;
                };
                if !family.split(' ').any(|f| f == root.etymon) {
                    continue;
                }
                if let Some(term) = read(word)
                    .into_iter()
                    .find(|w| w.root() == root && !w.affixes().is_empty())
                {
                    let path: Vec<&str> = term
                        .affixes()
                        .iter()
                        .map(|a| if a.shape.is_empty() { "∅" } else { a.shape })
                        .collect();
                    println!(
                        "  {:18} {:42} [{}]   really: {english}",
                        term.lemma(),
                        term.mean().english(),
                        path.join(" ")
                    );
                }
            }
        }
    }
}
