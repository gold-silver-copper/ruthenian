//! Morfologiczeskij rozbor: obratnaja funkcija jadrogo `ruthenian_core`. Modulj
//! strojit paradigmy probnyh osnovov i sobirajet iz jim zamjeny okonczanijev.
//! Obratnaja funkcija jest naroczno njeodnoznaczna: toljko prjamaja funkcija
//! mogit rjeszitj, kakaja zamjena djejstvujet na dannom szvi.
//!
//! # Sostav
//!
//! - Rozbor formy: [`analyze_form`] i [`MorphAnalysis`].
//! - Zakrytyje klasy (§9.1, §9.3, §9.4): `CLOSED`.
//! - Pravila zamjeny okonczanijev: `RULES`.
//!
//! # Jeszcze nje v kodi
//!
//! - **Narjeczija (§9.1).** Narjeczije sja strojit ot kratkoj formy
//!   prilagatjeljnogo na `-o`, ili na `-je` po mjagkoj osnovi: `dobro` (`well`),
//!   `iskrjennje` (`sincerely`). Sravnitjeljnaja stjepjenj sljedujet
//!   prilagatjeljnomu: `dobrjejje`. Kod sjego pravilogo nje imjejet; on hranit
//!   toljko zakrytyj spisok narjeczijev.
use ruthenian_core::*;
use serde::{Deserialize, Serialize, Serializer};
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::LazyLock,
};

/// Czastj rjeczi rozborogo.
#[derive(Clone, Copy, Debug, PartialOrd, Ord, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Pos {
    /// Suszczestvitjeljnoje.
    Noun,
    /// Prilagatjeljnoje, takzze jego stjepjeni sravnjenijego.
    Adjective,
    /// Glagol, takzze priczastije i djejepriczastije.
    Verb,
    /// Mjestoimjenije.
    Pronoun,
    /// Czislitjeljnoje.
    Numeral,
    /// Narjeczije (§9.1).
    Adverb,
    /// Prjedlog (§9.2).
    Preposition,
    /// Czastica (§9.4).
    Particle,
    /// Sojuz (§9.3).
    Conjunction,
    /// Ljuboje drugoje slovo.
    Other,
}

/// Glagoly pjervogo klasa na soglasnyj, kotoryh citatnuju formu njeljzja
/// vosstanovitj iz licznoga okonczanija, i kotoryje `ruthenian_core` nje hranit v
/// tablici skrytyh osnovov: `idti` (`id-`), `njesti` (`njes-`), `vjezti` (`vjez-`).
/// Zadnjejazycznyje glagoly (`mogti`, `pjekti`, `tjekti`, `bjerjegti`) hranjat
/// soglasnyj v infinitivi i rozbirajut sja obszczimi pravilami bjez spiska.
const CONSONANT_VERBS: &[&str] = &["idti", "njesti", "vjezti"];

/// Zamknutyj spisok glagolov, kotoryh formy analizator iszczet po tablici:
/// glagoly so skrytoj osnovoj iz dvizzka (`hidden_stem_verbs`: `zzitj`, `jesti`,
/// `vjesti`…) i `CONSONANT_VERBS`. Analizator hranit toljko citatnyje
/// formy; kazzduju formu strojit dvizzok (§7.3), potomu v `l`-priczastiji `l`
/// sja sohranjajet po kazzdom soglasnom (`mogl`, `njesl`, `pjekl`), kromje `d` i
/// `t` (`vjel`, `jel`).
fn hidden_verbs() -> impl Iterator<Item = &'static str> {
    ruthenian_core::verb::hidden_stem_verbs()
        .into_iter()
        .chain(CONSONANT_VERBS.iter().copied())
}

/// Otdjeljnyje njepraviljnyje formy nastojaszczego vrjemjy vnje `hidden_verbs`:
/// `hotjetj'` → `hoczu`, `hoczesz`.
const IRREGULAR: &[(&str, Person, &str)] = &[
    ("hotjetj'", Person::First, "hoczu"),
    ("hotjetj'", Person::Second, "hoczesz"),
];

// Only these derivations return a stem which can take long adjective agreement.
/// Funkcija jadrogo dlja proizvodnoj osnovy po nazvaniju formy: dvje stjepjeni
/// sravnjenijego i czetyrje priczastija. Toljko takaja osnova mogit prinimatj
/// okonczanija polnogo prilagatjeljnogo.
fn derivation(form: &str) -> Option<fn(&str) -> String> {
    Some(match form {
        "comparative" => comparative,
        "superlative" => superlative,
        "present_active" => |word| present_active_participle(word),
        "past_active" => |word| past_active_participle(word),
        "present_passive" => |word| present_passive_participle(word),
        "past_passive" => |word| past_passive_participle(word),
        _ => return None,
    })
}

/// Piszet priznak v `serde` jako stroku: `Some(Genitive)` dajet `"Genitive"`,
/// `None` dajet `null`.
fn feature<S: Serializer, T: std::fmt::Debug>(v: &Option<T>, s: S) -> Result<S::Ok, S::Error> {
    v.as_ref().map(|t| format!("{t:?}")).serialize(s)
}

