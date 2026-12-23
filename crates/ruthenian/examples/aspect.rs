//! Vid i para glagologo: `cargo run --release -p ruthenian --example aspect -- pisatj\' priidti`.
//!
//! `law FILE` dajetje vhod dlja `tools/aspect.py`, a `score FILE` srovnjuje otvjety so slovarjami.
use ruthenian::aspect::{law, repeated, simple, spelled};
use ruthenian::{Aspect, Pos, Word, read};

fn verb(form: &str) -> Option<Word> {
    let mut all: Vec<Word> = read(form)
        .into_iter()
        .filter(|w| w.class().pos == Pos::Verb)
        .take(3)
        .collect();
    // Zapisan glagol jest pjervyj, jako v biblioteci; potom pristavka na glagoli.
    all.sort_by_key(|w| (!matches!(w, Word::Root(_)), law(w).1.is_empty()));
    (!all.is_empty()).then(|| all.swap_remove(0))
}

fn each(lines: &[&str], run: impl Fn(&str) -> Option<String> + Sync) -> Vec<String> {
    std::thread::scope(|scope| {
        let run = &run;
        let runs: Vec<_> = (0..6)
            .map(|i| {
                let own = lines.iter().skip(i).step_by(6);
                scope.spawn(move || own.filter_map(|l| run(l)).collect::<Vec<_>>())
            })
            .collect();
        let done = runs.into_iter().filter_map(|run| run.join().ok());
        done.flatten().collect()
    })
}

fn name(aspect: Aspect) -> &'static str {
    match aspect {
        Aspect::Ongoing => "ongoing",
        Aspect::Finished => "finished",
        Aspect::Both => "both",
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let file = args.get(1).and_then(|f| std::fs::read_to_string(f).ok());
    let lines: Vec<&str> = file.iter().flat_map(|f| f.lines()).collect();
    match args.first().map(String::as_str) {
        Some("law") => {
            let rows = each(&lines, |line| {
                let form = line.split('\t').next()?;
                let word = verb(form)?;
                let (base, prefixes, aspect) = law(&word);
                let again = simple(&base).and_then(|w| repeated(&w));
                let again = again.map(|w| w.lemma()).unwrap_or_default();
                let all = prefixes.join("+");
                let quick = name(spelled(form).1);
                Some(format!(
                    "{form}\t{base}\t{all}\t{}\t{again}\t{quick}",
                    name(aspect)
                ))
            });
            println!("{}", rows.join("\n"));
        }
        Some("score") => {
            let rows = each(&lines, |line| {
                let form = line.split('\t').next()?;
                let word = verb(form)?;
                let own = word.aspect().map(name)?;
                let other = word.partner().map(|w| w.lemma()).unwrap_or_default();
                Some(format!("{line}\t{own}\t{other}"))
            });
            println!("{}", rows.join("\n"));
        }
        _ => {
            for form in &args {
                let Some(word) = verb(form) else {
                    println!("{form}: no such verb");
                    continue;
                };
                let own = word.aspect().map_or("", name);
                let other = word.partner().map(|w| {
                    let aspect = w.aspect().map_or("", name);
                    format!("  pair: {} ({aspect})", w.lemma())
                });
                println!("{} ({own}){}", word.lemma(), other.unwrap_or_default());
            }
        }
    }
}
