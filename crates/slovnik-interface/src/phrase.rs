//! Grammaticzeskoje postrojenije fraz intjerfjejsogo.
//!
//! Kazzdaja fraza jest poslidovatjeljnostj czastjev [`Part`]. Ni odina
//! rusinskaja forma nje jest zapisana kak gotovaja stroka: kazzdoje slovo
//! vyvodit sja iz [`crate::lemmas::resolve_lemma`] i sklonjajet sja czerjez
//! `ruthenian_core`. Imjennaja gruppa [`Np`] avtomaticzeski provirjajet
//! upravljenije prjedlogogo (`slovnik_ling::governed_cases`), upravljenije
//! czislitjeljnogo (§6.1) i soglasovanije prilagatjeljnyh i mistoimjenijev
//! s glavnym slovom.

use ruthenian_core::{
    Animacy, Case, Gender, Noun, Number, Person, adjective, bytj, clitic_pronoun, clitic_reflexive,
    comparative, conditional, future, imperative, infinitive, l_participle, noun, numeral, ordinal,
    past_passive_participle, perfect, possessive, pronominal, pronoun, reflexive,
    reflexive_possessive, relative, short_adjective, short_possessive, short_reflexive_possessive,
    superlative, that, this, verb, what, what_kind, which, who, whose,
};
use slovnik_ling::governed_cases;

use crate::lemmas::{LemmaId, resolve_lemma};

/// Rjegistr bukvov pri vyvodi gotovogo slovogo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cap {
    /// Strocznyje bukvy, kak vozvraszczajet `ruthenian_core`.
    None,
    /// Pjervaja bukva zaglavnaja.
    First,
    /// Vsje bukvy zaglavnyje.
    All,
}

/// Stilj ili stjepjenj prilagatjeljnogo (§4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AdjStyle {
    /// Polnoje, oprjedjeljennoje sklonjenije (§4.2).
    Long,
    /// Kratkoje, njeoprjedjeljennoje sklonjenije (§4.1).
    Short,
    /// Sravnitjeljnaja stjepjenj (§4.3).
    Comparative,
    /// Prjevoshodnaja stjepjenj (§4.3).
    Superlative,
}

/// Prilagatjeljnoje-oprjedjeljenije v imjennoj gruppi [`Np`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AdjMod {
    /// Objavlennoje prilagatjeljnoje.
    pub lemma: LemmaId,
    /// Forma prilagatjeljnogo.
    pub style: AdjStyle,
}

/// Ukazatjeljnoje ili pritjazzatjeljnoje mistoimjenije v [`Np`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Det {
    /// `sjej` (§5.4).
    This,
    /// `tot` (§5.4).
    That,
    /// `vjesj` (`pronominal("vsj", ...)`).
    Every,
    /// `kotoryj` (§5.5).
    Which,
    /// `jakyj` (§5.5).
    WhatKind,
    /// `czij` (§5.5).
    Whose,
    /// Pritjazzatjeljnoje mistoimjenije (§5.3).
    Possessive {
        /// Lico obladatjeljego.
        person: Person,
        /// Czislo obladatjeljego.
        poss_number: Number,
        /// Rod obladatjeljego.
        poss_gender: Gender,
    },
    /// Vozvratnoje pritjazzatjeljnoje `svoj` (§5.3).
    ReflexivePossessive,
}

/// Czislitjeljnoje v imjennoj gruppi [`Np`] s upravljenijem po §6.1.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NumSpec {
    /// Koliczestvjennoje czislitjeljnoje slovami czerjez `ruthenian_core::numeral`.
    Words(u64),
    /// Czislo ciframi, no suszczestvitjeljnoje vsje ravno podczinjajet sja pravilu §6.1.
    Digits(u64),
}