/// Odin rozbor formy: ljeksjema i jeje jaczejka v paradigmi.
///
/// Citatnaja forma prilagatjeljnogo jest osnova. Licznoje mjestoimjenije imjejet
/// citatnuju formu v imjenitjeljnom padjezzi svojego czislogo. Koliczestvjennoje
/// czislitjeljnoje imjejet citatnuju formu v imjenitjeljnom padjezzi muzzskogo
/// rodogo.
#[derive(Clone, Debug, PartialOrd, Ord, PartialEq, Eq, Serialize)]
pub struct MorphAnalysis {
    /// Citatnaja forma. Ona imjejet znak citaty `'` i vjelikuju bukvu tam, gdje jih
    /// trjebujet §2.1.
    pub lemma: String,
    /// Czastj rjeczi.
    pub pos: Pos,
    /// Nazvanije formy:
    ///
    /// - suszczestvitjeljnoje: `noun`;
    /// - prilagatjeljnoje: `long`, `short`, `comparative`, `superlative`;
    /// - glagol: `present`, `irregular_present`, `imperative`, `copula`, `future`,
    ///   `infinitive`, `l_participle`, `present_active`, `past_active`,
    ///   `present_passive`, `past_passive`, `present_gerund`, `past_gerund`;
    /// - mjestoimjenije: `personal`, `clitic`, `reflexive`, `clitic_reflexive`,
    ///   `who`, `what`, `relative`, `that`, `this`, `pronominal`;
    /// - czislitjeljnoje: `cardinal`, `ordinal`;
    /// - njeizmjenjajemoje slovo: `invariant`.
    pub form: String,
    /// Padjezz, jesli forma jega imjejet.
    #[serde(serialize_with = "feature")]
    pub case: Option<Case>,
    /// Czislo, jesli forma jega imjejet.
    #[serde(serialize_with = "feature")]
    pub number: Option<Number>,
    /// Rod, jesli forma jega imjejet.
    #[serde(serialize_with = "feature")]
    pub gender: Option<Gender>,
    /// Oduszevljennostj, jesli forma ju imjejet.
    #[serde(serialize_with = "feature")]
    pub animacy: Option<Animacy>,
    /// Lico, jesli forma jega imjejet.
    #[serde(serialize_with = "feature")]
    pub person: Option<Person>,
    /// Znaczenije czislitjeljnogo.
    pub value: Option<u64>,
}
impl MorphAnalysis {
    /// Rozbor bjez priznakov.
    pub(crate) fn new(lemma: &str, pos: Pos, form: &str) -> Self {
        Self {
            lemma: lemma.into(),
            pos,
            form: form.into(),
            case: None,
            number: None,
            gender: None,
            animacy: None,
            person: None,
            value: None,
        }
    }
    /// Strojit formu snova iz rozbora prjamoj funkcijej jadrogo; kod nje vjerit
    /// sohranjenoj stroci. Vozvraszczajet `None`, jesli rozbor nje imjejet nudzznogo
    /// priznakogo ili jadro nje dajet czitajemoj formy.
    ///
    /// Osobyje sluczajy:
    ///
    /// - `irregular_present` strojit dvizzok dlja glagolov iz `hidden_verbs`
    ///   (vsje djevjatj jaczejkov pjervogo sprjazzenijego) i czitajet `IRREGULAR`;
    /// - mjestoimjennyje osnovy `drug`, `tak`, `vsjak` sohranjajut `y` po
    ///   zadnjenjebnom soglasnom v citatnoj formi: `drugyj`;
    /// - stjepjeni sravnjenijego i priczastija snaczala dajut osnovu
    ///   (`derivation`), potom polnoje okonczanije, jesli rozbor imjejet padjezz.
    pub fn inflect(&self) -> Option<String> {
        let w = &self.lemma;
        let (c, n, g, a, p) = (
            self.case,
            self.number,
            self.gender,
            self.animacy,
            self.person,
        );
        let word = match self.form.as_str() {
            "noun" => noun(w, c?, n?),
            "long" => adjective(w, c?, n?, g?, a?),
            "short" => short_adjective(w, c?, n?, g?, a?),
            "invariant" => w.clone(),
            "present" => verb(w, p?, n?),
            "present_sti_d" => verb(VerbLemma::Sti(w, Sti::D), p?, n?),
            "present_sti_t" => verb(VerbLemma::Sti(w, Sti::T), p?, n?),
            "irregular_present" => {
                let (person, number) = (p?, n?);
                if hidden_verbs().any(|v| v == w) {
                    verb(w, person, number)
                } else if number == Number::Singular {
                    IRREGULAR
                        .iter()
                        .find(|&&(lemma, p, _)| w == lemma && p == person)?
                        .2
                        .into()
                } else {
                    return None;
                }
            }
            "imperative" => imperative(w, p?, n?),
            "copula" => bytj(p?, n?),
            "future" => future_auxiliary(p?, n?),
            "infinitive" => infinitive(w),
            "l_participle" => l_participle(w, g?, n?),
            "present_gerund" => present_gerund(w),
            "past_gerund" => past_gerund(w),
            "personal" => pronoun(p?, n?, g?, c?),
            "clitic" => clitic_pronoun(p?, n?, g?, c?),
            "reflexive" => reflexive(c?),
            "clitic_reflexive" => clitic_reflexive(c?),
            "who" => format!("{}{}", w.strip_suffix("kto")?, who(c?)),
            "what" => format!("{}{}", w.strip_suffix("czto")?, what(c?)),
            "relative" => relative(c?, n?, g?, a?),
            "that" => that(c?, n?, g?, a?),
            "this" => this(c?, n?, g?, a?),
            "pronominal"
                if n? == Number::Singular
                    && g? == Gender::Masculine
                    && (matches!(c?, Case::Nominative | Case::Vocative)
                        || (c? == Case::Accusative && a? == Animacy::Inanimate)) =>
            {
                match w.as_str() {
                    "sam" | "odin" | "vesj" | "vjesj" => w.clone(),
                    "drug" | "tak" | "wsjak" | "vsjak" => format!("{w}yj"),
                    _ => pronominal(w, c?, n?, g?, a?),
                }
            }
            "pronominal" => pronominal(w, c?, n?, g?, a?),
            "cardinal" => numeral(self.value?, c?, g?, a?),
            "ordinal" => ordinal(self.value?),
            form => {
                let stem = derivation(form)?(w);
                match c {
                    Some(case) if !fallback::is_unreadable(&stem) => {
                        adjective(&stem, case, n?, g?, a?)
                    }
                    _ => stem,
                }
            }
        };
        // A cell the language does not have is no word to analyse.
        (!fallback::is_unreadable(&word) && word != fallback::ABSENT).then_some(word)
    }
}

