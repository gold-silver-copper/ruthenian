//! Ostorozznyj prjeobrazovatjelj iz russkoga i ukrainska pisjma v rusinskoje;
//! smotrit vpjerjed na odino slovo. Sczitajet toljko kirilliczeskije slova;
//! promjezzutoki kopirujet, kromje promjezzutokogo vnutri slitoj prjevoshodnoj
//! stjepjeni. Upravljenije pjerjehodit czerjez promjezzutok, toljko jesli v jem
//! jesut toljko probjely. Sje nje jest sintaksiczeskij rozbor (§9.2): naprimjer,
//! odin russkij prjedlog `в` nje dajet pravogo zamjenitj vinitjeljnyj padjezz
//! mjestnym.

use crate::Pos;
use ruthenian_core::{
    Animacy, Case, Gender, Number, Person, adjective, bytj, comparative, fallback::is_unreadable,
    noun, numeral, pronoun, verb,
};
use ruthenian_orthography::to_latin_mixed;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Ishodnyj jazyk prjeobrazovatjeljego.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum EastSlavicLang {
    /// Russkij jazyk.
    Ru,
    /// Ukrainskij jazyk.
    Uk,
}

/// Slovarj prjeobrazovatjeljego: gotovyje formy i citatnyje formy, otdjeljno
/// dlja kazzdogo ishodnogo jazykogo.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct TransducerLexicon {
    /// Ishodnaja forma → gotovaja rusinskaja forma.
    forms: BTreeMap<EastSlavicLang, BTreeMap<String, String>>,
    /// Ishodnoje slovo → rusinskaja citatnaja forma i czastj rjeczi.
    lemmas: BTreeMap<EastSlavicLang, BTreeMap<String, (String, Pos)>>,
}

impl TransducerLexicon {
    /// Gotovaja rusinskaja forma, bukva v bukvu; jest siljnjejsza dazze
    /// produktivna rozbora.
    pub fn insert_form(&mut self, lang: EastSlavicLang, source: &str, target: &str) {
        self.forms
            .entry(lang)
            .or_default()
            .insert(source.to_lowercase(), target.into());
    }

    /// Rusinskaja citatnaja forma (s znakami citaty po §2.1). Suszczestvitjeljnoje
    /// mozzno uznatj po kosvjennoj ishodnoj formi i sklonjatj po kontjekstu.
    pub fn insert_lemma(&mut self, lang: EastSlavicLang, source: &str, target: &str, pos: Pos) {
        self.lemmas
            .entry(lang)
            .or_default()
            .insert(source.to_lowercase(), (target.into(), pos));
    }
}

/// Sposob, kotorym jest poluczeno rusinskoje slovo.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TransductionMethod {
    /// Iz slovarja.
    Lexicon,
    /// Po morfologiczeskomu pravilu.
    MorphRule,
    /// Toljko pjerjevod pisjmogo, bjez rozborogo.
    Fallback,
}

/// Odino slovo po prjeobrazovaniji: ishodnoje, rusinskoje i sposob.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct TransducedToken {
    /// Ishodnoje slovo.
    pub source: String,
    /// Rusinskoje slovo.
    pub target: String,
    /// Sposob, kotorym slovo jest poluczeno.
    pub method: TransductionMethod,
    /// Zamjetki o primjenjenyh pravilah.
    pub rule_notes: Vec<String>,
}

/// Sczet slovov po sposobam.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct TransductionStats {
    /// Vsje kirilliczeskije slova.
    pub total: usize,
    /// Slova iz slovarja; vkljuczajet i udacznoje sklonjenije slovarnoj citatnoj
    /// formy.
    pub lexicon: usize,
    /// Slova, poluczenyje po pravilam.
    pub morph_rule: usize,
    /// Slova, gdje jest toljko pjerjevod pisjmogo.
    pub fallback: usize,
}

/// Itog prjeobrazovanijego.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct TransductionResult {
    /// Vjesj rusinskij tjekst.
    pub output: String,
    /// Slova po porjadoku.
    pub tokens: Vec<TransducedToken>,
    /// Sczet po sposobam.
    pub stats: TransductionStats,
}

/// Upravljenije, kotoroje slovo nakladyvajet na sljedujuszczeje
/// suszczestvitjeljnoje (§9.2, §6.1).
#[derive(Clone, Copy)]
enum Government {
    /// Istocznik: `из`, `от`, `с`, `до` → otlozznyj padjezz. Russkij jazyk
    /// piszet zdjesj roditjeljnyj padjezz.
    Source,
    /// Otnoszenije ili otricanije: `без`, `у`, `для`, `нет` → roditjeljnyj
    /// padjezz (§9.5).
    Relation,
    /// Napravljenije: `через`, `про`, `сквозь` → vinitjeljnyj padjezz.
    Direction,
    /// Cjelj: `к`, `по`, `благодаря` → datjeljnyj padjezz.
    Goal,
    /// Soprovozzdjenije ili mjesto: `с`, `между`, `перед`, `над`, `под`, `за` → tvoritjeljnyj padjezz.
    Companion,
    /// Mjesto: `в`, `на`, `о`, `при` → mjestnyj padjezz s `-i` iz jatja i s vtoroj
    /// palatalizacijej (§3.1).
    Place,
    /// Para: `два`, `оба` → dvojstvjennoje czislo.
    Pair,
    /// Tri ili czetyrje → imjenitjeljnyj padjezz mnozzestvjennogo czislogo.
    Few,
    /// Czisla ot pjati → roditjeljnyj padjezz mnozzestvjennogo czislogo.
    Many,
}