/// Glavnoje slovo imjennoj gruppy [`Np`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Head {
    /// Suszczestvitjeljnoje; rod i oduszevljennostj sja czitajut iz `Noun::reading`.
    Noun(LemmaId),
    /// Substantivirovanoje prilagatjeljnoje s zadanym rodom i oduszevljennostju.
    SubstAdj {
        /// Objavlennoje prilagatjeljnoje.
        lemma: LemmaId,
        /// Rod.
        gender: Gender,
        /// Oduszevljennostj.
        animacy: Animacy,
    },
}

/// Imjennaja gruppa: prjedlog, czislitjeljnoje, mistoimjenije, prilagatjeljnyje i glavnoje slovo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Np {
    /// Njeobjazatjeljnyj prjedlog; jego upravljenije provirjajet `governed_cases`.
    pub prep: Option<LemmaId>,
    /// Padjezz gruppy.
    pub case: Case,
    /// Czislo gruppy (pri prjamom padjezzi s czislitjeljnym rjeszajet pravilo §6.1).
    pub number: Number,
    /// Njeobjazatjeljnoje czislitjeljnoje.
    pub numeral: Option<NumSpec>,
    /// Njeobjazatjeljnoje oprjedjelitjeljnoje mistoimjenije.
    pub det: Option<Det>,
    /// Prilagatjeljnyje, soglasovanyje s glavnym slovom.
    pub adjs: &'static [AdjMod],
    /// Glavnoje slovo gruppy.
    pub head: Head,
    /// Rjegistr pjervogo slovogo gruppy (ili vsjeh slovov pri `Cap::All`).
    pub cap: Cap,
}

/// Forma glagologo dlja [`Part::Verb`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VerbForm {
    /// Infinitiv.
    Infinitive,
    /// Njeproszedszeje vrjemja (`ruthenian_core::verb`).
    Present(Person, Number),
    /// Povjelitjeljnoje naklonjenije (`ruthenian_core::imperative`).
    Imperative(Person, Number),
    /// Priczastije na `-l` (`ruthenian_core::l_participle`).
    LParticiple(Gender, Number),
    /// Pjerfjekt (`ruthenian_core::perfect`).
    Perfect(Person, Number, Gender),
    /// Buduszczeje vrjemja (`ruthenian_core::future`).
    Future(Person, Number),
    /// Uslovnoje naklonjenije (`ruthenian_core::conditional`).
    Conditional(Gender, Number),
    /// Svjazka `bytj` (`ruthenian_core::bytj`).
    Copula(Person, Number),
    /// Kratkoje stradatjeljnoje priczastije proszedszego vrjemjy v imjenitjeljnom padjezzi.
    PassivePred(Gender, Number),
}

/// Vid mistoimjenijego dlja [`Part::Pron`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PronKind {
    /// Licznoje mistoimjenije (§5.1).
    Personal(Person),
    /// Klitika licznogo mistoimjenijego (§5.1a).
    Clitic(Person),
    /// Vozvratnoje mistoimjenije (§5.2).
    Reflexive,
    /// Vozvratnaja klitika `sja` / `si` (§5.2).
    CliticReflexive,
    /// `sjej` (§5.4).
    This,
    /// `tot` (§5.4).
    That,
    /// `kto` (§5.5).
    Who,
    /// `czto` (§5.5).
    What,
    /// `niczto` (`ni` + `what`).
    NegWhat,
    /// `izze` (§5.5).
    Relative,
    /// Pritjazzatjeljnoje (§5.3).
    Possessive(Person, Number, Gender),
    /// Kratkoje pritjazzatjeljnoje (§5.3).
    ShortPossessive(Person, Number, Gender),
    /// `svoj` (§5.3).
    ReflexivePossessive,
    /// Kratkoje `svoj` (§5.3).
    ShortReflexivePossessive,
    /// `czij` (§5.5).
    Whose,
    /// `kotoryj` (§5.5).
    Which,
    /// `jakyj` (§5.5).
    WhatKind,
}