/// Kazzdaja jaczejka paradigmy dlja citatnoj formy i czasti rjeczi, jeszcze
/// bjez provjerki.
///
/// - Suszczestvitjeljnoje: osmj padjezzov i tri czisla. Rod kod czitajet s
///   konjeca citatnoj formy (§3.2): `j'` ili `a` dajet zzenskij rod, `o` ili
///   `je` srjednij, ostaljnoje muzzskoj. Vjelikaja pjervaja bukva znaczit
///   oduszevljennostj (§2.1).
/// - Prilagatjeljnoje: polnaja i kratkaja forma i dvje stjepjeni sravnjenijego.
/// - Mjestoimjenije: `tot` imjejet formu `that`, `sjej` formu `this`. Osnovy
///   `moj`, `tvoj`, `svoj`, `nasz`, `vasz`, `czij`, `niczij`, `kotor`, `jak`,
///   `nijak`, `njejak` imjejut polnoje i kratkoje sklonjenije prilagatjeljnogo
///   (§5.3, §5.5–§5.6). Osnovy `tak`, `drug`, `kazzd`, `vsjak` imjejut
///   mjestoimjennoje i polnoje sklonjenije. Ostaljnyje imjejut toljko
///   mjestoimjennoje.
/// - Glagol: infinitiv, czetyrje priczastija, dva djejepriczastiji,
///   `l`-priczastije po rodu i czislu, nastojaszczeje vrjemja i povjelitjeljnoje
///   naklonjenije po licu i czislu. `bytj` takzze imjejet svjazku i buduszczeje
///   `budu`.
fn paradigm(lemma: &str, pos: Pos) -> Vec<MorphAnalysis> {
    let mut out = Vec::new();
    let make = |f: &str| MorphAnalysis::new(lemma, pos, f);
    match pos {
        Pos::Noun => {
            let gender = if lemma.ends_with("j'") || lemma.ends_with('a') {
                Gender::Feminine
            } else if lemma.ends_with('o') || lemma.ends_with("je") {
                Gender::Neuter
            } else {
                Gender::Masculine
            };
            let animacy = if lemma.starts_with(char::is_uppercase) {
                Animacy::Animate
            } else {
                Animacy::Inanimate
            };
            for n in Number::ALL {
                for c in Case::ALL {
                    out.push(MorphAnalysis {
                        case: Some(c),
                        number: Some(n),
                        gender: Some(gender),
                        animacy: Some(animacy),
                        ..make("noun")
                    });
                }
            }
        }
        Pos::Adjective | Pos::Pronoun => {
            let forms: &[&str] = match (pos, lemma) {
                (Pos::Adjective, _) => {
                    out.extend([make("comparative"), make("superlative")]);
                    &["long", "short"]
                }
                (_, "tot") => &["that"],
                (_, "sjej") => &["this"],
                // §5.3, §5.5–6: possessive and interrogative adjectives (long and short).
                (
                    _,
                    "moj" | "tvoj" | "svoj" | "nasz" | "vasz" | "czij" | "niczij" | "kotor" | "jak"
                    | "nijak" | "njejak",
                ) => &["long", "short"],
                (_, "tak" | "drug" | "kazzd" | "wsjak" | "vsjak") => &["pronominal", "long"],
                _ => &["pronominal"],
            };
            for a in Animacy::ALL {
                for g in Gender::ALL {
                    for n in Number::ALL {
                        for c in Case::ALL {
                            for f in forms {
                                out.push(MorphAnalysis {
                                    case: Some(c),
                                    number: Some(n),
                                    gender: Some(g),
                                    animacy: Some(a),
                                    ..make(f)
                                });
                            }
                        }
                    }
                }
            }
        }
        Pos::Verb => {
            for f in [
                "infinitive",
                "present_active",
                "past_active",
                "present_passive",
                "past_passive",
                "present_gerund",
                "past_gerund",
            ] {
                out.push(make(f));
            }
            for n in Number::ALL {
                for g in Gender::ALL {
                    out.push(MorphAnalysis {
                        number: Some(n),
                        gender: Some(g),
                        ..make("l_participle")
                    });
                }
                for p in Person::ALL {
                    for f in ["present", "imperative", "copula", "future"] {
                        if lemma == "bytj" || matches!(f, "present" | "imperative") {
                            out.push(MorphAnalysis {
                                number: Some(n),
                                person: Some(p),
                                ..make(f)
                            });
                        }
                    }
                }
            }
        }
        _ => {}
    }
    out
}

/// Koliczestvjennoje czislitjeljnoje v imjenitjeljnom padjezzi muzzskogo
/// rodogo: citatnaja forma czislogo.
fn cardinal(value: u64) -> String {
    numeral(
        value,
        Case::Nominative,
        Gender::Masculine,
        Animacy::Inanimate,
    )
}
/// Kazzdyj rozbor czislogo `value`: porjadkovoje czislitjeljnoje i
/// koliczestvjennoje po padjezzu, rodu i oduszevljennosti.
fn numerals(value: u64) -> Vec<MorphAnalysis> {
    let mut a = MorphAnalysis::new(&cardinal(value), Pos::Numeral, "ordinal");
    a.value = Some(value);
    let mut out = vec![a.clone()];
    a.form = "cardinal".into();
    for c in Case::ALL {
        for g in Gender::ALL {
            for anim in Animacy::ALL {
                out.push(MorphAnalysis {
                    case: Some(c),
                    gender: Some(g),
                    animacy: Some(anim),
                    ..a.clone()
                });
            }
        }
    }
    out
}

