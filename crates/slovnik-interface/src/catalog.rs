//! Polnyj katalog strok intjerfjejsogo, marszrutov i kataloga `ui_qru.json`.
//!
//! Kazzdaja stroka jest zadana kak posljedovatjeljnostj grammaticzeskih czastjev
//! [`Part`]. Ni odina rusinskaja forma nje jest napisana ot ruki.

use std::collections::BTreeMap;

use ruthenian_core::{Animacy, Case, Gender, Number, Person};
use serde::Serialize;

use crate::lemmas::LemmaId::{self, *};
use crate::phrase::{
    AbbrevSpec, AdjMod, AdjStyle as AS,
    Cap::{self, All as Ca, First as Cf, None as Cn},
    Det, Head, Np, NumSpec,
    Part::{self, Citation as Cit, Glue, Placeholder as Ph, Punct as P},
    PronKind, Token as T, VerbForm, render_phrase,
};
use Animacy::{Animate, Inanimate};
use Case::*;
use Gender::*;
use Number::*;
use Person::{First as P1, Second as P2, Third as P3};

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
    /// Czasti rjeczi po kodu.
    pub pos: BTreeMap<String, String>,
    /// Polnyje nazvanija slojev po kodu.
    pub layers: BTreeMap<String, String>,
    /// Kratkije i polnyje mjetki slojev.
    pub layer_short: BTreeMap<String, String>,
    /// Rozrjady istocznikov po porjadoku.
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
        style: AS::Long,
    }
}

/// Kratkaja zapisj otdjeljnogo polnogo prilagatjeljnogo v imjenitjeljnom padjezzi jed. cz.
const fn adj_nom(lemma: LemmaId, gender: Gender, cap: Cap) -> Part {
    Part::Adj {
        lemma,
        style: AS::Long,
        case: Case::Nominative,
        number: Number::Singular,
        gender,
        animacy: Animacy::Inanimate,
        cap,
    }
}