/// Sposob obrazovanijego sokraszczenijego iz gotovoj formy jazykogo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AbbrevSpec {
    /// Pjervyje `chars` bukvov polnogo prilagatjeljnogo + toczka.
    Adj {
        /// Objavlennoje prilagatjeljnoje.
        lemma: LemmaId,
        /// Rod.
        gender: Gender,
        /// Czislo bukvov.
        chars: usize,
    },
    /// Pjervyje `chars` bukvov imjenitjeljnogo padjezzogo suszczestvitjeljnogo + toczka.
    Noun {
        /// Objavlennoje suszczestvitjeljnoje.
        lemma: LemmaId,
        /// Czislo bukvov.
        chars: usize,
    },
    /// Pjervyje `chars` bukvov infinitivogo glagologo + toczka.
    Verb {
        /// Objavlennyj glagol.
        lemma: LemmaId,
        /// Czislo bukvov.
        chars: usize,
    },
    /// Zapisj `N-je` iz `ruthenian_core::ordinal(N)` (okonczanije srjednogo rodogo).
    OrdinalNeuter(u64),
}

/// Zakrytyj spisok tjehniczeskih i sobstvjennyh znakov vnje rusinskoj morfologijy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Token {
    /// Kodirovka `ASCII`.
    Ascii,
    /// `VASM` (`WebAssembly`).
    Vasm,
    /// `PIE` (praindojevropjejskij).
    Pie,
    /// `KWIC` (kontekstnyj poisk).
    Kwic,
    /// `FST` (konjecznyj avtomat).
    Fst,
    /// `MDS` (mnogomirnoje szkalovanije).
    Mds,
    /// `PCFP` (entropija paradigmy).
    Pcfp,
    /// `SHA-256`.
    Sha256,
    /// `HTTP`.
    Http,
    /// `MiB`.
    MiB,
    /// Jazyk programmirovanijego `Rust`.
    Rust,
    /// Razdil sajta `Grift`.
    Grift,
    /// Razdil sajta `Ratatui`.
    Ratatui,
    /// Funkcija `log10`.
    Log10,
    /// Imja `Zipf`.
    Zipf,
    /// Imja `Heaps`.
    Heaps,
    /// Imja `Ogijenko`.
    Ogijenko,
    /// Metka slojego `S1`.
    S1,
    /// Metka slojego `S1a`.
    S1a,
    /// Metka slojego `S2`.
    S2,
    /// Metka slojego `S2m`.
    S2m,
    /// Metka slojego `S3`.
    S3,
    /// Metka slojego `S4f`.
    S4f,
    /// Metka slojego `S4o`.
    S4o,
    /// Metka slojego `S5v`.
    S5v,
    /// Metka slojego `S5o`.
    S5o,
    /// Kod jazykogo `qru`.
    Qru,
    /// Vjersija shemy `2.0`.
    Version20,
    /// Bukva `A` v zagolovoci tablicy.
    LetterA,
    /// Bukva `B` v zagolovoci tablicy.
    LetterB,
    /// Citirujemoje okonczanije `-yj`.
    EndYj,
    /// Citirujemoje okonczanije `-ij`.
    EndIj,
    /// Citirujemoje okonczanije `-tj`.
    EndTj,
    /// Citirujemoje okonczanije `-ti`.
    EndTi,
    /// Citirujemoje okonczanije `-czj`.
    EndCzj,
    /// Citirujemaja bukva `j`.
    LetterJ,
    /// Citirujemaja czastj `l-` (`l-priczastije`).
    PrefixL,
    /// Citirujemaja czastj `viki-`.
    PrefixViki,
}