/// Slovarj ot okonczanija ili cjeloj formy k jeje rozboram.
type Index = BTreeMap<String, Vec<MorphAnalysis>>;
/// Zakrytyje klasy (§9 i mjestoimjenija §5): kazzdaja forma s gotovym rozborom.
/// Tablica hranit toljko formu, juzze prjamaja funkcija dajet snova.
///
/// # Mjestoimjenija i czislitjeljnyje
///
/// Vozvratnoje `sjebja` i jego klitika; `kto` i `czto` s pristavkami `ni-` i
/// `nje-`; otnositjeljnoje `izze`; licznyje mjestoimjenija i jih klitiki;
/// mjestoimjennyje osnovy `tot`, `sjej`, `t`, `sj`, `moj`, `tvoj`, `svoj`,
/// `nasz`, `vasz`, `kotor`, `vesj`, `vjesj`, `vsj`, `jak`, `tak`, `sam`, `in`,
/// `drug`, `odin`, `kazzd`, `nijak`, `njejak`, `wsjak`, `vsjak`, `czij`,
/// `niczij`; njeizmjenjajemyje `dvoje`, `naju`, `vaju`. Czislitjeljnyje: `0`–`19`,
/// djesjatki, sotnjy i szestj stupjenjev tysjaczi.
///
/// # Narjeczija (§9.1)
///
/// Mjestnyje i vrjemjennyje narjeczija rozliczajut mjesto i cjelj, jako
/// starocjerkovnoslavjanskij jazyk: `tu` (`here`) protiv `sjemo` (`to here`),
/// `tam` / `tamo`. Kod hranit spisok `tu`, `tam`, `zdjesj`, `sjemo`, `tamo`,
/// `dobro`, `jak`, `nijak`, `njejak`.
///
/// # Sojuzy (§9.3)
///
/// Soczinitjeljnyje: `i` (`and`), `a` (`and/but`, protivopostavljenije), `no`
/// (`but`), `ili` (`or`), `ni…ni` (`neither…nor`, slovo `ni`).
/// Podczinitjeljnyje: `czto` (`that`), `cztoby`, `jesli` (`if`), `kogda`
/// (`when`), `poka` (`while`), `jako` (`as, since`), `da` (`so that`).
///
/// # Czasticy (§9.4)
///
/// `li` (vopros i para `li…li`, vybor), `by` (uslovnoje naklonjenije), `zze`
/// (usiljenije), `nje` (otricanije, proklitika pri glagoli), `ni` (usiljennoje
/// otricanije), `-to` (oprjedjeljennostj), `vot` (ukazanije) i czasticy
/// trjetjego licogo povjelitjeljnogo naklonjenijego: `pustj`, `nehaj`, `da`
/// (§7.10).
///
/// # Glagoly
///
/// Tablica takzze imjejet formy glagolov iz `hidden_verbs` (infinitiv, vsje
/// djevjatj jaczejkov nastojaszczego vrjemjy i `l`-priczastije dlja osnovov na
/// soglasnyj), formy iz `IRREGULAR` i polnuju paradigmu svjazki `bytj` (§7.9).
///
/// Prjedlogov (§9.2) tablica nje hranit: jih dajet `governed_cases`.
static CLOSED: LazyLock<Index> = LazyLock::new(|| {
    let mut idx = Index::new();
    let mut add = |a: MorphAnalysis| {
        if let Some(word) = a.inflect() {
            idx.entry(word).or_default().push(a)
        }
    };
    for c in Case::ALL {
        for (lemma, f) in [
            ("sjebja", "reflexive"),
            ("sjebja", "clitic_reflexive"),
            ("kto", "who"),
            ("czto", "what"),
            ("nikto", "who"),
            ("niczto", "what"),
            ("njekto", "who"),
            ("njeczto", "what"),
        ] {
            add(MorphAnalysis {
                case: Some(c),
                ..MorphAnalysis::new(lemma, Pos::Pronoun, f)
            });
        }
        for n in Number::ALL {
            for g in Gender::ALL {
                let base = MorphAnalysis {
                    case: Some(c),
                    number: Some(n),
                    gender: Some(g),
                    ..MorphAnalysis::new("izze", Pos::Pronoun, "relative")
                };
                for a in Animacy::ALL {
                    add(MorphAnalysis {
                        animacy: Some(a),
                        ..base.clone()
                    });
                }
                for p in Person::ALL {
                    for f in ["personal", "clitic"] {
                        add(MorphAnalysis {
                            lemma: pronoun(p, n, g, Case::Nominative),
                            person: Some(p),
                            form: f.into(),
                            ..base.clone()
                        });
                    }
                }
            }
        }
    }
    for w in [
        "tot", "sjej", "t", "sj", "moj", "tvoj", "svoj", "nasz", "vasz", "kotor", "vesj", "vjesj",
        "vsj", "jak", "tak", "sam", "in", "drug", "odin", "kazzd", "nijak", "njejak", "wsjak",
        "vsjak", "czij", "niczij",
    ] {
        paradigm(w, Pos::Pronoun).into_iter().for_each(&mut add);
    }
    for (pos, words) in [
        (
            Pos::Conjunction,
            "i a no ili ni jesli czto cztoby kogda poka jako da ibo hotja",
        ),
        (Pos::Particle, "li by nje ni -to zze vot pustj nehaj da"),
        (
            Pos::Adverb,
            "tu tam zdjesj sjemo tamo dobro jak nijak njejak",
        ),
        (Pos::Pronoun, "dvoje naju vaju"),
    ] {
        for w in words.split_whitespace() {
            add(MorphAnalysis::new(w, pos, "invariant"));
        }
    }
    for lemma in hidden_verbs() {
        add(MorphAnalysis::new(lemma, Pos::Verb, "infinitive"));
        for n in Number::ALL {
            for p in Person::ALL {
                add(MorphAnalysis {
                    person: Some(p),
                    number: Some(n),
                    ..MorphAnalysis::new(lemma, Pos::Verb, "irregular_present")
                });
            }
            for g in Gender::ALL {
                add(MorphAnalysis {
                    gender: Some(g),
                    number: Some(n),
                    ..MorphAnalysis::new(lemma, Pos::Verb, "l_participle")
                });
            }
        }
        for (p, n) in [
            (Person::Second, Number::Singular),
            (Person::Second, Number::Dual),
            (Person::Second, Number::Plural),
            (Person::First, Number::Dual),
            (Person::First, Number::Plural),
        ] {
            add(MorphAnalysis {
                person: Some(p),
                number: Some(n),
                ..MorphAnalysis::new(lemma, Pos::Verb, "imperative")
            });
        }
    }
    for &(lemma, person, _) in IRREGULAR {
        add(MorphAnalysis {
            person: Some(person),
            number: Some(Number::Singular),
            ..MorphAnalysis::new(lemma, Pos::Verb, "irregular_present")
        });
    }
    paradigm("bytj", Pos::Verb).into_iter().for_each(&mut add);
    for value in (0..20)
        .chain((20..100).step_by(10))
        .chain((100..1000).step_by(100))
        .chain((1..=6).map(|n| 1000u64.pow(n)))
    {
        numerals(value).into_iter().for_each(&mut add);
    }
    idx
});

