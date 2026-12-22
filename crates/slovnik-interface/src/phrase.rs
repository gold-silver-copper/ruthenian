//! Grammaticzeskoje postrojenije fraz intjerfjejsogo.
//!
//! Kazzdaja fraza jest posljedovatjeljnostj czastjev [`Part`]. Ni odina
//! rusinskaja forma nje jest zapisana kak gotovaja stroka: kazzdoje slovo
//! vyvodit sja iz [`crate::lemmas::resolve_lemma`] i sklonjajet sja czerjez
//! `ruthenian_core`. Imjennaja gruppa [`Np`] avtomaticzeski provjerjajet
//! upravljenije prjedlogogo (`slovnik_ling::governed_cases`), upravljenije
//! czislitjeljnogo (§6.1) i soglasovanije prilagatjeljnyh i mjestoimjenijev
//! s glavnym slovom.

use ruthenian_ast::{RealizeConfig, realize_np};
use ruthenian_core::{
    Animacy, Case, Gender, Noun, Number, Person, adjective, bytj, clitic_pronoun, clitic_reflexive,
    comparative, conditional, future, imperative, infinitive, l_participle, noun, numeral, ordinal,
    past_passive_participle, perfect, possessive, pronoun, reflexive, reflexive_possessive,
    relative, short_adjective, short_possessive, short_reflexive_possessive, superlative, that,
    this, verb, what, what_kind, which, who, whose,
};
use slovnik_ling::governed_cases;

use crate::lemmas::{LemmaId, SlovnikLexicon, resolve_lemma};

pub use ruthenian_ast::{Det, NumSpec, numeral_governs};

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

/// Imjennaja gruppa: prjedlog, czislitjeljnoje, mjestoimjenije, prilagatjeljnyje i glavnoje slovo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Np {
    /// Njeobjazatjeljnyj prjedlog; jego upravljenije provjerjajet `governed_cases`.
    pub prep: Option<LemmaId>,
    /// Padjezz gruppy.
    pub case: Case,
    /// Czislo gruppy (pri prjamom padjezzi s czislitjeljnym rjeszajet pravilo §6.1).
    pub number: Number,
    /// Njeobjazatjeljnoje czislitjeljnoje.
    pub numeral: Option<NumSpec>,
    /// Njeobjazatjeljnoje oprjedjelitjeljnoje mjestoimjenije.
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

/// Vid mjestoimjenijego dlja [`Part::Pron`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PronKind {
    /// Licznoje mjestoimjenije (§5.1).
    Personal(Person),
    /// Klitika licznogo mjestoimjenijego (§5.1a).
    Clitic(Person),
    /// Vozvratnoje mjestoimjenije (§5.2).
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

/// Objavljajet spisok dopustimyh tjehniczeskih znakov iz odinogo istocznikogo.
macro_rules! define_tokens {
    ($($variant:ident => $text:literal),* $(,)?; extra: [$($extra:literal),* $(,)?]) => {
        /// Zakrytyj spisok tjehniczeskih i sobstvjennyh znakov vnje rusinskoj morfologijy.
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub enum Token {
            $(
                #[doc = concat!("Znak `", $text, "`.")]
                $variant,
            )*
        }

        impl Token {
            /// Strokovaja zapisj tjehniczeskogo znakogo.
            pub const fn as_str(self) -> &'static str {
                match self {
                    $(Self::$variant => $text,)*
                }
            }
        }

        /// Polnyj objavlennyj spisok dopustimyh tjehniczeskih i sobstvjennyh znakov.
        pub const DECLARED_TOKENS: &[&str] = &[$($text,)* $($extra,)*];
    };
}