impl Government {
    /// Vozvraszczajet padjezz, czislo i zamjetku dlja sjego upravljenijego.
    fn features(self) -> (Case, Number, &'static str) {
        match self {
            Self::Source => (
                Case::Ablative,
                Number::Singular,
                "source genitive → ablative",
            ),
            Self::Relation => (
                Case::Genitive,
                Number::Singular,
                "relation or negation → genitive",
            ),
            Self::Direction => (Case::Accusative, Number::Singular, "direction → accusative"),
            Self::Goal => (Case::Dative, Number::Singular, "goal → dative"),
            Self::Companion => (
                Case::Instrumental,
                Number::Singular,
                "accompaniment → instrumental",
            ),
            Self::Few => (Case::Nominative, Number::Plural, "three or four → plural"),
            Self::Many => (
                Case::Genitive,
                Number::Plural,
                "higher count → genitive plural",
            ),
            Self::Place => (
                Case::Locative,
                Number::Singular,
                "locative: yat -i, second palatalization",
            ),
            Self::Pair => (Case::Nominative, Number::Dual, "paired count → dual"),
        }
    }
}

/// Pohozze li slovo na formu tvoritjeljnogo padjezzogo: sudit po okonczaniju i
/// po spisoku mjestoimjenijev. Osnova dolzzna imjetj glasnyj: `дом` nje jest
/// tvoritjeljnyj padjezz na `-ом`.
fn instrumental(lang: EastSlavicLang, word: &str) -> bool {
    matches!(word, "ним" | "нею" | "ними" | "мною" | "тобою")
        || (lang == EastSlavicLang::Ru && matches!(word, "мной" | "тобой" | "ней"))
        || ["ом", "ем", "им", "ою", "ею", "ами", "ями"]
            .iter()
            .any(|suffix| {
                word.strip_suffix(suffix).is_some_and(|stem| {
                    stem.contains([
                        'а', 'е', 'ё', 'и', 'і', 'ї', 'є', 'о', 'у', 'ы', 'э', 'ю', 'я',
                    ])
                })
            })
}

/// Znaczenije ishodnogo czislitjeljnogo ot `2` do `100`; `None` dlja drugih
/// slovov.
fn count(lang: EastSlavicLang, word: &str) -> Option<u64> {
    use EastSlavicLang::{Ru, Uk};
    Some(match (lang, word) {
        (_, "два") | (Ru, "две") | (Uk, "дві") => 2,
        (_, "три") => 3,
        (Ru, "четыре") | (Uk, "чотири") => 4,
        (Ru, "пять") | (Uk, "п'ять" | "п’ять" | "пʼять") => 5,
        (Ru, "шесть") | (Uk, "шість") => 6,
        (Ru, "семь") | (Uk, "сім") => 7,
        (Ru, "восемь") | (Uk, "вісім") => 8,
        (Ru, "девять") | (Uk, "дев'ять" | "дев’ять" | "девʼять") => 9,
        (_, "десять") => 10,
        (Ru, "двадцать") | (Uk, "двадцять") => 20,
        (Ru, "тридцать") | (Uk, "тридцять") => 30,
        (_, "сорок") => 40,
        (Ru, "пятьдесят") | (Uk, "п'ятдесят" | "п’ятдесят" | "пʼятдесят") => {
            50
        }
        (Ru, "шестьдесят") | (Uk, "шістдесят") => 60,
        (Ru, "семьдесят") | (Uk, "сімдесят") => 70,
        (Ru, "восемьдесят") | (Uk, "вісімдесят") => 80,
        (Ru, "девяносто") | (Uk, "дев'яносто" | "дев’яносто" | "девʼяносто") => {
            90
        }
        (_, "сто") => 100,
        _ => return None,
    })
}