// Each core rewrite inspects the end of the stem only. Probe every
// participating letter/digraph plus an unaffected seam (empty tail).
// An extra vowelless probe captures the monosyllabic verb branch.
/// Pravila zamjeny okonczanijev i dlina najdlinnjejszogo okonczanijego.
///
/// Kazzdaja zamjena jadrogo smotrit toljko na konjec osnovy. Potomu kod strojit
/// paradigmy probnyh osnovov: odina osnova dlja kazzdoj bukvy ili digrafogo,
/// izze uczastvujet v zamjeni, i odina osnova s szvom bjez izmjenjenijego (pustyj
/// hvost). Jeszcze odina probnaja osnova bjez glasnogo nahodit sluczaj
/// odnoslozznyh glagolov (§7.3).
///
/// Kljucz jest okonczanije po probnoj golovi. Znaczenije jest spisok rozborov,
/// gdje citatnaja forma jest toljko hvost.
///
/// - Probnyje golovy: `ra` dlja prilagatjeljnyh; `ram` i `Ram` (oduszevljenno)
///   dlja suszczestvitjeljnyh; `ra` i `r` dlja glagolov.
/// - Szvy suszczestvitjeljnyh i prilagatjeljnyh: pustyj, `j`, `k`, `g`, `h`,
///   `c`, `cz`, `zz`, `sz`.
/// - Hvosty suszczestvitjeljnyh: pustyj, `j`, `a`, `ja`, `o`, `je`, `j'`, `a'`,
///   `ja'`.
/// - Szvy glagolov: pustyj, `j`, `ov`, `t`, `d`, `k`, `g`, `p`, `b`, `v`, `m`,
///   `s`, `z`, `h`, `cz`, `zz`, `sz`. Hvosty glagolov: `tj`, `atj`, `atj'`,
///   `ovatj`, `nutj`, `itj`, `jetj`.
///
/// Prjevoshodnaja stjepjenj tjerjajet `naj-` pjerjed sravnjenijem s golovoj.
static RULES: LazyLock<(Index, usize)> = LazyLock::new(|| {
    let mut rules = Index::new();
    let mut probe = |head: &str, tail: &str, pos, animate| {
        let word = format!("{head}{tail}");
        for mut a in paradigm(&word, pos) {
            let Some(surface) = a.inflect() else { continue };
            let surface = if a.form == "superlative" {
                surface.strip_prefix("naj").unwrap_or(&surface)
            } else {
                &surface
            };
            let Some(ending) = surface.strip_prefix(&head.to_ascii_lowercase()) else {
                continue;
            };
            a.lemma = tail.into();
            if animate {
                a.animacy = Some(Animacy::Animate);
            }
            rules.entry(ending.into()).or_default().push(a);
        }
    };
    for seam in ["", "j", "k", "g", "h", "c", "cz", "zz", "sz"] {
        probe("ra", seam, Pos::Adjective, false);
        for tail in ["", "j", "a", "ja", "o", "je", "j'", "a'", "ja'"] {
            for head in ["ram", "Ram"] {
                probe(head, &format!("{seam}{tail}"), Pos::Noun, head == "Ram");
            }
        }
    }
    for seam in [
        "", "j", "ov", "t", "d", "k", "g", "p", "b", "v", "m", "s", "z", "h", "cz", "zz", "sz",
    ] {
        for tail in [
            "tj", "ti", "atj", "atj'", "ovatj", "nutj", "itj", "jetj", "jetj'",
        ] {
            for head in ["ra", "r"] {
                probe(head, &format!("{seam}{tail}"), Pos::Verb, false);
            }
        }
    }
    // A root without its own vowel shows it in the present: `bratj'`, `bjeru`.
    let hard = [
        "b", "p", "d", "t", "k", "g", "h", "s", "z", "sz", "zz", "cz", "st",
    ];
    let rising = hard
        .iter()
        .flat_map(|first| ["r", "l", "n", "v"].map(|last| format!("{first}{last}")));
    let nasal = ["j", "nj", "mj", "pj", "klj", "cz", "zz"].map(str::to_owned);
    for root in rising.chain(nasal) {
        probe("na", &format!("{root}atj'"), Pos::Verb, false);
    }
    for (form, sti) in [("present_sti_d", Sti::D), ("present_sti_t", Sti::T)] {
        for n in Number::ALL {
            for p in Person::ALL {
                let surface = verb(VerbLemma::Sti("rasti", sti), p, n);
                if let Some(ending) = surface.strip_prefix("ra") {
                    rules.entry(ending.into()).or_default().push(MorphAnalysis {
                        person: Some(p),
                        number: Some(n),
                        ..MorphAnalysis::new("sti", Pos::Verb, form)
                    });
                }
            }
        }
    }
    for v in rules.values_mut() {
        v.sort();
        v.dedup();
    }
    let longest = rules.keys().map(String::len).max().unwrap_or_default();
    (rules, longest)
});