define_tokens! {
    Ascii => "ASCII", Vasm => "VASM", Pie => "PIE", Kwic => "KWIC", Fst => "FST",
    Mds => "MDS", Pcfp => "PCFP", Sha256 => "SHA-256", Http => "HTTP", MiB => "MiB",
    Json => "JSON", Markdown => "Markdown",
    Rust => "Rust", Grift => "Grift", Ratatui => "Ratatui", Log10 => "log10",
    Zipf => "Zipf", Heaps => "Heaps", Ogijenko => "Ogijenko",
    S1 => "S1", S1a => "S1a", S2 => "S2", S2m => "S2m", S3 => "S3",
    S4f => "S4f", S4o => "S4o", S5v => "S5v", S5o => "S5o",
    Qru => "qru", Version20 => "2.0", LetterA => "A", LetterB => "B",
    EndYj => "-yj", EndIj => "-ij", EndTj => "-tj", EndTi => "-ti",
    LetterJ => "j", PrefixL => "l-", PrefixViki => "viki-";
    extra: ["WASM", "SHA", "l", "yj", "ij", "tj", "ti", "czj", "viki"]
}

/// Odin eljemjent frazy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    /// Imjennaja gruppa s soglasovanijem i upravljenijem.
    Np(Np),
    /// Otdjeljnoje prilagatjeljnoje.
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
    /// Mjestoimjenije iz `ruthenian_core::pronoun`.
    Pron {
        /// Vid mjestoimjenijego.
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
    /// Njeizmjenjajemyj cljen (prjedlog, sojuz, czastica, narjeczije) ili citatnaja forma.
    Word {
        /// Objavlennoje slovo.
        lemma: LemmaId,
        /// Rjegistr.
        cap: Cap,
    },
    /// Citatnaja forma slovogo kak primjer (sohranjajet znak citaty `'` i rjegistr §2.1).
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
    /// Mjesto podstanovki `{imja}` dlja `t(key, values)`.
    Placeholder(&'static str),
    /// Znak prjepinanijego, cifra ili nomjer rozdjelogo `§`.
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
        AdjStyle::Comparative => adjective(&comparative(&stem), case, number, gender, animacy),
        AdjStyle::Superlative => adjective(&superlative(&stem), case, number, gender, animacy),
    }
}

/// Pjerjevodit stilj prilagatjeljnogo v tip `ruthenian_ast::AdjStyle`.
const fn ast_style(style: AdjStyle) -> ruthenian_ast::AdjStyle {
    match style {
        AdjStyle::Long => ruthenian_ast::AdjStyle::Long,
        AdjStyle::Short => ruthenian_ast::AdjStyle::Short,
        AdjStyle::Comparative => ruthenian_ast::AdjStyle::Comparative,
        AdjStyle::Superlative => ruthenian_ast::AdjStyle::Superlative,
    }
}

/// Strojit vsje slova imjennoj gruppy [`Np`] czerjez `ruthenian_ast::realize_np`.
fn render_np(np: Np) -> Vec<String> {
    let mut words = Vec::new();
    let head = match np.head {
        Head::Noun(id) => {
            let cit = resolve_lemma(id).citation;
            let r = Noun::new(&cit).reading();
            assert!(
                r.stem != "?",
                "njeczytajemoje suszczestvitjeljnoje: {id:?} (`{cit}`)"
            );
            ruthenian_ast::Head::Noun(id)
        }
        Head::SubstAdj {
            lemma,
            gender,
            animacy,
        } => ruthenian_ast::Head::SubstAdj {
            lemma,
            gender,
            animacy,
        },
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

    let ast_np = ruthenian_ast::Np {
        det: np.det,
        definite: false,
        numeral: np.numeral,
        adjs: np
            .adjs
            .iter()
            .map(|a| ruthenian_ast::AdjMod {
                lemma: a.lemma,
                style: ast_style(a.style),
            })
            .collect(),
        participles: Vec::new(),
        head,
        number: np.number,
        genitive_mod: None,
        pp_mods: Vec::new(),
        rel_clause: None,
        coord: Vec::new(),
    };
    let realized = realize_np(
        &ast_np,
        np.case,
        &SlovnikLexicon,
        &RealizeConfig {
            capitalize: false,
            ..Default::default()
        },
    );
    words.extend(realized.tokens.into_iter().map(|t| t.surface));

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

/// Strojit gotovuju stroku iz posljedovatjeljnosti [`Part`].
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
