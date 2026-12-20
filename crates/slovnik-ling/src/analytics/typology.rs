use super::*;
use ruthenian_core::{Case, Noun, Number};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LanguageProfile {
    pub language: String,
    pub noun_cases: usize,
    pub noun_numbers: usize,
    pub genders: usize,
    pub articles: bool,
    pub stress: String,
    pub noun_slots: usize,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct NounSize {
    pub lemma: String,
    /// §11 sums within-number inventories; pooled forms may be fewer.
    pub by_number: Vec<usize>,
    pub section_11_total: usize,
    pub distinct_forms: usize,
    pub syncretism: f64,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TypologyTable {
    pub languages: Vec<LanguageProfile>,
    pub ruthenian_nouns: Vec<NounSize>,
}

/// Contrast productive noun categories (exclude pronoun case, marginal cases,
/// relic duals and English phrasal possessive). Zero means no opposition.
pub fn typology_profile() -> TypologyTable {
    let cases = Case::ALL.len();
    let numbers = Number::ALL.len();
    let languages = [
        ("Ruthenian", cases, numbers, 3, false, "fixed"),
        ("Russian", 6, 2, 3, false, "mobile"),
        ("Ukrainian", 7, 2, 3, false, "mobile"),
        ("Belarusian", 6, 2, 3, false, "mobile"),
        ("Polish", 7, 2, 3, false, "predominantly penultimate"),
        ("Old Church Slavonic", 7, 3, 3, false, "mobile"),
        ("English", 0, 2, 0, true, "variable"),
        ("Prost Slovo", 0, 0, 0, false, "unspecified"),
    ]
    .into_iter()
    .map(
        |(language, noun_cases, noun_numbers, genders, articles, stress)| LanguageProfile {
            language: language.into(),
            noun_cases,
            noun_numbers,
            genders,
            articles,
            stress: stress.into(),
            noun_slots: noun_cases.max(1) * noun_numbers.max(1),
        },
    )
    .collect();
    let ruthenian_nouns = ["dom", "okno", "zzena", "noczj'"]
        .into_iter()
        .map(|lemma| {
            let forms = Noun::new(lemma).paradigm();
            let by_number = Number::ALL
                .map(|n| {
                    forms
                        .iter()
                        .filter(|(_, num, _)| *num == n)
                        .map(|(_, _, s)| s)
                        .collect::<BTreeSet<_>>()
                        .len()
                })
                .to_vec();
            let distinct_forms = forms
                .iter()
                .map(|(_, _, s)| s)
                .collect::<BTreeSet<_>>()
                .len();
            NounSize {
                lemma: lemma.into(),
                section_11_total: by_number.iter().sum(),
                by_number,
                distinct_forms,
                syncretism: 1. - ratio(distinct_forms, forms.len()),
            }
        })
        .collect();
    TypologyTable {
        languages,
        ruthenian_nouns,
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MachineSize {
    pub states: usize,
    pub transitions: usize,
    pub classes: usize,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct FstComplexityReport {
    pub ruthenian_nouns: MachineSize,
    pub ruthenian_verbs: MachineSize,
    pub russian_nouns: MachineSize,
    pub russian_verbs: MachineSize,
    pub scope: String,
}

// A deterministic partial transducer; stop at the first output. On valid
// lowercased citations scan right-to-left, using # as left boundary.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum State {
    Start,
    Marked,
    T(bool),
    Stem(bool),
    A(bool),
    O(bool),
    U,
    E,
    Vowel,
    VowelE,
    Class(u8),
}
use State::*;
fn step(s: State, c: char, verb: bool) -> Option<State> {
    Some(match s {
        Start if c == '\'' => Marked,
        Start | Marked if !verb => Class(match c {
            'a' => 1,
            'j' if s == Marked => 3,
            _ => 2,
        }),
        Start | Marked if c == 'j' => T(s == Marked),
        T(mark) if c == 't' => Stem(mark),
        Stem(mark) => match c {
            'a' => A(mark),
            'u' => U,
            'i' => Vowel,
            'e' => E,
            _ => Class(1),
        },
        U if c == 'n' => Class(3),
        A(mark) if c == 'v' => O(mark),
        O(_) if c == 'o' => Class(2),
        O(mark) | A(mark) => Class(if mark { 6 } else { 1 }),
        E if c == 'j' => VowelE,
        E | U => Class(1),
        Vowel | VowelE if c == '#' => Class(1),
        Vowel | VowelE if "aeiouy".contains(c) => Class(if s == Vowel { 4 } else { 5 }),
        Vowel | VowelE => s,
        _ => return None,
    })
}
fn measure(alphabet: &str, delta: impl Fn(State, char) -> Option<State>) -> MachineSize {
    let mut pending = vec![Start];
    let mut seen = BTreeSet::from([Start]);
    let mut transitions = 0;
    while let Some(s) = pending.pop() {
        for c in alphabet.chars() {
            if let Some(next) = delta(s, c) {
                transitions += 1;
                if seen.insert(next) {
                    pending.push(next);
                }
            }
        }
    }
    MachineSize {
        states: seen.len(),
        transitions,
        classes: seen.iter().filter(|s| matches!(s, Class(_))).count(),
    }
}
/// Russian classes cannot in general be predicted from bare spelling. Count
/// a decoder for atomic taxonomy labels, not a hypothetical Russian lexicon.
pub fn analyze_morph_complexity() -> FstComplexityReport {
    let citation = |verb| measure("abcdefghijklmnopqrstuvwxyz'#", |s, c| step(s, c, verb));
    let tags = |alphabet| measure(alphabet, |s, c| (s == Start).then_some(Class(c as u8)));
    FstComplexityReport{ruthenian_nouns:citation(false),ruthenian_verbs:citation(true),russian_nouns:tags("12345678"),russian_verbs:tags("123456789ABCDEFG"),scope:"Reachable states including outputs; defined character arcs. Ruthenian: valid lower-case reversed citations over a-z, apostrophe, # boundary. Russian: supplied Zaliznyak class tags (one symbol per type), not spelling prediction. Compare class inventories only; machine sizes depend on encoding. No stress, lexicon or realization.".into()}
}