// A cardinal spells out base-1000 digits with explicit descending scale
// markers. Reconstruct the value first, then check every agreement cell.
/// Znaczenija, jazze mogit imjetj sostavnoje koliczestvjennoje czislitjeljnoje.
///
/// Takoje czislitjeljnoje piszet cifry po osnovaniju 1000 i javnyje nazvanija
/// stupjenjev v ubyvajuszczom porjadoci (§6.3). Kod snaczala vosstanavlivajet
/// znaczenije; potom [`analyze_form`] provjerjajet kazzduju jaczejku
/// soglasovanijego.
fn compound_values(surface: &str) -> BTreeSet<u64> {
    let mut vals = BTreeSet::from([(0u64, 0u64)]);
    for word in surface.split(' ') {
        let mut parts: BTreeSet<_> = CLOSED
            .get(word)
            .into_iter()
            .flatten()
            .filter_map(|a| a.value)
            .collect();
        for k in 1..=6 {
            let scale = 1000u64.pow(k);
            let name = cardinal(scale);
            if Number::ALL
                .into_iter()
                .any(|n| Case::ALL.into_iter().any(|c| noun(&name, c, n) == word))
            {
                parts.insert(scale);
            }
        }
        let mut next = BTreeSet::new();
        for (total, group) in vals {
            for &v in &parts {
                if v >= 1000 {
                    if let Some(t) = group
                        .max(1)
                        .checked_mul(v)
                        .and_then(|x| total.checked_add(x))
                    {
                        next.insert((t, 0));
                    }
                } else if group + v < 1000 {
                    next.insert((total, group + v));
                }
            }
        }
        vals = next;
    }
    vals.into_iter()
        .filter_map(|(t, g)| t.checked_add(g))
        .collect()
}

/// Pjerjebirajet kazzdoje okonczanije slovogo `s`, izze jest v `RULES`, i
/// vyzyvajet `visit` s ostatkom slovogo i rozborom. Slovo s `naj-` kod probujet
/// dva raza: cjelikom i bjez `naj-`. Vtoryj putj podhodit toljko dlja
/// prjevoshodnoj stjepjeni.
fn matches_rules(s: &str, mut visit: impl FnMut(&str, &MorphAnalysis)) {
    for (base, superlative) in
        std::iter::once((s, false)).chain(s.strip_prefix("naj").map(|x| (x, true)))
    {
        for len in 0..=base.len().min(RULES.1) {
            let Some((prefix, ending)) = base.split_at_checked(base.len() - len) else {
                continue;
            };
            for a in RULES.0.get(ending).into_iter().flatten() {
                if superlative != (a.form == "superlative") {
                    continue;
                }
                visit(prefix, a);
            }
        }
    }
}

