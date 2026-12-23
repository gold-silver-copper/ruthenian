//! Desjatj prjedlozzenijev iz malogo vhodogo: `cargo run -p ruthenian --example sentences`.
use ruthenian::{Notation, notation, write, write_out};

fn main() {
    let given: Vec<String> = std::env::args().skip(1).collect();
    let ten = [
        "(vjedsti ja (Korova molod))",
        "(datj Bog (komu (Rob dobr)) (gorod bjel))",
        "(pjetj (baba mn) (v (gorod nov izv)))",
        "(nje pitj (Koza czern) dozzdzz)",
        "(byl kradsti on (Byk bjel))",
        "(vjedjetj ja (czto (ljubitj on ona)))",
        "(ljubitj ja (kniga (czitatj Bratr izze)))",
        "(spatj (Kot czern 3))",
        "(poczemu vidjetj ty (zvjezda mal))",
        "(! kladsti (kniga jedin) (na> stol))",
    ];
    let all: Vec<&str> = if given.is_empty() {
        ten.to_vec()
    } else {
        given.iter().map(String::as_str).collect()
    };
    for source in all {
        // Glavn zapis jest rusinskij; anglijskij, jesli rusinskij nje znajet slovov.
        let known = |n| notation::read(source, n).unknown.len();
        let which = match known(Notation::Ruthenian) <= known(Notation::English) {
            true => Notation::Ruthenian,
            false => Notation::English,
        };
        let s = write_out(source, which);
        println!(
            "{source}\n  {}\n  tree:  {}\n  words: {}",
            s.text,
            write(&notation::read(source, which).clause),
            s.literal
        );
        for r in s.why {
            println!(
                "  {} {:?} = {}: {}",
                r.node,
                r.feature,
                r.left.join("/"),
                r.because
            );
        }
        for a in s.open {
            println!("  OPEN {} {:?}: took {}", a.node, a.feature, a.taken);
            for (name, text) in a.others {
                println!("       {name}: {text}");
            }
        }
        for c in s.clashes {
            println!("  CLASH {} {:?}: refused {}", c.node, c.feature, c.refused);
        }
        if !s.unknown.is_empty() {
            println!("  UNKNOWN {}", s.unknown.join(", "));
        }
        println!();
    }
}