/// Uznajet slovo, kotoroje upravljajet sljedujuszczim: prjedlog ili
/// czislitjeljnoje. Vozvraszczajet jego rusinskuju formu i upravljenije.
///
/// Russkij prjedlog `с` i ukrainskij `з` znaczat soprovozzdjenije, toljko jesli
/// sljedujuszczeje slovo pohozze na tvoritjeljnyj padjezz; inacze znaczat
/// istocznik. Pri `za` i `pod` tvoritjeljnyj padjezz znaczit mjesto, a
/// vinitjeljnyj napravljenije. Dva dajet `Pair`, tri i czetyrje dajut `Few`,
/// czisla ot pjati dajut `Many`.
fn governor(lang: EastSlavicLang, word: &str, next: &str) -> Option<(String, Government)> {
    use EastSlavicLang::{Ru, Uk};
    use Government::*;
    if let Some(n) = count(lang, word) {
        let gender = if matches!(word, "две" | "дві") {
            Gender::Feminine
        } else {
            Gender::Masculine
        };
        let target = numeral(n, Case::Nominative, gender, Animacy::Inanimate);
        return Some((
            target,
            match n {
                2 => Pair,
                3 | 4 => Few,
                _ => Many,
            },
        ));
    }
    let (target, gov) = match (lang, word) {
        (Ru, "с") | (Uk, "з" | "із") if instrumental(lang, next) => ("s", Companion),
        (Ru, "из") | (Uk, "з" | "із") => ("iz", Source),
        (Ru, "от") | (Uk, "від") => ("ot", Source),
        (_, "до") => ("do", Source),
        (Ru, "с") => ("s", Source),
        (_, "без") => ("bjez", Relation),
        (Uk, "у") if matches!(next, "нього" | "неї" | "них") => ("u", Relation),
        (Ru, "у") => ("u", Relation),
        (_, "для") => ("dlja", Relation),
        (Ru, "около") | (Uk, "біля" | "навколо") => ("okolo", Relation),
        (Ru, "против") | (Uk, "проти") => ("protiv", Relation),
        (Ru, "вместо") | (Uk, "замість") => ("vmjesto", Relation),
        (Ru, "кроме") | (Uk, "крім") => ("kromje", Relation),
        (Ru, "ради") | (Uk, "заради") => ("radi", Relation),
        (Ru, "нет") | (Uk, "немає" | "нема") => ("nje jest", Relation),
        (Ru, "по") if next.ends_with('е') => ("po", Place),
        (Uk, "по") if next.ends_with('і') => ("po", Place),
        (_, "по") => ("po", Goal),
        (Ru, "благодаря") | (Uk, "завдяки") => ("blagodarja", Goal),
        (_, "через") => ("czerjez", Direction),
        (_, "про") => ("pro", Direction),
        (Ru, "сквозь") | (Uk, "крізь") => ("skvozj", Direction),
        (_, "за") if instrumental(lang, next) => ("za", Companion),
        (_, "за") => ("za", Direction),
        (Ru, "под") | (Uk, "під") if instrumental(lang, next) => ("pod", Companion),
        (Ru, "под") | (Uk, "під") => ("pod", Direction),
        (_, "над") => ("nad", Companion),
        (_, "перед") => ("pjerjed", Companion),
        (Ru, "между") | (Uk, "між" | "поміж") => ("mjezzdu", Companion),
        (Ru, "к") => ("k", Goal),
        (_, "в") | (Uk, "у") if next.ends_with(['у', 'ю']) => ("v", Direction),
        (_, "на") if next.ends_with(['у', 'ю']) => ("na", Direction),
        (_, "в") | (Uk, "у") => ("v", Place),
        (_, "на") => ("na", Place),
        (_, "о") => ("o", Place),
        (_, "при") => ("pri", Place),
        (Ru, "оба") | (Uk, "обидва") => ("oba", Pair),
        (Ru, "обе") | (Uk, "обидві") => ("obje", Pair),
        _ => return None,
    };
    Some((target.into(), gov))
}

// Adapt Ukrainian vowels to the orthography crate's Russian input alphabet.
// Keep the two-letter ї explicit, including after a Ukrainian apostrophe.
/// Pjerjevodit ishodnoje pisjmo v rusinskij alfavit. Ukrainskije glasnyje
/// prjeobrazujet v russkij alfavit, kotoryj czitajet pakjet orfografiji; `ї`
/// hranit dva zvuka, i po apostrofi. Po §3.8 rjefljeks `и` po zadnjenjebnyh i
/// szipjaszczih soglasnyh jest pisan `i`, a nje `y`.
fn latin(lang: EastSlavicLang, source: &str) -> String {
    if lang == EastSlavicLang::Ru {
        return to_latin_mixed(&source.replace('ё', "е").replace('Ё', "Е")).0;
    }
    let mut mapped = String::new();
    for c in source.chars() {
        match c {
            'ї' => mapped.push_str("йи"),
            'Ї' => mapped.push_str("ЙИ"),
            '\'' | '’' | 'ʼ' => mapped.push('ъ'),
            _ => mapped.push(match c {
                'ґ' => 'г',
                'Ґ' => 'Г',
                'і' => 'и',
                'І' => 'И',
                // §3.8: the reflex of и is written i, not y, after
                // velars and hushing consonants (читав).
                'и' if mapped.ends_with(['к', 'г', 'х', 'ж', 'ш', 'ч', 'щ']) => 'и',
                'и' => 'ы',
                'И' => 'Ы',
                'е' => 'э',
                'Е' => 'Э',
                'є' => 'е',
                'Є' => 'Е',
                _ => c,
            }),
        }
    }
    to_latin_mixed(&mapped.replace("ъй", "ъ").replace("ъЙ", "ъ")).0
}

