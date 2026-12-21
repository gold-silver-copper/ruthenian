//! Predict unseen §2.1 families, with and without the two citation cues.
#![forbid(unsafe_code)]

mod corpus;
use corpus::{Cell, Pos, Word, bare, held};
use flexion::{Known, Orthography};
use flexion_learn::{
    Entry,
    learn::{self, Shape},
};
use serde::Serialize;
use std::{collections::BTreeMap, io::BufRead};

#[derive(Serialize)]
pub struct Report {
    pub baselines: BTreeMap<&'static str, BTreeMap<&'static str, f64>>,
    baseline_note: &'static str,
    method: &'static str,
    pub results: BTreeMap<String, Comparison>,
}

#[derive(Serialize)]
pub struct Comparison {
    pub unreadable_lemmas: usize,
    pub complete_noun_tables: usize,
    pub citation_marked: Score,
    pub bare_surface: Score,
    pub gain_percentage_points: Option<f64>,
}

#[derive(Default, Serialize)]
pub struct Score {
    pub train_words: usize,
    pub train_keys: usize,
    pub distinct_training_columns: usize,
    pub held_out_words: usize,
    pub held_out_forms: usize,
    pub top1_correct: usize,
    pub top3_correct: usize,
    pub top1_accuracy: Option<f64>,
    pub top3_accuracy: Option<f64>,
    pub all_cells_right_words: usize,
    pub all_cells_right_rate: Option<f64>,
    pub learned_sound_laws: usize,
    pub rules: Vec<String>,
    pub irregular_lines: usize,
    pub miss_audit: BTreeMap<&'static str, Group>,
}

#[derive(Default, Serialize)]
pub struct Group {
    pub count: usize,
    pub witnesses: Vec<Witness>,
}

#[derive(Serialize)]
pub struct Witness {
    lemma: String,
    cell: String,
    expected: String,
    predicted: Option<String>,
    confidence: Option<f32>,
    explanation: String,
}

fn percent(ok: usize, total: usize) -> Option<f64> {
    (total != 0).then(|| 100.0 * ok as f64 / total as f64)
}

fn toggle_capital(word: &str) -> String {
    let mut result = word.to_owned();
    if let Some(first) = result.get_mut(..1) {
        if first.starts_with(char::is_uppercase) {
            first.make_ascii_lowercase();
        } else {
            first.make_ascii_uppercase();
        }
    }
    result
}

fn diagnose(
    word: &Word,
    cell: Cell,
    expected: &str,
    predicted: Option<&str>,
    marked: bool,
    support: usize,
) -> (&'static str, String) {
    let lemma = &word.lemma;
    let regular = cell.form(lemma);
    if regular != expected {
        return (
            "spec_edge",
            format!(
                "Korpus raszhoditsja s jadrom ({regular}); provjertje istocznik ili gjenerator."
            ),
        );
    }
    if bare(lemma) == "bytj" && matches!(cell, Cell::Imperative(..)) {
        return (
            "spec_edge",
            "§7.9 suppljetivnoje povjelitjeljnoje bud-.".into(),
        );
    }
    // Only attribute a miss to a lost bit when flipping that bit actually
    // produces the predicted answer. Never infer ambiguity from rarity alone.
    if !marked {
        let alternate = lemma
            .strip_suffix('\'')
            .map(str::to_owned)
            .unwrap_or_else(|| format!("{lemma}'"));
        for (reason, other) in [
            ("animacy_ambiguity", toggle_capital(lemma)),
            ("class_mark_ambiguity", alternate),
        ] {
            if predicted == Some(cell.form(&other).as_str()) {
                return (
                    reason,
                    format!(
                        "Prjedskazanije sovpadajet s §2.1 variantom {other}, tozzdjestvjennym bjez znaka."
                    ),
                );
            }
        }
    }
    if support < 3 {
        (
            "rare_pattern",
            format!("Tolko {support} obuczajuszczih kljuczej imjejut ti zze dva posljednih znaka."),
        )
    } else {
        (
            "learner_limit",
            format!(
                "Jadro stroit cjelj; pjervoje pravilo osziblosj pri {support} shozzih kljuczah."
            ),
        )
    }
}

