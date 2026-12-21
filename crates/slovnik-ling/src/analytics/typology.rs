//! Tipologiczeskoje sravnjenije jazykov, razmjery rusinskih paradigmov (§11) i
//! razmjer avtomatogo, kotoryj po citatnoj formi oprjedjeljajet klass slovogo.
use super::*;
use ruthenian_core::{Case, Noun, Number};

/// Tipologiczeskij profilj odinogo jazykogo.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LanguageProfile {
    /// Nazvanije jazykogo.
    pub language: String,
    /// Czislo padjezzov suszczestvitjeljnogo; nolj znaczit, czto padjezzov nje jest.
    pub noun_cases: usize,
    /// Czislo czislov suszczestvitjeljnogo.
    pub noun_numbers: usize,
    /// Czislo rodov; nolj znaczit, czto rodogo nje jest.
    pub genders: usize,
    /// Jest li v jazyci artiklj.
    pub articles: bool,
    /// Vid udarjenijego: postojannoje ili podvizznoje.
    pub stress: String,
    /// Czislo jaczejkov paradigmy: padjezzi × czisla.
    pub noun_slots: usize,
}
/// Razmjer paradigmy odinogo rusinskogo suszczestvitjeljnogo.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct NounSize {
    /// Citatnaja forma.
    pub lemma: String,
    /// §11 skladyvajet czisla razlicznyh formov v kazzdom czisli; vsjeh
    /// razlicznyh formov vmjestje mozzet bytj nje tak mnogo.
    pub by_number: Vec<usize>,
    /// Summa po czislam, kak v §11.
    pub section_11_total: usize,
    /// Czislo razlicznyh formov v vsjej paradigmi.
    pub distinct_forms: usize,
    /// Dolja jaczejkov, kotoryje povtorjajut druguju formu.
    pub syncretism: f64,
}
/// Tablica jazykov i tablica rusinskih suszczestvitjeljnyh.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TypologyTable {
    /// Profili jazykov.
    pub languages: Vec<LanguageProfile>,
    /// Razmjery czetyrjeh obrazjecovyh paradigmov: `dom`, `okno`, `zzena`, `noczj'`.
    pub ruthenian_nouns: Vec<NounSize>,
}

/// Sravnivajet produktivnyje kategorijy suszczestvitjeljnogo (bjez padjezzogo
/// mjestoimjenijev, bjez krajevyh padjezzov, bjez ostatokov dvojstvjennogo
/// czislogo i bjez anglijskogo frazovogo pritjazzatjeljnogo pokazatjeljego).
/// Nolj znaczit, czto protivopostavljenijego nje jest.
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

/// Razmjer avtomatogo.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MachineSize {
    /// Czislo dostizzimyh sostojanijev, vkljuczaja vyhody.
    pub states: usize,
    /// Czislo oprjedjeljenyh pjerjehodov.
    pub transitions: usize,
    /// Czislo sostojanijev-vyhodov, to jest klassov.
    pub classes: usize,
}
/// Sravnjenije avtomatov, kotoryje oprjedjeljajut klass slovogo.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct FstComplexityReport {
    /// Rusinskije suszczestvitjeljnyje: sklonjenije po citatnoj formi.
    pub ruthenian_nouns: MachineSize,
    /// Rusinskije glagoly: klass po citatnoj formi.
    pub ruthenian_verbs: MachineSize,
    /// Russkije suszczestvitjeljnyje: 8 gotovyh mjetkov tipov.
    pub russian_nouns: MachineSize,
    /// Russkije glagoly: 16 gotovyh mjetkov tipov.
    pub russian_verbs: MachineSize,
    /// Czto jest sosczitano i czego avtomat nje opisyvajet.
    pub scope: String,
}

// A deterministic partial transducer; stop at the first output. On valid
// lowercased citations scan right-to-left, using # as left boundary.
/// Sostojanije djetjerminirovanogo czasticznogo avtomatogo. Avtomat czitajet
/// citatnuju formu v malyh bukvah sprava naljevo i konczajet na pjervom vyhodi;
/// `#` jest ljevaja granica slovogo.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum State {
    /// Naczaljnoje sostojanije.
    Start,
    /// Jest proczitan konjecznyj znak citaty `'`.
    Marked,
    /// Jest proczitano `j` infinitivogo; polje govorit, jest li slovo otmjeczeno
    /// znakom `'`.
    T(bool),
    /// Jest proczitano `tj`; sljedujuszczaja bukva rjeszajet klass.
    Stem(bool),
    /// Jest proczitano `atj`.
    A(bool),
    /// Jest proczitano `vatj`; `o` dajet klass 2 (`-ovatj`).
    O(bool),
    /// Jest proczitano `utj`; `n` dajet klass 3 (`-nutj`).
    U,
    /// Jest proczitano `etj`; `j` dajet `-jetj`.
    E,
    /// Jest proczitano `itj`. Avtomat smotrit, jest li v osnovi glasnyj: bjez
    /// glasnogo klass 1, s glasnym klass 4.
    Vowel,
    /// Jest proczitano `jetj`: bjez glasnogo v osnovi klass 1, s glasnym klass 5.
    VowelE,
    /// Vyhod: nomjer sklonjenijego ili klassogo.
    Class(u8),
}
use State::*;
/// Pjerjehod avtomatogo po odinoj bukvi; `verb` vybirajet avtomat glagolov ili
/// suszczestvitjeljnyh. `None` znaczit, czto pjerjehodogo nje jest.
///
/// Suszczestvitjeljnoje: `-a` dajet sklonjenije I, `-j` s znakom `'` dajet
/// sklonjenije III, vsje ostaljnoje dajet sklonjenije II (§3.2). Glagol: klass
/// rjeszajet okonczanije infinitivogo, a `-atj` s znakom `'` jest klass 6 (§7.3).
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
/// Obhodit vsje dostizzimyje sostojanija i sczitajet sostojanija, pjerjehody i
/// vyhody.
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
/// Russkij klass v obszczem nje jest prjedskazujem po odinomu napisaniju.
/// Potomu dlja russkogo jazykogo funkcija sczitajet avtomat, kotoryj czitajet
/// gotovyje mjetki tipov, a nje vymyszlenyj russkij slovarj.
pub fn analyze_morph_complexity() -> FstComplexityReport {
    let citation = |verb| measure("abcdefghijklmnopqrstuvwxyz'#", |s, c| step(s, c, verb));
    let tags = |alphabet| measure(alphabet, |s, c| (s == Start).then_some(Class(c as u8)));
    FstComplexityReport{ruthenian_nouns:citation(false),ruthenian_verbs:citation(true),russian_nouns:tags("12345678"),russian_verbs:tags("123456789ABCDEFG"),scope:"Reachable states including outputs; defined character arcs. Ruthenian: valid lower-case reversed citations over a-z, apostrophe, # boundary. Russian: supplied Zaliznyak class tags (one symbol per type), not spelling prediction. Compare class inventories only; machine sizes depend on encoding. No stress, lexicon or realization.".into()}
}