/// Kratkaja zapisj otdjeljnogo kratkogo prilagatjeljnogo v imjenitjeljnom padjezzi.
const fn adj_short(lemma: LemmaId, gender: Gender, number: Number, cap: Cap) -> Part {
    Part::Adj {
        lemma,
        style: AS::Short,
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

/// Kratkaja zapisj njeizmjenjajemogo slovogo.
const fn wd(lemma: LemmaId, cap: Cap) -> Part {
    Part::Word { lemma, cap }
}

/// Kratkaja zapisj tjehniczeskogo znakogo.
const fn tk(t: T) -> Part {
    Part::Token(t)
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

/// Objavljajet tablicu [`STRINGS`] iz par `kljucz => [czasti]`.
macro_rules! strings {
    ( $( $key:literal => [ $( $part:expr ),* $(,)? ]; )* ) => {
        /// Polnaja tablica vsjeh strok intjerfjejsogo dlja `site/ui/strings.json`.
        pub const STRINGS: &[StringSpec] = &[
            $( StringSpec { key: $key, parts: &[$($part),*] }, )*
        ];
    };
}

strings! {
    "route.glavnaja" => [adj_nom(Glavnyj, Feminine, Cf)];
    "route.slovo" => [np_n(Slovo, Nominative, Singular, Cn)];
    "route.sub.statjja" => [np_n(Statjja, Nominative, Singular, Cn)];
    "route.sub.paradigma" => [np_n(Paradigma, Nominative, Singular, Cn)];
    "route.sub.zakon" => [np_n(Zakon, Nominative, Singular, Cn)];
    "route.ns.special" => [adj_nom(Osobnyj, Neuter, Cf)];
    "route.ns.appendix" => [np_n(Prilozzenije, Nominative, Singular, Cf)];
    "route.special.poisk" => [np_n(Poisk, Nominative, Singular, Cf)];
    "route.special.random" => [adj_nom(Sluczajen, Feminine, Cf)];
    "route.special.sklonjenije" => [np_n(Sklonjenije, Nominative, Singular, Cf)];
    "route.special.fonologija" => [np_n(Fonologija, Nominative, Singular, Cf)];
    "route.special.sintaksis" => [np_n(Sintaksis, Nominative, Singular, Cf)];
    "route.special.kornjeslov" => [np_n(Kornjeslov, Nominative, Singular, Cf)];
    "route.appendix.grammatika" => [np_n(Grammatika, Nominative, Singular, Cf)];
    "route.appendix.tipologija" => [np_n(Tipologija, Nominative, Singular, Cf)];
    "route.appendix.biblija" => [np_n(Biblija, Nominative, Singular, Cf)];
    "route.appendix.sravnjenije" => [np_n(Sravnjenije, Nominative, Singular, Cf)];
    "route.appendix.kolofon" => [np_n(Kolofon, Nominative, Singular, Cf)];
    "route.special.korjenj" => [np_n(Korjenj, Nominative, Singular, Cf)];
    "route.title.korjenj" => [adj_nom(Osobnyj, Neuter, Cf), Glue, P(":"), Glue, np_n(Korjenj, Nominative, Singular, Cf)];
    "route.title.poisk" => [adj_nom(Osobnyj, Neuter, Cf), Glue, P(":"), Glue, np_n(Poisk, Nominative, Singular, Cf)];
    "route.title.sklonjenije" => [adj_nom(Osobnyj, Neuter, Cf), Glue, P(":"), Glue, np_n(Sklonjenije, Nominative, Singular, Cf)];
    "route.title.fonologija" => [adj_nom(Osobnyj, Neuter, Cf), Glue, P(":"), Glue, np_n(Fonologija, Nominative, Singular, Cf)];
    "route.title.sintaksis" => [adj_nom(Osobnyj, Neuter, Cf), Glue, P(":"), Glue, np_n(Sintaksis, Nominative, Singular, Cf)];
    "route.title.kornjeslov" => [adj_nom(Osobnyj, Neuter, Cf), Glue, P(":"), Glue, np_n(Kornjeslov, Nominative, Singular, Cf)];
    "route.title.grammatika" => [np_n(Prilozzenije, Nominative, Singular, Cf), Glue, P(":"), Glue, np_n(Grammatika, Nominative, Singular, Cf)];
    "route.title.tipologija" => [np_n(Prilozzenije, Nominative, Singular, Cf), Glue, P(":"), Glue, np_n(Tipologija, Nominative, Singular, Cf)];
    "route.title.biblija" => [np_n(Prilozzenije, Nominative, Singular, Cf), Glue, P(":"), Glue, np_n(Biblija, Nominative, Singular, Cf)];
    "route.title.sravnjenije" => [np_n(Prilozzenije, Nominative, Singular, Cf), Glue, P(":"), Glue, np_n(Sravnjenije, Nominative, Singular, Cf)];
    "route.title.kolofon" => [np_n(Prilozzenije, Nominative, Singular, Cf), Glue, P(":"), Glue, np_n(Kolofon, Nominative, Singular, Cf)];
    "common.word" => [np_n(Slovo, Nominative, Singular, Cf)];
    "common.word_lower" => [np_n(Slovo, Nominative, Singular, Cn)];
    "common.layer" => [np_n(Sloj, Nominative, Singular, Cf)];
    "common.yes" => [wd(Da, Cf)];
    "common.no" => [wd(Nit, Cf)];
    "common.pos" => [np_n(Czastj, Nominative, Singular, Cf), np_n(Riczj, Genitive, Singular, Cn)];
    "common.meaning" => [np_n(Znaczenije, Nominative, Singular, Cf)];
    "example.golova" => [Cit(Golova)];
    "example.svjetcza" => [Cit(Svjetcza)];
    "example.drug" => [Cit(Drug)];
    "example.noczj" => [Cit(Noczj)];
    "example.ljes" => [Cit(Lis)];
    "example.nacija" => [Cit(Nacija)];
    "site.brand" => [np_n(Slovnik, Nominative, Singular, Ca)];
    "site.title" => [np_n(Slovnik, Nominative, Singular, Ca), P("—"), np_an(&[am(Svobodnyj), am(Rusinskij)], Slovarj, Nominative, Singular, Cf)];
    "site.title_page" => [Ph("page"), P("—"), np_n(Slovnik, Nominative, Singular, Ca)];
    "site.description" => [np_n(Slovnik, Nominative, Singular, Cf), P(":"), np_an(&[am(Svobodnyj), am(Rusinskij)], Slovarj, Nominative, Singular, Cn), np_num(NumSpec::Words(5), Sloj, Genitive, Cn), P(","), tk(T::PrefixViki), Glue, np_n(Statjja, Nominative, Plural, Cn), P(","), np_an(&[am(Zziv)], Slovoizminjenije, Nominative, Singular, Cn), tk(T::Vasm), wd(I, Cn), np_n(Prilozzenije, Nominative, Plural, Cn), np_pn(Po, Grammatika, Dative, Singular, Cn), P(".")];
    "nav.aria" => [np_n(Rozdil, Nominative, Plural, Cf), np_n(Stranica, Genitive, Plural, Cn)];
    "nav.home" => [P("☦"), np_n(Naczalo, Nominative, Singular, Cf)];
    "nav.rusinskij" => [adj_nom(Rusinskij, Masculine, Cf)];
    "nav.linguistics" => [np_n(Jazykoznanije, Nominative, Singular, Cf)];
    "rail.aria" => [np_n(Navigacija, Nominative, Singular, Cf), np_n(Slovnik, Genitive, Singular, Cf)];
    "rail.logo_sub_gold" => [adj_nom(Rusinskij, Masculine, Cn)];
    "rail.logo_sub_silver" => [np_n(Slovarj, Nominative, Singular, Cn)];
    "rail.heading.nav" => [np_n(Navigacija, Nominative, Singular, Cf)];
    "rail.main_page" => [np_an(&[am(Glavnyj)], Stranica, Nominative, Singular, Cf)];
    "rail.search_dict" => [np_n(Poisk, Nominative, Singular, Cf), np_pn(Po, Slovarj, Dative, Singular, Cn)];
    "rail.random_article" => [np_an(&[am(Sluczajen)], Statjja, Nominative, Singular, Cf)];
    "rail.wotd" => [np_n(Slovo, Nominative, Singular, Cf), np_n(Djenj, Genitive, Singular, Cn)];
    "rail.heading.tools" => [np_n(Orudjje, Nominative, Plural, Cf)];
    "rail.inflection_analysis" => [np_n(Sklonjenije, Nominative, Singular, Cf), wd(I, Cn), np_n(Rozbor, Nominative, Singular, Cn)];
    "rail.phonology_script" => [np_n(Fonologija, Nominative, Singular, Cf), wd(I, Cn), np_n(Pismo, Nominative, Singular, Cn)];
    "rail.syntax" => [np_n(Sintaksis, Nominative, Singular, Cf)];
    "rail.kornjeslov" => [np_n(Kornjeslov, Nominative, Singular, Cf)];
    "rail.heading.appendices" => [np_n(Prilozzenije, Nominative, Plural, Cf)];
    "rail.grammar" => [np_n(Grammatika, Nominative, Singular, Cf)];
    "rail.typology" => [np_n(Tipologija, Nominative, Singular, Cf)];
    "rail.bible_corpus" => [np_n(Biblija, Nominative, Singular, Cf), wd(I, Cn), np_n(Korpus, Nominative, Singular, Cn)];
    "rail.roots_dialects" => [np_n(Korjenj, Nominative, Plural, Cf), wd(I, Cn), np_n(Dialekt, Nominative, Plural, Cn)];
    "rail.colophon_metrics" => [np_n(Kolofon, Nominative, Singular, Cf), wd(I, Cn), np_n(Metrika, Nominative, Plural, Cn)];
    "rail.heading.featured" => [adj_nom(Izbratyj, Neuter, Cf)];
    "rail.loading" => [np_n(Zagruzjenije, Nominative, Singular, Cf), P("…")];
    "rail.wasm_loading" => [tk(T::Vasm), P(":"), np_n(Zagruzjenije, Nominative, Singular, Cn), P("…")];
    "rail.wasm_ready" => [tk(T::Vasm), P(":"), adj_short(Gotov, Masculine, Singular, Cn), P("("), Ph("n"), ab_n(Operacija, 2, Cn), P(")")];
    "rail.wasm_error" => [tk(T::Vasm), P(":"), np_n(Oszibka, Nominative, Singular, Cn)];
    "rail.bg_on" => [np_n(Polotno, Nominative, Singular, Cf), P(":"), ab_v(Vkljuczitj, 3, Cn)];
    "rail.bg_off" => [np_n(Polotno, Nominative, Singular, Cf), P(":"), ab_v(Vykljuczitj, 4, Cn)];
    "topbar.menu_aria" => [np_n(Mjenu, Nominative, Singular, Cf)];
    "topbar.menu_btn" => [P("≡"), np_n(Mjenu, Nominative, Singular, Cf)];
    "topbar.search_placeholder" => [np_n(Poisk, Nominative, Singular, Cf), np_pn(V, Slovnik, Locative, Singular, Cn), P("("), P("/"), P(")")];
    "topbar.search_aria" => [np_n(Poisk, Nominative, Singular, Cf), np_pan(Po, &[am(Rusinskij)], Slovo, Locative, Plural, Cn)];
    "topbar.find" => [vb(Naidti, VerbForm::Infinitive, Cf)];
    "main.boot" => [np_n(Zapusk, Nominative, Singular, Cf), np_n(Slovnik, Genitive, Singular, Cf), P("…")];
    "footer.summary" => [np_n(Slovnik, Nominative, Singular, Ca), P("·"), tk(T::Ascii), P("§2.1"), P("·"), np_num(NumSpec::Digits(8), Padjezz, Nominative, Cn), P("×"), np_num(NumSpec::Digits(3), Czislo, Nominative, Cn)];
    "footer.dict" => [np_n(Slovarj, Nominative, Singular, Cf)];
    "footer.stats_rail" => [Ph("entries"), np_n(Statjja, Genitive, Plural, Cn), P("·"), Ph("words"), np_n(Slovo, Genitive, Plural, Cn)];
    "footer.stats_footer" => [Ph("entries"), np_n(Statjja, Genitive, Plural, Cn)];
    "footer.runtime" => [P("100%"), adj_short(Autonomnyj, Neuter, Singular, Cn), P("·"), tk(T::Rust), P("→"), tk(T::Vasm)];
    "wasm.err_http" => [np_n(Oszibka, Nominative, Singular, Cf), np_n(Zagruzjenije, Genitive, Singular, Cn), tk(T::Vasm), P(":"), tk(T::Http), Ph("status"), P("("), Ph("url"), P(")")];
    "wasm.err_uninit" => [np_n(Modul, Nominative, Singular, Cf), tk(T::Vasm), wd(Nje, Cn), vb(Bytj, VerbForm::Copula(P3, Singular), Cn), adj_short(Gotov, Masculine, Singular, Cn)];
    "wasm.err_limit" => [np_an(&[am(Vhodnyj)], Tekst, Nominative, Singular, Cf), tk(T::Vasm), vb(Privyszatj, VerbForm::Present(P3, Singular), Cn), np_n(Pridil, Accusative, Singular, Cn), P("4"), tk(T::MiB)];
    "wasm.err_op_failed" => [np_n(Oszibka, Nominative, Singular, Cf), np_n(Operacija, Genitive, Singular, Cn), tk(T::Vasm), P("\""), Glue, Ph("op"), Glue, P("\"")];
    "data.err_http" => [np_n(Oszibka, Nominative, Singular, Cf), np_n(Zagruzjenije, Genitive, Singular, Cn), P(":"), tk(T::Http), Ph("status"), P("("), Ph("url"), P(")")];
    "data.other_lang" => [np_an(&[am(In)], Jazyk, Nominative, Singular, Cf)];
    "grammar.kind.fn" => [np_n(Funkcija, Nominative, Singular, Cn)];
    "grammar.kind.const" => [np_n(Konstanta, Nominative, Singular, Cn)];
    "grammar.kind.static" => [np_n(Konstanta, Nominative, Singular, Cn)];
    "grammar.kind.struct" => [np_n(Struktura, Nominative, Singular, Cn)];
    "grammar.kind.enum" => [np_n(Pjerjeczisljenije, Nominative, Singular, Cn)];
    "grammar.kind.variant" => [np_n(Znaczenije, Nominative, Singular, Cn)];
    "grammar.kind.field" => [np_n(Polje, Nominative, Singular, Cn)];
    "grammar.kind.rule" => [np_n(Pravilo, Nominative, Singular, Cn)];
    "grammar.kind.type" => [np_n(Tip, Nominative, Singular, Cn)];
    "grammar.kind.trait" => [np_n(Svojstvo, Nominative, Singular, Cn)];
    "grammar.kind.mod" => [np_n(Modul, Nominative, Singular, Cn)];
    "grammar.kind.macro" => [np_n(Makro, Nominative, Singular, Cn)];
    "grammar.kind.impl" => [np_n(Realisacija, Nominative, Singular, Cn)];
    "grammar.no_comment" => [np_pn(Bjez, Jasnjenije, Genitive, Singular, Cf), P(".")];
    "grammar.load_failed" => [np_n(Grammatika, Nominative, Singular, Cf), wd(Nje, Cn), vb(Bytj, VerbForm::Copula(P3, Singular), Cn), vb(Zagruzitj, VerbForm::PassivePred(Feminine, Singular), Cn), P(".")];
    "gram.pos.Noun" => [adj_nom(Suszczestvitjelnyj, Neuter, Cf)];
    "gram.pos.Verb" => [np_n(Glagol, Nominative, Singular, Cf)];
    "gram.pos.Adjective" => [adj_nom(Prilagatjelnyj, Neuter, Cf)];
    "gram.pos.Adverb" => [np_n(Nariczije, Nominative, Singular, Cf)];
    "gram.pos.Pronoun" => [np_n(Mistoimjenjje, Nominative, Singular, Cf)];
    "gram.pos.Preposition" => [np_n(Prjedlog, Nominative, Singular, Cf)];
    "gram.pos.Conjunction" => [np_n(Sojuz, Nominative, Singular, Cf)];
    "gram.pos.Numeral" => [adj_nom(Czislitjelnyj, Neuter, Cf)];
    "gram.pos.Particle" => [np_n(Czastica, Nominative, Singular, Cf)];
    "gram.case.Nominative" => [adj_nom(Imjenitjelnyj, Masculine, Cf)];
    "gram.case.Vocative" => [adj_nom(Zvatjelnyj, Masculine, Cf)];
    "gram.case.Accusative" => [adj_nom(Vinitjelnyj, Masculine, Cf)];
    "gram.case.Genitive" => [adj_nom(Roditjelnyj, Masculine, Cf)];
    "gram.case.Ablative" => [adj_nom(Otlozzen, Masculine, Cf)];
    "gram.case.Dative" => [adj_nom(Datjelnyj, Masculine, Cf)];
    "gram.case.Instrumental" => [adj_nom(Tvoritjelnyj, Masculine, Cf)];
    "gram.case.Locative" => [adj_nom(Mistnyj, Masculine, Cf)];
    "gram.number.Singular" => [adj_nom(Jedinstvjennyj, Neuter, Cf)];
    "gram.number.Dual" => [adj_nom(Dvojstvjennyj, Neuter, Cf)];
    "gram.number.Plural" => [adj_nom(Mnozzstvjennyj, Neuter, Cf)];
    "gram.gender.Masculine" => [adj_nom(Muzzskij, Masculine, Cf)];
    "gram.gender.Feminine" => [adj_nom(Zzenskij, Masculine, Cf)];
    "gram.gender.Neuter" => [adj_nom(Srjednyj, Masculine, Cf)];
    "gram.anim.Animate" => [adj_nom(Oduszenyj, Masculine, Cf)];
    "gram.anim.Inanimate" => [adj_nom(Njeoduszenyj, Masculine, Cf)];
    "gram.abbr.Nominative" => [ab_adj(Imjenitjelnyj, Masculine, 2, Cf)];
    "gram.abbr.Vocative" => [ab_adj(Zvatjelnyj, Masculine, 2, Cf)];
    "gram.abbr.Accusative" => [ab_adj(Vinitjelnyj, Masculine, 3, Cf)];
    "gram.abbr.Genitive" => [ab_adj(Roditjelnyj, Masculine, 3, Cf)];
    "gram.abbr.Ablative" => [ab_adj(Otlozzen, Masculine, 3, Cf)];
    "gram.abbr.Dative" => [ab_adj(Datjelnyj, Masculine, 3, Cf)];
    "gram.abbr.Instrumental" => [ab_adj(Tvoritjelnyj, Masculine, 2, Cf)];
    "gram.abbr.Locative" => [ab_adj(Mistnyj, Masculine, 4, Cf)];
    "gram.abbr.Singular" => [ab_adj(Jedinstvjennyj, Neuter, 3, Cf)];
    "gram.abbr.Dual" => [ab_adj(Dvojstvjennyj, Neuter, 2, Cf)];
    "gram.abbr.Plural" => [ab_adj(Mnozzstvjennyj, Neuter, 2, Cf)];
    "gram.abbr.Masculine" => [ab_adj(Muzzskij, Masculine, 1, Cf)];
    "gram.abbr.Feminine" => [ab_adj(Zzenskij, Masculine, 2, Cf)];
    "gram.abbr.Neuter" => [ab_adj(Srjednyj, Masculine, 2, Cf)];
    "gram.abbr.Animate" => [ab_adj(Oduszenyj, Masculine, 2, Cf)];
    "gram.abbr.Inanimate" => [ab_adj(Njeoduszenyj, Masculine, 5, Cf)];
    "gram.abbr.Definite" => [ab_adj(Opridiljenyj, Masculine, 3, Cf)];
    "gram.abbr.Indefinite" => [ab_adj(Njeopridiljenyj, Masculine, 6, Cf)];
    "gram.person.First" => [Part::Abbrev { spec: AbbrevSpec::OrdinalNeuter(1), cap: Cn }];
    "gram.person.Second" => [Part::Abbrev { spec: AbbrevSpec::OrdinalNeuter(2), cap: Cn }];
    "gram.person.Third" => [Part::Abbrev { spec: AbbrevSpec::OrdinalNeuter(3), cap: Cn }];
    "syntax.issue.host" => [np_n(Klitika, Nominative, Singular, Cf), vb(Trjebovatj, VerbForm::Present(P3, Singular), Cn), np_an(&[am(Udarnyj)], Slovo, Genitive, Singular, Cn), P(".")];
    "syntax.issue.clitic" => [np_an(&[am(Njeizvistnyj)], Klitika, Nominative, Singular, Cf), P(".")];
    "syntax.issue.position" => [np_n(Klitika, Nominative, Plural, Cf), adj_short(Dolzzen, Feminine, Plural, Cn), vb(Stojatj, VerbForm::Infinitive, Cn), wd(Vmisti, Cn), P(".")];
    "syntax.issue.order" => [np_n(Porjadok, Nominative, Singular, Cf), np_n(Klitika, Genitive, Plural, Cn), P(":"), wd(Li, Cn), P(","), wd(By, Cn), P(","), adj_nom(Datjelnyj, Masculine, Cn), P(","), adj_nom(Vinitjelnyj, Masculine, Cn), P(","), Part::Pron { kind: PronKind::CliticReflexive, case: Accusative, number: Singular, gender: Masculine, animacy: Inanimate, cap: Cn }, P(".")];
    "syntax.issue.government" => [np_n(Prjedlog, Nominative, Singular, Cf), vb(Trjebovatj, VerbForm::Present(P3, Singular), Cn), np_an(&[am(DrugAdj)], Padjezz, Genitive, Singular, Cn), P("("), P("§9.2"), P(")"), P(".")];
    "syntax.issue.verb" => [np_n(Glagol, Nominative, Singular, Cf), Part::Pron { kind: PronKind::CliticReflexive, case: Accusative, number: Singular, gender: Masculine, animacy: Inanimate, cap: Cn }, adj_short(Dolzzen, Masculine, Singular, Cn), vb(Soglasovatj, VerbForm::Infinitive, Cn), Part::Np(Np { prep: Some(S), case: Instrumental, number: Singular, numeral: None, det: None, adjs: &[], head: Head::SubstAdj { lemma: Podljezzaszczij, gender: Neuter, animacy: Inanimate }, cap: Cn }), np_pn(V, Lico, Locative, Singular, Cn), wd(I, Cn), np_n(Czislo, Locative, Singular, Cn), P(".")];
    "syntax.issue.dual" => [wd(Sdi, Cf), Part::Pron { kind: PronKind::CliticReflexive, case: Accusative, number: Singular, gender: Masculine, animacy: Inanimate, cap: Cn }, vb(Trjebovatj, VerbForm::Present(P3, Singular), Cn), np_an(&[am(Dvojstvjennyj)], Czislo, Nominative, Singular, Cn), P(".")];
    "syntax.issue.pronoun" => [np_n(Mistoimjenjje, Nominative, Singular, Cf), wd(Nje, Cn), vb(Bytj, VerbForm::Copula(P3, Singular), Cn), vb(Soglasovatj, VerbForm::PassivePred(Neuter, Singular), Cn), P(".")];
    "syntax.issue.numeral" => [np_sa(Czislitjelnyj, Neuter, Nominative, Singular, Cf), vb(Trjebovatj, VerbForm::Present(P3, Singular), Cn), np_an(&[am(DrugAdj)], Forma, Genitive, Singular, Cn), np_sa(Suszczestvitjelnyj, Neuter, Genitive, Singular, Cn), P(".")];
    "syntax.issue.negation" => [np_n(Pravilo, Nominative, Singular, Cf), np_n(Otricanije, Genitive, Singular, Cn), vb(Bytj, VerbForm::Copula(P3, Singular), Cn), vb(Naruszitj, VerbForm::PassivePred(Neuter, Singular), Cn), P(".")];
    "syntax.issue.definiteness" => [np_an(&[am(Ukazatjelnyj)], Slovo, Nominative, Singular, Cf), vb(Trjebovatj, VerbForm::Present(P3, Singular), Cn), np_an(&[am(Poln)], Forma, Genitive, Singular, Cn), np_sa(Prilagatjelnyj, Neuter, Genitive, Singular, Cn), P(".")];
    "syntax.issue.agreement" => [np_sa(Prilagatjelnyj, Neuter, Nominative, Singular, Cf), Part::Pron { kind: PronKind::CliticReflexive, case: Accusative, number: Singular, gender: Masculine, animacy: Inanimate, cap: Cn }, adj_short(Dolzzen, Neuter, Singular, Cn), vb(Soglasovatj, VerbForm::Infinitive, Cn), np_pn(V, Rod, Locative, Singular, Cn), P(","), np_n(Czislo, Locative, Singular, Cn), wd(I, Cn), np_n(Padjezz, Locative, Singular, Cn), P(".")];
    "syntax.issue.fallback" => [np_n(Naruszenije, Nominative, Singular, Cf), np_n(Sintaksis, Genitive, Singular, Cn), P(".")];
    "search.sub" => [np_an(&[am(Mgnovjen)], Poisk, Nominative, Singular, Cf), Part::Np(Np { prep: Some(Po), case: Dative, number: Plural, numeral: None, det: Some(Det::Every), adjs: &[am(Rusinskij), am(Glavnyj)], head: Head::Noun(Slovo), cap: Cn })];
    "search.placeholder" => [vb(Vvjesti, VerbForm::Imperative(P2, Plural), Cf), np_an(&[am(Rusinskij)], Slovo, Accusative, Singular, Cn), P("…")];
    "search.featured_heading" => [np_an(&[am(Izbratyj)], Statjja, Nominative, Plural, Cf), Part::Np(Np { prep: Some(Po), case: Dative, number: Plural, numeral: Some(NumSpec::Words(5)), det: None, adjs: &[], head: Head::Noun(Sloj), cap: Cn })];
    "search.col_def" => [np_n(Opridiljenije, Nominative, Singular, Cf)];
    "search.not_found" => [np_pn(Po, Zapros, Dative, Singular, Cf), Ph("q"), Part::Pron { kind: PronKind::NegWhat, case: Genitive, number: Singular, gender: Neuter, animacy: Inanimate, cap: Cn }, wd(Nje, Cn), vb(Bytj, VerbForm::Copula(P3, Singular), Cn), vb(Naidti, VerbForm::PassivePred(Neuter, Singular), Cn), P(".")];
    "search.open_live" => [vb(Otkrytj, VerbForm::Infinitive, Cf), np_an(&[am(Zziv)], Paradigma, Accusative, Singular, Cn)];
    "search.found_count" => [vb(Naidti, VerbForm::PassivePred(Neuter, Singular), Cf), P(":"), Ph("n")];
    "morph.sub" => [np_an(&[am(Zziv)], Sklonjenije, Nominative, Singular, Cf), P(","), np_n(Sprjazzenije, Nominative, Singular, Cn), wd(I, Cn), np_an(&[am(Vratnyj)], Rozbor, Nominative, Singular, Cn), np_n(Forma, Genitive, Plural, Cn), np_pn(Bjez, Slovnik, Genitive, Singular, Cn)];
    "morph.pron.personal" => [adj_nom(Licznyc, Neuter, Cf)];
    "morph.pron.clitic" => [np_n(Klitika, Nominative, Singular, Cf)];
    "morph.pron.reflexive" => [adj_nom(Sovratnyj, Neuter, Cf)];
    "morph.pron.this" => [Part::Pron { kind: PronKind::This, case: Nominative, number: Singular, gender: Masculine, animacy: Inanimate, cap: Cf }];
    "morph.pron.that" => [Part::Pron { kind: PronKind::That, case: Nominative, number: Singular, gender: Masculine, animacy: Inanimate, cap: Cf }];
    "morph.pron.moj" => [Part::Pron { kind: PronKind::ShortPossessive(P1, Singular, Masculine), case: Nominative, number: Singular, gender: Masculine, animacy: Inanimate, cap: Cf }];
    "morph.pron.tvoj" => [Part::Pron { kind: PronKind::ShortPossessive(P2, Singular, Masculine), case: Nominative, number: Singular, gender: Masculine, animacy: Inanimate, cap: Cf }];
    "morph.pron.svoj" => [Part::Pron { kind: PronKind::ShortReflexivePossessive, case: Nominative, number: Singular, gender: Masculine, animacy: Inanimate, cap: Cf }];
    "morph.pron.nasz" => [Part::Pron { kind: PronKind::ShortPossessive(P1, Plural, Masculine), case: Nominative, number: Singular, gender: Masculine, animacy: Inanimate, cap: Cf }];
    "morph.pron.vasz" => [Part::Pron { kind: PronKind::ShortPossessive(P2, Plural, Masculine), case: Nominative, number: Singular, gender: Masculine, animacy: Inanimate, cap: Cf }];
    "morph.pron.who" => [Part::Pron { kind: PronKind::Who, case: Nominative, number: Singular, gender: Masculine, animacy: Animate, cap: Cf }];
    "morph.pron.what" => [Part::Pron { kind: PronKind::What, case: Nominative, number: Singular, gender: Neuter, animacy: Inanimate, cap: Cf }];
    "morph.pron.whose" => [Part::Pron { kind: PronKind::Whose, case: Nominative, number: Singular, gender: Masculine, animacy: Inanimate, cap: Cf }];
    "morph.pron.which" => [Part::Pron { kind: PronKind::Which, case: Nominative, number: Singular, gender: Masculine, animacy: Inanimate, cap: Cf }];
    "morph.pron.what_kind" => [Part::Pron { kind: PronKind::WhatKind, case: Nominative, number: Singular, gender: Masculine, animacy: Inanimate, cap: Cf }];
    "morph.pron.relative" => [adj_nom(Otnositjelnyj, Neuter, Cf)];
    "morph.citation_aria" => [np_an(&[am(Citacijnyj)], Forma, Nominative, Singular, Cf)];
    "morph.style_long" => [np_an(&[am(Poln)], Forma, Nominative, Singular, Cf)];
    "morph.style_short" => [np_an(&[am(Kratok)], Forma, Nominative, Singular, Cf)];
    "morph.build" => [vb(Postrojitj, VerbForm::Infinitive, Cf)];
    "morph.err_build" => [np_n(Paradigma, Nominative, Singular, Cf), wd(Dlja, Cn), Ph("val"), wd(Nje, Cn), vb(Bytj, VerbForm::Copula(P3, Singular), Cn), vb(Postrojitj, VerbForm::PassivePred(Feminine, Singular), Cn), P(".")];
    "morph.hint_noun" => [adj_short(Nuzzen, Neuter, Singular, Cf), np_sa(Suszczestvitjelnyj, Neuter, Nominative, Singular, Cn), np_pan(V, &[am(Imjenitjelnyj)], Padjezz, Locative, Singular, Cn), P(".")];
    "morph.hint_adj" => [adj_short(Nuzzen, Feminine, Singular, Cf), np_an(&[am(Poln)], Forma, Nominative, Singular, Cn), wd(Na, Cn), tk(T::EndYj), wd(Ili, Cn), tk(T::EndIj), P(".")];
    "morph.hint_verb" => [adj_short(Nuzzen, Masculine, Singular, Cf), np_n(Infinitiv, Nominative, Singular, Cn), wd(Na, Cn), tk(T::EndTj), wd(Ili, Cn), tk(T::EndTi), P(".")];
    "morph.hint_numeral" => [adj_short(Nuzzen, Neuter, Singular, Cf), np_an(&[am(Cil)], Czislo, Nominative, Singular, Cn), P(".")];
    "morph.analyze_heading" => [np_an(&[am(Vratnyj)], Rozbor, Nominative, Singular, Cf), np_n(Forma, Genitive, Singular, Cn)];
    "morph.analyze_aria" => [np_n(Forma, Nominative, Singular, Cf), np_n(Slovo, Genitive, Singular, Cn)];
    "morph.analyze_btn" => [vb(Rozbratj, VerbForm::Infinitive, Cf)];
    "morph.analyze_empty" => [np_n(Rozbor, Genitive, Plural, Cf), wd(Nje, Cn), vb(Bytj, VerbForm::Copula(P3, Singular), Cn), vb(Naidti, VerbForm::PassivePred(Neuter, Singular), Cn), P(".")];
    "morph.analyze_unattested" => [np_pn(V, Slovarj, Locative, Singular, Cf), np_an(&[am(Tak)], Osnova, Genitive, Singular, Cn), wd(Nit, Cn), P(";"), vb(Pokazatj, VerbForm::PassivePred(Masculine, Plural), Cn), Part::Np(Np { prep: None, case: Nominative, number: Plural, numeral: None, det: Some(Det::Every), adjs: &[am(Vozmozzen)], head: Head::Noun(Rozbor), cap: Cn }), P(".")];
    "morph.derive_possible" => [np_an(&[am(Vozmozzen)], Slovo, Nominative, Singular, Cf), P(";"), np_pn(V, Slovarj, Locative, Singular, Cn), wd(Nit, Cn), P(".")];
    "morph.col_stem" => [np_n(Osnova, Nominative, Singular, Cf)];
    "morph.col_forms" => [np_n(Forma, Nominative, Plural, Cf)];
    "morph.analyze_err" => [np_n(Oszibka, Nominative, Singular, Cf), np_n(Rozbor, Genitive, Singular, Cn), np_n(Forma, Genitive, Singular, Cn), P(".")];
    "phon.sub" => [np_an(&[am(Praslovinskij), am(Zvukovyj)], Zakon, Nominative, Plural, Cf), P(","), np_an(&[am(Normnyj)], Ortografija, Nominative, Singular, Cn), tk(T::Ascii), wd(I, Cn), np_n(Slog, Nominative, Plural, Cn)];
    "phon.psl_heading" => [np_an(&[am(Praslovinskij)], Vyvod, Nominative, Singular, Cf), P("("), np_an(&[am(Zvukovyj)], Zakon, Nominative, Plural, Cn), P(")")];
    "phon.psl_aria" => [np_an(&[am(Praslovinskij)], Korjenj, Nominative, Singular, Cf)];
    "phon.derive_btn" => [vb(Vyvjesti, VerbForm::Infinitive, Cf)];
    "phon.doublet_lbl" => [np_an(&[am(Knizzen)], Dvojnik, Nominative, Singular, Cf), P("("), P("§2.6a"), P(")")];
    "phon.psl_err" => [np_n(Oszibka, Nominative, Singular, Cf), np_n(Vyvod, Genitive, Singular, Cn), np_n(Korjenj, Genitive, Singular, Cn), P(".")];
    "phon.ortho_heading" => [np_an(&[am(Normnyj)], Ortografija, Nominative, Singular, Cf), P("("), P("§2.1–§2.5"), P(")"), wd(I, Cn), np_n(Slog, Nominative, Plural, Cn)];
    "phon.ortho_aria" => [np_an(&[am(Rusinskij)], Tekst, Nominative, Singular, Cf)];
    "phon.check_btn" => [vb(Proviritj, VerbForm::Infinitive, Cf)];
    "phon.syllables_lbl" => [np_n(Slog, Nominative, Plural, Cf)];
    "phon.phonotactics_lbl" => [np_n(Fonotaktika, Nominative, Singular, Cf)];
    "phon.valid_short" => [adj_short(Virjen, Neuter, Singular, Cn)];
    "phon.invalid_short" => [np_n(Naruszenije, Nominative, Singular, Cn)];
    "phon.ortho_ok" => [P("✓"), np_an(&[am(Normnyj)], Napisanije, Nominative, Singular, Cf), P("§2"), tk(T::Ascii), vb(Bytj, VerbForm::Copula(P3, Singular), Cn), adj_short(Virjen, Neuter, Singular, Cn), P(".")];
    "phon.ortho_bad" => [P("✗"), np_n(Naruszenije, Nominative, Singular, Cf), np_n(Norma, Genitive, Singular, Cn), P("§2"), Glue, Ph("detail"), P(".")];
    "phon.ortho_bad_hush" => [P(" "), Glue, P("("), Part::Np(Np { prep: Some(Po), case: Locative, number: Plural, numeral: None, det: None, adjs: &[], head: Head::SubstAdj { lemma: Szipjaszczij, gender: Masculine, animacy: Inanimate }, cap: Cn }), wd(Nje, Cn), vb(Bytj, VerbForm::Copula(P3, Singular), Cn), tk(T::LetterJ), P(")")];
    "phon.ortho_bad_dbl" => [P(" "), Glue, P("("), np_an(&[am(Dvojen)], Apostrof, Nominative, Singular, Cn), P(")")];
    "syntax.sub" => [np_n(Provirjenije, Nominative, Singular, Cf), np_n(Soglasovanije, Genitive, Singular, Cn), wd(I, Cn), np_n(Upravljenije, Genitive, Singular, Cn), np_n(Padjezz, Instrumental, Plural, Cn), P("("), P("§9.2"), P(")")];
    "syntax.heading" => [np_n(Sintaksis, Nominative, Singular, Cf), wd(I, Cn), np_n(Soglasovanije, Nominative, Singular, Cn), P("("), P("§9.2"), P(")")];
    "syntax.input_aria" => [np_an(&[am(Rusinskij)], Prjedlozzenije, Nominative, Singular, Cf)];
    "syntax.misspelt" => [P("✗"), Ph("words"), P(":"), wd(Nje, Cn), np_an(&[am(Normnyj)], Napisanije, Nominative, Singular, Cn), P("§2"), P(";"), np_n(Provirjenije, Nominative, Singular, Cn), np_n(Sintaksis, Genitive, Singular, Cn), vb(Bytj, VerbForm::Copula(P3, Singular), Cn), adj_short(Njevozmozzenyj, Neuter, Singular, Cn), P(".")];
    "syntax.ok" => [P("✓"), np_n(Oszibka, Genitive, Plural, Cf), np_n(Soglasovanije, Genitive, Singular, Cn), wd(I, Cn), np_n(Upravljenije, Genitive, Singular, Cn), wd(Nje, Cn), vb(Bytj, VerbForm::Copula(P3, Singular), Cn), vb(Naidti, VerbForm::PassivePred(Neuter, Singular), Cn), P(".")];
    "syntax.err" => [np_n(Oszibka, Nominative, Singular, Cf), np_n(Provirjenije, Genitive, Singular, Cn), np_n(Prjedlozzenije, Genitive, Singular, Cn), P(".")];
    "route.special.jadro" => [np_n(Jadro, Nominative, Singular, Cf)];
    "route.title.jadro" => [adj_nom(Osobnyj, Neuter, Cf), Glue, P(":"), Glue, np_n(Jadro, Nominative, Singular, Cf)];
    "core.mark" => [np_n(Jadro, Nominative, Singular, Ca)];
    "core.title" => [np_n(Jadro, Nominative, Singular, Cf), np_n(Jazyk, Genitive, Singular, Cn)];
    "core.text" => [np_n(Tekst, Nominative, Singular, Cf), np_pn(Iz, Slovo, Ablative, Plural, Cn), np_n(Jadro, Genitive, Singular, Cn)];
    "root.kind.inherited" => [np_an(&[am(Nasljedovanyj)], Korjenj, Nominative, Singular, Cf)];
    "root.kind.borrowed" => [np_an(&[am(Zajmanyj)], Korjenj, Nominative, Singular, Cf)];
    "root.kind.unknown" => [np_an(&[am(Njeizvistnyj)], Istok, Nominative, Singular, Cf)];
    "root.rel.inh" => [adj_nom(Nasljedovanyj, Neuter, Cn)];
    "root.rel.bor" => [adj_nom(Zajmanyj, Neuter, Cn)];
    "root.rel.der" => [np_n(Istocznik, Nominative, Singular, Cn)];
    "root.rel.af" => [np_n(Osnova, Nominative, Singular, Cn)];
    "root.rel.var" => [np_n(Slovo, Nominative, Singular, Cn)];
    "root.rel.cog" => [np_an(&[am(Rodstvjennyj)], Slovo, Nominative, Singular, Cn)];
    "root.by_rule" => [adj_nom(Naidjenyj, Neuter, Cn), np_pn(Po, Pravilo, Dative, Singular, Cn)];
    "root.laws" => [np_an(&[am(Zvukovyj)], Zakon, Nominative, Plural, Cf)];
    "root.kin" => [np_an(&[am(Rodstvjennyj)], Korjenj, Nominative, Plural, Cf)];
    "root.withheld" => [np_an(&[am(Angliskij)], Slovo, Nominative, Plural, Cf), np_pn(Bjez, Statjja, Genitive, Singular, Cn)];
    "root.withheld.phrase" => [np_n(Vyrazzenije, Nominative, Plural, Cf)];
    "root.withheld.built" => [np_an(&[am(Postrojenyj)], Slovo, Nominative, Plural, Cf)];
    "root.withheld.variant" => [np_an(&[am(DrugAdj)], Napisanije, Nominative, Plural, Cf)];
    "root.withheld.affix" => [np_n(Afiks, Nominative, Plural, Cf)];
    "root.depth" => [np_n(Korjenj, Nominative, Singular, Cf), np_pn(Po, Vrjemja, Dative, Singular, Cn)];
    "root.origin" => [np_n(Istok, Nominative, Singular, Cf), np_n(Korjenj, Genitive, Singular, Cn)];
    "root.words" => [np_n(Slovo, Nominative, Plural, Cf), np_n(Korjenj, Genitive, Singular, Cn)];
    "root.relatives" => [np_an(&[am(Rodstvjennyj)], Slovo, Nominative, Plural, Cf)];
    "root.loans" => [np_n(Zajmanije, Nominative, Plural, Cf)];
    "root.review" => [np_n(Slovo, Nominative, Plural, Cf), np_pn(Dlja, Provirjenije, Genitive, Singular, Cn)];
    "root.source" => [np_n(Istocznik, Nominative, Singular, Cf)];
    "root.rivals" => [np_an(&[am(DrugAdj)], Korjenj, Nominative, Plural, Cf)];
    "root.shared" => [np_an(&[am(Rodstvjennyj)], Slovo, Nominative, Singular, Cf)];
    "root.predicted" => [np_n(Slovo, Nominative, Plural, Cf), np_pn(Po, Pravilo, Dative, Plural, Cn)];
    "root.outcome.hit" => [np_an(&[am(Rodstvjennyj)], Slovo, Nominative, Plural, Cf)];
    "root.outcome.other_root" => [np_an(&[am(DrugAdj)], Korjenj, Nominative, Singular, Cf)];
    "root.outcome.unsourced" => [np_pn(Bjez, Istocznik, Genitive, Singular, Cf)];
    "root.outcome.gap" => [np_an(&[am(Vozmozzen)], Slovo, Nominative, Plural, Cf)];
    "kornjeslov.sub" => [np_an(&[am(Korjennyj)], Svod, Nominative, Singular, Cf), P(","), np_an(&[am(Zvukovyj)], Zakon, Nominative, Plural, Cn), P(","), np_n(Slovoobrazovanije, Nominative, Singular, Cn), wd(I, Cn), np_n(Sklonjenije, Nominative, Singular, Cn)];
    "kornjeslov.home_desc" => [np_an(&[am(Korjennyj)], Svod, Nominative, Singular, Cn), P(","), np_an(&[am(Zvukovyj)], Zakon, Nominative, Plural, Cn), wd(I, Cn), np_n(Djerjevo, Nominative, Singular, Cn), np_n(Slovoobrazovanije, Genitive, Singular, Cn), P(".")];
    "kornjeslov.tab_all" => [Part::Np(Np { prep: None, case: Nominative, number: Plural, numeral: None, det: Some(Det::Every), adjs: &[], head: Head::Noun(Korjenj), cap: Cf })];
    "kornjeslov.tab_empirical" => [np_an(&[am(Korjennyj)], Svod, Nominative, Singular, Cf)];
    "kornjeslov.script_lbl" => [np_n(Pismo, Nominative, Singular, Cf)];
    "kornjeslov.sisters_lbl" => [np_an(&[am(Rodstvjennyj)], Jazyk, Nominative, Plural, Cf)];
    "kornjeslov.rules_lbl" => [np_an(&[am(Zvukovyj)], Zakon, Nominative, Plural, Cf)];
    "kornjeslov.ablate_hint" => [vb(Vykljuczitj, VerbForm::Infinitive, Cf), np_n(Zakon, Accusative, Singular, Cn)];
    "kornjeslov.ablate_reset" => [vb(Vratitj, VerbForm::Infinitive, Cf), np_n(Zakon, Accusative, Plural, Cn)];
    "kornjeslov.ablate_same" => [np_pn(Bjez, Izminjenije, Genitive, Singular, Cf), P(".")];
    "kornjeslov.derivatives_lbl" => [np_n(Slovoobrazovanije, Nominative, Singular, Cf)];
    "kornjeslov.chain_lbl" => [np_n(Cipj, Nominative, Singular, Cf), np_n(Vyvod, Genitive, Singular, Cn)];
    "kornjeslov.show_tree" => [vb(Otkrytj, VerbForm::Infinitive, Cf), np_n(Djerjevo, Accusative, Singular, Cn), P("("), Ph("n"), P(")")];
    "kornjeslov.hide_tree" => [vb(Skrytj, VerbForm::Infinitive, Cf), np_n(Djerjevo, Accusative, Singular, Cn)];
    "kornjeslov.verdict_keep" => [P("✓"), vb(Ostavitj, VerbForm::Infinitive, Cf)];
    "kornjeslov.verdict_rethink" => [P("?"), vb(Podumatj, VerbForm::Infinitive, Cf)];
    "kornjeslov.verdict_change" => [P("✗"), vb(Izminitj, VerbForm::Infinitive, Cf)];
    "kornjeslov.verdict_all" => [wd(Vjesj, Cf)];
    "kornjeslov.note_placeholder" => [np_n(Zamitka, Nominative, Singular, Cf), P("…")];
    "kornjeslov.export_md" => [vb(Vygruzitj, VerbForm::Infinitive, Cf), tk(T::Markdown)];
    "kornjeslov.export_json" => [vb(Vygruzitj, VerbForm::Infinitive, Cf), tk(T::Json)];
    "kornjeslov.clear_verdicts" => [vb(Oczistitj, VerbForm::Infinitive, Cf)];
    "kornjeslov.exported" => [adj_short(Gotov, Neuter, Singular, Cf), P(".")];
    "kornjeslov.emp_heading" => [np_an(&[am(Korjennyj)], Svod, Nominative, Singular, Cf), np_n(Slovarj, Genitive, Singular, Cn)];
    "kornjeslov.emp_entries" => [np_n(Statjja, Nominative, Plural, Cf)];
    "kornjeslov.emp_roots" => [np_n(Korjenj, Nominative, Plural, Cf)];
    "kornjeslov.emp_derived" => [np_n(Slovoobrazovanije, Nominative, Singular, Cf)];
    "kornjeslov.emp_coverage" => [np_n(Obhvat, Nominative, Singular, Cf), np_pn(Po, Korjenj, Dative, Plural, Cn)];
    "kornjeslov.emp_layers" => [np_n(Korjenj, Nominative, Plural, Cf), np_pn(Po, Sloj, Dative, Plural, Cn)];
    "kornjeslov.emp_col_family" => [np_n(Slovo, Nominative, Plural, Cf)];
    "kornjeslov.emp_col_attested" => [np_pn(V, Slovarj, Locative, Singular, Cf)];
    "kornjeslov.emp_col_rules" => [np_pn(Po, Pravilo, Dative, Plural, Cf)];
    "kornjeslov.emp_unavailable" => [np_n(Svod, Nominative, Singular, Cf), wd(Nje, Cn), vb(Bytj, VerbForm::Copula(P3, Singular), Cn), vb(Zagruzitj, VerbForm::PassivePred(Masculine, Singular), Cn), P(".")];
    "kornjeslov.err" => [np_n(Oszibka, Nominative, Singular, Cf), np_n(Zagruzjenije, Genitive, Singular, Cn), np_n(Kornjeslov, Genitive, Singular, Cn), P(".")];
    "appendix.typo.sub" => [np_an(&[am(Tipologiskij)], Oblik, Nominative, Singular, Cf), P(","), np_n(Sinkretizm, Nominative, Singular, Cn), wd(I, Cn), np_an(&[am(Konjecznyj)], Automaton, Nominative, Plural, Cn)];
    "appendix.typo.cmp_heading" => [np_an(&[am(Tipologiskij)], Sravnjenije, Nominative, Singular, Cf)];
    "appendix.typo.col_lang" => [np_n(Jazyk, Nominative, Singular, Cf)];
    "appendix.typo.col_cases" => [np_n(Padjezz, Nominative, Plural, Cf)];
    "appendix.typo.col_numbers" => [np_n(Czislo, Nominative, Plural, Cf)];
    "appendix.typo.col_genders" => [np_n(Rod, Nominative, Plural, Cf)];
    "appendix.typo.col_articles" => [np_n(Artikul, Nominative, Plural, Cf)];
    "appendix.typo.col_stress" => [np_n(Udarjenije, Nominative, Singular, Cf)];
    "appendix.typo.col_cells" => [np_n(Klitka, Nominative, Plural, Cf)];
    "appendix.typo.sync_heading" => [np_n(Sinkretizm, Nominative, Singular, Cf), Part::Np(Np { prep: None, case: Genitive, number: Plural, numeral: None, det: None, adjs: &[am(Rusinskij)], head: Head::SubstAdj { lemma: Suszczestvitjelnyj, gender: Neuter, animacy: Inanimate }, cap: Cn }), P("("), P("§11"), P(")")];
    "appendix.typo.col_num_tri" => [ab_adj(Jedinstvjennyj, Neuter, 3, Cf), P("/"), ab_adj(Dvojstvjennyj, Neuter, 2, Cf), P("/"), ab_adj(Mnozzstvjennyj, Neuter, 2, Cf)];
    "appendix.typo.col_distinct" => [np_an(&[am(Rozliczen)], Forma, Genitive, Plural, Cf)];
    "appendix.typo.col_sync" => [np_n(Sinkretizm, Nominative, Singular, Cf)];
    "appendix.typo.fst_heading" => [np_an(&[am(Konjecznyj)], Automaton, Nominative, Plural, Cf), np_n(Klasifikacija, Genitive, Singular, Cn), P("("), tk(T::Fst), P(")")];
    "appendix.typo.col_automaton" => [np_n(Automaton, Nominative, Singular, Cf)];
    "appendix.typo.col_states" => [np_n(Sostojanije, Nominative, Plural, Cf)];
    "appendix.typo.col_transitions" => [np_n(Pjerjehod, Nominative, Plural, Cf)];
    "appendix.typo.col_classes" => [np_n(Klas, Nominative, Plural, Cf)];
    "appendix.typo.row_qru_nouns" => [Part::Np(Np { prep: None, case: Nominative, number: Plural, numeral: None, det: None, adjs: &[am(Rusinskij)], head: Head::SubstAdj { lemma: Suszczestvitjelnyj, gender: Neuter, animacy: Inanimate }, cap: Cf })];
    "appendix.typo.row_qru_verbs" => [np_an(&[am(Rusinskij)], Glagol, Nominative, Plural, Cf)];
    "appendix.typo.row_ru_nouns" => [Part::Np(Np { prep: None, case: Nominative, number: Plural, numeral: None, det: None, adjs: &[am(Russkij)], head: Head::SubstAdj { lemma: Suszczestvitjelnyj, gender: Neuter, animacy: Inanimate }, cap: Cf })];
    "appendix.typo.row_ru_verbs" => [np_an(&[am(Russkij)], Glagol, Nominative, Plural, Cf)];
    "appendix.typo.fst_note" => [np_an(&[am(Rusinskij)], Automaton, Nominative, Singular, Cf), vb(Czitatj, VerbForm::Present(P3, Singular), Cn), np_an(&[am(Citacijnyj)], Forma, Accusative, Singular, Cn), wd(I, Cn), vb(Naidti, VerbForm::Present(P3, Singular), Cn), np_n(Klas, Accusative, Singular, Cn), np_n(Slovoizminjenije, Genitive, Singular, Cn), P("."), np_an(&[am(Russkij)], Klas, Nominative, Singular, Cf), Part::Pron { kind: PronKind::CliticReflexive, case: Accusative, number: Singular, gender: Masculine, animacy: Inanimate, cap: Cn }, np_pn(Po, Napisanije, Dative, Singular, Cn), wd(Nje, Cn), vb(Opridilitj, VerbForm::Present(P3, Singular), Cn), P(","), wd(Po, Cn), Part::Pron { kind: PronKind::That, case: Dative, number: Singular, gender: Neuter, animacy: Inanimate, cap: Cn }, Part::Np(Np { prep: Some(Dlja), case: Genitive, number: Singular, numeral: None, det: None, adjs: &[], head: Head::SubstAdj { lemma: Russkij, gender: Masculine, animacy: Inanimate }, cap: Cn }), vb(Bytj, VerbForm::Copula(P3, Singular), Cn), vb(Datj, VerbForm::PassivePred(Neuter, Singular), Cn), wd(Toljko, Cn), np_n(Czislo, Nominative, Singular, Cn), np_n(Klas, Genitive, Plural, Cn), P(".")];
    "appendix.bible.tag" => [Ph("n"), np_n(Slovo, Genitive, Plural, Cn)];
    "appendix.bible.sub" => [np_an(&[am(Paralelnyj), am(Rusinskij)], Pjerjevod, Nominative, Plural, Cf), np_n(Biblija, Genitive, Singular, Cf), P(","), np_n(Zakon, Nominative, Plural, Cn), tk(T::Zipf), wd(I, Cn), tk(T::Heaps), P(","), np_n(Konkordacija, Nominative, Singular, Cn), tk(T::Kwic)];
    "appendix.bible.kpi_tokens" => [np_n(Slovo, Genitive, Plural, Cf), np_pn(V, Korpus, Locative, Singular, Cn)];
    "appendix.bible.kpi_types" => [np_an(&[am(Rozliczen)], Slovo, Genitive, Plural, Cf)];
    "appendix.bible.kpi_zipf" => [tk(T::Zipf), P("("), P("R2="), Glue, Ph("r2"), P(")")];
    "appendix.bible.kpi_heaps" => [tk(T::Heaps), P("("), P("R2="), Glue, Ph("r2"), P(")")];
    "appendix.bible.kpi_hapax" => [np_an(&[am(Jedinczen)], Slovo, Genitive, Plural, Cf)];
    "appendix.bible.read_heading" => [np_an(&[am(Paralelnyj)], Czitanije, Nominative, Singular, Cf)];
    "appendix.bible.kwic_heading" => [np_an(&[am(Kontekstnyj)], Poisk, Nominative, Singular, Cf), np_pn(Po, Korpus, Dative, Singular, Cn), P("("), tk(T::Kwic), P(")")];
    "appendix.bible.kwic_aria" => [np_n(Slovo, Nominative, Singular, Cf), np_pn(Dlja, Poisk, Genitive, Singular, Cn), np_pn(V, Korpus, Locative, Singular, Cn)];
    "appendix.bible.kwic_btn" => [vb(Iskatj, VerbForm::Infinitive, Cf)];
    "appendix.bible.charts_summary" => [np_n(Grafik, Nominative, Plural, Cf), tk(T::Zipf), wd(I, Cn), tk(T::Heaps), P("·"), np_an(&[am(Czast)], Slovo, Nominative, Plural, Cn)];
    "appendix.bible.axis_rank" => [tk(T::Log10), Glue, P("("), Glue, np_n(Rank, Nominative, Singular, Cn), P(")")];
    "appendix.bible.axis_freq" => [tk(T::Log10), Glue, P("("), Glue, np_n(Czastostj, Nominative, Singular, Cn), P(")")];
    "appendix.bible.axis_words" => [np_n(Slovo, Nominative, Plural, Cn)];
    "appendix.bible.axis_unique" => [np_sa(Rozliczen, Neuter, Nominative, Plural, Cn)];
    "appendix.bible.col_freq" => [np_n(Czastostj, Nominative, Singular, Cf)];
    "appendix.bible.col_verse" => [np_n(Stih, Nominative, Singular, Cf)];
    "appendix.bible.col_synodal" => [adj_nom(Sinodnyj, Masculine, Cf), adj_nom(Rusinskij, Masculine, Cn)];
    "appendix.bible.col_ogienko" => [tk(T::Ogijenko), P("·"), adj_nom(Rusinskij, Masculine, Cn)];
    "appendix.bible.kwic_empty" => [np_n(Sovpadanije, Genitive, Plural, Cf), wd(Nje, Cn), vb(Bytj, VerbForm::Copula(P3, Singular), Cn), vb(Naidti, VerbForm::PassivePred(Neuter, Singular), Cn), P(".")];
    "appendix.cmp.tag" => [tk(T::Pie), P("·"), ab_adj(Slovinskij, Masculine, 7, Cf)];
    "appendix.cmp.sub" => [np_an(&[am(Slovinskij)], Dialektometrija, Nominative, Singular, Cf), P(","), np_n(Isoglossa, Nominative, Plural, Cn), P(","), np_an(&[am(Praindoeuropskij)], Korjenj, Nominative, Plural, Cn), wd(I, Cn), np_n(Koleksifikacija, Nominative, Singular, Cn)];
    "appendix.cmp.mds_heading" => [np_an(&[am(Dvumirnyj)], Karta, Nominative, Singular, Cf), np_an(&[am(Slovinskij)], Jazyk, Genitive, Plural, Cn), P("("), tk(T::Mds), P("·"), Ph("n"), np_n(Pojanije, Genitive, Plural, Cn), P(")")];
    "appendix.cmp.matrix_summary" => [np_n(Tabula, Nominative, Singular, Cf), np_n(Rozstojanije, Genitive, Plural, Cn), wd(I, Cn), np_an(&[am(Sravnitjelnyj)], Isoglossa, Nominative, Plural, Cn)];
    "appendix.cmp.col_feature" => [np_n(Priznak, Nominative, Singular, Cf)];
    "appendix.cmp.col_cu_short" => [ab_adj(Starocjerkovjeslovinskij, Masculine, 10, Cf)];
    "appendix.cmp.pie_heading" => [Part::Adj { lemma: Praindoeuropskij, style: AS::Long, case: Nominative, number: Plural, gender: Masculine, animacy: Inanimate, cap: Cf }, wd(I, Cn), np_an(&[am(Prabaltikoslovinskij)], Korjenj, Nominative, Plural, Cn)];
    "appendix.cmp.pie_placeholder" => [np_n(Filtjer, Nominative, Singular, Cf), np_pn(Po, Korjenj, Dative, Singular, Cn), wd(Ili, Cn), np_n(Znaczenije, Dative, Singular, Cn), P("…")];
    "appendix.cmp.pie_aria" => [np_n(Filtjer, Nominative, Singular, Cf), np_n(Korjenj, Genitive, Plural, Cn)];
    "appendix.cmp.colex_summary" => [np_n(Koleksifikacija, Nominative, Singular, Cf), wd(I, Cn), np_n(Kompeticija, Nominative, Singular, Cn), np_n(Sinonim, Genitive, Plural, Cn), P("("), Ph("n"), np_n(Pojanije, Genitive, Plural, Cn), P(")")];
    "appendix.cmp.col_synonyms" => [np_n(Sinonim, Nominative, Plural, Cf)];
    "appendix.cmp.col_concept_a" => [np_n(Pojanije, Nominative, Singular, Cf), tk(T::LetterA)];
    "appendix.cmp.col_concept_b" => [np_n(Pojanije, Nominative, Singular, Cf), tk(T::LetterB)];
    "appendix.cmp.col_weight" => [np_n(Vis, Nominative, Singular, Cf)];
    "appendix.cmp.col_shared" => [np_an(&[am(Objeszczj)], Slovo, Nominative, Plural, Cf)];
    "appendix.cmp.col_pie_root" => [np_n(Korjenj, Nominative, Singular, Cf), tk(T::Pie)];
    "appendix.cmp.col_psl" => [adj_nom(Praslovinskij, Masculine, Cf)];
    "appendix.cmp.col_descendants" => [np_an(&[am(Rusinskij)], Potomok, Nominative, Plural, Cf)];
    "appendix.col.tag_ok" => [P("✓"), np_n(Polnostj, Nominative, Singular, Ca)];
    "appendix.col.tag_check" => [np_n(Provirjenije, Nominative, Singular, Ca)];
    "appendix.col.sub" => [Ph("compiler"), P("·"), np_n(Shema, Nominative, Singular, Cn), Ph("schema"), P("·"), np_an(&[am(Pravilnyj)], Sborka, Nominative, Singular, Cn)];
    "appendix.col.compiler_default" => [np_n(Slovnik, Nominative, Singular, Cn), Glue, P("-"), Glue, np_n(Kompilator, Nominative, Singular, Cn)];
    "appendix.col.kpi_entries" => [np_n(Statjja, Genitive, Plural, Cf), np_pn(V, Slovarj, Locative, Singular, Cn)];
    "appendix.col.kpi_yes_full" => [wd(Da, Cf), P("("), P("100%"), P(")")];
    "appendix.col.kpi_coverage" => [np_n(Polnostj, Nominative, Singular, Cf), np_n(Obhvat, Genitive, Singular, Cn)];
    "appendix.col.kpi_hashes" => [np_n(Hasz, Nominative, Plural, Cf), tk(T::Sha256)];
    "appendix.col.layers_heading" => [np_n(Rozdiljenije, Nominative, Singular, Cf), Part::Np(Np { prep: Some(Po), case: Dative, number: Plural, numeral: Some(NumSpec::Words(5)), det: None, adjs: &[], head: Head::Noun(Sloj), cap: Cn })];
    "appendix.col.col_layer" => [np_n(Sloj, Nominative, Singular, Cf), np_n(Kompilacija, Genitive, Singular, Cn)];
    "appendix.col.col_entries" => [np_n(Statjja, Genitive, Plural, Cf)];
    "appendix.col.pcfp_heading" => [np_n(Entropija, Nominative, Singular, Cf), np_n(Paradigma, Genitive, Singular, Cn), P("("), tk(T::Pcfp), P(")")];
    "appendix.col.col_corpus" => [np_n(Korpus, Nominative, Singular, Cf)];
    "appendix.col.col_entropy" => [np_n(Entropija, Nominative, Singular, Cf)];
    "appendix.col.col_pred" => [np_n(Pridskazanije, Nominative, Singular, Cf)];
    "appendix.col.unit_bit" => [np_n(Bit, Nominative, Singular, Cn)];
    "appendix.col.row_qru_12" => [adj_nom(Rusinskij, Masculine, Cf), P("("), np_num(NumSpec::Digits(12), Klitka, Nominative, Cn), P(")")];
    "appendix.col.row_qru_24" => [adj_nom(Rusinskij, Masculine, Cf), P("("), np_num(NumSpec::Digits(24), Klitka, Nominative, Cn), P(")")];
    "appendix.col.row_ru_12" => [adj_nom(Russkij, Masculine, Cf), P("("), np_num(NumSpec::Digits(12), Klitka, Nominative, Cn), P(")")];
    "appendix.col.row_uk_12" => [adj_nom(Ukrajinskij, Masculine, Cf), P("("), np_num(NumSpec::Digits(12), Klitka, Nominative, Cn), P(")")];
    "appendix.col.row_pl_12" => [adj_nom(Polskij, Masculine, Cf), P("("), np_num(NumSpec::Digits(12), Klitka, Nominative, Cn), P(")")];
    "appendix.col.manifest_summary" => [np_n(Obhvat, Nominative, Singular, Cf), np_n(Istocznik, Genitive, Plural, Cn), P("("), Ph("sources"), P(")"), wd(I, Cn), np_n(Kriptografija, Nominative, Singular, Cn), P("("), Ph("files"), P(")")];
    "appendix.col.col_source" => [np_n(Istocznik, Nominative, Singular, Cf)];
    "appendix.col.col_lemmas" => [np_n(Lemma, Nominative, Plural, Cf)];
    "appendix.col.col_senses" => [np_n(Znaczenije, Nominative, Plural, Cf)];
    "appendix.col.col_skipped" => [np_an(&[am(Propustjenyj)], Forma, Nominative, Plural, Cf)];
    "appendix.col.col_file" => [np_an(&[am(Vhodnyj)], Spis, Nominative, Singular, Cf)];
    "appendix.col.col_bytes" => [np_n(Oktjet, Nominative, Plural, Cf)];
    "article.col_case" => [np_n(Padjezz, Nominative, Singular, Cf)];
    "article.col_gender" => [np_n(Rod, Nominative, Singular, Cf)];
    "article.col_person" => [np_n(Lico, Nominative, Singular, Cf)];
    "article.noun_meta" => [Ph("gender"), P("·"), Ph("animacy"), P("·"), np_n(Sklonjenije, Nominative, Singular, Cf), Ph("declension"), P("·"), np_n(Osnova, Nominative, Singular, Cf), P(":")];
    "article.adj_meta_comp" => [ab_adj(Sravnitjelnyj, Masculine, 5, Cf), P(":")];
    "article.adj_meta_sup" => [ab_adj(Najdobryj, Masculine, 3, Cf), P(":")];
    "article.verb_non_past" => [np_an(&[am(Njeproszedszij)], Vrjemja, Nominative, Singular, Cf)];
    "article.verb_past" => [np_an(&[am(Proszedsz)], Vrjemja, Nominative, Singular, Cf), P("("), tk(T::PrefixL), Glue, np_n(Czastnyj, Nominative, Singular, Cn), P(")")];
    "article.verb_imperative" => [np_an(&[am(Povjelitjelnyj)], Naklonjenije, Nominative, Singular, Cf)];
    "article.verb_perf" => [ab_adj(Svjerszenyj, Masculine, 3, Cf), P(":")];
    "article.verb_plup" => [ab_adj(Davjen, Masculine, 4, Cf), P(":")];
    "article.verb_fut" => [ab_adj(Buduczj, Masculine, 3, Cf), P(":")];
    "article.verb_cond" => [ab_adj(Uslovnyj, Masculine, 3, Cf), P(":")];
    "article.verb_part" => [ab_n(Czastnyj, 5, Cf), P(":")];
    "article.num_card" => [ab_adj(Koliczstvnyj, Neuter, 6, Cf), P(":")];
    "article.num_ord" => [ab_adj(Porjadkovyj, Neuter, 7, Cf), P(":")];
    "article.tab_article" => [np_n(Statjja, Nominative, Singular, Cf)];
    "article.tab_paradigm" => [np_n(Paradigma, Nominative, Singular, Cf)];
    "article.tab_law" => [np_n(Zakon, Nominative, Singular, Cf)];
    "article.see_also" => [ab_v(Smotritj, 2, Cf), wd(Tako, Cn), P(":")];
    "article.not_in_dict_tag" => [wd(Nje, Cf), np_pn(V, Slovarj, Locative, Singular, Cn)];
    "article.from_slovnik" => [np_pn(Iz, Slovnik, Ablative, Singular, Cf), P(","), np_an(&[am(Svobodnyj), am(Rusinskij)], Slovarj, Genitive, Singular, Cn)];
    "article.not_in_dict_msg" => [np_n(Statjja, Genitive, Singular, Cf), Ph("word"), np_pn(V, Slovarj, Locative, Singular, Cn), wd(Nit, Cn), P(".")];
    "article.live_below" => [wd(Nizze, Cf), vb(Bytj, VerbForm::Copula(P3, Singular), Cn), vb(Pokazatj, VerbForm::PassivePred(Neuter, Singular), Cn), np_an(&[am(Zziv)], Slovoizminjenije, Nominative, Singular, Cn), np_pn(Po, Pravilo, Dative, Plural, Cn), np_n(Jadro, Genitive, Singular, Cn), tk(T::Vasm), P(":")];
    "article.live_paradigm" => [np_an(&[am(Zziv)], Paradigma, Nominative, Singular, Cf), tk(T::Vasm)];
    "article.nearby_heading" => [np_an(&[am(Blizok)], Statjja, Nominative, Plural, Cf)];
    "article.syllables" => [np_n(Slog, Nominative, Plural, Cf), P(":")];
    "article.no_glosses" => [np_an(&[am(Slovarnyj)], Sootvitstvo, Genitive, Plural, Cf), wd(Nit, Cn), P(";"), ab_v(Smotritj, 2, Cn), np_n(Etimologija, Accusative, Singular, Cn), wd(I, Cn), np_n(Paradigma, Accusative, Singular, Cn), wd(Nizze, Cn), P(".")];
    "article.etym_heading" => [np_n(Etimologija, Nominative, Singular, Cf), wd(I, Cn), np_n(Vyvod, Nominative, Singular, Cn)];
    "article.etym_root" => [np_n(Korjenj, Nominative, Singular, Cf), P(":")];
    "article.etym_pie" => [adj_nom(Praindoeuropskij, Masculine, Cf), P(":")];
    "article.etym_pbs" => [adj_nom(Prabaltikoslovinskij, Masculine, Cf), P(":")];
    "article.etym_ocs" => [np_an(&[am(Knizzen)], Dvojnik, Nominative, Singular, Cf), P("("), P("§2.6a"), P(")"), P(":")];
    "article.etym_doublet_of" => [np_n(Dvojnik, Nominative, Singular, Cf), np_n(Slovo, Genitive, Singular, Cn), P(":")];
    "article.attested" => [np_n(Svidjetjelstvo, Nominative, Plural, Cf), P(":")];
    "article.proof_chain" => [np_n(Cipj, Nominative, Singular, Cf), np_n(Dokazatjelstvo, Genitive, Singular, Cn), P("("), Ph("n"), P(")")];
    "article.conjugation" => [np_n(Sprjazzenije, Nominative, Singular, Cf)];
    "article.declension" => [np_n(Sklonjenije, Nominative, Singular, Cf)];
    "article.full_paradigm" => [np_an(&[am(Poln)], Paradigma, Nominative, Singular, Cf), P("·"), Ph("word")];
    "article.related_heading" => [np_an(&[am(Rodstvjennyj)], Slovo, Nominative, Plural, Cf)];
    "article.cat_doublets" => [np_an(&[am(Knizzen)], Dvojnik, Nominative, Plural, Cf), P("("), P("§2.6a"), P(")")];
    "article.cat_animate" => [np_sa(Oduszenyj, Masculine, Nominative, Plural, Cf), P("("), P("§2.1"), P(")")];
    "article.cat_marked" => [np_an(&[am(Otmitjenyj)], Citacija, Nominative, Plural, Cf), P("("), P("§2.1"), P(")")];
    "article.sections_count" => [np_n(Rozdil, Nominative, Plural, Cf), P(":"), Ph("n")];
    "article.toc_title" => [np_n(Sdjerzzanije, Nominative, Singular, Cf)];
    "article.inflect_link" => [vb(Izminitj, VerbForm::Infinitive, Cf)];
    "article.sound_laws_link" => [np_an(&[am(Zvukovyj)], Zakon, Nominative, Plural, Cf)];
    "article.categories" => [np_n(Kategorija, Nominative, Plural, Cf), P(":")];
    "home.welcome" => [adj_short(Dobr, Neuter, Singular, Cf), vb(Pozzalovatj, VerbForm::Infinitive, Cn), np_pn(V, Slovnik, Accusative, Singular, Cn)];
    "home.entries_tag" => [Ph("n"), np_n(Statjja, Genitive, Plural, Cn)];
    "home.sub" => [np_an(&[am(Svobodnyj), am(Rusinskij)], Slovarj, Nominative, Singular, Cf), np_num(NumSpec::Words(5), Sloj, Genitive, Cn), P("·"), np_an(&[am(Normnyj)], Ortografija, Nominative, Singular, Cn), tk(T::Ascii), P("§2"), P("·"), P("100%"), adj_short(Autonomnyj, Neuter, Singular, Cn)];
    "home.search_placeholder" => [vb(Otkrytj, VerbForm::Infinitive, Cf), np_n(Statjja, Accusative, Singular, Cn), wd(Ili, Cn), vb(Naidti, VerbForm::Infinitive, Cn), np_n(Slovo, Accusative, Singular, Cn), P("("), Cit(Golova), P(","), Cit(Svjetcza), P(","), Cit(Drug), P(")"), P("…")];
    "home.open_btn" => [vb(Otkrytj, VerbForm::Infinitive, Cf)];
    "home.read_full" => [vb(Czitatj, VerbForm::Infinitive, Cf), np_an(&[am(Poln)], Statjja, Accusative, Singular, Cn), P("→")];
    "home.corpus_heading" => [np_n(Svodka, Nominative, Singular, Cf), np_n(Korpus, Genitive, Singular, Cn)];
    "home.corpus_counts_entries" => [np_an(&[am(Slovarnyj)], Statjja, Genitive, Plural, Cn)];
    "home.corpus_counts_words" => [np_an(&[am(Rozliczen)], Slovo, Genitive, Plural, Cn)];
    "home.corpus_meta" => [np_n(Polnostj, Nominative, Singular, Cf), np_n(Obhvat, Genitive, Singular, Cn), P(":"), Ph("status"), P("·"), np_num(NumSpec::Digits(8), Padjezz, Nominative, Cn), P("×"), np_num(NumSpec::Digits(3), Czislo, Nominative, Cn), P("·"), np_num(NumSpec::Digits(27), Operacija, Nominative, Cn), tk(T::Vasm), P(".")];
    "home.verified_yes" => [P("✓"), vb(Proviritj, VerbForm::PassivePred(Feminine, Singular), Cf), P("("), P("100%"), P(")")];
    "home.featured_heading" => [np_an(&[am(Izbratyj)], Statjja, Nominative, Plural, Cf), np_n(Slovnik, Genitive, Singular, Cf)];
    "home.tools_heading" => [P("╬"), np_n(Orudjje, Nominative, Plural, Cf), P("("), adj_nom(Osobnyj, Neuter, Cf), P(")")];
    "home.tools_morph_desc" => [np_n(Sklonjenije, Nominative, Singular, Cn), np_sa(Suszczestvitjelnyj, Neuter, Genitive, Plural, Cn), P(","), np_sa(Prilagatjelnyj, Neuter, Genitive, Plural, Cn), P(","), np_n(Glagol, Genitive, Plural, Cn), P(","), np_n(Mistoimjenjje, Genitive, Plural, Cn), wd(I, Cn), np_sa(Czislitjelnyj, Neuter, Genitive, Plural, Cn), wd(V, Cn), tk(T::Vasm), P(".")];
    "home.tools_phon_desc" => [np_an(&[am(Praslovinskij), am(Zvukovyj)], Zakon, Nominative, Plural, Cn), P(","), np_an(&[am(Normnyj)], Ortografija, Nominative, Singular, Cn), P("§2"), tk(T::Ascii), wd(I, Cn), np_n(Rozdiljenije, Nominative, Singular, Cn), np_pn(Na, Grafema, Accusative, Plural, Cn), P(".")];
    "home.tools_syntax_desc" => [np_n(Provirjenije, Nominative, Singular, Cn), np_n(Soglasovanije, Genitive, Singular, Cn), wd(I, Cn), np_n(Upravljenije, Genitive, Singular, Cn), np_n(Padjezz, Instrumental, Plural, Cn), P("§9.2"), P(".")];
    "home.app_heading" => [P("╬"), np_n(Prilozzenije, Nominative, Plural, Cf)];
    "home.app_gram_desc" => [np_n(Pravilo, Nominative, Plural, Cn), wd(I, Cn), np_n(Jasnjenije, Nominative, Plural, Cn), np_n(Jazyk, Genitive, Singular, Cn), P(","), Part::Adj { lemma: Proczitanyj, style: AS::Long, case: Nominative, number: Plural, gender: Neuter, animacy: Inanimate, cap: Cn }, np_pn(Iz, Kodeks, Ablative, Singular, Cn), P(".")];
    "home.app_bible_desc" => [np_an(&[am(Paralelnyj), am(Rusinskij)], Pjerjevod, Nominative, Plural, Cn), P(","), np_n(Zakon, Nominative, Plural, Cn), tk(T::Zipf), P("/"), tk(T::Heaps), wd(I, Cn), np_n(Poisk, Nominative, Singular, Cn), tk(T::Kwic), P(".")];
    "home.app_cmp_desc" => [np_an(&[am(Praindoeuropskij)], Korjenj, Nominative, Plural, Cn), P(","), np_n(Karta, Nominative, Singular, Cn), tk(T::Mds), P(","), np_n(Isoglossa, Nominative, Plural, Cn), wd(I, Cn), np_n(Koleksifikacija, Nominative, Singular, Cn), P(".")];
    "home.app_col_desc" => [np_n(Entropija, Nominative, Singular, Cn), np_n(Paradigma, Genitive, Singular, Cn), tk(T::Pcfp), P(","), np_n(Tocznostj, Nominative, Singular, Cn), wd(I, Cn), np_n(Hasz, Nominative, Plural, Cn), tk(T::Sha256), P(".")];
    "err.load_prefix" => [np_n(Oszibka, Nominative, Singular, Cf), np_n(Zagruzjenije, Genitive, Singular, Cn), P(":")];
    "err.to_main" => [wd(Na, Cf), Part::Adj { lemma: Glavnyj, style: AS::Long, case: Accusative, number: Singular, gender: Feminine, animacy: Inanimate, cap: Cn }];
    "ui.pos.noun" => [adj_nom(Suszczestvitjelnyj, Neuter, Cn)];
    "ui.pos.verb" => [np_n(Glagol, Nominative, Singular, Cn)];
    "ui.pos.adj" => [adj_nom(Prilagatjelnyj, Neuter, Cn)];
    "ui.pos.adv" => [np_n(Nariczije, Nominative, Singular, Cn)];
    "ui.pos.pron" => [np_n(Mistoimjenjje, Nominative, Singular, Cn)];
    "ui.pos.prep" => [np_n(Prjedlog, Nominative, Singular, Cn)];
    "ui.pos.conj" => [np_n(Sojuz, Nominative, Singular, Cn)];
    "ui.pos.num" => [adj_nom(Czislitjelnyj, Neuter, Cn)];
    "ui.pos.particle" => [np_n(Czastica, Nominative, Singular, Cn)];
    "ui.pos.intj" => [np_n(Mjezzdomjet, Nominative, Singular, Cn)];
    "ui.pos.det" => [np_n(Opridilitjelj, Nominative, Singular, Cn)];
    "ui.pos.name" => [np_an(&[am(Sobstvjen)], Imja, Nominative, Singular, Cn)];
    "ui.pos.affix" => [np_n(Afiks, Nominative, Singular, Cn)];
    "ui.pos.phrase" => [np_n(Vyrazzenije, Nominative, Singular, Cn)];
    "ui.pos.other" => [np_n(Slovo, Nominative, Singular, Cn)];
    "ui.layer.Layer1ProtoSlavic" => [np_n(Sloj, Nominative, Singular, Cf), P("1"), P("·"), np_an(&[am(Praslovinskij)], Zakon, Nominative, Singular, Cf)];
    "ui.layer.Layer1OcsDoublet" => [np_n(Sloj, Nominative, Singular, Cf), P("1a"), P("·"), np_an(&[am(Knizzen)], Dvojnik, Nominative, Singular, Cf)];
    "ui.layer.Layer2DerivationReplay" => [np_n(Sloj, Nominative, Singular, Cf), P("2"), P("·"), np_n(Slovoobrazovanije, Nominative, Singular, Cf)];
    "ui.layer.Layer2MorphSegmentation" => [np_n(Sloj, Nominative, Singular, Cf), P("2"), P("·"), np_an(&[am(Morfemnyj)], Rozbor, Nominative, Singular, Cf)];
    "ui.layer.Layer3LearnedLoan" => [np_n(Sloj, Nominative, Singular, Cf), P("3"), P("·"), np_an(&[am(Knizzen)], Zajmanije, Nominative, Singular, Cf)];
    "ui.layer.Layer4ModernIpaLoan" => [np_n(Sloj, Nominative, Singular, Cf), P("4"), P("·"), np_an(&[am(Fonetiknyj)], Zajmanije, Nominative, Singular, Cf)];
    "ui.layer.Layer4ModernSpellingLoan" => [np_n(Sloj, Nominative, Singular, Cf), P("4"), P("·"), np_an(&[am(Ortografinyj)], Zajmanije, Nominative, Singular, Cf)];
    "ui.layer.Layer5FallbackAligned" => [np_n(Sloj, Nominative, Singular, Cf), P("5"), P("·"), np_an(&[am(Zapasnyj)], Vyravnjenije, Nominative, Singular, Cf)];
    "ui.layer.Layer5FallbackOrtho" => [np_n(Sloj, Nominative, Singular, Cf), P("5"), P("·"), np_an(&[am(Zapasnyj)], Ortografija, Nominative, Singular, Cf)];
    "ui.tier.Primary" => [adj_nom(Ord1, Masculine, Cf)];
    "ui.tier.Secondary" => [adj_nom(Ord2, Masculine, Cf)];
    "ui.tier.Classical" => [adj_nom(Klasiknyj, Masculine, Cf)];
    "ui.tier.Modern" => [adj_nom(Svrimjen, Masculine, Cf)];
    "ui.conf.ExactSoundLaw" => [np_an(&[am(Toczen), am(Zvukovyj)], Zakon, Nominative, Singular, Cf)];
    "ui.conf.DoubletRule" => [np_n(Pravilo, Nominative, Singular, Cf), np_an(&[am(Knizzen)], Dvojnik, Genitive, Singular, Cn)];
    "ui.conf.DerivationRule" => [np_n(Pravilo, Nominative, Singular, Cf), np_n(Slovoobrazovanije, Genitive, Singular, Cn)];
    "ui.conf.EtymonLoan" => [np_n(Zajmanije, Nominative, Singular, Cf), np_pn(Ot, Etimon, Ablative, Singular, Cn)];
    "ui.conf.IpaLoan" => [np_an(&[am(Fonetiknyj)], Adaptacija, Nominative, Singular, Cf)];
    "ui.conf.SpellingLoan" => [np_an(&[am(Ortografinyj)], Adaptacija, Nominative, Singular, Cf)];
    "ui.conf.CognateAligned" => [np_n(Vyravnjenije, Nominative, Singular, Cf), np_pan(Po, &[am(Rodstvjennyj)], Slovo, Locative, Plural, Cn)];
    "ui.conf.UnreconstructedFallback" => [np_an(&[am(Zapasnyj)], Ortografija, Nominative, Singular, Cf)];
    "ui.lang.qru" => [adj_nom(Rusinskij, Masculine, Cf)];
    "ui.lang.ru" => [adj_nom(Russkij, Masculine, Cf)];
    "ui.lang.uk" => [adj_nom(Ukrajinskij, Masculine, Cf)];
    "ui.lang.be" => [adj_nom(Bilorusskij, Masculine, Cf)];
    "ui.lang.pl" => [adj_nom(Polskij, Masculine, Cf)];
    "ui.lang.en" => [adj_nom(Angliskij, Masculine, Cf)];
    "ui.lang.cu" => [adj_nom(Starocjerkovjeslovinskij, Masculine, Cf)];
    "ui.lang.orv" => [adj_nom(Starorusskij, Masculine, Cf)];
    "ui.lang.zle-ort" => [adj_nom(Starorusinskij, Masculine, Cf)];
    "ui.lang.cs" => [adj_nom(Czehskij, Masculine, Cf)];
    "ui.lang.sh" => [adj_nom(Sjerbohorvatskij, Masculine, Cf)];
    "ui.lang.bg" => [adj_nom(Bolgarskij, Masculine, Cf)];
    "ui.lang.mk" => [adj_nom(Makjedonskij, Masculine, Cf)];
    "ui.lang.sk" => [adj_nom(Slovakskij, Masculine, Cf)];
    "ui.lang.la" => [adj_nom(Latinskij, Masculine, Cf)];
    "ui.lang.grc" => [adj_nom(Starogrekskij, Masculine, Cf)];
    "ui.lang.sa" => [np_n(Samskrit, Nominative, Singular, Cf)];
    "ui.lang.sla-pro" => [adj_nom(Praslovinskij, Masculine, Cf)];
    "ui.lang.ine-bsl-pro" => [adj_nom(Prabaltikoslovinskij, Masculine, Cf)];
    "ui.lang.ine-pro" => [adj_nom(Praindoeuropskij, Masculine, Cf)];
}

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

    let by_prefix = |pfx: &str, keys: &[&str]| -> BTreeMap<String, String> {
        keys.iter()
            .map(|&k| (k.to_owned(), get(&format!("{pfx}.{k}"))))
            .collect()
    };
    let cases = by_prefix(
        "gram.case",
        &[
            "Nominative",
            "Vocative",
            "Accusative",
            "Genitive",
            "Ablative",
            "Dative",
            "Instrumental",
            "Locative",
        ],
    );
    let numbers = by_prefix("gram.number", &["Singular", "Dual", "Plural"]);
    let genders = by_prefix("gram.gender", &["Masculine", "Feminine", "Neuter"]);
    let languages = by_prefix(
        "ui.lang",
        &[
            "qru",
            "ru",
            "uk",
            "be",
            "pl",
            "en",
            "cu",
            "orv",
            "zle-ort",
            "cs",
            "sh",
            "bg",
            "la",
            "grc",
            "sa",
            "sla-pro",
            "ine-bsl-pro",
            "ine-pro",
        ],
    );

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