// Prefer an attested lemma to an orthographic guess. In particular, Russian
// -е says nothing about whether the citation form was дом, рука or окно.
/// Vozmozznyje ishodnyje citatnyje formy dlja kosvjennoj formy pri dannom
/// upravljeniji. Zasvjedjetjeljstvovanaja citatnaja forma jest vazznjejsza
/// dogadki: russkoje `-е` nje govorit, jest li citatnaja forma `дом`, `рука`
/// ili `окно`. Snaczala vosstanavlivajet osnovy s bjeglym glasnym (§2.5):
/// rusinskaja osnova jest njeizmjenna.
fn candidates(lang: EastSlavicLang, word: &str, gov: Government) -> Vec<String> {
    use EastSlavicLang::{Ru, Uk};
    use Government::*;
    if matches!(gov, Direction) {
        if let Some(stem) = word.strip_suffix('у') {
            return vec![format!("{stem}а")];
        }
        if let Some(stem) = word.strip_suffix('ю') {
            return vec![format!("{stem}я")];
        }
        return vec![word.into()];
    }
    if matches!(gov, Companion) {
        return word
            .strip_suffix("ом")
            .map(|stem| vec![stem.into(), format!("{stem}о")])
            .unwrap_or_default();
    }
    if matches!(gov, Many) {
        let suffix = if lang == Ru { "ов" } else { "ів" };
        return word
            .strip_suffix(suffix)
            .map(|s| vec![s.into()])
            .unwrap_or_default();
    }
    // Russian 2–4 share a source form, as do Ukrainian 2–4. Genitive
    // and source nouns likewise share an input, not an output paradigm.
    let gov = match gov {
        Few => Pair,
        Relation => Source,
        _ => gov,
    };
    let Some(last) = word.chars().next_back() else {
        return vec![];
    };
    let Some(stem) = word.strip_suffix(last).filter(|s| !s.is_empty()) else {
        return vec![];
    };
    let mut forms = Vec::new();
    let endings: &[&str] = match (gov, lang, last) {
        (Goal, Ru, 'е') | (Goal, Uk, 'і') => &["а", "я"],
        (Goal, _, 'у') => &[""],
        (Goal, _, 'ю') => &["ь", "й"],
        (Place, Ru, 'е') | (Place, Uk, 'і') => &["", "а", "о", "ь", "я", "е"],
        (Place, Ru, 'и') => &["ь", "я"],
        (Source | Pair, _, 'а') => &["", "о"],
        (Source | Pair, _, 'я') => &["ь", "й", "е"],
        (Source | Pair, Ru, 'и' | 'ы') | (Source, Uk, 'и' | 'і') => &["а", "я", "ь"],
        (Pair, Uk, 'и' | 'і') => &["а", "", "я", "ь"],
        (Source, Uk, 'у') => &[""],
        (Source, Uk, 'ю') => &["ь", "й"],
        _ => return forms,
    };
    // Recover reduced stems before consulting a dictionary (§2.5).
    match (lang, stem) {
        (_, "сн") => forms.push("сон".into()),
        (Ru, "отц") => forms.push("отец".into()),
        (Uk, "отц") => forms.push("отець".into()),
        (Uk, "дом") => forms.push("дім".into()),
        _ => {}
    }
    forms.extend(endings.iter().map(|ending| format!("{stem}{ending}")));
    if let (Place, Uk, 'і') = (gov, lang, last) {
        // Ukrainian may already have applied the second palatalization.
        for (soft, hard) in [('ц', 'к'), ('з', 'г'), ('с', 'х')] {
            if let Some(base) = stem.strip_suffix(soft) {
                forms.push(format!("{base}{hard}а"));
                forms.push(format!("{base}{hard}"));
            }
        }
    }
    forms
}

/// Rusinskaja citatnaja forma dlja ishodnogo slovogo. Rjefljeksy, kotoryje
/// zavisjat ot slova, nje sljedujut iz napisanija (§2.6), potomu njeskoljko
/// slovov jest dano spisokom; ostaljnoje jest pjerjevod pisjmogo.
fn infer_lemma(lang: EastSlavicLang, source: &str) -> String {
    // Lexically conditioned reflexes cannot be inferred from spelling (§2.6).
    match (lang, source) {
        (EastSlavicLang::Ru, "лес") | (EastSlavicLang::Uk, "ліс") => "ljes".into(),
        (EastSlavicLang::Uk, "дім") => "dom".into(),
        (EastSlavicLang::Uk, "книга") => "kniga".into(),
        (EastSlavicLang::Uk, "отець") => "otjec".into(),
        _ => latin(lang, source),
    }
}

/// Licznoje mjestoimjenije v imjenitjeljnom padjezzi: vozvraszczajet lico,
/// czislo i rod.
fn subject(lang: EastSlavicLang, word: &str) -> Option<(Person, Number, Gender)> {
    use EastSlavicLang::{Ru, Uk};
    use Gender::*;
    use Number::*;
    use Person::*;
    Some(match (lang, word) {
        (_, "я") => (First, Singular, Masculine),
        (Ru, "ты") | (Uk, "ти") => (Second, Singular, Masculine),
        (Ru, "он") | (Uk, "він") => (Third, Singular, Masculine),
        (Ru, "она") | (Uk, "вона") => (Third, Singular, Feminine),
        (Ru, "оно") | (Uk, "воно") => (Third, Singular, Neuter),
        (Ru, "мы") | (Uk, "ми") => (First, Plural, Masculine),
        (Ru, "вы") | (Uk, "ви") => (Second, Plural, Masculine),
        (Ru, "они") | (Uk, "вони") => (Third, Plural, Masculine),
        _ => return None,
    })
}

/// Kosvjennaja forma mjestoimjenijego po prjedlozi. Rusinskij jazyk nje imjejet
/// pristavnogo `n-` (§5.1): `у него` → `u jego`.
fn oblique(word: &str, gov: Government) -> Option<String> {
    use Gender::*;
    use Number::*;
    use Person::*;
    let (person, number, gender) = match word {
        "него" | "нього" | "нему" | "ньому" | "ним" | "нём" | "нем" => {
            (Third, Singular, Masculine)
        }
        "неё" | "нее" | "неї" | "ней" | "ній" | "нею" => {
            (Third, Singular, Feminine)
        }
        "них" | "ними" => (Third, Plural, Masculine),
        "мною" | "мной" => (First, Singular, Masculine),
        "тобою" | "тобой" => (Second, Singular, Masculine),
        _ => return None,
    };
    Some(pronoun(person, number, gender, gov.features().0))
}

/// Polnaja forma prilagatjeljnogo v imjenitjeljnom padjezzi muzzskogo rodogo;
/// `None`, jesli osnova nje jest czitajema.
fn long_adjective(stem: &str) -> Option<String> {
    let form = adjective(
        stem,
        Case::Nominative,
        Number::Singular,
        Gender::Masculine,
        Animacy::Inanimate,
    );
    (!is_unreadable(&form)).then_some(form)
}