// Flexion considers pairs of columns. Refine an equivalence partition on
// training rows only, fitting one model per distinct column. Keep every
// test cell, even if a syncretism observed in training breaks.
fn columns(width: usize, teaching: &BTreeMap<String, &Word>) -> Vec<usize> {
    let mut ids = vec![0; width];
    for word in teaching.values() {
        let mut groups = BTreeMap::new();
        for (id, form) in ids.iter_mut().zip(&word.forms) {
            let next = groups.len() + 1; // zero is reserved for the citation
            *id = *groups.entry((*id, form)).or_insert(next);
        }
    }
    ids
}

fn format_rule_qru(rule: &str) -> String {
    rule.replace(" after ", " poslje ")
        .replace(" before ", " pjerjed ")
        .replace("(the nearest ", "(blizzajsszij ")
        .replace(" of ", " ot ")
        .replace(" or ", " ili ")
        .replace(" and ", " i ")
        .replace("none", "pust")
        .replace("other", "inoje")
        .replace("left", "sljeva")
        .replace("right", "sprava")
}

fn score(pos: Pos, words: &[Word], marked: bool) -> Result<Score, String> {
    let cells = pos.cells();
    let (test, train): (Vec<_>, Vec<_>) = words.iter().partition(|w| held(pos, &w.lemma));
    if train.is_empty() {
        return Err(format!("{pos:?}: no readable training words"));
    }
    let input = |w: &Word| {
        if marked {
            w.lemma.clone()
        } else {
            bare(&w.lemma)
        }
    };
    let mut teaching = BTreeMap::new();
    for &word in &train {
        teaching.entry(input(word)).or_insert(word);
    }
    let ids = columns(cells.len(), &teaching);
    let mut names = vec!["citation".into()];
    let mut representatives = Vec::new();
    for (i, (&id, cell)) in ids.iter().zip(&cells).enumerate() {
        if id == names.len() {
            names.push(cell.name());
            representatives.push(i);
        }
    }
    let animacy = marked && pos == Pos::Noun;
    let width = u16::try_from(names.len()).map_err(|e| e.to_string())?;
    let shape = Shape {
        cells: names.len(),
        lemma_cell: Some(0),
        capitalized: false,
        inherent: if animacy { vec![2] } else { vec![] },
        coordinates: (0..width).map(|i| vec![0, i]).collect(),
        max_words: None,
        names,
        marks: None,
        part: format!("{pos:?}").to_ascii_lowercase(),
        parts: vec![],
        closed: false,
        stated_length: "",
        relatives: vec![],
    };
    let orthography = Orthography {
        case: None,
        vowels: "aeiouyAEIOUY",
        ..Default::default()
    };

    let animate = |w: &Word| animacy && w.lemma.starts_with(char::is_uppercase);
    let suffix = |key: &str| key.chars().rev().take(2).collect::<String>();
    let mut support = BTreeMap::new();
    let entries: Vec<_> = teaching
        .into_iter()
        .enumerate()
        .map(|(order, (key, word))| {
            *support.entry(suffix(&key)).or_insert(0) += 1;
            // Carry title case through the training table as a reversible spelling
            // convention: don't force the suffix learner to rewrite the initial.
            let forms = representatives
                .iter()
                .filter_map(|&i| word.forms.get(i))
                .map(|f| {
                    vec![if animate(word) {
                        toggle_capital(f)
                    } else {
                        f.clone()
                    }]
                });
            Entry {
                cells: std::iter::once(vec![key.clone()]).chain(forms).collect(),
                full: key.clone(),
                lemma: key.clone(),
                key,
                order,
                inherent: if animacy {
                    vec![u8::from(animate(word))]
                } else {
                    vec![]
                },
                ..Default::default()
            }
        })
        .collect();
    let fit = learn::learn(orthography, &shape, &entries, Default::default())?;
    let mut result = Score {
        train_words: train.len(),
        train_keys: entries.len(),
        distinct_training_columns: representatives.len(),
        held_out_words: test.len(),
        irregular_lines: fit.irregular.len(),
        learned_sound_laws: fit.laws.len(),
        rules: fit
            .laws
            .iter()
            .map(|l| format_rule_qru(&l.to_string()))
            .collect(),
        ..Default::default()
    };
    for word in test {
        let key = input(word);
        let features = [(0, u8::from(animate(word)))];
        let known = Known {
            inherent: if animacy { &features } else { &[] },
            ..Default::default()
        };
        let count = support.get(&suffix(&key)).copied().unwrap_or_default();
        let mut perfect = true;
        for (&id, (&cell, expected)) in ids.iter().zip(cells.iter().zip(&word.forms)) {
            let best = fit.grammar.best_candidate(&key, id, &known);
            let top = fit.grammar.candidates(&key, id, &known);
            result.held_out_forms += 1;
            if top
                .iter()
                .take(3)
                .any(|c| c.form.eq_ignore_ascii_case(expected))
            {
                result.top3_correct += 1;
            }
            let predicted = best.as_ref().map(|c| c.form.to_ascii_lowercase());
            if predicted.as_ref() == Some(expected) {
                result.top1_correct += 1;
                continue;
            }
            perfect = false;
            let (reason, explanation) =
                diagnose(word, cell, expected, predicted.as_deref(), marked, count);
            let group = result.miss_audit.entry(reason).or_default();
            group.count += 1;
            if group.witnesses.len() < 50 {
                group.witnesses.push(Witness {
                    lemma: word.lemma.clone(),
                    cell: cell.name(),
                    expected: expected.clone(),
                    predicted,
                    confidence: best.map(|c| c.probability),
                    explanation,
                });
            }
        }
        result.all_cells_right_words += usize::from(perfect);
    }
    result.top1_accuracy = percent(result.top1_correct, result.held_out_forms);
    result.top3_accuracy = percent(result.top3_correct, result.held_out_forms);
    result.all_cells_right_rate = percent(result.all_cells_right_words, result.held_out_words);
    Ok(result)
}

