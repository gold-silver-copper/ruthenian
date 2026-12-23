//! Korjenjy, jazze biblioteka strojit iz drugih korjenjev: vhod dlja `tools/roots.py`.
use ruthenian::{Pos, read, roots};

fn main() {
    let all = roots();
    let lines: Vec<String> = std::thread::scope(|scope| {
        let runs: Vec<_> = (0..6)
            .map(|i| {
                scope.spawn(move || {
                    let mut out = Vec::new();
                    for root in all.iter().skip(i).step_by(6) {
                        let from: Vec<String> = read(root.form)
                            .iter()
                            .filter(|w| w.root() != root && w.class().pos == root.pos)
                            .map(|w| {
                                let steps = w.affixes();
                                let seen = steps.iter().filter(|a| !a.shape.is_empty()).count();
                                format!(
                                    "{}|{}|{}|{seen}",
                                    w.root().form,
                                    w.root().etymon,
                                    steps.len()
                                )
                            })
                            .collect();
                        let pos = match root.pos {
                            Pos::Verb => "verb",
                            Pos::Adjective => "adj",
                            _ => "noun",
                        };
                        if !from.is_empty() {
                            out.push(format!(
                                "{}\t{pos}\t{}\t{}",
                                root.form,
                                root.etymon,
                                from.join(" ")
                            ));
                        }
                    }
                    out
                })
            })
            .collect();
        runs.into_iter()
            .filter_map(|run| run.join().ok())
            .flatten()
            .collect()
    });
    println!("{}", lines.join("\n"));
}