/// Glagoljnyje pravila: jotacija pjervogo licogo (§7.11), pjerfjekt s svjazkoj
/// (§7.7), svobodnaja vozvratnaja klitika `sja` (§5.2) i stradatjeljnoje
/// priczastije s odinjem `n` (§7.12).
fn predicate(lang: EastSlavicLang, word: &str, prev: &str) -> Option<(String, &'static str)> {
    use EastSlavicLang::{Ru, Uk};
    let first = match (lang, word) {
        (Ru, "вижу") => Some("vidjetj'"),
        (Ru, "вожу") => Some("voditj"),
        (Ru, "лечу") => Some("letjetj'"),
        _ => None,
    };
    if let Some(inf) = first {
        return Some((
            verb(inf, Person::First, Number::Singular),
            "first singular iotation",
        ));
    }
    if let Some((person, number, _)) = subject(lang, prev) {
        if matches!((lang, word), (Ru, "есть") | (Uk, "є")) {
            return Some((bytj(person, number), "copula agreement"));
        }
        let past = if lang == Uk && word.ends_with('в') {
            word.strip_suffix('в')
                .filter(|s| s.ends_with(['а', 'я', 'и', 'і']))
                .map(|stem| format!("{}l", latin(lang, stem)))
        } else {
            ["л", "ла", "ло", "ли"]
                .iter()
                .any(|suffix| {
                    word.strip_suffix(suffix)
                        .is_some_and(|s| s.ends_with(['а', 'я', 'и', 'і', 'е', 'ы']))
                })
                .then(|| latin(lang, word))
        };
        if let Some(participle) = past {
            return Some((
                format!("{} {participle}", bytj(person, number)),
                "perfect: auxiliary + l-participle",
            ));
        }
    }
    if lang == Ru {
        if word == "моется" {
            return Some((
                format!("sja {}", verb("mytj", Person::Third, Number::Singular)),
                "reflexive clitic",
            ));
        }
        if let Some(base) = word
            .strip_suffix("нный")
            .filter(|s| s.ends_with(['а', 'я', 'е', 'ё']))
        {
            return Some((
                long_adjective(&format!("{}n", latin(lang, base)))?,
                "passive participle: single n",
            ));
        }
    }
    None
}

// Fuse only a recognized adjective. Keep one token per source word and
// do not consume the separator if either word has a literal override.
/// Prjevoshodnaja stjepjenj po russkom `самый`: `naj-` + sravnitjeljnaja
/// stjepjenj (§4.3). Slivajet toljko uznanoje prilagatjeljnoje.
fn after_naj(word: &str) -> Option<String> {
    let stem = word
        .strip_suffix("ый")
        .or_else(|| word.strip_suffix("ий"))?;
    long_adjective(&comparative(&latin(EastSlavicLang::Ru, stem)))
}

/// Rozbor slovogo: rusinskaja forma, sposob i zamjetki.
type Analysis = (String, TransductionMethod, Vec<String>);

/// Rozbirajet odino slovo. Porjadok: gotovaja forma iz slovarja, citatnaja
/// forma iz slovarja, upravljajuszczeje slovo, mjestoimjenije, glagoljnyje
/// pravila i nakonjec sklonjenije po upravljeniju prjedyduszczego slovogo.
fn analyze(
    lang: EastSlavicLang,
    word: &str,
    lex: &TransducerLexicon,
    prev: &str,
    previous: Option<Government>,
    marker: Option<&str>,
) -> Option<Analysis> {
    use EastSlavicLang::{Ru, Uk};
    use TransductionMethod::{Lexicon, MorphRule};
    if let Some(surface) = lex.forms.get(&lang).and_then(|forms| forms.get(word)) {
        return Some((surface.clone(), Lexicon, vec!["exact form".into()]));
    }
    let lookup = |s: &str| lex.lemmas.get(&lang)?.get(s);
    if let Some((lemma, pos)) = lookup(word) {
        let surface = if matches!(pos, Pos::Noun) {
            if let Some(gov) = previous {
                let (case, number, _) = gov.features();
                noun(lemma, case, number)
            } else {
                noun(lemma, Case::Nominative, Number::Singular)
            }
        } else {
            lemma.clone()
        };
        return (!is_unreadable(&surface)).then(|| (surface, Lexicon, vec!["exact lemma".into()]));
    }
    if let Some(target) = marker {
        return Some((target.into(), MorphRule, vec!["government marker".into()]));
    }
    let closed = match (lang, word) {
        (_, "не") => Some("nje".into()),
        (Ru, "ни") | (Uk, "ні") => Some("ni".into()),
        (Ru, "их") | (Uk, "їх") => Some(pronoun(
            Person::Third,
            Number::Plural,
            Gender::Masculine,
            Case::Genitive,
        )),
        (Ru, "её" | "ее") | (Uk, "її") => Some(pronoun(
            Person::Third,
            Number::Singular,
            Gender::Feminine,
            Case::Genitive,
        )),
        (_, "один") => Some(numeral(
            1,
            Case::Nominative,
            Gender::Masculine,
            Animacy::Inanimate,
        )),
        (Ru, "миллион") | (Uk, "мільйон") => Some(numeral(
            1_000_000,
            Case::Nominative,
            Gender::Masculine,
            Animacy::Inanimate,
        )),
        _ => None,
    };
    if let Some(form) = closed {
        return Some((form, MorphRule, vec!["closed class".into()]));
    }
    if let Some((person, number, gender)) = subject(lang, word) {
        return Some((
            pronoun(person, number, gender, Case::Nominative),
            MorphRule,
            vec!["subject pronoun".into()],
        ));
    }
    if let Some(form) = previous.and_then(|gov| oblique(word, gov)) {
        return Some((form, MorphRule, vec!["post-prepositional pronoun".into()]));
    }
    if let Some((form, note)) = predicate(lang, word, prev) {
        return Some((form, MorphRule, vec![note.into()]));
    }
    if lang == Uk && matches!(word, "дім" | "книга" | "книгу") && previous.is_none() {
        let target = if word == "книгу" {
            noun(
                &infer_lemma(lang, "книга"),
                Case::Accusative,
                Number::Singular,
            )
        } else {
            infer_lemma(lang, word)
        };
        return Some((target, MorphRule, vec!["lexical vowel reflex".into()]));
    }
    // An isolated reduced form preserves its visible -a. Do not infer an
    // ablative from it; a neighbouring noun can instead license possession.
    let gov = match (previous, lang, word) {
        (None, Ru, "сна" | "отца") => {
            let stem = if word == "сна" { "son" } else { "otjec" };
            return Some((
                format!("{stem}a"),
                MorphRule,
                vec!["restore invariant stem".into()],
            ));
        }
        _ => previous?,
    };
    let mut forms = candidates(lang, word, gov);
    if forms.is_empty() && matches!(gov, Government::Relation) {
        forms.push(word.into());
    }
    let (lemma, method) = if let Some(known) = forms.iter().find_map(|form| {
        let (target, pos) = lookup(form)?;
        matches!(pos, Pos::Noun).then(|| target.clone())
    }) {
        (known, Lexicon)
    } else {
        (infer_lemma(lang, forms.first()?), MorphRule)
    };
    let (case, number, note) = gov.features();
    let target = noun(&lemma, case, number);
    (!is_unreadable(&target)).then(|| (target, method, vec![format!("{lemma}: {note}")]))
}

