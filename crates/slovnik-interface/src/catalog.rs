//! Polnyj katalog strok intjerfjejsogo, marszrutov i kataloga `ui_qru.json`.
//!
//! Kazzdaja stroka jest zadana kak poslidovatjeljnostj grammaticzeskih czastjev
//! [`Part`]. Ni odina rusinskaja forma nje jest napisana ot ruki.

use std::collections::BTreeMap;

use ruthenian_core::{Animacy, Case, Gender, Number, Person};
use serde::Serialize;

use crate::lemmas::LemmaId::{self, *};
use crate::phrase::{
    AbbrevSpec, AdjMod, AdjStyle, Cap, Det, Head, Np, NumSpec, Part, PronKind, Token, VerbForm,
    render_phrase,
};

/// Odina stroka intjerfjejsogo: postojannyj kljucz i grammaticzeskaja fraza.
#[derive(Debug, Clone, Copy)]
pub struct StringSpec {
    /// Postojannyj kljucz v `site/ui/strings.json`.
    pub key: &'static str,
    /// Grammaticzeskaja fraza.
    pub parts: &'static [Part],
}

/// Katalog mjetok slovarjego dlja `site-data/ui_qru.json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct UiQruCatalog {
    /// Nazvanije jazykogo.
    pub lang: String,
    /// Kod jazykogo `qru`.
    pub lang_code: &'static str,
    /// Czasti riczi po kodu.
    pub pos: BTreeMap<String, String>,
    /// Polnyje nazvanija slojev po kodu.
    pub layers: BTreeMap<String, String>,
    /// Kratkije i polnyje mjetki slojev.
    pub layer_short: BTreeMap<String, String>,
    /// Razrjady istocznikov po porjadoku.
    pub tiers: Vec<String>,
    /// Stjepjeni uvjerjennosti po porjadoku.
    pub confidence: Vec<String>,
    /// Nazvanija osmji padjezzov.
    pub cases: BTreeMap<String, String>,
    /// Nazvanija trjeh czislov.
    pub numbers: BTreeMap<String, String>,
    /// Nazvanija trjeh rodov.
    pub genders: BTreeMap<String, String>,
    /// Nazvanija jazykov po kodu.
    pub languages: BTreeMap<String, String>,
}

/// Kratkaja zapisj suszczestvitjeljnogo v imjennoj gruppi.
const fn np_n(head: LemmaId, case: Case, number: Number, cap: Cap) -> Part {
    Part::Np(Np {
        prep: None,
        case,
        number,
        numeral: None,
        det: None,
        adjs: &[],
        head: Head::Noun(head),
        cap,
    })
}

/// Kratkaja zapisj prjedlozznoj gruppy s suszczestvitjeljnym.
const fn np_pn(prep: LemmaId, head: LemmaId, case: Case, number: Number, cap: Cap) -> Part {
    Part::Np(Np {
        prep: Some(prep),
        case,
        number,
        numeral: None,
        det: None,
        adjs: &[],
        head: Head::Noun(head),
        cap,
    })
}

/// Kratkaja zapisj suszczestvitjeljnogo s prilagatjeljnymi.
const fn np_an(
    adjs: &'static [AdjMod],
    head: LemmaId,
    case: Case,
    number: Number,
    cap: Cap,
) -> Part {
    Part::Np(Np {
        prep: None,
        case,
        number,
        numeral: None,
        det: None,
        adjs,
        head: Head::Noun(head),
        cap,
    })
}

/// Kratkaja zapisj prjedlozznoj gruppy s prilagatjeljnymi i suszczestvitjeljnym.
const fn np_pan(
    prep: LemmaId,
    adjs: &'static [AdjMod],
    head: LemmaId,
    case: Case,
    number: Number,
    cap: Cap,
) -> Part {
    Part::Np(Np {
        prep: Some(prep),
        case,
        number,
        numeral: None,
        det: None,
        adjs,
        head: Head::Noun(head),
        cap,
    })
}

/// Kratkaja zapisj gruppy s czislitjeljnym i suszczestvitjeljnym.
const fn np_num(num: NumSpec, head: LemmaId, case: Case, cap: Cap) -> Part {
    Part::Np(Np {
        prep: None,
        case,
        number: Number::Plural,
        numeral: Some(num),
        det: None,
        adjs: &[],
        head: Head::Noun(head),
        cap,
    })
}

/// Kratkaja zapisj substantivirovanogo prilagatjeljnogo.
const fn np_sa(lemma: LemmaId, gender: Gender, case: Case, number: Number, cap: Cap) -> Part {
    Part::Np(Np {
        prep: None,
        case,
        number,
        numeral: None,
        det: None,
        adjs: &[],
        head: Head::SubstAdj {
            lemma,
            gender,
            animacy: Animacy::Inanimate,
        },
        cap,
    })
}

/// Kratkaja zapisj polnogo prilagatjeljnogo-oprjedjeljenijego.
const fn am(lemma: LemmaId) -> AdjMod {
    AdjMod {
        lemma,
        style: AdjStyle::Long,
    }
}

/// Kratkaja zapisj otdiljnogo polnogo prilagatjeljnogo v imjenitjeljnom padjezzi jed. cz.
const fn adj_nom(lemma: LemmaId, gender: Gender, cap: Cap) -> Part {
    Part::Adj {
        lemma,
        style: AdjStyle::Long,
        case: Case::Nominative,
        number: Number::Singular,
        gender,
        animacy: Animacy::Inanimate,
        cap,
    }
}

/// Kratkaja zapisj otdiljnogo kratkogo prilagatjeljnogo v imjenitjeljnom padjezzi.
const fn adj_short(lemma: LemmaId, gender: Gender, number: Number, cap: Cap) -> Part {
    Part::Adj {
        lemma,
        style: AdjStyle::Short,
        case: Case::Nominative,
        number,
        gender,
        animacy: Animacy::Inanimate,
        cap,
    }
}

/// Kratkaja zapisj glagologo.
const fn vb(lemma: LemmaId, form: VerbForm, cap: Cap) -> Part {
    Part::Verb { lemma, form, cap }
}

/// Kratkaja zapisj njeizminjajemogo slovogo.
const fn wd(lemma: LemmaId, cap: Cap) -> Part {
    Part::Word { lemma, cap }
}

/// Kratkaja zapisj stroki kataloga.
const fn entry(key: &'static str, parts: &'static [Part]) -> StringSpec {
    StringSpec { key, parts }
}

/// Kratkaja zapisj sokraszczenijego prilagatjeljnogo.
const fn ab_adj(lemma: LemmaId, gender: Gender, chars: usize, cap: Cap) -> Part {
    Part::Abbrev {
        spec: AbbrevSpec::Adj {
            lemma,
            gender,
            chars,
        },
        cap,
    }
}

/// Kratkaja zapisj sokraszczenijego suszczestvitjeljnogo.
const fn ab_n(lemma: LemmaId, chars: usize, cap: Cap) -> Part {
    Part::Abbrev {
        spec: AbbrevSpec::Noun { lemma, chars },
        cap,
    }
}

/// Kratkaja zapisj sokraszczenijego glagologo.
const fn ab_v(lemma: LemmaId, chars: usize, cap: Cap) -> Part {
    Part::Abbrev {
        spec: AbbrevSpec::Verb { lemma, chars },
        cap,
    }
}

/// Staryje napisanija marszrutov i jih novyje kanoniczeskije kljuczi.
pub const ROUTE_ALIAS_SPECS: &[(&str, &str)] = &[
    ("Spjecialjnoje", "route.ns.special"),
    ("Prilozzjenije", "route.ns.appendix"),
    ("Sluczajnaja", "route.special.random"),
    ("statja", "route.sub.statjja"),
];

