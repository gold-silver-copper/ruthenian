//! Pokrytije: koliko slovov dajut korjenjy i zakony, i koliko dajut slucajnyje slova.
use ruthenian::{Pos, plain, read, roots};
use std::collections::BTreeSet;

fn scrambled(word: &str, salt: usize) -> String {
    // Soglasnyje i glasnyje mjenjajut mjesta mjezzdu soboj: forma ostajet slavjanska.
    let chars: Vec<char> = word.chars().collect();
    let vowel = |c: char| "aeiouy".contains(c);
    let mut pools = [Vec::new(), Vec::new()];
    for &c in &chars {
        pools[usize::from(vowel(c))].push(c);
    }
    for pool in &mut pools {
        let n = pool.len();
        for i in (1..n).rev() {
            pool.swap(i, (i * 7 + salt * 3 + n) % (i + 1));
        }
    }
    chars
        .iter()
        .map(|&c| pools[usize::from(vowel(c))].pop().unwrap_or(c))
        .collect()
}

/// Rjezuljtat odinoj czasti spiska.
#[derive(Default)]
struct Score {
    all: [usize; 4],
    hit: [usize; 4],
    kin: usize,
    stored: usize,
    noise: usize,
    noise_hit: usize,
    missed: Vec<String>,
    odd: Vec<String>,
}

const POS: [Pos; 4] = [Pos::Noun, Pos::Verb, Pos::Adjective, Pos::Adverb];

fn score(lines: &[&str], known: &BTreeSet<&str>, whole: bool) -> Score {
    let mut s = Score::default();
    for line in lines {
        let cells: Vec<&str> = line.split('\t').collect();
        let [word, pos, family, english] = cells[..] else {
            continue;
        };
        let ours = family.split(' ').any(|f| known.contains(f));
        if !whole && !ours {
            continue;
        }
        let kind = match pos {
            "noun" => 0,
            "verb" => 1,
            "adj" => 2,
            _ => 3,
        };
        let find = |text: &str| -> Vec<_> {
            read(text)
                .into_iter()
                .filter(|w| w.class().pos == POS[kind])
                .collect()
        };
        s.all[kind] += 1;
        if kind == 3 && ruthenian::closed().iter().any(|w| w.spell() == word) {
            s.hit[kind] += 1;
            continue;
        }
        let terms = find(word);
        let right = terms
            .iter()
            .any(|w| family.split(' ').any(|f| f == w.root().etymon));
        s.kin += usize::from(right);
        s.stored += usize::from(terms.iter().any(|w| w.affixes().is_empty()));
        match terms.first() {
            Some(_) if right || whole => s.hit[kind] += 1,
            _ => s.missed.push(format!("{word} ({english})")),
        }
        if let (Some(term), false) = (terms.first(), right) {
            let path: Vec<_> = term.affixes().iter().map(|a| a.shape).collect();
            s.odd
                .push(format!("{word} < {} {path:?}", term.root().form));
        }
        let fake = scrambled(&plain(word, POS[kind]), 1);
        if fake != plain(word, POS[kind]) {
            s.noise += 1;
            s.noise_hit += usize::from(!find(&fake).is_empty());
        }
    }
    s
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (show, whole) = (
        args.iter().any(|a| a == "show"),
        args.iter().any(|a| a == "all"),
    );
    let known: BTreeSet<&str> = roots().iter().map(|r| r.etymon).collect();
    let lines: Vec<&str> = include_str!("../tests/words.tsv").lines().collect();
    let parts: Vec<Vec<&str>> = (0..6)
        .map(|i| lines.iter().skip(i).step_by(6).copied().collect())
        .collect();
    let scores: Vec<Score> = std::thread::scope(|scope| {
        let runs: Vec<_> = parts
            .iter()
            .map(|part| scope.spawn(|| score(part, &known, whole)))
            .collect();
        runs.into_iter().filter_map(|run| run.join().ok()).collect()
    });
    let sum = |f: &dyn Fn(&Score) -> usize| scores.iter().map(f).sum::<usize>();
    let share = |a: usize, b: usize| 100.0 * a as f64 / b.max(1) as f64;
    let (hit, all) = (sum(&|s| s.hit.iter().sum()), sum(&|s| s.all.iter().sum()));
    println!(
        "{} roots; covered {hit}/{all} = {:.1}%",
        roots().len(),
        share(hit, all)
    );
    for (i, name) in ["noun", "verb", "adj", "adv"].iter().enumerate() {
        let (h, a) = (sum(&|s| s.hit[i]), sum(&|s| s.all[i]));
        println!("  {name:5} {h}/{a} = {:.1}%", share(h, a));
    }
    let stored = sum(&|s| s.stored);
    println!(
        "  stored as roots {stored}, built {} of {} others = {:.1}%",
        hit - stored.min(hit),
        all - stored,
        share(hit - stored.min(hit), all - stored)
    );
    println!("from a root its etymology names: {}", sum(&|s| s.kin));
    let (h, n) = (sum(&|s| s.noise_hit), sum(&|s| s.noise));
    println!("control, scrambled words: {h}/{n} = {:.1}%", share(h, n));
    if show {
        let list = |f: &dyn Fn(&Score) -> &Vec<String>| {
            scores
                .iter()
                .flat_map(f)
                .cloned()
                .collect::<Vec<_>>()
                .join("; ")
        };
        println!(
            "missed: {}\nother root: {}",
            list(&|s| &s.missed),
            list(&|s| &s.odd)
        );
    }
}
