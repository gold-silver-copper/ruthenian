//! Rozbor slovogo i jego smysl: `cargo run --release -p ruthenian --example define -- rozumnyj`.
use ruthenian::{Pos, plain, read};

fn main() {
    for text in std::env::args().skip(1) {
        println!("{text}");
        let words = read(&text);
        if words.is_empty() {
            println!("  no root and no law gives this word");
        }
        for word in words.iter().take(4) {
            let class = word.class();
            let kind = match (class.pos, class.animate) {
                (Pos::Noun, true) => {
                    format!("{:?}, animate", class.gender).to_lowercase() + " noun"
                }
                (Pos::Noun, false) => format!("{:?}", class.gender).to_lowercase() + " noun",
                (pos, _) => format!("{pos:?}").to_lowercase(),
            };
            let root = word.root();
            let path: Vec<String> = word
                .affixes()
                .iter()
                .map(|a| match (a.shape, a.prefix) {
                    ("", _) => "(bare)".into(),
                    (shape, true) => format!("{shape}-"),
                    (shape, false) => format!("-{shape}"),
                })
                .collect();
            println!("  {}  \"{}\"", word.lemma(), word.mean().english());
            println!(
                "      {kind}; root {} \"{}\" (tier {}, {}) {}",
                root.form,
                root.gloss,
                root.tier,
                root.etymon,
                path.join(" ")
            );
            if let Some((.., gloss)) = ruthenian::today()
                .iter()
                .find(|t| plain(t.0, t.1) == plain(&word.lemma(), class.pos) && t.1 == class.pos)
            {
                println!("      today it means \"{gloss}\"");
            }
            for other in word.meanings().iter().skip(1).take(2) {
                println!("      or: {}", other.english());
            }
        }
    }
}