/// Polnaja tablica vsjeh strok intjerfjejsogo dlja `site/ui/strings.json`.
pub const STRINGS: &[StringSpec] = &[
    // =========================================================================
    // Marszruty (URL)
    // =========================================================================
    entry(
        "route.glavnaja",
        &[adj_nom(Glavnyj, Gender::Feminine, Cap::First)],
    ),
    entry(
        "route.slovo",
        &[np_n(Slovo, Case::Nominative, Number::Singular, Cap::None)],
    ),
    entry(
        "route.sub.statjja",
        &[np_n(Statjja, Case::Nominative, Number::Singular, Cap::None)],
    ),
    entry(
        "route.sub.paradigma",
        &[np_n(
            Paradigma,
            Case::Nominative,
            Number::Singular,
            Cap::None,
        )],
    ),
    entry(
        "route.sub.zakon",
        &[np_n(Zakon, Case::Nominative, Number::Singular, Cap::None)],
    ),
    entry(
        "route.ns.special",
        &[adj_nom(Osobnyj, Gender::Neuter, Cap::First)],
    ),
    entry(
        "route.ns.appendix",
        &[np_n(
            Prilozzenije,
            Case::Nominative,
            Number::Singular,
            Cap::First,
        )],
    ),
    entry(
        "route.special.poisk",
        &[np_n(Poisk, Case::Nominative, Number::Singular, Cap::First)],
    ),
    entry(
        "route.special.random",
        &[adj_nom(Sluczajen, Gender::Feminine, Cap::First)],
    ),
    entry(
        "route.special.sklonjenije",
        &[np_n(
            Sklonjenije,
            Case::Nominative,
            Number::Singular,
            Cap::First,
        )],
    ),
    entry(
        "route.special.fonologija",
        &[np_n(
            Fonologija,
            Case::Nominative,
            Number::Singular,
            Cap::First,
        )],
    ),
    entry(
        "route.special.sintaksis",
        &[np_n(
            Sintaksis,
            Case::Nominative,
            Number::Singular,
            Cap::First,
        )],
    ),
    entry(
        "route.appendix.grammatika",
        &[np_n(
            Grammatika,
            Case::Nominative,
            Number::Singular,
            Cap::First,
        )],
    ),
    entry(
        "route.appendix.tipologija",
        &[np_n(
            Tipologija,
            Case::Nominative,
            Number::Singular,
            Cap::First,
        )],
    ),
    entry(
        "route.appendix.biblija",
        &[np_n(
            Biblija,
            Case::Nominative,
            Number::Singular,
            Cap::First,
        )],
    ),
    entry(
        "route.appendix.sravnjenije",
        &[np_n(
            Sravnjenije,
            Case::Nominative,
            Number::Singular,
            Cap::First,
        )],
    ),
    entry(
        "route.appendix.kolofon",
        &[np_n(
            Kolofon,
            Case::Nominative,
            Number::Singular,
            Cap::First,
        )],
    ),
    // Sostavnyje zagolovki marszrutov (`Osobnoje:Poisk`, `Prilozzenije:Grammatika`, ...)
    entry(
        "route.title.poisk",
        &[
            adj_nom(Osobnyj, Gender::Neuter, Cap::First),
            Part::Glue,
            Part::Punct(":"),
            Part::Glue,
            np_n(Poisk, Case::Nominative, Number::Singular, Cap::First),
        ],
    ),
    entry(
        "route.title.sklonjenije",
        &[
            adj_nom(Osobnyj, Gender::Neuter, Cap::First),
            Part::Glue,
            Part::Punct(":"),
            Part::Glue,
            np_n(Sklonjenije, Case::Nominative, Number::Singular, Cap::First),
        ],
    ),
    entry(
        "route.title.fonologija",
        &[
            adj_nom(Osobnyj, Gender::Neuter, Cap::First),
            Part::Glue,
            Part::Punct(":"),
            Part::Glue,
            np_n(Fonologija, Case::Nominative, Number::Singular, Cap::First),
        ],
    ),
    entry(
        "route.title.sintaksis",
        &[
            adj_nom(Osobnyj, Gender::Neuter, Cap::First),
            Part::Glue,
            Part::Punct(":"),
            Part::Glue,
            np_n(Sintaksis, Case::Nominative, Number::Singular, Cap::First),
        ],
    ),
    entry(
        "route.title.grammatika",
        &[
            np_n(Prilozzenije, Case::Nominative, Number::Singular, Cap::First),
            Part::Glue,
            Part::Punct(":"),
            Part::Glue,
            np_n(Grammatika, Case::Nominative, Number::Singular, Cap::First),
        ],
    ),
    entry(
        "route.title.tipologija",
        &[
            np_n(Prilozzenije, Case::Nominative, Number::Singular, Cap::First),
            Part::Glue,
            Part::Punct(":"),
            Part::Glue,
            np_n(Tipologija, Case::Nominative, Number::Singular, Cap::First),
        ],
    ),
    entry(
        "route.title.biblija",
        &[
            np_n(Prilozzenije, Case::Nominative, Number::Singular, Cap::First),
            Part::Glue,
            Part::Punct(":"),
            Part::Glue,
            np_n(Biblija, Case::Nominative, Number::Singular, Cap::First),
        ],
    ),
    entry(
        "route.title.sravnjenije",
        &[
            np_n(Prilozzenije, Case::Nominative, Number::Singular, Cap::First),
            Part::Glue,
            Part::Punct(":"),
            Part::Glue,
            np_n(Sravnjenije, Case::Nominative, Number::Singular, Cap::First),
        ],
    ),
    entry(
        "route.title.kolofon",
        &[
            np_n(Prilozzenije, Case::Nominative, Number::Singular, Cap::First),
            Part::Glue,
            Part::Punct(":"),
            Part::Glue,
            np_n(Kolofon, Case::Nominative, Number::Singular, Cap::First),
        ],
    ),
    // =========================================================================
    // Obszczije mjetki (v tom czisli dlja tablicy sinonimov)
    // =========================================================================
    entry(
        "common.word",
        &[np_n(Slovo, Case::Nominative, Number::Singular, Cap::First)],
    ),
    entry(
        "common.word_lower",
        &[np_n(Slovo, Case::Nominative, Number::Singular, Cap::None)],
    ),
    entry(
        "common.layer",
        &[np_n(Sloj, Case::Nominative, Number::Singular, Cap::First)],
    ),
    entry("common.yes", &[wd(Da, Cap::First)]),
    entry("common.no", &[wd(Nit, Cap::First)]),
    entry(
        "common.pos",
        &[
            np_n(Czastj, Case::Nominative, Number::Singular, Cap::First),
            np_n(Riczj, Case::Genitive, Number::Singular, Cap::None),
        ],
    ),
    entry(
        "common.meaning",
        &[np_n(
            Znaczenije,
            Case::Nominative,
            Number::Singular,
            Cap::First,
        )],
    ),
    // Primiry slovov v navigaciji (vse iz zakonov)
    entry("example.golova", &[Part::Citation(Golova)]),
    entry("example.svjetcza", &[Part::Citation(Svjetcza)]),
    entry("example.drug", &[Part::Citation(Drug)]),
    entry("example.noczj", &[Part::Citation(Noczj)]),
    entry("example.lis", &[Part::Citation(Lis)]),
    entry("example.nacija", &[Part::Citation(Nacija)]),
    // =========================================================================
    // site/index.html — zagolovok, navigacija, bokovaja panjelj, podval
    // =========================================================================
    entry(
        "site.brand",
        &[np_n(Slovnik, Case::Nominative, Number::Singular, Cap::All)],
    ),
    entry(
        "site.title",
        &[
            np_n(Slovnik, Case::Nominative, Number::Singular, Cap::All),
            Part::Punct("—"),
            np_an(
                &[am(Svobodnyj), am(Rusinskij)],
                Slovarj,
                Case::Nominative,
                Number::Singular,
                Cap::First,
            ),
        ],
    ),
    entry(
        "site.title_page",
        &[
            Part::Placeholder("page"),
            Part::Punct("—"),
            np_n(Slovnik, Case::Nominative, Number::Singular, Cap::All),
        ],
    ),
    entry(
        "site.description",
        &[
            np_n(Slovnik, Case::Nominative, Number::Singular, Cap::First),
            Part::Punct(":"),
            np_an(
                &[am(Svobodnyj), am(Rusinskij)],
                Slovarj,
                Case::Nominative,
                Number::Singular,
                Cap::None,
            ),
            np_num(NumSpec::Words(5), Sloj, Case::Genitive, Cap::None),
            Part::Punct(","),
            Part::Token(Token::PrefixViki),
            Part::Glue,
            np_n(Statjja, Case::Nominative, Number::Plural, Cap::None),
            Part::Punct(","),
            np_an(
                &[am(Zziv)],
                Slovoizminjenije,
                Case::Nominative,
                Number::Singular,
                Cap::None,
            ),
            Part::Token(Token::Vasm),
            wd(I, Cap::None),
            np_n(Prilozzenije, Case::Nominative, Number::Plural, Cap::None),
            np_pn(Po, Grammatika, Case::Dative, Number::Singular, Cap::None),
            Part::Punct("."),
        ],
    ),
    entry(
        "nav.aria",
        &[
            np_n(Razdil, Case::Nominative, Number::Plural, Cap::First),
            np_n(Stranica, Case::Genitive, Number::Plural, Cap::None),
        ],
    ),
    entry(
        "nav.home",
        &[
            Part::Punct("☦"),
            np_n(Naczalo, Case::Nominative, Number::Singular, Cap::First),
        ],
    ),
    entry(
        "nav.rusinskij",
        &[adj_nom(Rusinskij, Gender::Masculine, Cap::First)],
    ),
    entry(
        "nav.linguistics",
        &[np_n(
            Jazykoznanije,
            Case::Nominative,
            Number::Singular,
            Cap::First,
        )],
    ),
    entry(
        "rail.aria",
        &[
            np_n(Navigacija, Case::Nominative, Number::Singular, Cap::First),
            np_n(Slovnik, Case::Genitive, Number::Singular, Cap::First),
        ],
    ),
    entry(
        "rail.logo_sub_gold",
        &[adj_nom(Rusinskij, Gender::Masculine, Cap::None)],
    ),
    entry(
        "rail.logo_sub_silver",
        &[np_n(Slovarj, Case::Nominative, Number::Singular, Cap::None)],
    ),
    entry(
        "rail.heading.nav",
        &[np_n(
            Navigacija,
            Case::Nominative,
            Number::Singular,
            Cap::First,
        )],
    ),
    entry(
        "rail.main_page",
        &[np_an(
            &[am(Glavnyj)],
            Stranica,
            Case::Nominative,
            Number::Singular,
            Cap::First,
        )],
    ),
    entry(
        "rail.search_dict",
        &[
            np_n(Poisk, Case::Nominative, Number::Singular, Cap::First),
            np_pn(Po, Slovarj, Case::Dative, Number::Singular, Cap::None),
        ],
    ),
    entry(
        "rail.random_article",
        &[np_an(
            &[am(Sluczajen)],
            Statjja,
            Case::Nominative,
            Number::Singular,
            Cap::First,
        )],
    ),
    entry(
        "rail.wotd",
        &[
            np_n(Slovo, Case::Nominative, Number::Singular, Cap::First),
            np_n(Djenj, Case::Genitive, Number::Singular, Cap::None),
        ],
    ),
    entry(
        "rail.heading.tools",
        &[np_n(Orudjje, Case::Nominative, Number::Plural, Cap::First)],
    ),
    entry(
        "rail.inflection_analysis",
        &[
            np_n(Sklonjenije, Case::Nominative, Number::Singular, Cap::First),
            wd(I, Cap::None),
            np_n(Razbor, Case::Nominative, Number::Singular, Cap::None),
        ],
    ),
    entry(
        "rail.phonology_script",
        &[
            np_n(Fonologija, Case::Nominative, Number::Singular, Cap::First),
            wd(I, Cap::None),
            np_n(Pismo, Case::Nominative, Number::Singular, Cap::None),
        ],
    ),
    entry(
        "rail.syntax",
        &[np_n(
            Sintaksis,
            Case::Nominative,
            Number::Singular,
            Cap::First,
        )],
    ),
    entry(
        "rail.heading.appendices",
        &[np_n(
            Prilozzenije,
            Case::Nominative,
            Number::Plural,
            Cap::First,
        )],
    ),
    entry(
        "rail.grammar",
        &[np_n(
            Grammatika,
            Case::Nominative,
            Number::Singular,
            Cap::First,
        )],
    ),
    entry(
        "rail.typology",
        &[np_n(
            Tipologija,
            Case::Nominative,
            Number::Singular,
            Cap::First,
        )],
    ),
    entry(
        "rail.bible_corpus",
        &[
            np_n(Biblija, Case::Nominative, Number::Singular, Cap::First),
            wd(I, Cap::None),
            np_n(Korpus, Case::Nominative, Number::Singular, Cap::None),
        ],
    ),
    entry(
        "rail.roots_dialects",
        &[
            np_n(Korjenj, Case::Nominative, Number::Plural, Cap::First),
            wd(I, Cap::None),
            np_n(Dialekt, Case::Nominative, Number::Plural, Cap::None),
        ],
    ),
    entry(
        "rail.colophon_metrics",
        &[
            np_n(Kolofon, Case::Nominative, Number::Singular, Cap::First),
            wd(I, Cap::None),
            np_n(Metrika, Case::Nominative, Number::Plural, Cap::None),
        ],
    ),
    entry(
        "rail.heading.featured",
        &[adj_nom(Izbratyj, Gender::Neuter, Cap::First)],
    ),
    entry(
        "rail.loading",
        &[
            np_n(Zagruzjenije, Case::Nominative, Number::Singular, Cap::First),
            Part::Punct("…"),
        ],
    ),
    entry(
        "rail.wasm_loading",
        &[
            Part::Token(Token::Vasm),
            Part::Punct(":"),
            np_n(Zagruzjenije, Case::Nominative, Number::Singular, Cap::None),
            Part::Punct("…"),
        ],
    ),
    entry(
        "rail.wasm_ready",
        &[
            Part::Token(Token::Vasm),
            Part::Punct(":"),
            adj_short(Gotov, Gender::Masculine, Number::Singular, Cap::None),
            Part::Punct("("),
            Part::Placeholder("n"),
            ab_n(Operacija, 2, Cap::None),
            Part::Punct(")"),
        ],
    ),
    entry(
        "rail.wasm_error",
        &[
            Part::Token(Token::Vasm),
            Part::Punct(":"),
            np_n(Oszibka, Case::Nominative, Number::Singular, Cap::None),
        ],
    ),
    entry(
        "rail.bg_on",
        &[
            np_n(Polotno, Case::Nominative, Number::Singular, Cap::First),
            Part::Punct(":"),
            ab_v(Vkljuczitj, 3, Cap::None),
        ],
    ),
    entry(
        "rail.bg_off",
        &[
            np_n(Polotno, Case::Nominative, Number::Singular, Cap::First),
            Part::Punct(":"),
            ab_v(Vykljuczitj, 4, Cap::None),
        ],
    ),
    entry(
        "topbar.menu_aria",
        &[np_n(Mjenu, Case::Nominative, Number::Singular, Cap::First)],
    ),
    entry(
        "topbar.menu_btn",
        &[
            Part::Punct("≡"),
            np_n(Mjenu, Case::Nominative, Number::Singular, Cap::First),
        ],
    ),
    entry(
        "topbar.search_placeholder",
        &[
            np_n(Poisk, Case::Nominative, Number::Singular, Cap::First),
            np_pn(V, Slovnik, Case::Locative, Number::Singular, Cap::None),
            Part::Punct("("),
            Part::Punct("/"),
            Part::Punct(")"),
        ],
    ),
    entry(
        "topbar.search_aria",
        &[
            np_n(Poisk, Case::Nominative, Number::Singular, Cap::First),
            np_pan(
                Po,
                &[am(Rusinskij)],
                Slovo,
                Case::Locative,
                Number::Plural,
                Cap::None,
            ),
        ],
    ),
    entry(
        "topbar.find",
        &[vb(Naidti, VerbForm::Infinitive, Cap::First)],
    ),
    entry(
        "main.boot",
        &[
            np_n(Zapusk, Case::Nominative, Number::Singular, Cap::First),
            np_n(Slovnik, Case::Genitive, Number::Singular, Cap::First),
            Part::Punct("…"),
        ],
    ),
    entry(
        "footer.summary",
        &[
            np_n(Slovnik, Case::Nominative, Number::Singular, Cap::All),
            Part::Punct("·"),
            Part::Token(Token::Ascii),
            Part::Punct("§2.1"),
            Part::Punct("·"),
            np_num(NumSpec::Digits(8), Padjezz, Case::Nominative, Cap::None),
            Part::Punct("×"),
            np_num(NumSpec::Digits(3), Czislo, Case::Nominative, Cap::None),
        ],
    ),
    entry(
        "footer.dict",
        &[np_n(
            Slovarj,
            Case::Nominative,
            Number::Singular,
            Cap::First,
        )],
    ),
    entry(
        "footer.stats_rail",
        &[
            Part::Placeholder("entries"),
            np_n(Statjja, Case::Genitive, Number::Plural, Cap::None),
            Part::Punct("·"),
            Part::Placeholder("words"),
            np_n(Slovo, Case::Genitive, Number::Plural, Cap::None),
        ],
    ),
    entry(
        "footer.stats_footer",
        &[
            Part::Placeholder("entries"),
            np_n(Statjja, Case::Genitive, Number::Plural, Cap::None),
        ],
    ),
    entry(
        "footer.runtime",
        &[
            Part::Punct("100%"),
            adj_short(Autonomnyj, Gender::Neuter, Number::Singular, Cap::None),
            Part::Punct("·"),
            Part::Token(Token::Rust),
            Part::Punct("→"),
            Part::Token(Token::Vasm),
        ],
    ),
    // =========================================================================
    // site/js/wasm.js
    // =========================================================================
    entry(
        "wasm.err_http",
        &[
            np_n(Oszibka, Case::Nominative, Number::Singular, Cap::First),
            np_n(Zagruzjenije, Case::Genitive, Number::Singular, Cap::None),
            Part::Token(Token::Vasm),
            Part::Punct(":"),
            Part::Token(Token::Http),
            Part::Placeholder("status"),
            Part::Punct("("),
            Part::Placeholder("url"),
            Part::Punct(")"),
        ],
    ),
    entry(
        "wasm.err_uninit",
        &[
            np_n(Modul, Case::Nominative, Number::Singular, Cap::First),
            Part::Token(Token::Vasm),
            wd(Nje, Cap::None),
            vb(
                Bytj,
                VerbForm::Copula(Person::Third, Number::Singular),
                Cap::None,
            ),
            adj_short(Gotov, Gender::Masculine, Number::Singular, Cap::None),
        ],
    ),
    entry(
        "wasm.err_limit",
        &[
            np_an(
                &[am(Vhodnyj)],
                Tekst,
                Case::Nominative,
                Number::Singular,
                Cap::First,
            ),
            Part::Token(Token::Vasm),
            vb(
                Privyszatj,
                VerbForm::Present(Person::Third, Number::Singular),
                Cap::None,
            ),
            np_n(Pridil, Case::Accusative, Number::Singular, Cap::None),
            Part::Punct("4"),
            Part::Token(Token::MiB),
        ],
    ),
    entry(
        "wasm.err_op_failed",
        &[
            np_n(Oszibka, Case::Nominative, Number::Singular, Cap::First),
            np_n(Operacija, Case::Genitive, Number::Singular, Cap::None),
            Part::Token(Token::Vasm),
            Part::Punct("\""),
            Part::Glue,
            Part::Placeholder("op"),
            Part::Glue,
            Part::Punct("\""),
        ],
    ),
    // =========================================================================
    // site/js/data.js
    // =========================================================================
    entry(
        "data.err_http",
        &[
            np_n(Oszibka, Case::Nominative, Number::Singular, Cap::First),
            np_n(Zagruzjenije, Case::Genitive, Number::Singular, Cap::None),
            Part::Punct(":"),
            Part::Token(Token::Http),
            Part::Placeholder("status"),
            Part::Punct("("),
            Part::Placeholder("url"),
            Part::Punct(")"),
        ],
    ),
    entry(
        "data.other_lang",
        &[np_an(
            &[am(In)],
            Jazyk,
            Case::Nominative,
            Number::Singular,
            Cap::First,
        )],
    ),
    // =========================================================================
    // site/js/grammar.js
    // =========================================================================
    entry(
        "grammar.kind.fn",
        &[np_n(
            Funkcija,
            Case::Nominative,
            Number::Singular,
            Cap::None,
        )],
    ),
    entry(
        "grammar.kind.const",
        &[np_n(
            Konstanta,
            Case::Nominative,
            Number::Singular,
            Cap::None,
        )],
    ),
    entry(
        "grammar.kind.static",
        &[np_n(
            Konstanta,
            Case::Nominative,
            Number::Singular,
            Cap::None,
        )],
    ),
    entry(
        "grammar.kind.struct",
        &[np_n(
            Struktura,
            Case::Nominative,
            Number::Singular,
            Cap::None,
        )],
    ),
    entry(
        "grammar.kind.enum",
        &[np_n(
            Pjerjeczisljenije,
            Case::Nominative,
            Number::Singular,
            Cap::None,
        )],
    ),
    entry(
        "grammar.kind.variant",
        &[np_n(
            Znaczenije,
            Case::Nominative,
            Number::Singular,
            Cap::None,
        )],
    ),
    entry(
        "grammar.kind.field",
        &[np_n(Polje, Case::Nominative, Number::Singular, Cap::None)],
    ),
    entry(
        "grammar.kind.rule",
        &[np_n(Pravilo, Case::Nominative, Number::Singular, Cap::None)],
    ),
    entry(
        "grammar.kind.type",
        &[np_n(Tip, Case::Nominative, Number::Singular, Cap::None)],
    ),
    entry(
        "grammar.kind.trait",
        &[np_n(
            Svojstvo,
            Case::Nominative,
            Number::Singular,
            Cap::None,
        )],
    ),
    entry(
        "grammar.kind.mod",
        &[np_n(Modul, Case::Nominative, Number::Singular, Cap::None)],
    ),
    entry(
        "grammar.kind.macro",
        &[np_n(Makro, Case::Nominative, Number::Singular, Cap::None)],
    ),
    entry(
        "grammar.kind.impl",
        &[np_n(
            Realisacija,
            Case::Nominative,
            Number::Singular,
            Cap::None,
        )],
    ),
    entry(
        "grammar.no_comment",
        &[
            np_pn(
                Bjez,
                Jasnjenije,
                Case::Genitive,
                Number::Singular,
                Cap::First,
            ),
            Part::Punct("."),
        ],
    ),
    entry(
        "grammar.load_failed",
        &[
            np_n(Grammatika, Case::Nominative, Number::Singular, Cap::First),
            wd(Nje, Cap::None),
            vb(
                Bytj,
                VerbForm::Copula(Person::Third, Number::Singular),
                Cap::None,
            ),
            vb(
                Zagruzitj,
                VerbForm::PassivePred(Gender::Feminine, Number::Singular),
                Cap::None,
            ),
            Part::Punct("."),
        ],
    ),
    // =========================================================================
    // Grammaticzeskije mjetki i sokraszczenija (special.js, article.js, ui_qru)
    // =========================================================================
    entry(
        "gram.pos.Noun",
        &[adj_nom(Suszczestvitjelnyj, Gender::Neuter, Cap::First)],
    ),
    entry(
        "gram.pos.Verb",
        &[np_n(Glagol, Case::Nominative, Number::Singular, Cap::First)],
    ),
    entry(
        "gram.pos.Adjective",
        &[adj_nom(Prilagatjelnyj, Gender::Neuter, Cap::First)],
    ),
    entry(
        "gram.pos.Adverb",
        &[np_n(
            Nariczije,
            Case::Nominative,
            Number::Singular,
            Cap::First,
        )],
    ),
    entry(
        "gram.pos.Pronoun",
        &[np_n(
            Mistoimjenjje,
            Case::Nominative,
            Number::Singular,
            Cap::First,
        )],
    ),
    entry(
        "gram.pos.Preposition",
        &[np_n(
            Prjedlog,
            Case::Nominative,
            Number::Singular,
            Cap::First,
        )],
    ),
    entry(
        "gram.pos.Conjunction",
        &[np_n(Sojuz, Case::Nominative, Number::Singular, Cap::First)],
    ),
    entry(
        "gram.pos.Numeral",
        &[adj_nom(Czislitjelnyj, Gender::Neuter, Cap::First)],
    ),
    entry(
        "gram.pos.Particle",
        &[np_n(
            Czastica,
            Case::Nominative,
            Number::Singular,
            Cap::First,
        )],
    ),
    entry(
        "gram.case.Nominative",
        &[adj_nom(Imjenitjelnyj, Gender::Masculine, Cap::First)],
    ),
    entry(
        "gram.case.Vocative",
        &[adj_nom(Zvatjelnyj, Gender::Masculine, Cap::First)],
    ),
    entry(
        "gram.case.Accusative",
        &[adj_nom(Vinitjelnyj, Gender::Masculine, Cap::First)],
    ),
    entry(
        "gram.case.Genitive",
        &[adj_nom(Roditjelnyj, Gender::Masculine, Cap::First)],
    ),
    entry(
        "gram.case.Ablative",
        &[adj_nom(Otlozzen, Gender::Masculine, Cap::First)],
    ),
    entry(
        "gram.case.Dative",
        &[adj_nom(Datjelnyj, Gender::Masculine, Cap::First)],
    ),
    entry(
        "gram.case.Instrumental",
        &[adj_nom(Tvoritjelnyj, Gender::Masculine, Cap::First)],
    ),
    entry(
        "gram.case.Locative",
        &[adj_nom(Mistnyj, Gender::Masculine, Cap::First)],
    ),
    entry(
        "gram.number.Singular",
        &[adj_nom(Jedinstvjennyj, Gender::Neuter, Cap::First)],
    ),
    entry(
        "gram.number.Dual",
        &[adj_nom(Dvojstvjennyj, Gender::Neuter, Cap::First)],
    ),
    entry(
        "gram.number.Plural",
        &[adj_nom(Mnozzstvjennyj, Gender::Neuter, Cap::First)],
    ),
    entry(
        "gram.gender.Masculine",
        &[adj_nom(Muzzskij, Gender::Masculine, Cap::First)],
    ),
    entry(
        "gram.gender.Feminine",
        &[adj_nom(Zzenskij, Gender::Masculine, Cap::First)],
    ),
    entry(
        "gram.gender.Neuter",
        &[adj_nom(Srjednyj, Gender::Masculine, Cap::First)],
    ),
    entry(
        "gram.anim.Animate",
        &[adj_nom(Oduszenyj, Gender::Masculine, Cap::First)],
    ),
    entry(
        "gram.anim.Inanimate",
        &[adj_nom(Njeoduszenyj, Gender::Masculine, Cap::First)],
    ),
    entry(
        "gram.abbr.Nominative",
        &[ab_adj(Imjenitjelnyj, Gender::Masculine, 2, Cap::First)],
    ),
    entry(
        "gram.abbr.Vocative",
        &[ab_adj(Zvatjelnyj, Gender::Masculine, 2, Cap::First)],
    ),
    entry(
        "gram.abbr.Accusative",
        &[ab_adj(Vinitjelnyj, Gender::Masculine, 3, Cap::First)],
    ),
    entry(
        "gram.abbr.Genitive",
        &[ab_adj(Roditjelnyj, Gender::Masculine, 3, Cap::First)],
    ),
    entry(
        "gram.abbr.Ablative",
        &[ab_adj(Otlozzen, Gender::Masculine, 3, Cap::First)],
    ),
    entry(
        "gram.abbr.Dative",
        &[ab_adj(Datjelnyj, Gender::Masculine, 3, Cap::First)],
    ),
    entry(
        "gram.abbr.Instrumental",
        &[ab_adj(Tvoritjelnyj, Gender::Masculine, 2, Cap::First)],
    ),
    entry(
        "gram.abbr.Locative",
        &[ab_adj(Mistnyj, Gender::Masculine, 4, Cap::First)],
    ),
    entry(
        "gram.abbr.Singular",
        &[ab_adj(Jedinstvjennyj, Gender::Neuter, 3, Cap::First)],
    ),
    entry(
        "gram.abbr.Dual",
        &[ab_adj(Dvojstvjennyj, Gender::Neuter, 2, Cap::First)],
    ),
    entry(
        "gram.abbr.Plural",
        &[ab_adj(Mnozzstvjennyj, Gender::Neuter, 2, Cap::First)],
    ),
    entry(
        "gram.abbr.Masculine",
        &[ab_adj(Muzzskij, Gender::Masculine, 1, Cap::First)],
    ),
    entry(
        "gram.abbr.Feminine",
        &[ab_adj(Zzenskij, Gender::Masculine, 2, Cap::First)],
    ),
    entry(
        "gram.abbr.Neuter",
        &[ab_adj(Srjednyj, Gender::Masculine, 2, Cap::First)],
    ),
    entry(
        "gram.abbr.Animate",
        &[ab_adj(Oduszenyj, Gender::Masculine, 2, Cap::First)],
    ),
    entry(
        "gram.abbr.Inanimate",
        &[ab_adj(Njeoduszenyj, Gender::Masculine, 5, Cap::First)],
    ),
    entry(
        "gram.abbr.Definite",
        &[ab_adj(Opridiljenyj, Gender::Masculine, 3, Cap::First)],
    ),
    entry(
        "gram.abbr.Indefinite",
        &[ab_adj(Njeopridiljenyj, Gender::Masculine, 6, Cap::First)],
    ),
    entry(
        "gram.person.First",
        &[Part::Abbrev {
            spec: AbbrevSpec::OrdinalNeuter(1),
            cap: Cap::None,
        }],
    ),
    entry(
        "gram.person.Second",
        &[Part::Abbrev {
            spec: AbbrevSpec::OrdinalNeuter(2),
            cap: Cap::None,
        }],
    ),
    entry(
        "gram.person.Third",
        &[Part::Abbrev {
            spec: AbbrevSpec::OrdinalNeuter(3),
            cap: Cap::None,
        }],
    ),
    // =========================================================================
    // site/js/special.js — sintaksis, poisk, morfologija, fonologija
    // =========================================================================
    entry(
        "syntax.issue.host",
        &[
            np_n(Klitika, Case::Nominative, Number::Singular, Cap::First),
            vb(
                Trjebovatj,
                VerbForm::Present(Person::Third, Number::Singular),
                Cap::None,
            ),
            np_an(
                &[am(Udarnyj)],
                Slovo,
                Case::Genitive,
                Number::Singular,
                Cap::None,
            ),
            Part::Punct("."),
        ],
    ),
    entry(
        "syntax.issue.clitic",
        &[
            np_an(
                &[am(Njeizvistnyj)],
                Klitika,
                Case::Nominative,
                Number::Singular,
                Cap::First,
            ),
            Part::Punct("."),
        ],
    ),
    entry(
        "syntax.issue.position",
        &[
            np_n(Klitika, Case::Nominative, Number::Plural, Cap::First),
            adj_short(Dolzzen, Gender::Feminine, Number::Plural, Cap::None),
            vb(Stojatj, VerbForm::Infinitive, Cap::None),
            wd(Vmisti, Cap::None),
            Part::Punct("."),
        ],
    ),
    entry(
        "syntax.issue.order",
        &[
            np_n(Porjadok, Case::Nominative, Number::Singular, Cap::First),
            np_n(Klitika, Case::Genitive, Number::Plural, Cap::None),
            Part::Punct(":"),
            wd(Li, Cap::None),
            Part::Punct(","),
            wd(By, Cap::None),
            Part::Punct(","),
            adj_nom(Datjelnyj, Gender::Masculine, Cap::None),
            Part::Punct(","),
            adj_nom(Vinitjelnyj, Gender::Masculine, Cap::None),
            Part::Punct(","),
            Part::Pron {
                kind: PronKind::CliticReflexive,
                case: Case::Accusative,
                number: Number::Singular,
                gender: Gender::Masculine,
                animacy: Animacy::Inanimate,
                cap: Cap::None,
            },
            Part::Punct("."),
        ],
    ),
    entry(
        "syntax.issue.government",
        &[
            np_n(Prjedlog, Case::Nominative, Number::Singular, Cap::First),
            vb(
                Trjebovatj,
                VerbForm::Present(Person::Third, Number::Singular),
                Cap::None,
            ),
            np_an(
                &[am(DrugAdj)],
                Padjezz,
                Case::Genitive,
                Number::Singular,
                Cap::None,
            ),
            Part::Punct("("),
            Part::Punct("§9.2"),
            Part::Punct(")"),
            Part::Punct("."),
        ],
    ),
    entry(
        "syntax.issue.verb",
        &[
            np_n(Glagol, Case::Nominative, Number::Singular, Cap::First),
            Part::Pron {
                kind: PronKind::CliticReflexive,
                case: Case::Accusative,
                number: Number::Singular,
                gender: Gender::Masculine,
                animacy: Animacy::Inanimate,
                cap: Cap::None,
            },
            adj_short(Dolzzen, Gender::Masculine, Number::Singular, Cap::None),
            vb(Soglasovatj, VerbForm::Infinitive, Cap::None),
            Part::Np(Np {
                prep: Some(S),
                case: Case::Instrumental,
                number: Number::Singular,
                numeral: None,
                det: None,
                adjs: &[],
                head: Head::SubstAdj {
                    lemma: Podljezzaszczij,
                    gender: Gender::Neuter,
                    animacy: Animacy::Inanimate,
                },
                cap: Cap::None,
            }),
            np_pn(V, Lico, Case::Locative, Number::Singular, Cap::None),
            wd(I, Cap::None),
            np_n(Czislo, Case::Locative, Number::Singular, Cap::None),
            Part::Punct("."),
        ],
    ),
    entry(
        "syntax.issue.dual",
        &[
            wd(Sdi, Cap::First),
            Part::Pron {
                kind: PronKind::CliticReflexive,
                case: Case::Accusative,
                number: Number::Singular,
                gender: Gender::Masculine,
                animacy: Animacy::Inanimate,
                cap: Cap::None,
            },
            vb(
                Trjebovatj,
                VerbForm::Present(Person::Third, Number::Singular),
                Cap::None,
            ),
            np_an(
                &[am(Dvojstvjennyj)],
                Czislo,
                Case::Nominative,
                Number::Singular,
                Cap::None,
            ),
            Part::Punct("."),
        ],
    ),
    entry(
        "syntax.issue.pronoun",
        &[
            np_n(
                Mistoimjenjje,
                Case::Nominative,
                Number::Singular,
                Cap::First,
            ),
            wd(Nje, Cap::None),
            vb(
                Bytj,
                VerbForm::Copula(Person::Third, Number::Singular),
                Cap::None,
            ),
            vb(
                Soglasovatj,
                VerbForm::PassivePred(Gender::Neuter, Number::Singular),
                Cap::None,
            ),
            Part::Punct("."),
        ],
    ),
    entry(
        "syntax.issue.numeral",
        &[
            np_sa(
                Czislitjelnyj,
                Gender::Neuter,
                Case::Nominative,
                Number::Singular,
                Cap::First,
            ),
            vb(
                Trjebovatj,
                VerbForm::Present(Person::Third, Number::Singular),
                Cap::None,
            ),
            np_an(
                &[am(DrugAdj)],
                Forma,
                Case::Genitive,
                Number::Singular,
                Cap::None,
            ),
            np_sa(
                Suszczestvitjelnyj,
                Gender::Neuter,
                Case::Genitive,
                Number::Singular,
                Cap::None,
            ),
            Part::Punct("."),
        ],
    ),
    entry(
        "syntax.issue.negation",
        &[
            np_n(Pravilo, Case::Nominative, Number::Singular, Cap::First),
            np_n(Otricanije, Case::Genitive, Number::Singular, Cap::None),
            vb(
                Bytj,
                VerbForm::Copula(Person::Third, Number::Singular),
                Cap::None,
            ),
            vb(
                Naruszitj,
                VerbForm::PassivePred(Gender::Neuter, Number::Singular),
                Cap::None,
            ),
            Part::Punct("."),
        ],
    ),
    entry(
        "syntax.issue.definiteness",
        &[
            np_an(
                &[am(Ukazatjelnyj)],
                Slovo,
                Case::Nominative,
                Number::Singular,
                Cap::First,
            ),
            vb(
                Trjebovatj,
                VerbForm::Present(Person::Third, Number::Singular),
                Cap::None,
            ),
            np_an(
                &[am(Poln)],
                Forma,
                Case::Genitive,
                Number::Singular,
                Cap::None,
            ),
            np_sa(
                Prilagatjelnyj,
                Gender::Neuter,
                Case::Genitive,
                Number::Singular,
                Cap::None,
            ),
            Part::Punct("."),
        ],
    ),
    entry(
        "syntax.issue.agreement",
        &[
            np_sa(
                Prilagatjelnyj,
                Gender::Neuter,
                Case::Nominative,
                Number::Singular,
                Cap::First,
            ),
            Part::Pron {
                kind: PronKind::CliticReflexive,
                case: Case::Accusative,
                number: Number::Singular,
                gender: Gender::Masculine,
                animacy: Animacy::Inanimate,
                cap: Cap::None,
            },
            adj_short(Dolzzen, Gender::Neuter, Number::Singular, Cap::None),
            vb(Soglasovatj, VerbForm::Infinitive, Cap::None),
            np_pn(V, Rod, Case::Locative, Number::Singular, Cap::None),
            Part::Punct(","),
            np_n(Czislo, Case::Locative, Number::Singular, Cap::None),
            wd(I, Cap::None),
            np_n(Padjezz, Case::Locative, Number::Singular, Cap::None),
            Part::Punct("."),
        ],
    ),
    entry(
        "syntax.issue.fallback",
        &[
            np_n(Naruszenije, Case::Nominative, Number::Singular, Cap::First),
            np_n(Sintaksis, Case::Genitive, Number::Singular, Cap::None),
            Part::Punct("."),
        ],
    ),
    entry(
        "search.sub",
        &[
            np_an(
                &[am(Mgnovjen)],
                Poisk,
                Case::Nominative,
                Number::Singular,
                Cap::First,
            ),
            Part::Np(Np {
                prep: Some(Po),
                case: Case::Dative,
                number: Number::Plural,
                numeral: None,
                det: Some(Det::Every),
                adjs: &[am(Rusinskij), am(Glavnyj)],
                head: Head::Noun(Slovo),
                cap: Cap::None,
            }),
        ],
    ),
    entry(
        "search.placeholder",
        &[
            vb(
                Vvjesti,
                VerbForm::Imperative(Person::Second, Number::Plural),
                Cap::First,
            ),
            np_an(
                &[am(Rusinskij)],
                Slovo,
                Case::Accusative,
                Number::Singular,
                Cap::None,
            ),
            Part::Punct("…"),
        ],
    ),
    entry(
        "search.featured_heading",
        &[
            np_an(
                &[am(Izbratyj)],
                Statjja,
                Case::Nominative,
                Number::Plural,
                Cap::First,
            ),
            Part::Np(Np {
                prep: Some(Po),
                case: Case::Dative,
                number: Number::Plural,
                numeral: Some(NumSpec::Words(5)),
                det: None,
                adjs: &[],
                head: Head::Noun(Sloj),
                cap: Cap::None,
            }),
        ],
    ),
    entry(
        "search.col_def",
        &[np_n(
            Opridiljenije,
            Case::Nominative,
            Number::Singular,
            Cap::First,
        )],
    ),
    entry(
        "search.not_found",
        &[
            np_pn(Po, Zapros, Case::Dative, Number::Singular, Cap::First),
            Part::Placeholder("q"),
            Part::Pron {
                kind: PronKind::NegWhat,
                case: Case::Genitive,
                number: Number::Singular,
                gender: Gender::Neuter,
                animacy: Animacy::Inanimate,
                cap: Cap::None,
            },
            wd(Nje, Cap::None),
            vb(
                Bytj,
                VerbForm::Copula(Person::Third, Number::Singular),
                Cap::None,
            ),
            vb(
                Naidti,
                VerbForm::PassivePred(Gender::Neuter, Number::Singular),
                Cap::None,
            ),
            Part::Punct("."),
        ],
    ),
    entry(
        "search.open_live",
        &[
            vb(Otkrytj, VerbForm::Infinitive, Cap::First),
            np_an(
                &[am(Zziv)],
                Paradigma,
                Case::Accusative,
                Number::Singular,
                Cap::None,
            ),
        ],
    ),
    entry(
        "search.found_count",
        &[
            vb(
                Naidti,
                VerbForm::PassivePred(Gender::Neuter, Number::Singular),
                Cap::First,
            ),
            Part::Punct(":"),
            Part::Placeholder("n"),
        ],
    ),
    entry(
        "morph.sub",
        &[
            np_an(
                &[am(Zziv)],
                Sklonjenije,
                Case::Nominative,
                Number::Singular,
                Cap::First,
            ),
            Part::Punct(","),
            np_n(Sprjazzenije, Case::Nominative, Number::Singular, Cap::None),
            wd(I, Cap::None),
            np_an(
                &[am(Vratnyj)],
                Razbor,
                Case::Nominative,
                Number::Singular,
                Cap::None,
            ),
            np_n(Forma, Case::Genitive, Number::Plural, Cap::None),
            np_pn(Bjez, Slovnik, Case::Genitive, Number::Singular, Cap::None),
        ],
    ),
    entry(
        "morph.pron.personal",
        &[adj_nom(Licznyc, Gender::Neuter, Cap::First)],
    ),
    entry(
        "morph.pron.clitic",
        &[np_n(
            Klitika,
            Case::Nominative,
            Number::Singular,
            Cap::First,
        )],
    ),
    entry(
        "morph.pron.reflexive",
        &[adj_nom(Sovratnyj, Gender::Neuter, Cap::First)],
    ),
    entry(
        "morph.pron.this",
        &[Part::Pron {
            kind: PronKind::This,
            case: Case::Nominative,
            number: Number::Singular,
            gender: Gender::Masculine,
            animacy: Animacy::Inanimate,
            cap: Cap::First,
        }],
    ),
    entry(
        "morph.pron.that",
        &[Part::Pron {
            kind: PronKind::That,
            case: Case::Nominative,
            number: Number::Singular,
            gender: Gender::Masculine,
            animacy: Animacy::Inanimate,
            cap: Cap::First,
        }],
    ),
    entry(
        "morph.pron.moj",
        &[Part::Pron {
            kind: PronKind::ShortPossessive(Person::First, Number::Singular, Gender::Masculine),
            case: Case::Nominative,
            number: Number::Singular,
            gender: Gender::Masculine,
            animacy: Animacy::Inanimate,
            cap: Cap::First,
        }],
    ),
    entry(
        "morph.pron.tvoj",
        &[Part::Pron {
            kind: PronKind::ShortPossessive(Person::Second, Number::Singular, Gender::Masculine),
            case: Case::Nominative,
            number: Number::Singular,
            gender: Gender::Masculine,
            animacy: Animacy::Inanimate,
            cap: Cap::First,
        }],
    ),
    entry(
        "morph.pron.svoj",
        &[Part::Pron {
            kind: PronKind::ShortReflexivePossessive,
            case: Case::Nominative,
            number: Number::Singular,
            gender: Gender::Masculine,
            animacy: Animacy::Inanimate,
            cap: Cap::First,
        }],
    ),
    entry(
        "morph.pron.nasz",
        &[Part::Pron {
            kind: PronKind::ShortPossessive(Person::First, Number::Plural, Gender::Masculine),
            case: Case::Nominative,
            number: Number::Singular,
            gender: Gender::Masculine,
            animacy: Animacy::Inanimate,
            cap: Cap::First,
        }],
    ),
    entry(
        "morph.pron.vasz",
        &[Part::Pron {
            kind: PronKind::ShortPossessive(Person::Second, Number::Plural, Gender::Masculine),
            case: Case::Nominative,
            number: Number::Singular,
            gender: Gender::Masculine,
            animacy: Animacy::Inanimate,
            cap: Cap::First,
        }],
    ),
    entry(
        "morph.pron.who",
        &[Part::Pron {
            kind: PronKind::Who,
            case: Case::Nominative,
            number: Number::Singular,
            gender: Gender::Masculine,
            animacy: Animacy::Animate,
            cap: Cap::First,
        }],
    ),
    entry(
        "morph.pron.what",
        &[Part::Pron {
            kind: PronKind::What,
            case: Case::Nominative,
            number: Number::Singular,
            gender: Gender::Neuter,
            animacy: Animacy::Inanimate,
            cap: Cap::First,
        }],
    ),
    entry(
        "morph.pron.whose",
        &[Part::Pron {
            kind: PronKind::Whose,
            case: Case::Nominative,
            number: Number::Singular,
            gender: Gender::Masculine,
            animacy: Animacy::Inanimate,
            cap: Cap::First,
        }],
    ),
    entry(
        "morph.pron.which",
        &[Part::Pron {
            kind: PronKind::Which,
            case: Case::Nominative,
            number: Number::Singular,
            gender: Gender::Masculine,
            animacy: Animacy::Inanimate,
            cap: Cap::First,
        }],
    ),
    entry(
        "morph.pron.what_kind",
        &[Part::Pron {
            kind: PronKind::WhatKind,
            case: Case::Nominative,
            number: Number::Singular,
            gender: Gender::Masculine,
            animacy: Animacy::Inanimate,
            cap: Cap::First,
        }],
    ),
    entry(
        "morph.pron.relative",
        &[adj_nom(Otnositjelnyj, Gender::Neuter, Cap::First)],
    ),
    entry(
        "morph.citation_aria",
        &[np_an(
            &[am(Citacijnyj)],
            Forma,
            Case::Nominative,
            Number::Singular,
            Cap::First,
        )],
    ),
    entry(
        "morph.style_long",
        &[np_an(
            &[am(Poln)],
            Forma,
            Case::Nominative,
            Number::Singular,
            Cap::First,
        )],
    ),
    entry(
        "morph.style_short",
        &[np_an(
            &[am(Kratok)],
            Forma,
            Case::Nominative,
            Number::Singular,
            Cap::First,
        )],
    ),
    entry(
        "morph.build",
        &[vb(Postrojitj, VerbForm::Infinitive, Cap::First)],
    ),
    entry(
        "morph.err_build",
        &[
            np_n(Paradigma, Case::Nominative, Number::Singular, Cap::First),
            wd(Dlja, Cap::None),
            Part::Placeholder("val"),
            wd(Nje, Cap::None),
            vb(
                Bytj,
                VerbForm::Copula(Person::Third, Number::Singular),
                Cap::None,
            ),
            vb(
                Postrojitj,
                VerbForm::PassivePred(Gender::Feminine, Number::Singular),
                Cap::None,
            ),
            Part::Punct("."),
        ],
    ),
    entry(
        "morph.hint_noun",
        &[
            adj_short(Nuzzen, Gender::Neuter, Number::Singular, Cap::First),
            np_sa(
                Suszczestvitjelnyj,
                Gender::Neuter,
                Case::Nominative,
                Number::Singular,
                Cap::None,
            ),
            np_pan(
                V,
                &[am(Imjenitjelnyj)],
                Padjezz,
                Case::Locative,
                Number::Singular,
                Cap::None,
            ),
            Part::Punct("."),
        ],
    ),
    entry(
        "morph.hint_adj",
        &[
            adj_short(Nuzzen, Gender::Feminine, Number::Singular, Cap::First),
            np_an(
                &[am(Poln)],
                Forma,
                Case::Nominative,
                Number::Singular,
                Cap::None,
            ),
            wd(Na, Cap::None),
            Part::Token(Token::EndYj),
            wd(Ili, Cap::None),
            Part::Token(Token::EndIj),
            Part::Punct("."),
        ],
    ),
    entry(
        "morph.hint_verb",
        &[
            adj_short(Nuzzen, Gender::Masculine, Number::Singular, Cap::First),
            np_n(Infinitiv, Case::Nominative, Number::Singular, Cap::None),
            wd(Na, Cap::None),
            Part::Token(Token::EndTj),
            Part::Punct(","),
            Part::Token(Token::EndTi),
            wd(Ili, Cap::None),
            Part::Token(Token::EndCzj),
            Part::Punct("."),
        ],
    ),
    entry(
        "morph.hint_numeral",
        &[
            adj_short(Nuzzen, Gender::Neuter, Number::Singular, Cap::First),
            np_an(
                &[am(Cil)],
                Czislo,
                Case::Nominative,
                Number::Singular,
                Cap::None,
            ),
            Part::Punct("."),
        ],
    ),
    entry(
        "morph.analyze_heading",
        &[
            np_an(
                &[am(Vratnyj)],
                Razbor,
                Case::Nominative,
                Number::Singular,
                Cap::First,
            ),
            np_n(Forma, Case::Genitive, Number::Singular, Cap::None),
        ],
    ),
    entry(
        "morph.analyze_aria",
        &[
            np_n(Forma, Case::Nominative, Number::Singular, Cap::First),
            np_n(Slovo, Case::Genitive, Number::Singular, Cap::None),
        ],
    ),
    entry(
        "morph.analyze_btn",
        &[vb(Razbratj, VerbForm::Infinitive, Cap::First)],
    ),
    entry(
        "morph.analyze_empty",
        &[
            np_n(Razbor, Case::Genitive, Number::Plural, Cap::First),
            wd(Nje, Cap::None),
            vb(
                Bytj,
                VerbForm::Copula(Person::Third, Number::Singular),
                Cap::None,
            ),
            vb(
                Naidti,
                VerbForm::PassivePred(Gender::Neuter, Number::Singular),
                Cap::None,
            ),
            Part::Punct("."),
        ],
    ),
    entry(
        "morph.analyze_unattested",
        &[
            np_pn(V, Slovarj, Case::Locative, Number::Singular, Cap::First),
            np_an(
                &[am(Tak)],
                Osnova,
                Case::Genitive,
                Number::Singular,
                Cap::None,
            ),
            wd(Nit, Cap::None),
            Part::Punct(";"),
            vb(
                Pokazatj,
                VerbForm::PassivePred(Gender::Masculine, Number::Plural),
                Cap::None,
            ),
            Part::Np(Np {
                prep: None,
                case: Case::Nominative,
                number: Number::Plural,
                numeral: None,
                det: Some(Det::Every),
                adjs: &[am(Vozmozzen)],
                head: Head::Noun(Razbor),
                cap: Cap::None,
            }),
            Part::Punct("."),
        ],
    ),
    entry(
        "morph.col_stem",
        &[np_n(Osnova, Case::Nominative, Number::Singular, Cap::First)],
    ),
    entry(
        "morph.col_forms",
        &[np_n(Forma, Case::Nominative, Number::Plural, Cap::First)],
    ),
    entry(
        "morph.analyze_err",
        &[
            np_n(Oszibka, Case::Nominative, Number::Singular, Cap::First),
            np_n(Razbor, Case::Genitive, Number::Singular, Cap::None),
            np_n(Forma, Case::Genitive, Number::Singular, Cap::None),
            Part::Punct("."),
        ],
    ),
    entry(
        "phon.sub",
        &[
            np_an(
                &[am(Praslovinskij), am(Zvukovyj)],
                Zakon,
                Case::Nominative,
                Number::Plural,
                Cap::First,
            ),
            Part::Punct(","),
            np_an(
                &[am(Normnyj)],
                Ortografija,
                Case::Nominative,
                Number::Singular,
                Cap::None,
            ),
            Part::Token(Token::Ascii),
            wd(I, Cap::None),
            np_n(Slog, Case::Nominative, Number::Plural, Cap::None),
        ],
    ),
    entry(
        "phon.psl_heading",
        &[
            np_an(
                &[am(Praslovinskij)],
                Vyvod,
                Case::Nominative,
                Number::Singular,
                Cap::First,
            ),
            Part::Punct("("),
            np_an(
                &[am(Zvukovyj)],
                Zakon,
                Case::Nominative,
                Number::Plural,
                Cap::None,
            ),
            Part::Punct(")"),
        ],
    ),
    entry(
        "phon.psl_aria",
        &[np_an(
            &[am(Praslovinskij)],
            Korjenj,
            Case::Nominative,
            Number::Singular,
            Cap::First,
        )],
    ),
    entry(
        "phon.derive_btn",
        &[vb(Vyvjesti, VerbForm::Infinitive, Cap::First)],
    ),
    entry(
        "phon.doublet_lbl",
        &[
            np_an(
                &[am(Knizzen)],
                Dvojnik,
                Case::Nominative,
                Number::Singular,
                Cap::First,
            ),
            Part::Punct("("),
            Part::Punct("§2.6a"),
            Part::Punct(")"),
        ],
    ),
    entry(
        "phon.psl_err",
        &[
            np_n(Oszibka, Case::Nominative, Number::Singular, Cap::First),
            np_n(Vyvod, Case::Genitive, Number::Singular, Cap::None),
            np_n(Korjenj, Case::Genitive, Number::Singular, Cap::None),
            Part::Punct("."),
        ],
    ),
    entry(
        "phon.ortho_heading",
        &[
            np_an(
                &[am(Normnyj)],
                Ortografija,
                Case::Nominative,
                Number::Singular,
                Cap::First,
            ),
            Part::Punct("("),
            Part::Punct("§2.1–§2.5"),
            Part::Punct(")"),
            wd(I, Cap::None),
            np_n(Slog, Case::Nominative, Number::Plural, Cap::None),
        ],
    ),
    entry(
        "phon.ortho_aria",
        &[np_an(
            &[am(Rusinskij)],
            Tekst,
            Case::Nominative,
            Number::Singular,
            Cap::First,
        )],
    ),
    entry(
        "phon.check_btn",
        &[vb(Proviritj, VerbForm::Infinitive, Cap::First)],
    ),
    entry(
        "phon.syllables_lbl",
        &[np_n(Slog, Case::Nominative, Number::Plural, Cap::First)],
    ),
    entry(
        "phon.phonotactics_lbl",
        &[np_n(
            Fonotaktika,
            Case::Nominative,
            Number::Singular,
            Cap::First,
        )],
    ),
    entry(
        "phon.valid_short",
        &[adj_short(
            Virjen,
            Gender::Neuter,
            Number::Singular,
            Cap::None,
        )],
    ),
    entry(
        "phon.invalid_short",
        &[np_n(
            Naruszenije,
            Case::Nominative,
            Number::Singular,
            Cap::None,
        )],
    ),
    entry(
        "phon.ortho_ok",
        &[
            Part::Punct("✓"),
            np_an(
                &[am(Normnyj)],
                Napisanije,
                Case::Nominative,
                Number::Singular,
                Cap::First,
            ),
            Part::Punct("§2"),
            Part::Token(Token::Ascii),
            vb(
                Bytj,
                VerbForm::Copula(Person::Third, Number::Singular),
                Cap::None,
            ),
            adj_short(Virjen, Gender::Neuter, Number::Singular, Cap::None),
            Part::Punct("."),
        ],
    ),
    entry(
        "phon.ortho_bad",
        &[
            Part::Punct("✗"),
            np_n(Naruszenije, Case::Nominative, Number::Singular, Cap::First),
            np_n(Norma, Case::Genitive, Number::Singular, Cap::None),
            Part::Punct("§2"),
            Part::Glue,
            Part::Placeholder("detail"),
            Part::Punct("."),
        ],
    ),
    entry(
        "phon.ortho_bad_hush",
        &[
            Part::Punct(" "),
            Part::Glue,
            Part::Punct("("),
            Part::Np(Np {
                prep: Some(Po),
                case: Case::Locative,
                number: Number::Plural,
                numeral: None,
                det: None,
                adjs: &[],
                head: Head::SubstAdj {
                    lemma: Szipjaszczij,
                    gender: Gender::Masculine,
                    animacy: Animacy::Inanimate,
                },
                cap: Cap::None,
            }),
            wd(Nje, Cap::None),
            vb(
                Bytj,
                VerbForm::Copula(Person::Third, Number::Singular),
                Cap::None,
            ),
            Part::Token(Token::LetterJ),
            Part::Punct(")"),
        ],
    ),
    entry(
        "phon.ortho_bad_dbl",
        &[
            Part::Punct(" "),
            Part::Glue,
            Part::Punct("("),
            np_an(
                &[am(Dvojen)],
                Apostrof,
                Case::Nominative,
                Number::Singular,
                Cap::None,
            ),
            Part::Punct(")"),
        ],
    ),
    entry(
        "syntax.sub",
        &[
            np_n(Provirjenije, Case::Nominative, Number::Singular, Cap::First),
            np_n(Soglasovanije, Case::Genitive, Number::Singular, Cap::None),
            wd(I, Cap::None),
            np_n(Upravljenije, Case::Genitive, Number::Singular, Cap::None),
            np_n(Padjezz, Case::Instrumental, Number::Plural, Cap::None),
            Part::Punct("("),
            Part::Punct("§9.2"),
            Part::Punct(")"),
        ],
    ),
    entry(
        "syntax.heading",
        &[
            np_n(Sintaksis, Case::Nominative, Number::Singular, Cap::First),
            wd(I, Cap::None),
            np_n(Soglasovanije, Case::Nominative, Number::Singular, Cap::None),
            Part::Punct("("),
            Part::Punct("§9.2"),
            Part::Punct(")"),
        ],
    ),
    entry(
        "syntax.input_aria",
        &[np_an(
            &[am(Rusinskij)],
            Prjedlozzenije,
            Case::Nominative,
            Number::Singular,
            Cap::First,
        )],
    ),
    entry(
        "syntax.misspelt",
        &[
            Part::Punct("✗"),
            Part::Placeholder("words"),
            Part::Punct(":"),
            wd(Nje, Cap::None),
            np_an(
                &[am(Normnyj)],
                Napisanije,
                Case::Nominative,
                Number::Singular,
                Cap::None,
            ),
            Part::Punct("§2"),
            Part::Punct(";"),
            np_n(Provirjenije, Case::Nominative, Number::Singular, Cap::None),
            np_n(Sintaksis, Case::Genitive, Number::Singular, Cap::None),
            vb(
                Bytj,
                VerbForm::Copula(Person::Third, Number::Singular),
                Cap::None,
            ),
            adj_short(Njevozmozzenyj, Gender::Neuter, Number::Singular, Cap::None),
            Part::Punct("."),
        ],
    ),
    entry(
        "syntax.ok",
        &[
            Part::Punct("✓"),
            np_n(Oszibka, Case::Genitive, Number::Plural, Cap::First),
            np_n(Soglasovanije, Case::Genitive, Number::Singular, Cap::None),
            wd(I, Cap::None),
            np_n(Upravljenije, Case::Genitive, Number::Singular, Cap::None),
            wd(Nje, Cap::None),
            vb(
                Bytj,
                VerbForm::Copula(Person::Third, Number::Singular),
                Cap::None,
            ),
            vb(
                Naidti,
                VerbForm::PassivePred(Gender::Neuter, Number::Singular),
                Cap::None,
            ),
            Part::Punct("."),
        ],
    ),
    entry(
        "syntax.err",
        &[
            np_n(Oszibka, Case::Nominative, Number::Singular, Cap::First),
            np_n(Provirjenije, Case::Genitive, Number::Singular, Cap::None),
            np_n(Prjedlozzenije, Case::Genitive, Number::Singular, Cap::None),
            Part::Punct("."),
        ],
    ),
    // =========================================================================
    // site/js/appendix.js
    // =========================================================================
    entry(
        "appendix.typo.sub",
        &[
            np_an(
                &[am(Tipologiskij)],
                Oblik,
                Case::Nominative,
                Number::Singular,
                Cap::First,
            ),
            Part::Punct(","),
            np_n(Sinkretizm, Case::Nominative, Number::Singular, Cap::None),
            wd(I, Cap::None),
            np_an(
                &[am(Konjecznyj)],
                Automaton,
                Case::Nominative,
                Number::Plural,
                Cap::None,
            ),
        ],
    ),
    entry(
        "appendix.typo.cmp_heading",
        &[np_an(
            &[am(Tipologiskij)],
            Sravnjenije,
            Case::Nominative,
            Number::Singular,
            Cap::First,
        )],
    ),
    entry(
        "appendix.typo.col_lang",
        &[np_n(Jazyk, Case::Nominative, Number::Singular, Cap::First)],
    ),
    entry(
        "appendix.typo.col_cases",
        &[np_n(Padjezz, Case::Nominative, Number::Plural, Cap::First)],
    ),
    entry(
        "appendix.typo.col_numbers",
        &[np_n(Czislo, Case::Nominative, Number::Plural, Cap::First)],
    ),
    entry(
        "appendix.typo.col_genders",
        &[np_n(Rod, Case::Nominative, Number::Plural, Cap::First)],
    ),
    entry(
        "appendix.typo.col_articles",
        &[np_n(Artikul, Case::Nominative, Number::Plural, Cap::First)],
    ),
    entry(
        "appendix.typo.col_stress",
        &[np_n(
            Udarjenije,
            Case::Nominative,
            Number::Singular,
            Cap::First,
        )],
    ),
    entry(
        "appendix.typo.col_cells",
        &[np_n(Klitka, Case::Nominative, Number::Plural, Cap::First)],
    ),
    entry(
        "appendix.typo.sync_heading",
        &[
            np_n(Sinkretizm, Case::Nominative, Number::Singular, Cap::First),
            Part::Np(Np {
                prep: None,
                case: Case::Genitive,
                number: Number::Plural,
                numeral: None,
                det: None,
                adjs: &[am(Rusinskij)],
                head: Head::SubstAdj {
                    lemma: Suszczestvitjelnyj,
                    gender: Gender::Neuter,
                    animacy: Animacy::Inanimate,
                },
                cap: Cap::None,
            }),
            Part::Punct("("),
            Part::Punct("§11"),
            Part::Punct(")"),
        ],
    ),
    entry(
        "appendix.typo.col_num_tri",
        &[
            ab_adj(Jedinstvjennyj, Gender::Neuter, 3, Cap::First),
            Part::Punct("/"),
            ab_adj(Dvojstvjennyj, Gender::Neuter, 2, Cap::First),
            Part::Punct("/"),
            ab_adj(Mnozzstvjennyj, Gender::Neuter, 2, Cap::First),
        ],
    ),
    entry(
        "appendix.typo.col_distinct",
        &[np_an(
            &[am(Razliczen)],
            Forma,
            Case::Genitive,
            Number::Plural,
            Cap::First,
        )],
    ),
    entry(
        "appendix.typo.col_sync",
        &[np_n(
            Sinkretizm,
            Case::Nominative,
            Number::Singular,
            Cap::First,
        )],
    ),
    entry(
        "appendix.typo.fst_heading",
        &[
            np_an(
                &[am(Konjecznyj)],
                Automaton,
                Case::Nominative,
                Number::Plural,
                Cap::First,
            ),
            np_n(Klasifikacija, Case::Genitive, Number::Singular, Cap::None),
            Part::Punct("("),
            Part::Token(Token::Fst),
            Part::Punct(")"),
        ],
    ),
    entry(
        "appendix.typo.col_automaton",
        &[np_n(
            Automaton,
            Case::Nominative,
            Number::Singular,
            Cap::First,
        )],
    ),
    entry(
        "appendix.typo.col_states",
        &[np_n(
            Sostojanije,
            Case::Nominative,
            Number::Plural,
            Cap::First,
        )],
    ),
    entry(
        "appendix.typo.col_transitions",
        &[np_n(
            Pjerjehod,
            Case::Nominative,
            Number::Plural,
            Cap::First,
        )],
    ),
    entry(
        "appendix.typo.col_classes",
        &[np_n(Klas, Case::Nominative, Number::Plural, Cap::First)],
    ),
    entry(
        "appendix.typo.row_qru_nouns",
        &[Part::Np(Np {
            prep: None,
            case: Case::Nominative,
            number: Number::Plural,
            numeral: None,
            det: None,
            adjs: &[am(Rusinskij)],
            head: Head::SubstAdj {
                lemma: Suszczestvitjelnyj,
                gender: Gender::Neuter,
                animacy: Animacy::Inanimate,
            },
            cap: Cap::First,
        })],
    ),
    entry(
        "appendix.typo.row_qru_verbs",
        &[np_an(
            &[am(Rusinskij)],
            Glagol,
            Case::Nominative,
            Number::Plural,
            Cap::First,
        )],
    ),
    entry(
        "appendix.typo.row_ru_nouns",
        &[Part::Np(Np {
            prep: None,
            case: Case::Nominative,
            number: Number::Plural,
            numeral: None,
            det: None,
            adjs: &[am(Russkij)],
            head: Head::SubstAdj {
                lemma: Suszczestvitjelnyj,
                gender: Gender::Neuter,
                animacy: Animacy::Inanimate,
            },
            cap: Cap::First,
        })],
    ),
    entry(
        "appendix.typo.row_ru_verbs",
        &[np_an(
            &[am(Russkij)],
            Glagol,
            Case::Nominative,
            Number::Plural,
            Cap::First,
        )],
    ),
    entry(
        "appendix.typo.fst_note",
        &[
            np_an(
                &[am(Rusinskij)],
                Automaton,
                Case::Nominative,
                Number::Singular,
                Cap::First,
            ),
            vb(
                Czitatj,
                VerbForm::Present(Person::Third, Number::Singular),
                Cap::None,
            ),
            np_an(
                &[am(Citacijnyj)],
                Forma,
                Case::Accusative,
                Number::Singular,
                Cap::None,
            ),
            wd(I, Cap::None),
            vb(
                Naidti,
                VerbForm::Present(Person::Third, Number::Singular),
                Cap::None,
            ),
            np_n(Klas, Case::Accusative, Number::Singular, Cap::None),
            np_n(
                Slovoizminjenije,
                Case::Genitive,
                Number::Singular,
                Cap::None,
            ),
            Part::Punct("."),
            np_an(
                &[am(Russkij)],
                Klas,
                Case::Nominative,
                Number::Singular,
                Cap::First,
            ),
            Part::Pron {
                kind: PronKind::CliticReflexive,
                case: Case::Accusative,
                number: Number::Singular,
                gender: Gender::Masculine,
                animacy: Animacy::Inanimate,
                cap: Cap::None,
            },
            np_pn(Po, Napisanije, Case::Dative, Number::Singular, Cap::None),
            wd(Nje, Cap::None),
            vb(
                Opridilitj,
                VerbForm::Present(Person::Third, Number::Singular),
                Cap::None,
            ),
            Part::Punct(","),
            wd(Po, Cap::None),
            Part::Pron {
                kind: PronKind::That,
                case: Case::Dative,
                number: Number::Singular,
                gender: Gender::Neuter,
                animacy: Animacy::Inanimate,
                cap: Cap::None,
            },
            Part::Np(Np {
                prep: Some(Dlja),
                case: Case::Genitive,
                number: Number::Singular,
                numeral: None,
                det: None,
                adjs: &[],
                head: Head::SubstAdj {
                    lemma: Russkij,
                    gender: Gender::Masculine,
                    animacy: Animacy::Inanimate,
                },
                cap: Cap::None,
            }),
            vb(
                Bytj,
                VerbForm::Copula(Person::Third, Number::Singular),
                Cap::None,
            ),
            vb(
                Datj,
                VerbForm::PassivePred(Gender::Neuter, Number::Singular),
                Cap::None,
            ),
            wd(Toljko, Cap::None),
            np_n(Czislo, Case::Nominative, Number::Singular, Cap::None),
            np_n(Klas, Case::Genitive, Number::Plural, Cap::None),
            Part::Punct("."),
        ],
    ),
    entry(
        "appendix.bible.tag",
        &[
            Part::Placeholder("n"),
            np_n(Slovo, Case::Genitive, Number::Plural, Cap::None),
        ],
    ),
    entry(
        "appendix.bible.sub",
        &[
            np_an(
                &[am(Paralelnyj), am(Rusinskij)],
                Pjerjevod,
                Case::Nominative,
                Number::Plural,
                Cap::First,
            ),
            np_n(Biblija, Case::Genitive, Number::Singular, Cap::First),
            Part::Punct(","),
            np_n(Zakon, Case::Nominative, Number::Plural, Cap::None),
            Part::Token(Token::Zipf),
            wd(I, Cap::None),
            Part::Token(Token::Heaps),
            Part::Punct(","),
            np_n(Konkordacija, Case::Nominative, Number::Singular, Cap::None),
            Part::Token(Token::Kwic),
        ],
    ),
    entry(
        "appendix.bible.kpi_tokens",
        &[
            np_n(Slovo, Case::Genitive, Number::Plural, Cap::First),
            np_pn(V, Korpus, Case::Locative, Number::Singular, Cap::None),
        ],
    ),
    entry(
        "appendix.bible.kpi_types",
        &[np_an(
            &[am(Razliczen)],
            Slovo,
            Case::Genitive,
            Number::Plural,
            Cap::First,
        )],
    ),
    entry(
        "appendix.bible.kpi_zipf",
        &[
            Part::Token(Token::Zipf),
            Part::Punct("("),
            Part::Punct("R2="),
            Part::Glue,
            Part::Placeholder("r2"),
            Part::Punct(")"),
        ],
    ),
    entry(
        "appendix.bible.kpi_heaps",
        &[
            Part::Token(Token::Heaps),
            Part::Punct("("),
            Part::Punct("R2="),
            Part::Glue,
            Part::Placeholder("r2"),
            Part::Punct(")"),
        ],
    ),
    entry(
        "appendix.bible.kpi_hapax",
        &[np_an(
            &[am(Jedinczen)],
            Slovo,
            Case::Genitive,
            Number::Plural,
            Cap::First,
        )],
    ),
    entry(
        "appendix.bible.read_heading",
        &[np_an(
            &[am(Paralelnyj)],
            Czitanije,
            Case::Nominative,
            Number::Singular,
            Cap::First,
        )],
    ),
    entry(
        "appendix.bible.kwic_heading",
        &[
            np_an(
                &[am(Kontekstnyj)],
                Poisk,
                Case::Nominative,
                Number::Singular,
                Cap::First,
            ),
            np_pn(Po, Korpus, Case::Dative, Number::Singular, Cap::None),
            Part::Punct("("),
            Part::Token(Token::Kwic),
            Part::Punct(")"),
        ],
    ),
    entry(
        "appendix.bible.kwic_aria",
        &[
            np_n(Slovo, Case::Nominative, Number::Singular, Cap::First),
            np_pn(Dlja, Poisk, Case::Genitive, Number::Singular, Cap::None),
            np_pn(V, Korpus, Case::Locative, Number::Singular, Cap::None),
        ],
    ),
    entry(
        "appendix.bible.kwic_btn",
        &[vb(Iskatj, VerbForm::Infinitive, Cap::First)],
    ),
    entry(
        "appendix.bible.charts_summary",
        &[
            np_n(Grafik, Case::Nominative, Number::Plural, Cap::First),
            Part::Token(Token::Zipf),
            wd(I, Cap::None),
            Part::Token(Token::Heaps),
            Part::Punct("·"),
            np_an(
                &[am(Czast)],
                Slovo,
                Case::Nominative,
                Number::Plural,
                Cap::None,
            ),
        ],
    ),
    entry(
        "appendix.bible.axis_rank",
        &[
            Part::Token(Token::Log10),
            Part::Glue,
            Part::Punct("("),
            Part::Glue,
            np_n(Rank, Case::Nominative, Number::Singular, Cap::None),
            Part::Punct(")"),
        ],
    ),
    entry(
        "appendix.bible.axis_freq",
        &[
            Part::Token(Token::Log10),
            Part::Glue,
            Part::Punct("("),
            Part::Glue,
            np_n(Czastostj, Case::Nominative, Number::Singular, Cap::None),
            Part::Punct(")"),
        ],
    ),
    entry(
        "appendix.bible.axis_words",
        &[np_n(Slovo, Case::Nominative, Number::Plural, Cap::None)],
    ),
    entry(
        "appendix.bible.axis_unique",
        &[np_sa(
            Razliczen,
            Gender::Neuter,
            Case::Nominative,
            Number::Plural,
            Cap::None,
        )],
    ),
    entry(
        "appendix.bible.col_freq",
        &[np_n(
            Czastostj,
            Case::Nominative,
            Number::Singular,
            Cap::First,
        )],
    ),
    entry(
        "appendix.bible.col_verse",
        &[np_n(Stih, Case::Nominative, Number::Singular, Cap::First)],
    ),
    entry(
        "appendix.bible.col_synodal",
        &[
            adj_nom(Sinodnyj, Gender::Masculine, Cap::First),
            adj_nom(Rusinskij, Gender::Masculine, Cap::None),
        ],
    ),
    entry(
        "appendix.bible.col_ogienko",
        &[
            Part::Token(Token::Ogijenko),
            Part::Punct("·"),
            adj_nom(Rusinskij, Gender::Masculine, Cap::None),
        ],
    ),
    entry(
        "appendix.bible.kwic_empty",
        &[
            np_n(Sovpadanije, Case::Genitive, Number::Plural, Cap::First),
            wd(Nje, Cap::None),
            vb(
                Bytj,
                VerbForm::Copula(Person::Third, Number::Singular),
                Cap::None,
            ),
            vb(
                Naidti,
                VerbForm::PassivePred(Gender::Neuter, Number::Singular),
                Cap::None,
            ),
            Part::Punct("."),
        ],
    ),
    entry(
        "appendix.cmp.tag",
        &[
            Part::Token(Token::Pie),
            Part::Punct("·"),
            ab_adj(Slovinskij, Gender::Masculine, 6, Cap::First),
        ],
    ),
    entry(
        "appendix.cmp.sub",
        &[
            np_an(
                &[am(Slovinskij)],
                Dialektometrija,
                Case::Nominative,
                Number::Singular,
                Cap::First,
            ),
            Part::Punct(","),
            np_n(Isoglossa, Case::Nominative, Number::Plural, Cap::None),
            Part::Punct(","),
            np_an(
                &[am(Praindoeuropskij)],
                Korjenj,
                Case::Nominative,
                Number::Plural,
                Cap::None,
            ),
            wd(I, Cap::None),
            np_n(
                Koleksifikacija,
                Case::Nominative,
                Number::Singular,
                Cap::None,
            ),
        ],
    ),
    entry(
        "appendix.cmp.mds_heading",
        &[
            np_an(
                &[am(Dvumirnyj)],
                Karta,
                Case::Nominative,
                Number::Singular,
                Cap::First,
            ),
            np_an(
                &[am(Slovinskij)],
                Jazyk,
                Case::Genitive,
                Number::Plural,
                Cap::None,
            ),
            Part::Punct("("),
            Part::Token(Token::Mds),
            Part::Punct("·"),
            Part::Placeholder("n"),
            np_n(Pojanije, Case::Genitive, Number::Plural, Cap::None),
            Part::Punct(")"),
        ],
    ),
    entry(
        "appendix.cmp.matrix_summary",
        &[
            np_n(Tabula, Case::Nominative, Number::Singular, Cap::First),
            np_n(Razstojanije, Case::Genitive, Number::Plural, Cap::None),
            wd(I, Cap::None),
            np_an(
                &[am(Sravnitjelnyj)],
                Isoglossa,
                Case::Nominative,
                Number::Plural,
                Cap::None,
            ),
        ],
    ),
    entry(
        "appendix.cmp.col_feature",
        &[np_n(
            Priznak,
            Case::Nominative,
            Number::Singular,
            Cap::First,
        )],
    ),
    entry(
        "appendix.cmp.col_cu_short",
        &[ab_adj(
            Starocjerkovjeslovinskij,
            Gender::Masculine,
            10,
            Cap::First,
        )],
    ),
    entry(
        "appendix.cmp.pie_heading",
        &[
            Part::Adj {
                lemma: Praindoeuropskij,
                style: AdjStyle::Long,
                case: Case::Nominative,
                number: Number::Plural,
                gender: Gender::Masculine,
                animacy: Animacy::Inanimate,
                cap: Cap::First,
            },
            wd(I, Cap::None),
            np_an(
                &[am(Prabaltikoslovinskij)],
                Korjenj,
                Case::Nominative,
                Number::Plural,
                Cap::None,
            ),
        ],
    ),
    entry(
        "appendix.cmp.pie_placeholder",
        &[
            np_n(Filtjer, Case::Nominative, Number::Singular, Cap::First),
            np_pn(Po, Korjenj, Case::Dative, Number::Singular, Cap::None),
            wd(Ili, Cap::None),
            np_n(Znaczenije, Case::Dative, Number::Singular, Cap::None),
            Part::Punct("…"),
        ],
    ),
    entry(
        "appendix.cmp.pie_aria",
        &[
            np_n(Filtjer, Case::Nominative, Number::Singular, Cap::First),
            np_n(Korjenj, Case::Genitive, Number::Plural, Cap::None),
        ],
    ),
    entry(
        "appendix.cmp.colex_summary",
        &[
            np_n(
                Koleksifikacija,
                Case::Nominative,
                Number::Singular,
                Cap::First,
            ),
            wd(I, Cap::None),
            np_n(Kompeticija, Case::Nominative, Number::Singular, Cap::None),
            np_n(Sinonim, Case::Genitive, Number::Plural, Cap::None),
            Part::Punct("("),
            Part::Placeholder("n"),
            np_n(Pojanije, Case::Genitive, Number::Plural, Cap::None),
            Part::Punct(")"),
        ],
    ),
    entry(
        "appendix.cmp.col_synonyms",
        &[np_n(Sinonim, Case::Nominative, Number::Plural, Cap::First)],
    ),
    entry(
        "appendix.cmp.col_concept_a",
        &[
            np_n(Pojanije, Case::Nominative, Number::Singular, Cap::First),
            Part::Token(Token::LetterA),
        ],
    ),
    entry(
        "appendix.cmp.col_concept_b",
        &[
            np_n(Pojanije, Case::Nominative, Number::Singular, Cap::First),
            Part::Token(Token::LetterB),
        ],
    ),
    entry(
        "appendix.cmp.col_weight",
        &[np_n(Vis, Case::Nominative, Number::Singular, Cap::First)],
    ),
    entry(
        "appendix.cmp.col_shared",
        &[np_an(
            &[am(Objeszczj)],
            Slovo,
            Case::Nominative,
            Number::Plural,
            Cap::First,
        )],
    ),
    entry(
        "appendix.cmp.col_pie_root",
        &[
            np_n(Korjenj, Case::Nominative, Number::Singular, Cap::First),
            Part::Token(Token::Pie),
        ],
    ),
    entry(
        "appendix.cmp.col_psl",
        &[adj_nom(Praslovinskij, Gender::Masculine, Cap::First)],
    ),
    entry(
        "appendix.cmp.col_descendants",
        &[np_an(
            &[am(Rusinskij)],
            Potomok,
            Case::Nominative,
            Number::Plural,
            Cap::First,
        )],
    ),
    entry(
        "appendix.col.tag_ok",
        &[
            Part::Punct("✓"),
            np_n(Polnostj, Case::Nominative, Number::Singular, Cap::All),
        ],
    ),
    entry(
        "appendix.col.tag_check",
        &[np_n(
            Provirjenije,
            Case::Nominative,
            Number::Singular,
            Cap::All,
        )],
    ),
    entry(
        "appendix.col.sub",
        &[
            Part::Placeholder("compiler"),
            Part::Punct("·"),
            np_n(Shema, Case::Nominative, Number::Singular, Cap::None),
            Part::Placeholder("schema"),
            Part::Punct("·"),
            np_an(
                &[am(Pravilnyj)],
                Sborka,
                Case::Nominative,
                Number::Singular,
                Cap::None,
            ),
        ],
    ),
    entry(
        "appendix.col.compiler_default",
        &[
            np_n(Slovnik, Case::Nominative, Number::Singular, Cap::None),
            Part::Glue,
            Part::Punct("-"),
            Part::Glue,
            np_n(Kompilator, Case::Nominative, Number::Singular, Cap::None),
        ],
    ),
    entry(
        "appendix.col.kpi_entries",
        &[
            np_n(Statjja, Case::Genitive, Number::Plural, Cap::First),
            np_pn(V, Slovarj, Case::Locative, Number::Singular, Cap::None),
        ],
    ),
    entry(
        "appendix.col.kpi_yes_full",
        &[
            wd(Da, Cap::First),
            Part::Punct("("),
            Part::Punct("100%"),
            Part::Punct(")"),
        ],
    ),
    entry(
        "appendix.col.kpi_coverage",
        &[
            np_n(Polnostj, Case::Nominative, Number::Singular, Cap::First),
            np_n(Obhvat, Case::Genitive, Number::Singular, Cap::None),
        ],
    ),
    entry(
        "appendix.col.kpi_hashes",
        &[
            np_n(Hasz, Case::Nominative, Number::Plural, Cap::First),
            Part::Token(Token::Sha256),
        ],
    ),
    entry(
        "appendix.col.layers_heading",
        &[
            np_n(Razdiljenije, Case::Nominative, Number::Singular, Cap::First),
            Part::Np(Np {
                prep: Some(Po),
                case: Case::Dative,
                number: Number::Plural,
                numeral: Some(NumSpec::Words(5)),
                det: None,
                adjs: &[],
                head: Head::Noun(Sloj),
                cap: Cap::None,
            }),
        ],
    ),
    entry(
        "appendix.col.col_layer",
        &[
            np_n(Sloj, Case::Nominative, Number::Singular, Cap::First),
            np_n(Kompilacija, Case::Genitive, Number::Singular, Cap::None),
        ],
    ),
    entry(
        "appendix.col.col_entries",
        &[np_n(Statjja, Case::Genitive, Number::Plural, Cap::First)],
    ),
    entry(
        "appendix.col.pcfp_heading",
        &[
            np_n(Entropija, Case::Nominative, Number::Singular, Cap::First),
            np_n(Paradigma, Case::Genitive, Number::Singular, Cap::None),
            Part::Punct("("),
            Part::Token(Token::Pcfp),
            Part::Punct(")"),
        ],
    ),
    entry(
        "appendix.col.col_corpus",
        &[np_n(Korpus, Case::Nominative, Number::Singular, Cap::First)],
    ),
    entry(
        "appendix.col.col_entropy",
        &[np_n(
            Entropija,
            Case::Nominative,
            Number::Singular,
            Cap::First,
        )],
    ),
    entry(
        "appendix.col.col_pred",
        &[np_n(
            Pridskazanije,
            Case::Nominative,
            Number::Singular,
            Cap::First,
        )],
    ),
    entry(
        "appendix.col.unit_bit",
        &[np_n(Bit, Case::Nominative, Number::Singular, Cap::None)],
    ),
    entry(
        "appendix.col.row_qru_12",
        &[
            adj_nom(Rusinskij, Gender::Masculine, Cap::First),
            Part::Punct("("),
            np_num(NumSpec::Digits(12), Klitka, Case::Nominative, Cap::None),
            Part::Punct(")"),
        ],
    ),
    entry(
        "appendix.col.row_qru_24",
        &[
            adj_nom(Rusinskij, Gender::Masculine, Cap::First),
            Part::Punct("("),
            np_num(NumSpec::Digits(24), Klitka, Case::Nominative, Cap::None),
            Part::Punct(")"),
        ],
    ),
    entry(
        "appendix.col.row_ru_12",
        &[
            adj_nom(Russkij, Gender::Masculine, Cap::First),
            Part::Punct("("),
            np_num(NumSpec::Digits(12), Klitka, Case::Nominative, Cap::None),
            Part::Punct(")"),
        ],
    ),
    entry(
        "appendix.col.row_uk_12",
        &[
            adj_nom(Ukrajinskij, Gender::Masculine, Cap::First),
            Part::Punct("("),
            np_num(NumSpec::Digits(12), Klitka, Case::Nominative, Cap::None),
            Part::Punct(")"),
        ],
    ),
    entry(
        "appendix.col.row_pl_12",
        &[
            adj_nom(Polskij, Gender::Masculine, Cap::First),
            Part::Punct("("),
            np_num(NumSpec::Digits(12), Klitka, Case::Nominative, Cap::None),
            Part::Punct(")"),
        ],
    ),
    entry(
        "appendix.col.manifest_summary",
        &[
            np_n(Obhvat, Case::Nominative, Number::Singular, Cap::First),
            np_n(Istocznik, Case::Genitive, Number::Plural, Cap::None),
            Part::Punct("("),
            Part::Placeholder("sources"),
            Part::Punct(")"),
            wd(I, Cap::None),
            np_n(Kriptografija, Case::Nominative, Number::Singular, Cap::None),
            Part::Punct("("),
            Part::Placeholder("files"),
            Part::Punct(")"),
        ],
    ),
    entry(
        "appendix.col.col_source",
        &[np_n(
            Istocznik,
            Case::Nominative,
            Number::Singular,
            Cap::First,
        )],
    ),
    entry(
        "appendix.col.col_lemmas",
        &[np_n(Lemma, Case::Nominative, Number::Plural, Cap::First)],
    ),
    entry(
        "appendix.col.col_senses",
        &[np_n(
            Znaczenije,
            Case::Nominative,
            Number::Plural,
            Cap::First,
        )],
    ),
    entry(
        "appendix.col.col_skipped",
        &[np_an(
            &[am(Propustjenyj)],
            Forma,
            Case::Nominative,
            Number::Plural,
            Cap::First,
        )],
    ),
    entry(
        "appendix.col.col_file",
        &[np_an(
            &[am(Vhodnyj)],
            Spis,
            Case::Nominative,
            Number::Singular,
            Cap::First,
        )],
    ),
    entry(
        "appendix.col.col_bytes",
        &[np_n(Oktjet, Case::Nominative, Number::Plural, Cap::First)],
    ),
    // =========================================================================
    // site/js/article.js
    // =========================================================================
    entry(
        "article.col_case",
        &[np_n(
            Padjezz,
            Case::Nominative,
            Number::Singular,
            Cap::First,
        )],
    ),
    entry(
        "article.col_gender",
        &[np_n(Rod, Case::Nominative, Number::Singular, Cap::First)],
    ),
    entry(
        "article.col_person",
        &[np_n(Lico, Case::Nominative, Number::Singular, Cap::First)],
    ),
    entry(
        "article.noun_meta",
        &[
            Part::Placeholder("gender"),
            Part::Punct("·"),
            Part::Placeholder("animacy"),
            Part::Punct("·"),
            np_n(Sklonjenije, Case::Nominative, Number::Singular, Cap::First),
            Part::Placeholder("declension"),
            Part::Punct("·"),
            np_n(Osnova, Case::Nominative, Number::Singular, Cap::First),
            Part::Punct(":"),
        ],
    ),
    entry(
        "article.adj_meta_comp",
        &[
            ab_adj(Sravnitjelnyj, Gender::Masculine, 5, Cap::First),
            Part::Punct(":"),
        ],
    ),
    entry(
        "article.adj_meta_sup",
        &[
            ab_adj(Najdobryj, Gender::Masculine, 3, Cap::First),
            Part::Punct(":"),
        ],
    ),
    entry(
        "article.verb_non_past",
        &[np_an(
            &[am(Njeproszedszij)],
            Vrjemja,
            Case::Nominative,
            Number::Singular,
            Cap::First,
        )],
    ),
    entry(
        "article.verb_past",
        &[
            np_an(
                &[am(Proszedsz)],
                Vrjemja,
                Case::Nominative,
                Number::Singular,
                Cap::First,
            ),
            Part::Punct("("),
            Part::Token(Token::PrefixL),
            Part::Glue,
            np_n(Czastnyj, Case::Nominative, Number::Singular, Cap::None),
            Part::Punct(")"),
        ],
    ),
    entry(
        "article.verb_imperative",
        &[np_an(
            &[am(Povjelitjelnyj)],
            Naklonjenije,
            Case::Nominative,
            Number::Singular,
            Cap::First,
        )],
    ),
    entry(
        "article.verb_perf",
        &[
            ab_adj(Svjerszenyj, Gender::Masculine, 3, Cap::First),
            Part::Punct(":"),
        ],
    ),
    entry(
        "article.verb_plup",
        &[
            ab_adj(Davjen, Gender::Masculine, 4, Cap::First),
            Part::Punct(":"),
        ],
    ),
    entry(
        "article.verb_fut",
        &[
            ab_adj(Buduczj, Gender::Masculine, 3, Cap::First),
            Part::Punct(":"),
        ],
    ),
    entry(
        "article.verb_cond",
        &[
            ab_adj(Uslovnyj, Gender::Masculine, 3, Cap::First),
            Part::Punct(":"),
        ],
    ),
    entry(
        "article.verb_part",
        &[ab_n(Czastnyj, 5, Cap::First), Part::Punct(":")],
    ),
    entry(
        "article.num_card",
        &[
            ab_adj(Koliczstvnyj, Gender::Neuter, 6, Cap::First),
            Part::Punct(":"),
        ],
    ),
    entry(
        "article.num_ord",
        &[
            ab_adj(Porjadkovyj, Gender::Neuter, 7, Cap::First),
            Part::Punct(":"),
        ],
    ),
    entry(
        "article.tab_article",
        &[np_n(
            Statjja,
            Case::Nominative,
            Number::Singular,
            Cap::First,
        )],
    ),
    entry(
        "article.tab_paradigm",
        &[np_n(
            Paradigma,
            Case::Nominative,
            Number::Singular,
            Cap::First,
        )],
    ),
    entry(
        "article.tab_law",
        &[np_n(Zakon, Case::Nominative, Number::Singular, Cap::First)],
    ),
    entry(
        "article.see_also",
        &[
            ab_v(Smotritj, 2, Cap::First),
            wd(Tako, Cap::None),
            Part::Punct(":"),
        ],
    ),
    entry(
        "article.not_in_dict_tag",
        &[
            wd(Nje, Cap::First),
            np_pn(V, Slovarj, Case::Locative, Number::Singular, Cap::None),
        ],
    ),
    entry(
        "article.from_slovnik",
        &[
            np_pn(Iz, Slovnik, Case::Ablative, Number::Singular, Cap::First),
            Part::Punct(","),
            np_an(
                &[am(Svobodnyj), am(Rusinskij)],
                Slovarj,
                Case::Genitive,
                Number::Singular,
                Cap::None,
            ),
        ],
    ),
    entry(
        "article.not_in_dict_msg",
        &[
            np_n(Statjja, Case::Genitive, Number::Singular, Cap::First),
            Part::Placeholder("word"),
            np_pn(V, Slovarj, Case::Locative, Number::Singular, Cap::None),
            wd(Nit, Cap::None),
            Part::Punct("."),
        ],
    ),
    entry(
        "article.live_below",
        &[
            wd(Nizze, Cap::First),
            vb(
                Bytj,
                VerbForm::Copula(Person::Third, Number::Singular),
                Cap::None,
            ),
            vb(
                Pokazatj,
                VerbForm::PassivePred(Gender::Neuter, Number::Singular),
                Cap::None,
            ),
            np_an(
                &[am(Zziv)],
                Slovoizminjenije,
                Case::Nominative,
                Number::Singular,
                Cap::None,
            ),
            np_pn(Po, Pravilo, Case::Dative, Number::Plural, Cap::None),
            np_n(Jadro, Case::Genitive, Number::Singular, Cap::None),
            Part::Token(Token::Vasm),
            Part::Punct(":"),
        ],
    ),
    entry(
        "article.live_paradigm",
        &[
            np_an(
                &[am(Zziv)],
                Paradigma,
                Case::Nominative,
                Number::Singular,
                Cap::First,
            ),
            Part::Token(Token::Vasm),
        ],
    ),
    entry(
        "article.nearby_heading",
        &[np_an(
            &[am(Blizok)],
            Statjja,
            Case::Nominative,
            Number::Plural,
            Cap::First,
        )],
    ),
    entry(
        "article.syllables",
        &[
            np_n(Slog, Case::Nominative, Number::Plural, Cap::First),
            Part::Punct(":"),
        ],
    ),
    entry(
        "article.no_glosses",
        &[
            np_an(
                &[am(Slovarnyj)],
                Sootvitstvo,
                Case::Genitive,
                Number::Plural,
                Cap::First,
            ),
            wd(Nit, Cap::None),
            Part::Punct(";"),
            ab_v(Smotritj, 2, Cap::None),
            np_n(Etimologija, Case::Accusative, Number::Singular, Cap::None),
            wd(I, Cap::None),
            np_n(Paradigma, Case::Accusative, Number::Singular, Cap::None),
            wd(Nizze, Cap::None),
            Part::Punct("."),
        ],
    ),
    entry(
        "article.etym_heading",
        &[
            np_n(Etimologija, Case::Nominative, Number::Singular, Cap::First),
            wd(I, Cap::None),
            np_n(Vyvod, Case::Nominative, Number::Singular, Cap::None),
        ],
    ),
    entry(
        "article.etym_root",
        &[
            np_n(Korjenj, Case::Nominative, Number::Singular, Cap::First),
            Part::Punct(":"),
        ],
    ),
    entry(
        "article.etym_pie",
        &[
            adj_nom(Praindoeuropskij, Gender::Masculine, Cap::First),
            Part::Punct(":"),
        ],
    ),
    entry(
        "article.etym_pbs",
        &[
            adj_nom(Prabaltikoslovinskij, Gender::Masculine, Cap::First),
            Part::Punct(":"),
        ],
    ),
    entry(
        "article.etym_ocs",
        &[
            np_an(
                &[am(Knizzen)],
                Dvojnik,
                Case::Nominative,
                Number::Singular,
                Cap::First,
            ),
            Part::Punct("("),
            Part::Punct("§2.6a"),
            Part::Punct(")"),
            Part::Punct(":"),
        ],
    ),
    entry(
        "article.etym_doublet_of",
        &[
            np_n(Dvojnik, Case::Nominative, Number::Singular, Cap::First),
            np_n(Slovo, Case::Genitive, Number::Singular, Cap::None),
            Part::Punct(":"),
        ],
    ),
    entry(
        "article.attested",
        &[
            np_n(Svidjetjelstvo, Case::Nominative, Number::Plural, Cap::First),
            Part::Punct(":"),
        ],
    ),
    entry(
        "article.proof_chain",
        &[
            np_n(Cipj, Case::Nominative, Number::Singular, Cap::First),
            np_n(Dokazatjelstvo, Case::Genitive, Number::Singular, Cap::None),
            Part::Punct("("),
            Part::Placeholder("n"),
            Part::Punct(")"),
        ],
    ),
    entry(
        "article.conjugation",
        &[np_n(
            Sprjazzenije,
            Case::Nominative,
            Number::Singular,
            Cap::First,
        )],
    ),
    entry(
        "article.declension",
        &[np_n(
            Sklonjenije,
            Case::Nominative,
            Number::Singular,
            Cap::First,
        )],
    ),
    entry(
        "article.full_paradigm",
        &[
            np_an(
                &[am(Poln)],
                Paradigma,
                Case::Nominative,
                Number::Singular,
                Cap::First,
            ),
            Part::Punct("·"),
            Part::Placeholder("word"),
        ],
    ),
    entry(
        "article.related_heading",
        &[np_an(
            &[am(Rodstvjennyj)],
            Slovo,
            Case::Nominative,
            Number::Plural,
            Cap::First,
        )],
    ),
    entry(
        "article.cat_doublets",
        &[
            np_an(
                &[am(Knizzen)],
                Dvojnik,
                Case::Nominative,
                Number::Plural,
                Cap::First,
            ),
            Part::Punct("("),
            Part::Punct("§2.6a"),
            Part::Punct(")"),
        ],
    ),
    entry(
        "article.cat_animate",
        &[
            np_sa(
                Oduszenyj,
                Gender::Masculine,
                Case::Nominative,
                Number::Plural,
                Cap::First,
            ),
            Part::Punct("("),
            Part::Punct("§2.1"),
            Part::Punct(")"),
        ],
    ),
    entry(
        "article.cat_marked",
        &[
            np_an(
                &[am(Otmitjenyj)],
                Citacija,
                Case::Nominative,
                Number::Plural,
                Cap::First,
            ),
            Part::Punct("("),
            Part::Punct("§2.1"),
            Part::Punct(")"),
        ],
    ),
    entry(
        "article.sections_count",
        &[
            np_n(Razdil, Case::Nominative, Number::Plural, Cap::First),
            Part::Punct(":"),
            Part::Placeholder("n"),
        ],
    ),
    entry(
        "article.toc_title",
        &[np_n(
            Sdjerzzanije,
            Case::Nominative,
            Number::Singular,
            Cap::First,
        )],
    ),
    entry(
        "article.inflect_link",
        &[vb(Izminitj, VerbForm::Infinitive, Cap::First)],
    ),
    entry(
        "article.sound_laws_link",
        &[np_an(
            &[am(Zvukovyj)],
            Zakon,
            Case::Nominative,
            Number::Plural,
            Cap::First,
        )],
    ),
    entry(
        "article.categories",
        &[
            np_n(Kategorija, Case::Nominative, Number::Plural, Cap::First),
            Part::Punct(":"),
        ],
    ),
    // =========================================================================
    // site/js/app.js
    // =========================================================================
    entry(
        "home.welcome",
        &[
            adj_short(Dobr, Gender::Neuter, Number::Singular, Cap::First),
            vb(Pozzalovatj, VerbForm::Infinitive, Cap::None),
            np_pn(V, Slovnik, Case::Accusative, Number::Singular, Cap::None),
        ],
    ),
    entry(
        "home.entries_tag",
        &[
            Part::Placeholder("n"),
            np_n(Statjja, Case::Genitive, Number::Plural, Cap::None),
        ],
    ),
    entry(
        "home.sub",
        &[
            np_an(
                &[am(Svobodnyj), am(Rusinskij)],
                Slovarj,
                Case::Nominative,
                Number::Singular,
                Cap::First,
            ),
            np_num(NumSpec::Words(5), Sloj, Case::Genitive, Cap::None),
            Part::Punct("·"),
            np_an(
                &[am(Normnyj)],
                Ortografija,
                Case::Nominative,
                Number::Singular,
                Cap::None,
            ),
            Part::Token(Token::Ascii),
            Part::Punct("§2"),
            Part::Punct("·"),
            Part::Punct("100%"),
            adj_short(Autonomnyj, Gender::Neuter, Number::Singular, Cap::None),
        ],
    ),
    entry(
        "home.search_placeholder",
        &[
            vb(Otkrytj, VerbForm::Infinitive, Cap::First),
            np_n(Statjja, Case::Accusative, Number::Singular, Cap::None),
            wd(Ili, Cap::None),
            vb(Naidti, VerbForm::Infinitive, Cap::None),
            np_n(Slovo, Case::Accusative, Number::Singular, Cap::None),
            Part::Punct("("),
            Part::Citation(Golova),
            Part::Punct(","),
            Part::Citation(Svjetcza),
            Part::Punct(","),
            Part::Citation(Drug),
            Part::Punct(")"),
            Part::Punct("…"),
        ],
    ),
    entry(
        "home.open_btn",
        &[vb(Otkrytj, VerbForm::Infinitive, Cap::First)],
    ),
    entry(
        "home.read_full",
        &[
            vb(Czitatj, VerbForm::Infinitive, Cap::First),
            np_an(
                &[am(Poln)],
                Statjja,
                Case::Accusative,
                Number::Singular,
                Cap::None,
            ),
            Part::Punct("→"),
        ],
    ),
    entry(
        "home.corpus_heading",
        &[
            np_n(Svodka, Case::Nominative, Number::Singular, Cap::First),
            np_n(Korpus, Case::Genitive, Number::Singular, Cap::None),
        ],
    ),
    entry(
        "home.corpus_counts_entries",
        &[np_an(
            &[am(Slovarnyj)],
            Statjja,
            Case::Genitive,
            Number::Plural,
            Cap::None,
        )],
    ),
    entry(
        "home.corpus_counts_words",
        &[np_an(
            &[am(Razliczen)],
            Slovo,
            Case::Genitive,
            Number::Plural,
            Cap::None,
        )],
    ),
    entry(
        "home.corpus_meta",
        &[
            np_n(Polnostj, Case::Nominative, Number::Singular, Cap::First),
            np_n(Obhvat, Case::Genitive, Number::Singular, Cap::None),
            Part::Punct(":"),
            Part::Placeholder("status"),
            Part::Punct("·"),
            np_num(NumSpec::Digits(8), Padjezz, Case::Nominative, Cap::None),
            Part::Punct("×"),
            np_num(NumSpec::Digits(3), Czislo, Case::Nominative, Cap::None),
            Part::Punct("·"),
            np_num(NumSpec::Digits(27), Operacija, Case::Nominative, Cap::None),
            Part::Token(Token::Vasm),
            Part::Punct("."),
        ],
    ),
    entry(
        "home.verified_yes",
        &[
            Part::Punct("✓"),
            vb(
                Proviritj,
                VerbForm::PassivePred(Gender::Feminine, Number::Singular),
                Cap::First,
            ),
            Part::Punct("("),
            Part::Punct("100%"),
            Part::Punct(")"),
        ],
    ),
    entry(
        "home.featured_heading",
        &[
            np_an(
                &[am(Izbratyj)],
                Statjja,
                Case::Nominative,
                Number::Plural,
                Cap::First,
            ),
            np_n(Slovnik, Case::Genitive, Number::Singular, Cap::First),
        ],
    ),
    entry(
        "home.tools_heading",
        &[
            Part::Punct("╬"),
            np_n(Orudjje, Case::Nominative, Number::Plural, Cap::First),
            Part::Punct("("),
            adj_nom(Osobnyj, Gender::Neuter, Cap::First),
            Part::Punct(")"),
        ],
    ),
    entry(
        "home.tools_morph_desc",
        &[
            np_n(Sklonjenije, Case::Nominative, Number::Singular, Cap::None),
            np_sa(
                Suszczestvitjelnyj,
                Gender::Neuter,
                Case::Genitive,
                Number::Plural,
                Cap::None,
            ),
            Part::Punct(","),
            np_sa(
                Prilagatjelnyj,
                Gender::Neuter,
                Case::Genitive,
                Number::Plural,
                Cap::None,
            ),
            Part::Punct(","),
            np_n(Glagol, Case::Genitive, Number::Plural, Cap::None),
            Part::Punct(","),
            np_n(Mistoimjenjje, Case::Genitive, Number::Plural, Cap::None),
            wd(I, Cap::None),
            np_sa(
                Czislitjelnyj,
                Gender::Neuter,
                Case::Genitive,
                Number::Plural,
                Cap::None,
            ),
            wd(V, Cap::None),
            Part::Token(Token::Vasm),
            Part::Punct("."),
        ],
    ),
    entry(
        "home.tools_phon_desc",
        &[
            np_an(
                &[am(Praslovinskij), am(Zvukovyj)],
                Zakon,
                Case::Nominative,
                Number::Plural,
                Cap::None,
            ),
            Part::Punct(","),
            np_an(
                &[am(Normnyj)],
                Ortografija,
                Case::Nominative,
                Number::Singular,
                Cap::None,
            ),
            Part::Punct("§2"),
            Part::Token(Token::Ascii),
            wd(I, Cap::None),
            np_n(Razdiljenije, Case::Nominative, Number::Singular, Cap::None),
            np_pn(Na, Grafema, Case::Accusative, Number::Plural, Cap::None),
            Part::Punct("."),
        ],
    ),
    entry(
        "home.tools_syntax_desc",
        &[
            np_n(Provirjenije, Case::Nominative, Number::Singular, Cap::None),
            np_n(Soglasovanije, Case::Genitive, Number::Singular, Cap::None),
            wd(I, Cap::None),
            np_n(Upravljenije, Case::Genitive, Number::Singular, Cap::None),
            np_n(Padjezz, Case::Instrumental, Number::Plural, Cap::None),
            Part::Punct("§9.2"),
            Part::Punct("."),
        ],
    ),
    entry(
        "home.app_heading",
        &[
            Part::Punct("╬"),
            np_n(Prilozzenije, Case::Nominative, Number::Plural, Cap::First),
        ],
    ),
    entry(
        "home.app_gram_desc",
        &[
            np_n(Pravilo, Case::Nominative, Number::Plural, Cap::None),
            wd(I, Cap::None),
            np_n(Jasnjenije, Case::Nominative, Number::Plural, Cap::None),
            np_n(Jazyk, Case::Genitive, Number::Singular, Cap::None),
            Part::Punct(","),
            Part::Adj {
                lemma: Proczitanyj,
                style: AdjStyle::Long,
                case: Case::Nominative,
                number: Number::Plural,
                gender: Gender::Neuter,
                animacy: Animacy::Inanimate,
                cap: Cap::None,
            },
            np_pn(Iz, Kodeks, Case::Ablative, Number::Singular, Cap::None),
            Part::Punct("."),
        ],
    ),
    entry(
        "home.app_bible_desc",
        &[
            np_an(
                &[am(Paralelnyj), am(Rusinskij)],
                Pjerjevod,
                Case::Nominative,
                Number::Plural,
                Cap::None,
            ),
            Part::Punct(","),
            np_n(Zakon, Case::Nominative, Number::Plural, Cap::None),
            Part::Token(Token::Zipf),
            Part::Punct("/"),
            Part::Token(Token::Heaps),
            wd(I, Cap::None),
            np_n(Poisk, Case::Nominative, Number::Singular, Cap::None),
            Part::Token(Token::Kwic),
            Part::Punct("."),
        ],
    ),
    entry(
        "home.app_cmp_desc",
        &[
            np_an(
                &[am(Praindoeuropskij)],
                Korjenj,
                Case::Nominative,
                Number::Plural,
                Cap::None,
            ),
            Part::Punct(","),
            np_n(Karta, Case::Nominative, Number::Singular, Cap::None),
            Part::Token(Token::Mds),
            Part::Punct(","),
            np_n(Isoglossa, Case::Nominative, Number::Plural, Cap::None),
            wd(I, Cap::None),
            np_n(
                Koleksifikacija,
                Case::Nominative,
                Number::Singular,
                Cap::None,
            ),
            Part::Punct("."),
        ],
    ),
    entry(
        "home.app_col_desc",
        &[
            np_n(Entropija, Case::Nominative, Number::Singular, Cap::None),
            np_n(Paradigma, Case::Genitive, Number::Singular, Cap::None),
            Part::Token(Token::Pcfp),
            Part::Punct(","),
            np_n(Tocznostj, Case::Nominative, Number::Singular, Cap::None),
            wd(I, Cap::None),
            np_n(Hasz, Case::Nominative, Number::Plural, Cap::None),
            Part::Token(Token::Sha256),
            Part::Punct("."),
        ],
    ),
    entry(
        "err.load_prefix",
        &[
            np_n(Oszibka, Case::Nominative, Number::Singular, Cap::First),
            np_n(Zagruzjenije, Case::Genitive, Number::Singular, Cap::None),
            Part::Punct(":"),
        ],
    ),
    entry(
        "err.to_main",
        &[
            wd(Na, Cap::First),
            Part::Adj {
                lemma: Glavnyj,
                style: AdjStyle::Long,
                case: Case::Accusative,
                number: Number::Singular,
                gender: Gender::Feminine,
                animacy: Animacy::Inanimate,
                cap: Cap::None,
            },
        ],
    ),
    // =========================================================================
    // Katalog `ui_qru.json` (czasti riczi, sloji, razrjady, uvjerjennostj, jazyki)
    // =========================================================================
    entry(
        "ui.pos.noun",
        &[adj_nom(Suszczestvitjelnyj, Gender::Neuter, Cap::None)],
    ),
    entry(
        "ui.pos.verb",
        &[np_n(Glagol, Case::Nominative, Number::Singular, Cap::None)],
    ),
    entry(
        "ui.pos.adj",
        &[adj_nom(Prilagatjelnyj, Gender::Neuter, Cap::None)],
    ),
    entry(
        "ui.pos.adv",
        &[np_n(
            Nariczije,
            Case::Nominative,
            Number::Singular,
            Cap::None,
        )],
    ),
    entry(
        "ui.pos.pron",
        &[np_n(
            Mistoimjenjje,
            Case::Nominative,
            Number::Singular,
            Cap::None,
        )],
    ),
    entry(
        "ui.pos.prep",
        &[np_n(
            Prjedlog,
            Case::Nominative,
            Number::Singular,
            Cap::None,
        )],
    ),
    entry(
        "ui.pos.conj",
        &[np_n(Sojuz, Case::Nominative, Number::Singular, Cap::None)],
    ),
    entry(
        "ui.pos.num",
        &[adj_nom(Czislitjelnyj, Gender::Neuter, Cap::None)],
    ),
    entry(
        "ui.pos.particle",
        &[np_n(
            Czastica,
            Case::Nominative,
            Number::Singular,
            Cap::None,
        )],
    ),
    entry(
        "ui.pos.intj",
        &[np_n(
            Mjezzdomjet,
            Case::Nominative,
            Number::Singular,
            Cap::None,
        )],
    ),
    entry(
        "ui.pos.det",
        &[np_n(
            Opridilitjelj,
            Case::Nominative,
            Number::Singular,
            Cap::None,
        )],
    ),
    entry(
        "ui.pos.name",
        &[np_an(
            &[am(Sobstvjen)],
            Imja,
            Case::Nominative,
            Number::Singular,
            Cap::None,
        )],
    ),
    entry(
        "ui.pos.affix",
        &[np_n(Afiks, Case::Nominative, Number::Singular, Cap::None)],
    ),
    entry(
        "ui.pos.phrase",
        &[np_n(
            Vyrazzenije,
            Case::Nominative,
            Number::Singular,
            Cap::None,
        )],
    ),
    entry(
        "ui.pos.other",
        &[np_n(Slovo, Case::Nominative, Number::Singular, Cap::None)],
    ),
    entry(
        "ui.layer.Layer1ProtoSlavic",
        &[
            np_n(Sloj, Case::Nominative, Number::Singular, Cap::First),
            Part::Punct("1"),
            Part::Punct("·"),
            np_an(
                &[am(Praslovinskij)],
                Zakon,
                Case::Nominative,
                Number::Singular,
                Cap::First,
            ),
        ],
    ),
    entry(
        "ui.layer.Layer1OcsDoublet",
        &[
            np_n(Sloj, Case::Nominative, Number::Singular, Cap::First),
            Part::Punct("1a"),
            Part::Punct("·"),
            np_an(
                &[am(Knizzen)],
                Dvojnik,
                Case::Nominative,
                Number::Singular,
                Cap::First,
            ),
        ],
    ),
    entry(
        "ui.layer.Layer2DerivationReplay",
        &[
            np_n(Sloj, Case::Nominative, Number::Singular, Cap::First),
            Part::Punct("2"),
            Part::Punct("·"),
            np_n(
                Slovoobrazovanije,
                Case::Nominative,
                Number::Singular,
                Cap::First,
            ),
        ],
    ),
    entry(
        "ui.layer.Layer2MorphSegmentation",
        &[
            np_n(Sloj, Case::Nominative, Number::Singular, Cap::First),
            Part::Punct("2"),
            Part::Punct("·"),
            np_an(
                &[am(Morfemnyj)],
                Razbor,
                Case::Nominative,
                Number::Singular,
                Cap::First,
            ),
        ],
    ),
    entry(
        "ui.layer.Layer3LearnedLoan",
        &[
            np_n(Sloj, Case::Nominative, Number::Singular, Cap::First),
            Part::Punct("3"),
            Part::Punct("·"),
            np_an(
                &[am(Knizzen)],
                Zajmanije,
                Case::Nominative,
                Number::Singular,
                Cap::First,
            ),
        ],
    ),
    entry(
        "ui.layer.Layer4ModernIpaLoan",
        &[
            np_n(Sloj, Case::Nominative, Number::Singular, Cap::First),
            Part::Punct("4"),
            Part::Punct("·"),
            np_an(
                &[am(Fonetiknyj)],
                Zajmanije,
                Case::Nominative,
                Number::Singular,
                Cap::First,
            ),
        ],
    ),
    entry(
        "ui.layer.Layer4ModernSpellingLoan",
        &[
            np_n(Sloj, Case::Nominative, Number::Singular, Cap::First),
            Part::Punct("4"),
            Part::Punct("·"),
            np_an(
                &[am(Ortografinyj)],
                Zajmanije,
                Case::Nominative,
                Number::Singular,
                Cap::First,
            ),
        ],
    ),
    entry(
        "ui.layer.Layer5FallbackAligned",
        &[
            np_n(Sloj, Case::Nominative, Number::Singular, Cap::First),
            Part::Punct("5"),
            Part::Punct("·"),
            np_an(
                &[am(Zapasnyj)],
                Vyravnjenije,
                Case::Nominative,
                Number::Singular,
                Cap::First,
            ),
        ],
    ),
    entry(
        "ui.layer.Layer5FallbackOrtho",
        &[
            np_n(Sloj, Case::Nominative, Number::Singular, Cap::First),
            Part::Punct("5"),
            Part::Punct("·"),
            np_an(
                &[am(Zapasnyj)],
                Ortografija,
                Case::Nominative,
                Number::Singular,
                Cap::First,
            ),
        ],
    ),
    entry(
        "ui.tier.Primary",
        &[adj_nom(Ord1, Gender::Masculine, Cap::First)],
    ),
    entry(
        "ui.tier.Secondary",
        &[adj_nom(Ord2, Gender::Masculine, Cap::First)],
    ),
    entry(
        "ui.tier.Classical",
        &[adj_nom(Klasiknyj, Gender::Masculine, Cap::First)],
    ),
    entry(
        "ui.tier.Modern",
        &[adj_nom(Svrimjen, Gender::Masculine, Cap::First)],
    ),
    entry(
        "ui.conf.ExactSoundLaw",
        &[np_an(
            &[am(Toczen), am(Zvukovyj)],
            Zakon,
            Case::Nominative,
            Number::Singular,
            Cap::First,
        )],
    ),
    entry(
        "ui.conf.DoubletRule",
        &[
            np_n(Pravilo, Case::Nominative, Number::Singular, Cap::First),
            np_an(
                &[am(Knizzen)],
                Dvojnik,
                Case::Genitive,
                Number::Singular,
                Cap::None,
            ),
        ],
    ),
    entry(
        "ui.conf.DerivationRule",
        &[
            np_n(Pravilo, Case::Nominative, Number::Singular, Cap::First),
            np_n(
                Slovoobrazovanije,
                Case::Genitive,
                Number::Singular,
                Cap::None,
            ),
        ],
    ),
    entry(
        "ui.conf.EtymonLoan",
        &[
            np_n(Zajmanije, Case::Nominative, Number::Singular, Cap::First),
            np_pn(Ot, Etimon, Case::Ablative, Number::Singular, Cap::None),
        ],
    ),
    entry(
        "ui.conf.IpaLoan",
        &[np_an(
            &[am(Fonetiknyj)],
            Adaptacija,
            Case::Nominative,
            Number::Singular,
            Cap::First,
        )],
    ),
    entry(
        "ui.conf.SpellingLoan",
        &[np_an(
            &[am(Ortografinyj)],
            Adaptacija,
            Case::Nominative,
            Number::Singular,
            Cap::First,
        )],
    ),
    entry(
        "ui.conf.CognateAligned",
        &[
            np_n(Vyravnjenije, Case::Nominative, Number::Singular, Cap::First),
            np_pan(
                Po,
                &[am(Rodstvjennyj)],
                Slovo,
                Case::Locative,
                Number::Plural,
                Cap::None,
            ),
        ],
    ),
    entry(
        "ui.conf.UnreconstructedFallback",
        &[np_an(
            &[am(Zapasnyj)],
            Ortografija,
            Case::Nominative,
            Number::Singular,
            Cap::First,
        )],
    ),
    entry(
        "ui.lang.qru",
        &[adj_nom(Rusinskij, Gender::Masculine, Cap::First)],
    ),
    entry(
        "ui.lang.ru",
        &[adj_nom(Russkij, Gender::Masculine, Cap::First)],
    ),
    entry(
        "ui.lang.uk",
        &[adj_nom(Ukrajinskij, Gender::Masculine, Cap::First)],
    ),
    entry(
        "ui.lang.be",
        &[adj_nom(Bilorusskij, Gender::Masculine, Cap::First)],
    ),
    entry(
        "ui.lang.pl",
        &[adj_nom(Polskij, Gender::Masculine, Cap::First)],
    ),
    entry(
        "ui.lang.en",
        &[adj_nom(Angliskij, Gender::Masculine, Cap::First)],
    ),
    entry(
        "ui.lang.cu",
        &[adj_nom(
            Starocjerkovjeslovinskij,
            Gender::Masculine,
            Cap::First,
        )],
    ),
    entry(
        "ui.lang.orv",
        &[adj_nom(Starorusskij, Gender::Masculine, Cap::First)],
    ),
    entry(
        "ui.lang.cs",
        &[adj_nom(Czehskij, Gender::Masculine, Cap::First)],
    ),
    entry(
        "ui.lang.sh",
        &[adj_nom(Sjerbohorvatskij, Gender::Masculine, Cap::First)],
    ),
    entry(
        "ui.lang.bg",
        &[adj_nom(Bolgarskij, Gender::Masculine, Cap::First)],
    ),
    entry(
        "ui.lang.la",
        &[adj_nom(Latinskij, Gender::Masculine, Cap::First)],
    ),
    entry(
        "ui.lang.grc",
        &[adj_nom(Starogrekskij, Gender::Masculine, Cap::First)],
    ),
    entry(
        "ui.lang.sa",
        &[np_n(
            Samskrit,
            Case::Nominative,
            Number::Singular,
            Cap::First,
        )],
    ),
    entry(
        "ui.lang.sla-pro",
        &[adj_nom(Praslovinskij, Gender::Masculine, Cap::First)],
    ),
    entry(
        "ui.lang.ine-bsl-pro",
        &[adj_nom(Prabaltikoslovinskij, Gender::Masculine, Cap::First)],
    ),
    entry(
        "ui.lang.ine-pro",
        &[adj_nom(Praindoeuropskij, Gender::Masculine, Cap::First)],
    ),
];