// A bare ending is not enough to infer possession (книга лежала).
// Require noun evidence on both sides of an unmarked construction.
/// Jest li `next` roditjeljnyj padjezz pri suszczestvitjeljnom `head`
/// (`дом отца`). Odinogo okonczanijego nje jest dovoljno (`книга лежала`): i
/// `head`, i `next` jest izvjestno kak suszczestvitjeljnoje.
fn adnominal(lang: EastSlavicLang, lex: &TransducerLexicon, head: &str, next: &str) -> bool {
    let known = |word: &str| match lex.lemmas.get(&lang).and_then(|lemmas| lemmas.get(word)) {
        Some((_, pos)) => matches!(pos, Pos::Noun),
        None => matches!(
            word,
            "дом"
                | "дім"
                | "книга"
                | "друг"
                | "сон"
                | "отец"
                | "отець"
                | "брат"
                | "лес"
                | "ліс"
        ),
    };
    known(head)
        && candidates(lang, next, Government::Relation)
            .iter()
            .any(|form| known(form))
}

/// Vozvraszczajet vjelikije bukvy ishodnogo slovogo: vsje ili toljko pjervuju.
fn restore_case(source: &str, target: &mut str) {
    if source.chars().all(char::is_uppercase) {
        target.make_ascii_uppercase();
    } else if source.starts_with(char::is_uppercase) {
        if let Some(first) = target.get_mut(..1) {
            first.make_ascii_uppercase();
        }
    }
}

/// Jest li znak kirilliczeskaja bukva.
fn cyrillic(c: char) -> bool {
    ('\u{0400}'..='\u{052f}').contains(&c) && c.is_alphabetic()
}

/// Jest li ishodnoje slovo obrabatyvajemo dinamiknymi morfologiczeskimi
/// pravilami (`governor`, `count`, `subject`, `oblique`, zakrytyje slova,
/// svjazka i prjevoshodnaja stjepjenj), kotoryje slovarj nje dolzzen
/// zakryvatj.
pub fn is_morph_rule_source(lang: EastSlavicLang, word: &str) -> bool {
    use EastSlavicLang::{Ru, Uk};
    let lower = word.trim().to_lowercase();
    let w = lower.as_str();
    let empty = TransducerLexicon::default();
    governor(lang, w, "").is_some()
        || count(lang, w).is_some()
        || oblique(w, Government::Relation).is_some()
        || analyze(lang, w, &empty, "", None, None).is_some()
        || matches!((lang, w), (Ru, "есть" | "самый") | (Uk, "є"))
}

