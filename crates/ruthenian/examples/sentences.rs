//! Desjatj prjedlozzenijev iz malogo vhodogo: `cargo run -p ruthenian --example sentences`.
use ruthenian::solve;

fn main() {
    let given: Vec<String> = std::env::args().skip(1).collect();
    let ten = [
        "(lead I (cow young))",
        "(give god (to (slave good)) (city white))",
        "(sing (woman many) (in (city the new)))",
        "(not drink (goat black) rain)",
        "(past steal he (bull white))",
        "(will ask we (lord good))",
        "(do put (city one) (on head))",
        "(go they (toward (city whole)))",
        "(cut (woman young) (birch black) (by (arm two)))",
        "(drink (cat two) (of rain))",
    ];
    let all: Vec<&str> = if given.is_empty() {
        ten.to_vec()
    } else {
        given.iter().map(String::as_str).collect()
    };
    for source in all {
        let s = solve(source);
        println!("{source}\n  {}\n  words: {}", s.text, s.literal);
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