/// Evaluate each supported part present. Rates are null for empty test splits.
pub fn evaluate_corpus(reader: impl BufRead, max_per_pos: Option<usize>) -> Result<Report, String> {
    let corpus = corpus::read(reader, max_per_pos)?;
    if corpus.is_empty() {
        return Err("no qru nouns, adjectives or verbs".into());
    }
    let mut results = BTreeMap::new();
    for (pos, bucket) in corpus {
        let citation_marked = score(pos, &bucket.words, true)?;
        let bare_surface = score(pos, &bucket.words, false)?;
        let gain_percentage_points = citation_marked
            .top1_accuracy
            .zip(bare_surface.top1_accuracy)
            .map(|(m, b)| m - b);
        results.insert(
            format!("{pos:?}").to_ascii_lowercase(),
            Comparison {
                citation_marked,
                bare_surface,
                gain_percentage_points,
                unreadable_lemmas: bucket.unreadable,
                complete_noun_tables: bucket.complete_tables,
            },
        );
    }
    let baseline = |n, a, v| BTreeMap::from([("noun", n), ("adjective", a), ("verb", v)]);
    Ok(Report {
        results,
        baselines: BTreeMap::from([
            ("Russkij", baseline(94.76, 99.84, 96.26)),
            ("Poljskij", baseline(93.56, 99.86, 97.05)),
            ("Anglijskij", baseline(97.17, 96.53, 97.77)),
        ]),
        baseline_note: "Orientir fljeksiji c8d1a9fd: tocznostj pjervoj formy po slovam, raznyje korpusy i nabory form.",
        method: "Razdjeljenije po heszu korjenja (mod 10 == 9 na kontrolj). Ocenivajutsja vsje kletki paradigmy; tozzdjestvjennyje stolbcy obuczajutsja odnoj modjeljju. Orfografija sohranjajet rjegistr, ocenka v strocznom vidje. Otmjeczennyje suszczestvitjeljnyje pjerjedajut naczaljnyj rjegistr oduszjevljjennosti i konjecznyj apostrof.",
    })
}

#[cfg(test)]
mod tests;