/// Rozbirajet formu. Vozvraszczajet kazzdyj rozbor, jegozze prjamaja funkcija
/// prjevraszczajet snova v tu zze formu.
///
/// 1. Kod pjerjevodit formu v malyje bukvy. Stroka s inymi znakami, kromje
///    `a`–`z`, `'`, `-` i probjelogo, dajet pustyj spisok.
/// 2. Kod iskajet formu v `CLOSED`.
/// 3. Forma s probjelom jest sostavnoje czislitjeljnoje (granica jest 27
///    slovov): `compound_values`.
/// 4. Inako kod dobavljajet prjedlog iz `governed_cases`, a potom kazzdoje
///    pravilo iz `RULES`. On otbrasyvajet rozbor muzzskogo
///    suszczestvitjeljnogo bjez okonczanijego, jesli sja citatnaja forma
///    konczajet na `a`, `o`, `j`, `'` ili `je`. On takzze otbrasyvajet
///    prilagatjeljnoje so znakom `'`.
/// 5. Polnoje prilagatjeljnoje kod rozbirajet jeszcze raz: jego osnova mogit
///    bytj stjepjenj sravnjenijego ili priczastije. Dva szva sja rozbirajetje
///    njezavisimo.
/// 6. Ostajet toljko rozbor, izze [`MorphAnalysis::inflect`] prjevraszczajet
///    v tu zze formu. Tak prjamaja funkcija provjerjajet oba szva i kazzduju
///    zamjenu pod suffiksom.
/// 7. Porjadok: snaczala ljeksjemy iz `known_lemmas`, potom citatnyje formy
///    bjez znakogo `'` i bjez vjelikoj bukvy, potom ostaljnyje.
pub fn analyze_form(
    surface: &str,
    known_lemmas: Option<&BTreeMap<String, Vec<Pos>>>,
) -> Vec<MorphAnalysis> {
    let s = surface.to_lowercase();
    if s.is_empty()
        || !s
            .bytes()
            .all(|b| b.is_ascii_lowercase() || matches!(b, b'\'' | b' ' | b'-'))
    {
        return Vec::new();
    }
    let mut out = CLOSED.get(&s).cloned().unwrap_or_default();
    if s.contains(' ') {
        if s.split(' ').count() <= 27 {
            for value in compound_values(&s) {
                out.extend(numerals(value));
            }
        }
    } else {
        if !crate::governed_cases(&s).is_empty() {
            out.push(MorphAnalysis::new(&s, Pos::Preposition, "invariant"));
        }
        matches_rules(&s, |prefix, a| {
            let mut cand = a.clone();
            cand.lemma.insert_str(0, prefix);
            if cand.pos == Pos::Noun && cand.animacy == Some(Animacy::Animate) {
                if let Some(first) = cand.lemma.get_mut(..1) {
                    first.make_ascii_uppercase();
                }
            }
            // The generic bare masculine probe can also match a vowel-final lemma.
            if cand.pos == Pos::Noun
                && a.lemma.is_empty()
                && (cand.lemma.ends_with(['a', 'o', 'j', '\'']) || cand.lemma.ends_with("je"))
            {
                return;
            }
            if cand.pos == Pos::Adjective && cand.lemma.ends_with('\'') {
                return;
            }
            // Invert the two seams independently. The final forward replay checks
            // both, including any mutation under the degree or participle suffix.
            if cand.form == "long" {
                matches_rules(&cand.lemma, |root, rule| {
                    if derivation(&rule.form).is_some() {
                        out.push(MorphAnalysis {
                            lemma: format!("{root}{}", rule.lemma),
                            case: cand.case,
                            number: cand.number,
                            gender: cand.gender,
                            animacy: cand.animacy,
                            ..rule.clone()
                        });
                    }
                });
            }
            out.push(cand);
        });
    }
    out.retain(|a| a.inflect().as_deref() == Some(s.as_str()));
    let rank = |a: &MorphAnalysis| {
        (
            !known_lemmas
                .and_then(|d| d.get(&a.lemma))
                .is_some_and(|v| v.contains(&a.pos)),
            a.lemma.ends_with('\'') || a.lemma.starts_with(char::is_uppercase),
        )
    };
    out.sort_by(|a, b| rank(a).cmp(&rank(b)).then_with(|| a.cmp(b)));
    out.dedup();
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    fn check(cells: impl IntoIterator<Item = MorphAnalysis>) {
        let mut groups = BTreeMap::new();
        for a in cells {
            // A cell the language does not have (the copula's participles) has no form.
            let Some(word) = a.inflect() else {
                continue;
            };
            groups.entry(word).or_insert_with(Vec::new).push(a);
        }
        for (word, cells) in groups {
            let found = analyze_form(&word, None);
            for a in cells {
                assert!(found.contains(&a), "missing {a:?} for {word}");
            }
            assert!(found.iter().all(|a| a.inflect() == Some(word.clone())));
        }
    }
    #[test]
    fn nominal_inverse() {
        for l in [
            "dom", "Drug", "Konj", "otjec", "duh", "okno", "polje", "zzena", "ruka", "kniga",
            "zjemlja", "Sluga'", "notczj'", "myszj'",
        ] {
            check(paradigm(l, Pos::Noun));
        }
    }
    #[test]
    fn adjective_inverse() {
        for l in [
            "dobr", "vjelik", "tih", "svezz", "dolg", "otjec", "moj", "czij", "nasz", "jak",
        ] {
            check(paradigm(l, Pos::Adjective));
        }
    }
    #[test]
    fn verb_inverse() {
        for l in [
            "bytj", "czitatj", "carovatj", "dvinutj", "pitj", "jetj", "govoritj", "vidjetj'",
            "pisatj'", "lovitj", "platitj", "ljubitj", "kupitj", "lomitj", "mogitj", "pjekitj",
            "kovatj'",
        ] {
            check(paradigm(l, Pos::Verb));
        }
    }
    #[test]
    fn closed_inverse() {
        check(CLOSED.values().flatten().cloned());
        for stem in ["vjesj", "odin", "in"] {
            check(paradigm(stem, Pos::Pronoun));
        }
        for n in [21, 432, 2000, 13701, u64::MAX] {
            check(numerals(n));
        }
    }
    fn require(word: &str, lemma: &str, pos: Pos, form: &str) -> MorphAnalysis {
        let a = analyze_form(word, None)
            .into_iter()
            .find(|a| a.lemma == lemma && a.pos == pos && a.form == form)
            .unwrap_or_else(|| panic!("missing {lemma} {pos:?} {form} for {word}"));
        assert_eq!(a.inflect().as_deref(), Some(word));
        a
    }
    #[test]
    fn derived_agreement() {
        for (word, lemma, form) in [
            ("dobrjejszij", "dobr", "comparative"),
            ("najdobrjejszij", "dobr", "superlative"),
            ("dorozzejszij", "dorog", "comparative"),
            ("tiszejszij", "tih", "comparative"),
            ("vjeliczejszij", "vjelik", "comparative"),
            ("poczitanyj", "poczitatj", "past_passive"),
            ("rjeszenyj", "rjeszitj", "past_passive"),
            ("bityj", "bitj", "past_passive"),
            ("czitajuszczij", "czitatj", "present_active"),
            ("czitavszij", "czitatj", "past_active"),
            ("czitajemyj", "czitatj", "present_passive"),
            ("vidimyj", "vidjetj'", "present_passive"),
            ("poczitanuju", "poczitatj", "past_passive"),
        ] {
            let pos = if matches!(form, "comparative" | "superlative") {
                Pos::Adjective
            } else {
                Pos::Verb
            };
            assert!(require(word, lemma, pos, form).case.is_some());
        }
    }
    #[test]
    fn closed_pronouns_only() {
        for w in ["dom", "njego"] {
            assert!(!analyze_form(w, None).iter().any(|a| a.form == "pronominal"));
        }
        for (word, lemma, form) in [
            ("nikto", "nikto", "who"),
            ("nikoga", "nikto", "who"),
            ("niczto", "niczto", "what"),
            ("moj", "moj", "short"),
            ("moja", "moj", "short"),
            ("mojyj", "moj", "long"),
            ("mojego", "moj", "long"),
            ("svoju", "svoj", "short"),
            ("nasz", "nasz", "short"),
            ("naszij", "nasz", "long"),
            ("naju", "naju", "invariant"),
            ("vaju", "vaju", "invariant"),
            ("czij", "czij", "short"),
            ("czijyj", "czij", "long"),
            ("czijej", "czij", "long"),
            ("niczijego", "niczij", "long"),
            ("kotoryj", "kotor", "long"),
            ("jakyj", "jak", "long"),
            ("jak", "jak", "short"),
            ("nijakyj", "nijak", "long"),
            ("njejakyj", "njejak", "long"),
            ("dvoje", "dvoje", "invariant"),
            ("drugyj", "drug", "pronominal"),
        ] {
            require(word, lemma, Pos::Pronoun, form);
        }
    }
    #[test]
    fn lexical_forms() {
        for (words, pos) in [
            (
                "iz ot s do pjerjed u bjez dlja k po v na o pri",
                Pos::Preposition,
            ),
            (
                "i a no ili ni jesli czto cztoby kogda poka jako da",
                Pos::Conjunction,
            ),
            ("li by nje ni -to zze vot pustj nehaj da", Pos::Particle),
            (
                "tu tam zdjesj sjemo tamo dobro jak nijak njejak",
                Pos::Adverb,
            ),
        ] {
            for w in words.split_whitespace() {
                require(w, w, pos, "invariant");
            }
        }
    }
    #[test]
    fn irregular_verbs() {
        for (word, lemma, person, number) in [
            ("zzivu", "zzitj", Person::First, Number::Singular),
            ("plyvu", "plytj", Person::First, Number::Singular),
            ("idu", "idti", Person::First, Number::Singular),
            ("idjet", "idti", Person::Third, Number::Singular),
            ("idjeta", "idti", Person::Second, Number::Dual),
            ("idjetje", "idti", Person::Third, Number::Dual),
            ("hoczu", "hotjetj'", Person::First, Number::Singular),
            ("hoczesz", "hotjetj'", Person::Second, Number::Singular),
            ("njesu", "njesti", Person::First, Number::Singular),
            ("vjedu", "vjesti", Person::First, Number::Singular),
            ("vjezu", "vjezti", Person::First, Number::Singular),
        ] {
            let a = require(word, lemma, Pos::Verb, "irregular_present");
            assert_eq!((a.person, a.number), (Some(person), Some(number)));
        }
        // Velar -kti/-gti verbs are now recovered by the general regular probe table!
        for (word, lemma, person, number) in [
            ("mogu", "mogti", Person::First, Number::Singular),
            ("mozzet", "mogti", Person::Third, Number::Singular),
            ("pomogut", "pomogti", Person::Third, Number::Plural),
            ("pjeczet", "pjekti", Person::Third, Number::Singular),
            ("bjerjezzet", "bjerjegti", Person::Third, Number::Singular),
        ] {
            let a = require(word, lemma, Pos::Verb, "present");
            assert_eq!((a.person, a.number), (Some(person), Some(number)));
        }
        require("hotisz", "hotjetj'", Pos::Verb, "present");
        for inf in [
            "idti",
            "jesti",
            "njesti",
            "vjesti",
            "vjezti",
            "mogti",
            "pomogti",
            "pjekti",
            "tjekti",
            "bjerjegti",
        ] {
            require(inf, inf, Pos::Verb, "infinitive");
        }
        assert!(
            !analyze_form("njestj", None)
                .iter()
                .any(|a| a.lemma == "njesti")
        );
        // "Go" and "eat" remain distinct in every cell.
        assert!(!analyze_form("idu", None).iter().any(|a| a.lemma == "jesti"));
        assert!(!analyze_form("jedu", None).iter().any(|a| a.lemma == "idti"));
        require("jedu", "jesti", Pos::Verb, "irregular_present");
        for (word, lemma) in [
            ("mogl", "mogti"),
            ("pomogl", "pomogti"),
            ("njesl", "njesti"),
            ("pjekl", "pjekti"),
            ("vjel", "vjesti"),
            ("vjezl", "vjezti"),
            ("tjekl", "tjekti"),
            ("bjerjegl", "bjerjegti"),
        ] {
            let a = require(word, lemma, Pos::Verb, "l_participle");
            assert_eq!(
                (a.gender, a.number),
                (Some(Gender::Masculine), Some(Number::Singular))
            );
        }
        assert!(
            !analyze_form("pomog", None)
                .iter()
                .any(|a| a.form == "l_participle")
        );
    }
    #[test]
    fn ranking() {
        let known = BTreeMap::from([("Drug".to_string(), vec![Pos::Noun])]);
        let found = analyze_form("DRUGA", Some(&known));
        assert_eq!(found.first().unwrap().lemma, "Drug");
        assert!(analyze_form("?", None).is_empty());
    }
}