impl Token {
    /// Strokovaja zapisj tjehniczeskogo znakogo.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Ascii => "ASCII",
            Self::Vasm => "VASM",
            Self::Pie => "PIE",
            Self::Kwic => "KWIC",
            Self::Fst => "FST",
            Self::Mds => "MDS",
            Self::Pcfp => "PCFP",
            Self::Sha256 => "SHA-256",
            Self::Http => "HTTP",
            Self::MiB => "MiB",
            Self::Rust => "Rust",
            Self::Grift => "Grift",
            Self::Ratatui => "Ratatui",
            Self::Log10 => "log10",
            Self::Zipf => "Zipf",
            Self::Heaps => "Heaps",
            Self::Ogijenko => "Ogijenko",
            Self::S1 => "S1",
            Self::S1a => "S1a",
            Self::S2 => "S2",
            Self::S2m => "S2m",
            Self::S3 => "S3",
            Self::S4f => "S4f",
            Self::S4o => "S4o",
            Self::S5v => "S5v",
            Self::S5o => "S5o",
            Self::Qru => "qru",
            Self::Version20 => "2.0",
            Self::LetterA => "A",
            Self::LetterB => "B",
            Self::EndYj => "-yj",
            Self::EndIj => "-ij",
            Self::EndTj => "-tj",
            Self::EndTi => "-ti",
            Self::EndCzj => "-czj",
            Self::LetterJ => "j",
            Self::PrefixL => "l-",
            Self::PrefixViki => "viki-",
        }
    }
}

/// Polnyj objavlennyj spisok dopustimyh tjehniczeskih i sobstvjennyh znakov.
pub const DECLARED_TOKENS: &[&str] = &[
    "ASCII", "VASM", "WASM", "PIE", "KWIC", "FST", "MDS", "PCFP", "SHA-256", "SHA", "HTTP", "MiB",
    "Rust", "Grift", "Ratatui", "log10", "Zipf", "Heaps", "Ogijenko", "S1", "S1a", "S2", "S2m",
    "S3", "S4f", "S4o", "S5v", "S5o", "qru", "2.0", "A", "B", "j", "l", "yj", "ij", "tj", "ti",
    "czj", "viki",
];

