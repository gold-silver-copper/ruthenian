//! Pokrytije: koliko slovov dajut korjenjy i zakony, i koliko dajut slucajnyje slova.
use ruthenian::{Pos, plain, read, roots};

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

fn main() {
    let show = std::env::args().nth(1).is_some();
    let known: std::collections::BTreeSet<&str> = roots().iter().map(|r| r.etymon).collect();
    let (mut all, mut hit, mut wrong) = ([0; 4], [0; 4], 0);
    let (mut noise, mut noise_hit, mut other, mut other_hit) = (0, 0, 0, 0);
    let mut missed = Vec::new();
    let mut strangers = Vec::new();
    for (i, line) in include_str!("../tests/words.tsv").lines().enumerate() {
        let cells: Vec<&str> = line.split('\t').collect();
        let [word, pos, family, english] = cells[..] else {
            continue;
        };
        let kind = match pos {
            "noun" => 0,
            "verb" => 1,
            "adj" => 2,
            _ => 3,
        };
        let pos = [Pos::Noun, Pos::Verb, Pos::Adjective, Pos::Adverb][kind];
        let covered = |text: &str| {
            read(text)
                .into_iter()
                .filter(|w| w.class().pos == pos)
                .collect::<Vec<_>>()
        };
        if family.is_empty() {
            if i % 8 == 0 {
                other += 1;
                let found = covered(word);
                if let (Some(term), true) = (found.first(), show) {
                    strangers.push(format!(
                        "{word} < {} {:?}",
                        term.root().form,
                        term.affixes().iter().map(|a| a.shape).collect::<Vec<_>>()
                    ));
                }
                other_hit += usize::from(!found.is_empty());
            }
            continue;
        }
        all[kind] += 1;
        let terms = covered(word);
        let right = terms.iter().any(|w| {
            family
                .split(' ')
                .any(|f| f == w.root().etymon && known.contains(f))
        });
        if right {
            hit[kind] += 1
        } else {
            wrong += usize::from(!terms.is_empty());
            missed.push(format!("{word} ({family}: {english})"));
        }
        for salt in 1..4 {
            let fake = scrambled(&plain(word, pos), salt);
            if fake != plain(word, pos) {
                noise += 1;
                noise_hit += usize::from(!covered(&fake).is_empty());
            }
        }
    }
    let sum = |x: [usize; 4]| x.iter().sum::<usize>();
    let share = |a: usize, b: usize| 100.0 * a as f64 / b.max(1) as f64;
    println!(
        "covered   {}/{} = {:.1}%",
        sum(hit),
        sum(all),
        share(sum(hit), sum(all))
    );
    for (name, i) in [("noun", 0), ("verb", 1), ("adj", 2), ("adv", 3)] {
        println!(
            "  {name:5} {}/{} = {:.1}%",
            hit[i],
            all[i],
            share(hit[i], all[i])
        );
    }
    println!("wrong root only {wrong}");
    println!(
        "control: scrambled {noise_hit}/{noise} = {:.1}%, words of other roots {other_hit}/{other} = {:.1}%",
        share(noise_hit, noise),
        share(other_hit, other)
    );
    if show {
        println!(
            "strangers: {}\nmissed: {}",
            strangers.join("; "),
            missed.join("; ")
        );
    }
}