/// Vyvodit mapu vsjeh strok intjerfjejsogo (kljucz → rusinskaja stroka).
pub fn generate_strings() -> BTreeMap<String, String> {
    let mut map = BTreeMap::new();
    for item in STRINGS {
        let rendered = render_phrase(item.parts);
        let prev = map.insert(item.key.to_owned(), rendered);
        assert!(prev.is_none(), "povtorjajuszczijsja kljucz: {}", item.key);
    }
    map
}

/// Vyvodit gotovyj `JSON` dlja `site/ui/strings.json`.
pub fn render_strings_json() -> String {
    let strings = generate_strings();
    serde_json::to_string_pretty(&strings).expect("serializacija strings.json") + "\n"
}

/// Strojit katalog `ui_qru.json` iz toj zze tablicy strok `STRINGS`.
pub fn build_ui_qru_catalog() -> UiQruCatalog {
    let all = generate_strings();
    let get = |k: &str| {
        all.get(k)
            .cloned()
            .unwrap_or_else(|| panic!("otsutstvujet kljucz `{k}`"))
    };

    let mut pos = BTreeMap::new();
    for (code, key) in [
        ("noun", "ui.pos.noun"),
        ("verb", "ui.pos.verb"),
        ("adj", "ui.pos.adj"),
        ("adjective", "ui.pos.adj"),
        ("adv", "ui.pos.adv"),
        ("adverb", "ui.pos.adv"),
        ("pron", "ui.pos.pron"),
        ("prep", "ui.pos.prep"),
        ("conj", "ui.pos.conj"),
        ("num", "ui.pos.num"),
        ("particle", "ui.pos.particle"),
        ("intj", "ui.pos.intj"),
        ("det", "ui.pos.det"),
        ("name", "ui.pos.name"),
        ("affix", "ui.pos.affix"),
        ("phrase", "ui.pos.phrase"),
        ("other", "ui.pos.other"),
    ] {
        pos.insert(code.to_owned(), get(key));
    }

    let mut layers = BTreeMap::new();
    let mut layer_short = BTreeMap::new();
    for (name, short, key) in [
        ("Layer1ProtoSlavic", "S1", "ui.layer.Layer1ProtoSlavic"),
        ("Layer1OcsDoublet", "S1a", "ui.layer.Layer1OcsDoublet"),
        (
            "Layer2DerivationReplay",
            "S2",
            "ui.layer.Layer2DerivationReplay",
        ),
        (
            "Layer2MorphSegmentation",
            "S2m",
            "ui.layer.Layer2MorphSegmentation",
        ),
        ("Layer3LearnedLoan", "S3", "ui.layer.Layer3LearnedLoan"),
        ("Layer4ModernIpaLoan", "S4f", "ui.layer.Layer4ModernIpaLoan"),
        (
            "Layer4ModernSpellingLoan",
            "S4o",
            "ui.layer.Layer4ModernSpellingLoan",
        ),
        (
            "Layer5FallbackAligned",
            "S5v",
            "ui.layer.Layer5FallbackAligned",
        ),
        ("Layer5FallbackOrtho", "S5o", "ui.layer.Layer5FallbackOrtho"),
    ] {
        let label = get(key);
        layers.insert(name.to_owned(), label.clone());
        layer_short.insert(name.to_owned(), short.to_owned());
        layer_short.insert(short.to_owned(), label);
    }

    let tiers = vec![
        get("ui.tier.Primary"),
        get("ui.tier.Secondary"),
        get("ui.tier.Classical"),
        get("ui.tier.Modern"),
    ];

    let confidence = vec![
        get("ui.conf.ExactSoundLaw"),
        get("ui.conf.DoubletRule"),
        get("ui.conf.DerivationRule"),
        get("ui.conf.EtymonLoan"),
        get("ui.conf.IpaLoan"),
        get("ui.conf.SpellingLoan"),
        get("ui.conf.CognateAligned"),
        get("ui.conf.UnreconstructedFallback"),
    ];

    let cases: BTreeMap<String, String> = [
        ("Nominative", "gram.case.Nominative"),
        ("Vocative", "gram.case.Vocative"),
        ("Accusative", "gram.case.Accusative"),
        ("Genitive", "gram.case.Genitive"),
        ("Ablative", "gram.case.Ablative"),
        ("Dative", "gram.case.Dative"),
        ("Instrumental", "gram.case.Instrumental"),
        ("Locative", "gram.case.Locative"),
    ]
    .into_iter()
    .map(|(k, v)| (k.to_owned(), get(v)))
    .collect();

    let numbers: BTreeMap<String, String> = [
        ("Singular", "gram.number.Singular"),
        ("Dual", "gram.number.Dual"),
        ("Plural", "gram.number.Plural"),
    ]
    .into_iter()
    .map(|(k, v)| (k.to_owned(), get(v)))
    .collect();

    let genders: BTreeMap<String, String> = [
        ("Masculine", "gram.gender.Masculine"),
        ("Feminine", "gram.gender.Feminine"),
        ("Neuter", "gram.gender.Neuter"),
    ]
    .into_iter()
    .map(|(k, v)| (k.to_owned(), get(v)))
    .collect();

    let languages: BTreeMap<String, String> = [
        "qru",
        "ru",
        "uk",
        "be",
        "pl",
        "en",
        "cu",
        "orv",
        "cs",
        "sh",
        "bg",
        "la",
        "grc",
        "sa",
        "sla-pro",
        "ine-bsl-pro",
        "ine-pro",
    ]
    .into_iter()
    .map(|code| (code.to_owned(), get(&format!("ui.lang.{code}"))))
    .collect();

    UiQruCatalog {
        lang: get("ui.lang.qru"),
        lang_code: "qru",
        pos,
        layers,
        layer_short,
        tiers,
        confidence,
        cases,
        numbers,
        genders,
        languages,
    }
}