/// Pjerjevodit russkij ili ukrainskij tjekst v rusinskij, slovo za slovom. Vsje,
/// czto nje jest kirilliczeskoje slovo, kopirujet; znak prjepinanijego
/// sbrasyvajet upravljenije. Dlja kazzdogo slovogo hranit sposob i zamjetki.
pub fn transduce_east_slavic(
    text: &str,
    source_lang: EastSlavicLang,
    lex: &TransducerLexicon,
) -> TransductionResult {
    let mut result = TransductionResult::default();
    let mut previous = None;
    let mut prev = String::new();
    let mut fused = None;
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if !cyrillic(c) {
            result.output.push(c);
            if !c.is_whitespace() {
                previous = None;
                prev.clear();
            }
            continue;
        }
        let mut source = c.to_string();
        while let Some(&next) = chars.peek() {
            let inner_quote =
                matches!(next, '\'' | '’' | 'ʼ') && chars.clone().nth(1).is_some_and(cyrillic);
            if !(cyrillic(next) || inner_quote || next == ruthenian_orthography::STRESS) {
                break;
            }
            source.push(next);
            chars.next();
        }
        let word = source.to_lowercase();
        let next = chars
            .clone()
            .skip_while(|c| c.is_whitespace())
            .take_while(|&c| cyrillic(c))
            .collect::<String>()
            .to_lowercase();
        let marker = governor(source_lang, &word, &next);
        let prefix = if source_lang == EastSlavicLang::Ru
            && word == "самый"
            && !lex
                .forms
                .get(&source_lang)
                .is_some_and(|f| f.contains_key(&next))
            && !lex
                .lemmas
                .get(&source_lang)
                .is_some_and(|f| f.contains_key(&next))
        {
            after_naj(&next)
        } else {
            None
        };
        let (target, method, rule_notes) = if let Some((mut target, method, notes)) = analyze(
            source_lang,
            &word,
            lex,
            &prev,
            previous,
            fused
                .take()
                .as_deref()
                .or(prefix.as_ref().map(|_| "naj"))
                .or_else(|| marker.as_ref().map(|(target, _)| target.as_str())),
        ) {
            restore_case(&source, &mut target);
            (target, method, notes)
        } else {
            (
                latin(source_lang, &source),
                TransductionMethod::Fallback,
                vec!["orthography only".into()],
            )
        };
        previous = match (source_lang, prev.as_str(), word.as_str()) {
            (EastSlavicLang::Ru, "не", "вижу") => Some(Government::Relation),
            _ if adnominal(source_lang, lex, &word, &next) => Some(Government::Relation),
            (EastSlavicLang::Ru, _, adjective)
                if adjective.ends_with("ее")
                    || matches!(
                        adjective,
                        "лучше" | "хуже" | "больше" | "меньше" | "старше" | "младше"
                    ) =>
            {
                Some(Government::Source)
            }
            _ => marker.map(|(_, gov)| gov),
        };
        if prefix.is_some() && method == TransductionMethod::MorphRule {
            fused = prefix;
            while chars.next_if(|c| c.is_whitespace()).is_some() {}
        }
        prev = word;
        result.output.push_str(&target);
        result.stats.total += 1;
        match method {
            TransductionMethod::Lexicon => result.stats.lexicon += 1,
            TransductionMethod::MorphRule => result.stats.morph_rule += 1,
            TransductionMethod::Fallback => result.stats.fallback += 1,
        }
        result.tokens.push(TransducedToken {
            source,
            target,
            method,
            rule_notes,
        });
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use EastSlavicLang::{Ru, Uk};

    #[test]
    fn government_drives_case_and_number_without_a_dictionary() {
        let lex = TransducerLexicon::default();
        for (lang, text, expected) in [
            (
                Ru,
                "из дома, из леса, от бога",
                "iz doma, iz ljesa, ot boga",
            ),
            (Ru, "в доме, в руке, о друге", "v domi, v ruci, o druzi"),
            (Ru, "два дома, две книги", "dva doma, dvje knizi"),
            (
                Ru,
                "между домом, перед домом",
                "mjezzdu domom, pjerjed domom",
            ),
            (Ru, "через книгу, про книгу", "czerjez knigu, pro knigu"),
            (Ru, "по дому, благодаря другу", "po domu, blagodarja drugu"),
            (Uk, "між домом, про книгу", "mjezzdu domom, pro knigu"),
            (
                Ru,
                "за дом, за домом, под домом",
                "za dom, za domom, pod domom",
            ),
            (Ru, "сквозь книгу, над домом", "skvozj knigu, nad domom"),
            (
                Uk,
                "крізь книгу, завдяки другу",
                "skvozj knigu, blagodarja drugu",
            ),
            (Ru, "сна, отца", "sona, otjeca"),
            (Uk, "з лісу, від бога", "iz ljesa, ot boga"),
            (Uk, "в руці, дві книги", "v ruci, dvje knizi"),
        ] {
            let result = transduce_east_slavic(text, lang, &lex);
            assert_eq!(result.output, expected);
            assert_eq!(
                result.stats.morph_rule,
                result.tokens.len(),
                "{text}: {:?}",
                result.tokens
            );
        }
    }

    #[test]
    fn relation_and_negation_are_not_source() {
        let lex = TransducerLexicon::default();
        for (source, marker) in [
            ("без", "bjez"),
            ("у", "u"),
            ("для", "dlja"),
            ("около", "okolo"),
            ("против", "protiv"),
            ("вместо", "vmjesto"),
            ("кроме", "kromje"),
            ("ради", "radi"),
            ("нет", "nje jest"),
            ("не вижу", "nje vidzzu"),
        ] {
            for (form, lemma) in [
                ("дома", "dom"),
                ("друга", "drug"),
                ("сна", "son"),
                ("отца", "otjec"),
            ] {
                let text = format!("{source} {form}");
                let genitive = noun(lemma, Case::Genitive, Number::Singular);
                assert_eq!(
                    transduce_east_slavic(&text, Ru, &lex).output,
                    format!("{marker} {genitive}"),
                    "{text}"
                );
            }
        }
        for (source, target) in [("из", "iz"), ("от", "ot"), ("с", "s"), ("до", "do")] {
            assert_eq!(
                transduce_east_slavic(&format!("{source} дома"), Ru, &lex).output,
                format!("{target} doma")
            );
        }
    }

    #[test]
    fn inflection_and_closed_classes_in_context() {
        let lex = TransducerLexicon::default();
        for (lang, input, expected) in [
            (
                Ru,
                "дом отца, не вижу дом",
                "dom otjecogo, nje vidzzu domogo",
            ),
            (Ru, "к руке, к ноге, к мухе", "k ruci, k nozi, k musi"),
            (Ru, "три дома, четыре дома", "tri domy, czetyrje domy"),
            (
                Ru,
                "у него, с ним, к ней, о них, в нём",
                "u jego, s jim, k jej, o jih, v jem",
            ),
            (
                Ru,
                "не ни, её их, один миллион",
                "nje ni, jeje jih, odin miljon",
            ),
            (
                Uk,
                "не ні, її їх, один мільйон",
                "nje ni, jeje jih, odin miljon",
            ),
            (Ru, "я есть, они есть", "ja jesm, oni jesut"),
            (Uk, "ми є", "my jesmy"),
            (Ru, "вижу вожу лечу", "vidzzu vodzzu letczu"),
            (
                Ru,
                "я читал, она читала книгу",
                "ja jesm czital, ona jest czitala knigu",
            ),
            (Ru, "он моется", "on sja myjet"),
            (Ru, "прочитанный решенный", "proczitanyj rjeszenyj"),
            (Ru, "самый добрый", "najdobrjejszij"),
            (
                Ru,
                "двадцать тридцать сорок",
                "dvadjesjat tridjesjat czetyrjedjesjat",
            ),
            (Uk, "з домом, з другом, з ним", "s domom, s drugom, s jim"),
            (
                Uk,
                "у нього, три доми, п'ять домів",
                "u jego, tri domy, pjatj domov",
            ),
            (
                Uk,
                "дім отця, до дому, немає сну",
                "dom otjecogo, do doma, nje jest sonogo",
            ),
            (Uk, "він читав книгу", "on jest czital knigu"),
        ] {
            let result = transduce_east_slavic(input, lang, &lex);
            assert_eq!(result.output, expected, "{input}");
            assert_eq!(result.stats.total, result.tokens.len());
        }
    }

    #[test]
    fn tens_follow_the_core_count_paradigm() {
        let lex = TransducerLexicon::default();
        for (n, ru, uk) in [
            (20, "двадцать", "двадцять"),
            (30, "тридцать", "тридцять"),
            (40, "сорок", "сорок"),
            (50, "пятьдесят", "п’ятдесят"),
            (60, "шестьдесят", "шістдесят"),
            (70, "семьдесят", "сімдесят"),
            (80, "восемьдесят", "вісімдесят"),
            (90, "девяносто", "девʼяносто"),
        ] {
            let target = numeral(n, Case::Nominative, Gender::Masculine, Animacy::Inanimate);
            for (lang, text) in [(Ru, format!("{ru} домов")), (Uk, format!("{uk} домів"))]
            {
                assert_eq!(
                    transduce_east_slavic(&text, lang, &lex).output,
                    format!("{target} domov")
                );
            }
        }
    }

    #[test]
    fn context_stops_at_punctuation_and_respects_overrides() {
        let mut lex = TransducerLexicon::default();
        lex.insert_lemma(Ru, "дом", "grad", Pos::Noun);
        lex.insert_form(Ru, "добрый", "dobr");
        for (input, output) in [
            ("не вижу дом", "nje vidzzu gradogo"),
            ("не, вижу дом", "nje, vidzzu grad"),
            ("из дома", "iz grada"),
            ("за дом, за домом", "za grad, za gradom"),
            ("старше дома", "starsze grada"),
            ("старше отца", "starsze otjeca"),
            ("дом друга", "grad drugogo"),
            ("книга отца", "kniga otjecogo"),
            ("книга лежала", "kniga ljezzala"),
            ("самый добрый", "samyj dobr"),
            ("дом, отца", "grad, otjeca"),
        ] {
            assert_eq!(
                transduce_east_slavic(input, Ru, &lex).output,
                output,
                "{input}"
            );
        }
    }

    #[test]
    fn ukrainian_accompaniment_requires_local_evidence() {
        let lex = TransducerLexicon::default();
        for word in [
            "домом",
            "конем",
            "добрим",
            "рукою",
            "землею",
            "домами",
            "полями",
            "ним",
            "нею",
            "ними",
            "мною",
            "тобою",
        ] {
            assert!(
                transduce_east_slavic(&format!("з\t{word}"), Uk, &lex)
                    .output
                    .starts_with("s\t"),
                "{word}"
            );
        }
        for input in ["з, домом", "з дому", "з лісу", "з"] {
            assert!(
                transduce_east_slavic(input, Uk, &lex)
                    .output
                    .starts_with("iz")
            );
        }
    }

    #[test]
    fn lookup_is_language_scoped_and_punctuation_resets_context() {
        let mut lex = TransducerLexicon::default();
        lex.insert_form(Ru, "да", "tak");
        lex.insert_lemma(Ru, "рука", "noga", Pos::Noun);
        let input = "Да! В\tРУКЕ — в, руке.\n42 Latin";
        let result = transduce_east_slavic(input, Ru, &lex);
        assert_eq!(result.output, "Tak! V\tNOZI — v, rukje.\n42 Latin");
        assert_eq!(
            result.stats,
            TransductionStats {
                total: 5,
                lexicon: 2,
                morph_rule: 2,
                fallback: 1
            }
        );
        assert_eq!(result.stats.total, result.tokens.len());
        assert_eq!(result, transduce_east_slavic(input, Ru, &lex));
        assert_eq!(transduce_east_slavic("да", Uk, &lex).stats.lexicon, 0);
    }
}