/// Odin eljemjent frazy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    /// Imjennaja gruppa s soglasovanijem i upravljenijem.
    Np(Np),
    /// Otdiljnoje prilagatjeljnoje.
    Adj {
        /// Objavlennoje prilagatjeljnoje.
        lemma: LemmaId,
        /// Stilj.
        style: AdjStyle,
        /// Padjezz.
        case: Case,
        /// Czislo.
        number: Number,
        /// Rod.
        gender: Gender,
        /// Oduszevljennostj.
        animacy: Animacy,
        /// Rjegistr.
        cap: Cap,
    },
    /// Glagol ili svjazka.
    Verb {
        /// Objavlennyj glagol.
        lemma: LemmaId,
        /// Forma glagologo.
        form: VerbForm,
        /// Rjegistr.
        cap: Cap,
    },
    /// Mistoimjenije iz `ruthenian_core::pronoun`.
    Pron {
        /// Vid mistoimjenijego.
        kind: PronKind,
        /// Padjezz.
        case: Case,
        /// Czislo.
        number: Number,
        /// Rod.
        gender: Gender,
        /// Oduszevljennostj.
        animacy: Animacy,
        /// Rjegistr.
        cap: Cap,
    },
    /// Czislitjeljnoje iz `ruthenian_core::numeral`.
    Num {
        /// Znaczenije.
        value: u64,
        /// Padjezz.
        case: Case,
        /// Rod.
        gender: Gender,
        /// Oduszevljennostj.
        animacy: Animacy,
        /// Rjegistr.
        cap: Cap,
    },
    /// Njeizminjajemyj cljen (prjedlog, sojuz, czastica, nariczije) ili citatnaja forma.
    Word {
        /// Objavlennoje slovo.
        lemma: LemmaId,
        /// Rjegistr.
        cap: Cap,
    },
    /// Citatnaja forma slovogo kak primir (sohranjajet znak citaty `'` i rjegistr §2.1).
    Citation(LemmaId),
    /// Sokraszczenije, vyvedjennoje iz polnoj formy.
    Abbrev {
        /// Pravilo sokraszczenijego.
        spec: AbbrevSpec,
        /// Rjegistr.
        cap: Cap,
    },
    /// Objavlennyj tjehniczeskij ili sobstvjennyj znak.
    Token(Token),
    /// Misto podstanovki `{imja}` dlja `t(key, values)`.
    Placeholder(&'static str),
    /// Znak prjepinanijego, cifra ili nomjer razdilogo `§`.
    Punct(&'static str),
    /// Skljejivajet sosjednije czasti bjez probjelogo.
    Glue,
}

/// Primjenjajet rjegistr [`Cap`] k stroci.
fn apply_cap(mut s: String, cap: Cap) -> String {
    match cap {
        Cap::None => s,
        Cap::First => {
            if let Some(first) = s.get_mut(..1) {
                first.make_ascii_uppercase();
            }
            s
        }
        Cap::All => {
            s.make_ascii_uppercase();
            s
        }
    }
}

/// Upravljenije czislitjeljnogo v prjamom padjezzi (§6.1).
pub const fn numeral_governs(value: u64) -> (Case, Number) {
    let last_two = value % 100;
    if last_two >= 11 && last_two <= 14 {
        return (Case::Genitive, Number::Plural);
    }
    match value % 10 {
        1 => (Case::Nominative, Number::Singular),
        2 => (Case::Nominative, Number::Dual),
        3 | 4 => (Case::Nominative, Number::Plural),
        _ => (Case::Genitive, Number::Plural),
    }
}

/// Sklonjajet prilagatjeljnoje po [`AdjStyle`].
fn inflect_adj(
    lemma: LemmaId,
    style: AdjStyle,
    case: Case,
    number: Number,
    gender: Gender,
    animacy: Animacy,
) -> String {
    let stem = resolve_lemma(lemma).citation;
    match style {
        AdjStyle::Long => adjective(&stem, case, number, gender, animacy),
        AdjStyle::Short => short_adjective(&stem, case, number, gender, animacy),
        AdjStyle::Comparative => {
            let cmp = comparative(&stem);
            adjective(&cmp, case, number, gender, animacy)
        }
        AdjStyle::Superlative => {
            let sup = superlative(&stem);
            adjective(&sup, case, number, gender, animacy)
        }
    }
}

/// Sklonjajet oprjedjelitjeljnoje mistoimjenije [`Det`].
fn inflect_det(det: Det, case: Case, number: Number, gender: Gender, animacy: Animacy) -> String {
    match det {
        Det::This => this(case, number, gender, animacy),
        Det::That => that(case, number, gender, animacy),
        Det::Every => pronominal("vsj", case, number, gender, animacy),
        Det::Which => which(case, number, gender, animacy),
        Det::WhatKind => what_kind(case, number, gender, animacy),
        Det::Whose => whose(case, number, gender, animacy),
        Det::Possessive {
            person,
            poss_number,
            poss_gender,
        } => possessive(
            person,
            poss_number,
            poss_gender,
            case,
            number,
            gender,
            animacy,
        ),
        Det::ReflexivePossessive => reflexive_possessive(case, number, gender, animacy),
    }
}

/// Strojit vsje slova imjennoj gruppy [`Np`] s provirkoj upravljenijego i soglasovanijego.
fn render_np(np: Np) -> Vec<String> {
    let mut words = Vec::new();
    let (gender, animacy, head_citation) = match np.head {
        Head::Noun(id) => {
            let cit = resolve_lemma(id).citation;
            let r = Noun::new(&cit).reading();
            assert!(
                r.stem != "?",
                "njeczytajemoje suszczestvitjeljnoje: {id:?} (`{cit}`)"
            );
            (r.gender, r.animacy, cit)
        }
        Head::SubstAdj {
            lemma,
            gender,
            animacy,
        } => (gender, animacy, resolve_lemma(lemma).citation),
    };

    if let Some(prep_id) = np.prep {
        let prep_word = resolve_lemma(prep_id).citation;
        let allowed = governed_cases(&prep_word);
        assert!(
            allowed.contains(&np.case),
            "prjedlog `{prep_word}` nje upravljajet padjezzom {:?} (dopustimyje: {allowed:?})",
            np.case
        );
        words.push(prep_word);
    }

    let direct = matches!(
        np.case,
        Case::Nominative | Case::Accusative | Case::Vocative
    );
    let (eff_case, eff_num) = match np.numeral {
        Some(NumSpec::Words(n) | NumSpec::Digits(n)) if direct => {
            let (gov_case, gov_num) = numeral_governs(n);
            let final_case = if gov_case == Case::Nominative {
                np.case
            } else {
                gov_case
            };
            (final_case, gov_num)
        }
        Some(_) => (np.case, Number::Plural),
        None => (np.case, np.number),
    };

    if let Some(num) = np.numeral {
        match num {
            NumSpec::Words(n) => words.push(numeral(n, np.case, gender, animacy)),
            NumSpec::Digits(n) => words.push(n.to_string()),
        }
    }

    if let Some(det) = np.det {
        words.push(inflect_det(det, eff_case, eff_num, gender, animacy));
    }

    for adj in np.adjs {
        words.push(inflect_adj(
            adj.lemma, adj.style, eff_case, eff_num, gender, animacy,
        ));
    }

    let head_surface = match np.head {
        Head::Noun(_) => noun(&head_citation, eff_case, eff_num),
        Head::SubstAdj { .. } => adjective(&head_citation, eff_case, eff_num, gender, animacy),
    };
    words.push(head_surface);

    match np.cap {
        Cap::None => words,
        Cap::First => {
            if let Some(first) = words.first_mut() {
                *first = apply_cap(std::mem::take(first), Cap::First);
            }
            words
        }
        Cap::All => words.into_iter().map(|w| apply_cap(w, Cap::All)).collect(),
    }
}

/// Strojit gotovuju stroku iz poslidovatjeljnosti [`Part`].
pub fn render_phrase(parts: &[Part]) -> String {
    let mut out = String::new();
    let mut glue_next = false;

    for part in parts {
        if matches!(part, Part::Glue) {
            glue_next = true;
            continue;
        }
        let pieces: Vec<String> = match *part {
            Part::Np(np) => render_np(np),
            Part::Adj {
                lemma,
                style,
                case,
                number,
                gender,
                animacy,
                cap,
            } => vec![apply_cap(
                inflect_adj(lemma, style, case, number, gender, animacy),
                cap,
            )],
            Part::Verb { lemma, form, cap } => {
                let cit = resolve_lemma(lemma).citation;
                let s = match form {
                    VerbForm::Infinitive => infinitive(cit.as_str()),
                    VerbForm::Present(p, n) => verb(cit.as_str(), p, n),
                    VerbForm::Imperative(p, n) => imperative(cit.as_str(), p, n),
                    VerbForm::LParticiple(g, n) => l_participle(cit.as_str(), g, n),
                    VerbForm::Perfect(p, n, g) => perfect(cit.as_str(), p, n, g),
                    VerbForm::Future(p, n) => future(cit.as_str(), p, n),
                    VerbForm::Conditional(g, n) => conditional(cit.as_str(), g, n),
                    VerbForm::Copula(p, n) => bytj(p, n),
                    VerbForm::PassivePred(g, n) => {
                        let stem = past_passive_participle(cit.as_str());
                        short_adjective(&stem, Case::Nominative, n, g, Animacy::Inanimate)
                    }
                };
                vec![apply_cap(s, cap)]
            }
            Part::Pron {
                kind,
                case,
                number,
                gender,
                animacy,
                cap,
            } => {
                let s = match kind {
                    PronKind::Personal(p) => pronoun(p, number, gender, case),
                    PronKind::Clitic(p) => clitic_pronoun(p, number, gender, case),
                    PronKind::Reflexive => reflexive(case),
                    PronKind::CliticReflexive => clitic_reflexive(case),
                    PronKind::This => this(case, number, gender, animacy),
                    PronKind::That => that(case, number, gender, animacy),
                    PronKind::Who => who(case),
                    PronKind::What => what(case),
                    PronKind::NegWhat => format!("ni{}", what(case)),
                    PronKind::Relative => relative(case, number, gender),
                    PronKind::Possessive(p, pn, pg) => {
                        possessive(p, pn, pg, case, number, gender, animacy)
                    }
                    PronKind::ShortPossessive(p, pn, pg) => {
                        short_possessive(p, pn, pg, case, number, gender, animacy)
                    }
                    PronKind::ReflexivePossessive => {
                        reflexive_possessive(case, number, gender, animacy)
                    }
                    PronKind::ShortReflexivePossessive => {
                        short_reflexive_possessive(case, number, gender, animacy)
                    }
                    PronKind::Whose => whose(case, number, gender, animacy),
                    PronKind::Which => which(case, number, gender, animacy),
                    PronKind::WhatKind => what_kind(case, number, gender, animacy),
                };
                vec![apply_cap(s, cap)]
            }
            Part::Num {
                value,
                case,
                gender,
                animacy,
                cap,
            } => vec![apply_cap(numeral(value, case, gender, animacy), cap)],
            Part::Word { lemma, cap } => vec![apply_cap(resolve_lemma(lemma).citation, cap)],
            Part::Citation(lemma) => vec![resolve_lemma(lemma).citation],
            Part::Abbrev { spec, cap } => {
                let s = match spec {
                    AbbrevSpec::Adj {
                        lemma,
                        gender,
                        chars,
                    } => {
                        let full = inflect_adj(
                            lemma,
                            AdjStyle::Long,
                            Case::Nominative,
                            Number::Singular,
                            gender,
                            Animacy::Inanimate,
                        );
                        let cut: String = full.chars().take(chars).collect();
                        format!("{cut}.")
                    }
                    AbbrevSpec::Noun { lemma, chars } => {
                        let full = noun(
                            &resolve_lemma(lemma).citation,
                            Case::Nominative,
                            Number::Singular,
                        );
                        let cut: String = full.chars().take(chars).collect();
                        format!("{cut}.")
                    }
                    AbbrevSpec::Verb { lemma, chars } => {
                        let full = infinitive(resolve_lemma(lemma).citation.as_str());
                        let cut: String = full.chars().take(chars).collect();
                        format!("{cut}.")
                    }
                    AbbrevSpec::OrdinalNeuter(n) => {
                        let stem = ordinal(n);
                        let full = adjective(
                            &stem,
                            Case::Nominative,
                            Number::Singular,
                            Gender::Neuter,
                            Animacy::Inanimate,
                        );
                        let suffix = full.strip_prefix(&stem).unwrap_or("je");
                        format!("{n}-{suffix}")
                    }
                };
                vec![apply_cap(s, cap)]
            }
            Part::Token(tok) => vec![tok.as_str().to_owned()],
            Part::Placeholder(name) => vec![format!("{{{name}}}")],
            Part::Punct(p) => vec![p.to_owned()],
            Part::Glue => unreachable!(),
        };

        for piece in pieces {
            if piece.is_empty() {
                continue;
            }
            let no_space_before = matches!(
                piece.as_str(),
                "." | "," | ";" | ":" | "!" | "?" | ")" | "]" | "…" | "%"
            );
            let no_space_after_prev = out.ends_with('(')
                || out.ends_with('[')
                || out.ends_with('-')
                || out.ends_with('"') && glue_next;
            if !out.is_empty() && !glue_next && !no_space_before && !no_space_after_prev {
                out.push(' ');
            }
            out.push_str(&piece);
            glue_next = false;
        }
    }
    out
}
