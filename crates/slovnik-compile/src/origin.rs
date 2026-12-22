//! Graf etimologijev: iz jakogo korjenjego i jakim putjem priszlo slovo.
//!
//! Kazzdaja stranica slovarjevogo nazyvajet svoj blizzajszij istocznik: prjedok
//! (`inh`), darovatjelj (`bor`), ili osnovu s affiksami (`af`). Stranica jest
//! uzol, a nazvanyj istocznik jest rjebro. Put slovogo jest cjep takih
//! rjebjer, a korjenj jest poslednij zasvjedjetjeljstvovanyj uzol cjepi:
//!
//! - nasljedovanoje slovo imjet praslavjanskij korjenj (`*viděti`);
//! - zaimstvovanoje slovo imjet korjenj jazyka-darovatjelja (`videō`), a nje
//!   svoju cjeluju formu (`vīsiō`);
//! - slovo bjez istocznikogo imjet njeizvjestnyj korjenj, i sje jest otvjet.
//!
//! Indojevropjejskij korjenj pod nimi (`*weyd-`) sojedinjajet raznyje putji.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;

use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use slovnik_phonology::normalize_psl;
use unicode_normalization::UnicodeNormalization;

use crate::CompileError;
use crate::raw::{RawDescendant, RawEtymTemplate, RawSense, canonical_pos, etymology_number};

pub const PSL: &str = "sla-pro";
pub const PIE: &str = "ine-pro";

/// Vsje slovari, jih kody i poradok cztenija.
pub const DUMPS: &[(&str, &str)] = &[
    ("ru", "Russian.jsonl"),
    ("uk", "Ukrainian.jsonl"),
    ("be", "Belarusian.jsonl"),
    ("pl", "Polish.jsonl"),
    ("cu", "OldChurchSlavonic.jsonl"),
    ("orv", "OldEastSlavic.jsonl"),
    ("cs", "Czech.jsonl"),
    ("sh", "SerboCroatian.jsonl"),
    ("bg", "Bulgarian.jsonl"),
    (PSL, "ProtoSlavic.jsonl"),
    ("ine-bsl-pro", "ProtoBaltoSlavic.jsonl"),
    (PIE, "ProtoIndoEuropean.jsonl"),
    ("la", "Latin.jsonl"),
    ("grc", "AncientGreek.jsonl"),
    ("sa", "Sanskrit.jsonl"),
    ("en", "English.jsonl"),
];

pub const SLAVIC: &[&str] = &["ru", "uk", "be", "pl", "cu", "orv", "cs", "sh", "bg"];

/// Jak odin uzol priszel iz drugogo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Rel {
    /// Nasljedovano ot starszego stadijego togo zze jazyka.
    Inherited,
    /// Zaimstvovano iz drugogo jazyka.
    Borrowed,
    /// Istocznik nazyvajet prjedka, no nje kazzet, jakim putjem.
    Derived,
    /// Postrojeno affiksami ili slozzenijem v svojem jazyku.
    Built,
    /// Drugaja forma ili napisanije togo zze slovogo.
    Variant,
    /// Rodnoje slovo drugogo jazyka: put idet czerez jega.
    Cognate,
}

/// Uzol grafogo: jazyk i kljucz stranicy.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Term {
    pub lang: String,
    /// Forma, jak jejo piszet istocznik.
    pub form: String,
    /// Znak smyslogo, jesli istocznik rozlicza omonimy.
    pub id: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Link {
    pub rel: Rel,
    pub to: Term,
}

#[derive(Debug, Clone, Default)]
pub struct Page {
    pub lang: String,
    pub word: String,
    pub pos: String,
    pub number: Option<u32>,
    pub gloss: String,
    ids: Vec<String>,
    /// Cjep prjedkov, blizzajszij pjervym.
    lineage: Vec<Link>,
    /// Svobodnyje czasti slovogo, jesli ono postrojeno v svojem jazyku.
    bases: Vec<Term>,
    pub affixes: Vec<String>,
    /// Stroj jest pjervyj otvjet stranicy, a prjedki otnosjat sja k osnovje.
    built_first: bool,
    /// Indojevropjejskije korni, ktoryje stranica nazyvajet sama.
    pub deep: Vec<String>,
    /// Toljko forma ili napisanije drugogo slovogo.
    pub form: bool,
    /// Jazyki, ktoryje stranica nazyvajet kodom i anglijskim imjenjem.
    names: Vec<(String, String)>,
    /// Anglijskije odnoslovnyje znaczjenija slavjanskogo slovogo.
    pub senses: Vec<String>,
}

impl Page {
    /// Czi sama stranica nazyvajet svoj istocznik.
    pub fn sourced(&self) -> bool {
        !self.bases.is_empty() || self.lineage.iter().any(|l| l.rel != Rel::Variant)
    }
}

#[derive(Debug, Default, Deserialize)]
struct RawTerm {
    #[serde(default)]
    word: String,
}

#[derive(Debug, Default, Deserialize)]
struct RawPage {
    #[serde(default)]
    word: String,
    #[serde(default)]
    pos: String,
    #[serde(default, deserialize_with = "etymology_number")]
    etymology_number: Option<u32>,
    #[serde(default)]
    etymology_templates: Vec<RawEtymTemplate>,
    #[serde(default)]
    senses: Vec<RawSense>,
    #[serde(default)]
    descendants: Vec<RawDescendant>,
    #[serde(default)]
    derived: Vec<RawTerm>,
}

/// Odin kod dlja vsjeh vremjen latinskogo i grjeczeskogo jazyka.
fn plain_lang(code: &str) -> &str {
    let code = code.trim().split(',').next().unwrap_or("");
    match code {
        "LL." | "ML." | "NL." | "EL." | "VL." | "CL." | "RL." => "la",
        _ if code.starts_with("la-") => "la",
        _ if code.starts_with("grc-") || code == "gkm" => "grc",
        "zlw-opl" | "zlw-mpl" => "zlw-opl",
        _ => code,
    }
}

fn is_lang_code(text: &str) -> bool {
    (2..=12).contains(&text.len())
        && text
            .chars()
            .all(|c| c.is_ascii_alphabetic() || c == '-' || c == '.')
}

/// Bjez znakov udarjenijego i dolgosti, ktoryh njet v zaglavju stranicy.
pub fn title_key(lang: &str, form: &str) -> String {
    let form = form.trim();
    if lang == PSL {
        return normalize_psl(form);
    }
    // Latinskij i sjerbohorvatskij slovarj znaczet dolgost i ton nad glasnymi
    // i `r`; grjeczeskij toljko dolgost; pismo Slavjan toljko udarjenije.
    let latin = matches!(lang, "la" | "sh" | "ang" | "enm");
    let mut base = ' ';
    form.trim_start_matches('*')
        .nfd()
        .filter(move |&c| {
            if !('\u{0300}'..='\u{036F}').contains(&c) {
                base = c;
                return !matches!(c, '\u{0951}' | '\u{0952}');
            }
            let letter = base.to_ascii_lowercase();
            let vowel = matches!(letter, 'a' | 'e' | 'i' | 'o' | 'u' | 'y' | 'r');
            let length = matches!(c, '\u{0304}' | '\u{0306}');
            let tone = length
                || matches!(
                    c,
                    '\u{0300}' | '\u{0301}' | '\u{0302}' | '\u{030F}' | '\u{0311}'
                );
            let cyrillic = ('\u{0400}'..='\u{052F}').contains(&base);
            !match lang {
                "grc" => length,
                _ if latin => vowel && tone,
                _ => cyrillic && tone && !(base == 'и' && c == '\u{0306}'),
            }
        })
        .map(|c| match c {
            '’' | '\u{02BC}' => '\'',
            c => c,
        })
        .nfc()
        .collect()
}

/// Argument szablona: `grc:ὄψ<id:voice><ety:inh<ine-pro:*wekʷ->>`.
struct Arg {
    term: Option<Term>,
    /// Prjedki, vlozzenyje v argument.
    nested: Vec<Link>,
}

/// Dijelit tekst na golovu i mjetki `<...>` s uczetom vlozzenosti.
fn modifiers(text: &str) -> (&str, Vec<&str>) {
    let Some(open) = text.find('<') else {
        return (text, Vec::new());
    };
    let (head, rest) = text.split_at(open);
    let mut out = Vec::new();
    let mut depth = 0usize;
    let mut start = 0usize;
    for (at, c) in rest.char_indices() {
        match c {
            '<' => {
                if depth == 0 {
                    start = at + 1;
                }
                depth += 1;
            }
            '>' => {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    out.extend(rest.get(start..at));
                }
            }
            _ => {}
        }
    }
    (head, out)
}

fn plain_form(text: &str) -> String {
    // `[[a|b]]` pokazuje b, no vedet na a.
    let mut out = String::new();
    let mut rest = text;
    while let Some((before, after)) = rest.split_once("[[") {
        out.push_str(before);
        let (link, tail) = after.split_once("]]").unwrap_or((after, ""));
        out.push_str(link.split('|').next().unwrap_or(link));
        rest = tail;
    }
    out.push_str(rest);
    let out = out.split(['#', '^']).next().unwrap_or("").trim();
    // `(ars) medicina` jest stranica `medicina`.
    let out = match out.strip_prefix('(').and_then(|r| r.split_once(')')) {
        Some((_, rest)) if !rest.trim().is_empty() => rest.trim(),
        _ => out,
    };
    // Iz njeskoljkih napisanij pjervoje jest glavno.
    let out = out
        .split([',', ';', '/', '~'])
        .map(str::trim)
        .find(|w| !w.is_empty())
        .unwrap_or("");
    let bare: String = out
        .chars()
        .filter(|c| !matches!(c, '\u{200B}'..='\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2060}'))
        .collect();
    let out = bare.as_str();
    // Mnogo slov ili zapisj programmy nje jesut slovo.
    if out.contains(['[', ']', '{', '=', '\n']) {
        return String::new();
    }
    out.to_owned()
}

fn parse_arg(text: &str, own: &str) -> Arg {
    let (head, marks) = modifiers(text);
    let (lang, form) = match head.split_once(':') {
        Some((code, form)) if is_lang_code(code) => (plain_lang(code), form),
        _ => (own, head),
    };
    let form = plain_form(form);
    let mut id = None;
    let mut nested = Vec::new();
    for mark in marks {
        if let Some(value) = mark.strip_prefix("id:") {
            id = Some(value.to_owned());
        } else if let Some(value) = mark.strip_prefix("ety:") {
            let (kind, inner) = modifiers(value);
            let Some(rel) = relation(kind.trim()) else {
                continue;
            };
            if let Some(first) = inner.first() {
                let arg = parse_arg(first, lang);
                nested.extend(arg.term.map(|to| Link { rel, to }));
                nested.extend(arg.nested);
            }
        }
    }
    let known = !form.is_empty() && form != "-" && form != "?";
    Arg {
        term: known.then(|| Term {
            lang: lang.to_owned(),
            form,
            id,
        }),
        nested,
    }
}

/// Otnoszenije, ktoroje nazyvajet szablon ili kljuczevoje slovo `ety`.
fn relation(name: &str) -> Option<Rel> {
    Some(match name {
        "inh" | "inh+" => Rel::Inherited,
        "bor" | "bor+" | "lbor" | "lbor+" | "slbor" | "ubor" | "ubor+" | "obor" | "abor"
        | "learned borrowing" | "sl" | "psm" | "translit" | "transliteration" => Rel::Borrowed,
        "der" | "der+" | "uder" | "from" => Rel::Derived,
        _ => return None,
    })
}

fn formation(name: &str) -> bool {
    matches!(
        name,
        "af" | "affix"
            | "univ"
            | "univerbation"
            | "deverbal"
            | "denominal"
            | "denom"
            | "nom"
            | "nominalization"
            | "bf"
            | "back-formation"
            | "backform"
            | "clipping"
            | "clip"
            | "ellipsis"
            | "ellip"
            | "abbr"
            | "abbrev"
            | "blend"
            | "com"
            | "compound"
            | "com+"
            | "rdp"
            | "redup"
            | "vrd"
            | "vrddhi"
    )
}

/// Czi szablon skladajet njeskoljko czastjej, a nje nazyvajet odin istocznik.
fn joins(name: &str) -> bool {
    matches!(
        name,
        "af" | "affix" | "univ" | "univerbation" | "blend" | "com" | "compound" | "com+"
    )
}

/// Vozrast jazyka: prajazyk, pisjmjennaja starina, sjegodnja.
pub fn age(lang: &str) -> u8 {
    const OLD: &[&str] = &[
        "la", "grc", "sa", "cu", "orv", "ang", "enm", "goh", "gmh", "gml", "osx", "odt", "dum",
        "fro", "frm", "xno", "non", "got", "akk", "hbo", "arc", "ota", "sga", "peo", "pal", "phn",
        "itc-ola", "ltc", "och", "roa-oit",
    ];
    if lang.ends_with("-pro") {
        0
    } else if OLD.contains(&lang) || (family(lang) == "sla" && lang.len() > 3) {
        1
    } else {
        2
    }
}

/// Czi mozze jedno slovo prodolzzatj drugoje: starszeje nje idet iz mladszego, i
/// slavjanskoje slovo nje stoit za njeslavjanskim, jesli stranica togo nje kazzet.
fn precedes(older: &Link, younger: &str) -> bool {
    let (from, to) = (younger, older.to.lang.as_str());
    age(to) <= age(from) && (family(to) != "sla" || family(from) == "sla")
}

pub fn is_affix(form: &str) -> bool {
    form.trim_start_matches('*').starts_with('-') || form.ends_with('-')
}

/// Praindoeuropskij korjenj piszet sja s czertoju na konci (`*weyd-`), no on
/// jest osnova, a nje pristavka.
fn is_bound(term: &Term) -> bool {
    is_affix(&term.form) && (term.lang != PIE || term.form.trim_start_matches('*').starts_with('-'))
}

fn positional(t: &RawEtymTemplate) -> Vec<(usize, &str)> {
    let mut args: Vec<(usize, &str)> = t
        .args
        .iter()
        .filter_map(|(k, v)| Some((k.parse().ok()?, v.as_str()?)))
        .filter(|(n, v)| *n > 1 && !v.trim().is_empty())
        .collect();
    args.sort_unstable();
    args
}

/// Vsjo, czto szablony odnoj stranicy kazzut o jej istoczniku.
#[derive(Default)]
struct Reading {
    lineage: Vec<Link>,
    bases: Vec<Term>,
    affixes: Vec<String>,
    built_first: bool,
    deep: Vec<String>,
    ids: Vec<String>,
    /// Naczalo sja drugoje objasnjenije; put idet po pjervom.
    rival: bool,
    /// Praindoeuropskije osnovy v rozborje mladszego slovogo.
    far: Vec<Term>,
}

impl Reading {
    fn ancestor(&mut self, rel: Rel, arg: Arg) {
        for link in arg
            .term
            .map(|to| Link { rel, to })
            .into_iter()
            .chain(arg.nested)
        {
            if is_bound(&link.to) {
                continue;
            }
            let same = |l: &Link| {
                l.to.lang == link.to.lang
                    && title_key(&l.to.lang, &l.to.form) == title_key(&l.to.lang, &link.to.form)
            };
            // Prajazyk nje mozzet imjetj istocznik v jazyku potomkov.
            let backwards = self
                .lineage
                .last()
                .is_some_and(|l| age(&l.to.lang) == 0 && age(&link.to.lang) > 0);
            if self.rival || backwards || self.lineage.iter().any(same) {
                continue;
            }
            // Praindoeuropskij jest konjec puti. Mladszij prajazyk posle njego
            // stoit pjerjed nim, a vtoraja forma togo zze jazyka naczinajet
            // drugoje objasnjenije.
            let ends = self.lineage.iter().rposition(|l| l.to.lang != PIE);
            let after_pie = self.lineage.last().is_some_and(|l| l.to.lang == PIE);
            if after_pie && link.to.lang != PIE {
                self.rival = self.lineage.iter().any(|l| l.to.lang == link.to.lang);
                if !self.rival {
                    self.lineage.insert(ends.map_or(0, |i| i + 1), link);
                }
            } else {
                self.lineage.push(link);
            }
        }
    }

    /// Pjervyj rozbor slovogo; pozdnjejszije jesut povtorjenija.
    fn parts(&mut self, own: &str, parts: Vec<Arg>) {
        if !self.bases.is_empty() {
            return;
        }
        if self.lineage.is_empty() {
            self.built_first = true;
        }
        for part in parts {
            let nested = part.nested;
            let Some(term) = part.term else { continue };
            if is_bound(&term) {
                self.affixes.push(term.form);
            } else if term.lang == PIE && own != PIE {
                // Svoj rozbor stranicy jest blizzszij, czem praindoeuropskij.
                self.far.push(term);
            } else {
                self.bases.push(term);
                if self.built_first && self.bases.len() == 1 {
                    self.lineage.extend(nested);
                }
            }
        }
    }
}

fn read_templates(own: &str, templates: &[RawEtymTemplate]) -> Reading {
    let mut out = Reading::default();
    for t in templates {
        let name = t.name.as_str();
        let args = positional(t);
        if let Some(rel) = relation(name) {
            let mut args = args.into_iter();
            let Some((_, lang)) = args.next() else {
                continue;
            };
            let lang = plain_lang(lang);
            // Tretij argument jest stranica, czetvjertyj toljko vid.
            let word = args.next().map_or("", |(_, w)| w);
            let mut arg = parse_arg(word, lang);
            if arg.term.is_none() && rel != Rel::Derived {
                arg.term = Some(Term {
                    lang: lang.to_owned(),
                    form: String::new(),
                    id: None,
                });
            }
            if let (Some(term), Some(id)) = (&mut arg.term, t.arg_str("id")) {
                term.id.get_or_insert_with(|| id.to_owned());
            }
            out.ancestor(rel, arg);
            continue;
        }
        match name {
            "ety" | "etymon" => {
                out.ids.extend(t.arg_str("id").map(str::to_owned));
                let mut kind = "";
                let mut parts: Vec<Arg> = Vec::new();
                let mut surface = false;
                for (_, value) in args {
                    if let Some(word) = value.strip_prefix(':') {
                        kind = word.split('<').next().unwrap_or(word);
                        surface = kind == "afeq";
                        continue;
                    }
                    let arg = parse_arg(value, own);
                    if let Some(rel) = relation(kind) {
                        out.ancestor(rel, arg);
                    } else if formation(kind) || surface {
                        parts.push(arg);
                    }
                }
                if !parts.is_empty() {
                    out.parts(own, parts);
                }
            }
            "root" | "PIE root" => {
                let mut args = args.into_iter();
                let native = args.next().is_some_and(|(_, code)| code == own);
                if native {
                    // Sanskritskaja stranica nazyvajet svoj korjenj: `विद्`.
                    let bases: Vec<Term> = args
                        .by_ref()
                        .filter_map(|(_, v)| parse_arg(v, own).term)
                        .collect();
                    if out.bases.is_empty() && !bases.is_empty() {
                        out.built_first = true;
                        out.bases = bases;
                    }
                }
                for (_, value) in args {
                    let form = value.split('<').next().unwrap_or(value);
                    if let Some(form) = form.strip_prefix('*') {
                        out.deep.push(form.to_owned());
                    }
                }
            }
            "etymid" => out.ids.extend(t.arg_str("2").map(str::to_owned)),
            _ => {
                let bare = |v: &str| parse_arg(v, own);
                // Pustoje mjesto tozze jest mjesto: `{{suffix|en||ium}}`.
                let last = t
                    .args
                    .keys()
                    .filter_map(|k| k.parse::<usize>().ok())
                    .max()
                    .unwrap_or(0);
                let kind = match name {
                    "surf" | "surface analysis" | "af+" => "af",
                    "prefix" | "pre" => "prefix",
                    "suffix" | "suf" => "suffix",
                    "confix" => "confix",
                    n if formation(n) => "af",
                    _ => continue,
                };
                // `{{deverbal|sla-pro|*zapadati||to decline}}` nazyvajet odno
                // slovo; dalje stojat jego vid i toljkovanije.
                let args = if formation(name) && !joins(name) {
                    args.into_iter().filter(|(n, _)| *n < 4).take(1).collect()
                } else {
                    args
                };
                let parts: Vec<Arg> = args
                    .iter()
                    .map(|(n, value)| {
                        let mut arg = bare(value);
                        if let Some(term) = &mut arg.term {
                            let slot = n - 1;
                            if let Some(code) = t.arg_str(&format!("lang{slot}")) {
                                plain_lang(code).clone_into(&mut term.lang);
                            }
                            if let Some(id) = t.arg_str(&format!("id{slot}")) {
                                term.id.get_or_insert_with(|| id.to_owned());
                            }
                            let prefix = (kind == "prefix" && (*n < last || last == 2))
                                || (kind == "confix" && *n == 2);
                            let suffix = (kind == "suffix" && *n > 2)
                                || (kind == "confix" && *n > 2 && *n == last);
                            if prefix && !term.form.ends_with('-') {
                                term.form.push('-');
                            }
                            if suffix && !term.form.starts_with('-') {
                                term.form.insert(0, '-');
                            }
                        }
                        arg
                    })
                    .collect();
                if !parts.is_empty() {
                    out.parts(own, parts);
                }
            }
        }
    }
    out.deep.extend(
        out.far
            .iter()
            .map(|t| t.form.trim_start_matches('*').to_owned()),
    );
    if out.lineage.is_empty() && out.bases.is_empty() {
        out.lineage.extend(out.far.first().map(|to| Link {
            rel: Rel::Derived,
            to: to.clone(),
        }));
    }
    out
}

fn collect_descendants(
    nodes: &[RawDescendant],
    from: &Term,
    borrowed: bool,
    out: &mut Vec<(Term, Link)>,
) {
    for node in nodes {
        let code = plain_lang(&node.lang_code);
        let tagged = |tag: &str| {
            node.raw_tags
                .iter()
                .chain(&node.tags)
                .any(|t| t.contains(tag))
        };
        let loan = borrowed || tagged("borrowed");
        let word = plain_form(node.word.as_deref().unwrap_or(""));
        let next = if word.is_empty() || code.is_empty() {
            None
        } else {
            let term = Term {
                lang: code.to_owned(),
                form: word,
                id: None,
            };
            let rel = if tagged("borrowed") {
                Rel::Borrowed
            } else if tagged("derived") || tagged("reshaped") {
                Rel::Derived
            } else {
                Rel::Inherited
            };
            if !tagged("uncertain") {
                out.push((
                    term.clone(),
                    Link {
                        rel,
                        to: from.clone(),
                    },
                ));
            }
            Some(term)
        };
        collect_descendants(&node.descendants, next.as_ref().unwrap_or(from), loan, out);
    }
}

type Listed = Vec<(Term, Link)>;

/// Kod i imja jazyka iz gotovogo tjeksta szablona: `fro` iz `Old French vision`.
fn language_name(t: &RawEtymTemplate) -> Option<(String, String)> {
    let (code, form, shown) = match t.name.as_str() {
        "cog" | "ncog" => ("1", "2", "3"),
        name if relation(name).is_some() => ("2", "3", "4"),
        _ => return None,
    };
    let text = t.expansion.as_deref()?;
    let form = [shown, form]
        .into_iter()
        .filter_map(|key| t.arg_str(key))
        .find(|f| !f.is_empty() && text.contains(*f))?;
    let before = text.split(form).next()?;
    let name = before.rsplit(" from ").next()?.trim_matches([' ', '*']);
    let titled = !name.is_empty()
        && name.split(' ').all(|w| {
            w.starts_with(char::is_uppercase) && w.chars().all(|c| c.is_alphabetic() || c == '-')
        });
    titled.then(|| {
        (
            plain_lang(t.arg_str(code).unwrap_or("")).to_owned(),
            name.to_owned(),
        )
    })
}

fn read_page(lang: &str, line: &str) -> Option<(Page, Listed)> {
    let raw: RawPage = serde_json::from_str(line).ok()?;
    let variant = raw
        .senses
        .iter()
        .flat_map(|s| s.alt_of.iter().chain(&s.form_of))
        .map(|f| f.word.clone())
        .find(|w| !w.trim().is_empty());
    let all_forms = !raw.senses.is_empty()
        && raw
            .senses
            .iter()
            .all(|s| !s.alt_of.is_empty() || !s.form_of.is_empty());
    let mut read = read_templates(lang, &raw.etymology_templates);
    if read.lineage.is_empty()
        && read.bases.is_empty()
        && all_forms
        && let Some(form) = variant
    {
        read.lineage.push(Link {
            rel: Rel::Variant,
            to: Term {
                lang: lang.to_owned(),
                form: plain_form(&form),
                id: None,
            },
        });
    }
    let gloss = raw
        .senses
        .iter()
        .filter_map(|s| s.glosses.last())
        .find(|g| !g.trim().is_empty())
        .cloned()
        .unwrap_or_default();
    let mut senses: Vec<String> = Vec::new();
    if !all_forms && (lang == PSL || SLAVIC.contains(&lang)) {
        for alternative in raw
            .senses
            .iter()
            .flat_map(|s| &s.glosses)
            .flat_map(|g| slovnik_ling::gloss_alternatives(g))
        {
            if senses.len() < 16 && !senses.contains(&alternative) {
                senses.push(alternative);
            }
        }
    }
    let own = Term {
        lang: lang.to_owned(),
        form: raw.word.clone(),
        id: read.ids.first().cloned(),
    };
    let mut listed = Vec::new();
    collect_descendants(&raw.descendants, &own, false, &mut listed);
    for word in &raw.derived {
        let form = plain_form(&word.word);
        if !form.is_empty() && !is_affix(&form) && !is_affix(&raw.word) {
            listed.push((
                Term {
                    lang: lang.to_owned(),
                    form,
                    id: None,
                },
                Link {
                    rel: Rel::Built,
                    to: own.clone(),
                },
            ));
        }
    }
    Some((
        Page {
            lang: lang.to_owned(),
            word: raw.word,
            pos: canonical_pos(&raw.pos).to_owned(),
            number: raw.etymology_number,
            gloss,
            ids: read.ids,
            lineage: read.lineage,
            bases: read.bases,
            affixes: read.affixes,
            built_first: read.built_first,
            deep: read.deep,
            form: all_forms,
            names: raw
                .etymology_templates
                .iter()
                .filter_map(language_name)
                .collect(),
            senses,
        },
        listed,
    ))
}

/// Odin szag putjego ot slovogo k korjenju.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PathStep {
    pub rel: Rel,
    pub lang: String,
    pub form: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub affixes: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Inherited,
    Borrowed,
    Unknown,
}

impl Kind {
    /// Praslavjanskoje slovo jest nasljedovano, daze jesli dalje njet nicz.
    pub fn max_known(self) -> Self {
        match self {
            Self::Unknown => Self::Inherited,
            known => known,
        }
    }
}

/// Korjenj odnoj svobodnoj czasti slovogo i put k njemu.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Origin {
    pub kind: Kind,
    /// `jazyk:forma`; pusto, jesli korjenj jest njeizvjestnyj.
    pub root: String,
    pub path: Vec<PathStep>,
    /// Indojevropjejskije korni pod korjenjem.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub deep: BTreeSet<String>,
    /// Istocznik nje rozliczil omonimov.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub ambiguous: bool,
}

#[derive(Debug, Default)]
pub struct Graph {
    pages: Vec<Page>,
    index: HashMap<(String, String), Vec<usize>>,
    /// Slovo -> stranicy, ktoryje nazyvajut jega svojim potomkom.
    listed: HashMap<(String, String), Vec<Link>>,
    /// Slovo bjez svojej stranicy -> czto za nim stavjat drugije stranicy:
    /// `de:Gruppe` -> `it:gruppo`.
    follows: HashMap<(String, String), Vec<(Link, u32)>>,
    /// Kod jazyka -> jego anglijskije imjena v tjekstje istocznikov.
    names: BTreeMap<String, BTreeMap<String, u32>>,
}

const LONGEST_PATH: usize = 24;

impl Graph {
    pub fn load(dumps: &Path) -> Result<Self, CompileError> {
        let mut graph = Self::default();
        for (lang, file) in DUMPS {
            let path = dumps.join(file);
            if !path.exists() {
                continue;
            }
            let io = |source| CompileError::Io {
                path: path.display().to_string(),
                source,
            };
            let mut lines =
                BufReader::with_capacity(1 << 20, File::open(&path).map_err(io)?).lines();
            loop {
                let batch: Vec<String> = lines
                    .by_ref()
                    .take(1 << 15)
                    .collect::<Result<_, _>>()
                    .map_err(io)?;
                if batch.is_empty() {
                    break;
                }
                let read: Vec<Option<(Page, Listed)>> =
                    batch.par_iter().map(|line| read_page(lang, line)).collect();
                for (page, listed) in read.into_iter().flatten() {
                    graph.add(page, listed);
                }
            }
        }
        Ok(graph)
    }

    fn add(&mut self, mut page: Page, listed: Listed) {
        for (code, name) in std::mem::take(&mut page.names) {
            *self.names.entry(code).or_default().entry(name).or_default() += 1;
        }
        let at = self.pages.len();
        for (link, next) in page.lineage.iter().zip(page.lineage.iter().skip(1)) {
            let own = |t: &Term| (t.lang.clone(), title_key(&t.lang, &t.form));
            if link.to.form.is_empty()
                || next.to.form.is_empty()
                || next.rel == Rel::Variant
                || !precedes(next, &link.to.lang)
                || own(&link.to) == own(&next.to)
            {
                continue;
            }
            let known = self.follows.entry(own(&link.to)).or_default();
            let to = own(&next.to);
            match known.iter_mut().find(|(l, _)| own(&l.to) == to) {
                Some((_, n)) => *n += 1,
                None => known.push((next.clone(), 1)),
            }
        }
        self.index
            .entry((page.lang.clone(), title_key(&page.lang, &page.word)))
            .or_default()
            .push(at);
        self.pages.push(page);
        for (word, link) in listed {
            let links = self
                .listed
                .entry((word.lang.clone(), title_key(&word.lang, &word.form)))
                .or_default();
            if links.len() < 8 && !links.contains(&link) {
                links.push(link);
            }
        }
    }

    /// Najczastszeje imja kazzdogo jazyka.
    pub fn language_names(&self) -> impl Iterator<Item = (&str, &str)> {
        self.names.iter().filter_map(|(code, names)| {
            let (name, _) = names
                .iter()
                .max_by_key(|(name, n)| (**n, std::cmp::Reverse(*name)))?;
            Some((code.as_str(), name.as_str()))
        })
    }

    pub fn pages(&self) -> &[Page] {
        &self.pages
    }

    pub fn find(&self, lang: &str, word: &str) -> &[usize] {
        self.index
            .get(&(lang.to_owned(), title_key(lang, word)))
            .map_or(&[], Vec::as_slice)
    }

    /// Svobodnyje czasti slovogo, ktoroje stranica rozbirajet v svojem jazyku.
    pub fn parts(&self, page: usize) -> Vec<String> {
        self.pages
            .get(page)
            .filter(|p| p.built_first)
            .map(|p| p.bases.iter().map(|b| b.form.clone()).collect())
            .unwrap_or_default()
    }

    /// Slovo, czjeju formoju jest sja stranica.
    pub fn variant_of(&self, page: usize) -> Option<usize> {
        let link = self.pages.get(page)?.lineage.first()?;
        (link.rel == Rel::Variant)
            .then(|| self.resolve(&link.to, Some(page)))?
            .map(|(i, _)| i)
    }

    /// Jedinstvenaja osnova slovogo, postrojenogo v svojem jazyku.
    pub fn base(&self, page: usize) -> Option<usize> {
        let p = self.pages.get(page)?;
        let [base] = p.bases.as_slice() else {
            return None;
        };
        Some(self.resolve(base, Some(page))?.0)
    }

    /// Stranica, ktoruju znaczit ssylka, i czi byla ona dvusmyslna.
    fn resolve(&self, term: &Term, from: Option<usize>) -> Option<(usize, bool)> {
        let found = self.find(&term.lang, &term.form);
        let page = |i: usize| self.pages.get(i);
        if let Some(id) = &term.id
            && let Some(&i) = found
                .iter()
                .find(|&&i| page(i).is_some_and(|p| p.ids.contains(id)))
        {
            return Some((i, false));
        }
        let numbers: BTreeSet<Option<u32>> = found
            .iter()
            .filter_map(|&i| page(i))
            .filter(|p| !is_affix(&p.word))
            .map(|p| p.number)
            .collect();
        let says = |p: &Page| -> u8 {
            let variant = p.lineage.first().is_some_and(|l| l.rel == Rel::Variant);
            match (variant, p.lineage.is_empty() && p.bases.is_empty()) {
                (false, false) => 2,
                (false, true) => 1,
                (true, _) => 0,
            }
        };
        found
            .iter()
            .copied()
            .filter(|&i| Some(i) != from)
            .filter_map(|i| page(i).map(|p| (i, p)))
            .max_by_key(|(i, p)| (says(p), std::cmp::Reverse((p.number, *i))))
            .map(|(i, _)| (i, numbers.len() > 1))
    }

    /// Vsje korni stranicy: odin, a u slozzenogo slovogo po odinomu na czastj.
    pub fn origins(&self, page: usize) -> Vec<Origin> {
        let Some(p) = self.pages.get(page) else {
            return Vec::new();
        };
        let start = vec![PathStep {
            rel: Rel::Variant,
            lang: p.lang.clone(),
            form: p.word.clone(),
            affixes: Vec::new(),
        }];
        let mut out = Vec::new();
        self.walk(
            page,
            start,
            BTreeSet::from([page]),
            &[],
            Vec::new(),
            false,
            &mut out,
        );
        let mut seen = BTreeSet::new();
        out.into_iter()
            .map(|walk| self.settle(walk))
            .filter(|o| seen.insert(o.root.clone()))
            .collect()
    }

    #[allow(clippy::too_many_arguments)]
    fn walk(
        &self,
        at: usize,
        path: Vec<PathStep>,
        seen: BTreeSet<usize>,
        rest: &[Link],
        mut deep: Vec<(usize, String)>,
        ambiguous: bool,
        out: &mut Vec<Walk>,
    ) {
        let Some(page) = self.pages.get(at) else {
            return;
        };
        // Slozzenoje slovo nazyvajet korni vsjeh czastjej razom.
        if page.bases.len() < 2 {
            deep.extend(page.deep.iter().map(|d| (path.len(), d.clone())));
        }
        if path.len() >= LONGEST_PATH {
            out.push(Walk {
                path,
                deep,
                ambiguous,
            });
            return;
        }
        if page.built_first && !page.bases.is_empty() {
            // `под` + `класть` jest slovo s pristavkoju, a nje slozzenije.
            let (bases, prefixes): (Vec<&Term>, Vec<&Term>) =
                page.bases.iter().partition(|b| !self.is_function_word(b));
            let (bases, prefixes) = if bases.is_empty() {
                (page.bases.iter().collect(), Vec::new())
            } else {
                (bases, prefixes)
            };
            let affixes: Vec<String> = prefixes
                .iter()
                .map(|p| format!("{}-", p.form))
                .chain(page.affixes.iter().cloned())
                .collect();
            let single = bases.len() == 1;
            for base in bases {
                let step = PathStep {
                    rel: Rel::Built,
                    lang: base.lang.clone(),
                    form: base.form.clone(),
                    affixes: affixes.clone(),
                };
                let rest: &[Link] = if single { &page.lineage } else { &[] };
                self.enter(
                    at,
                    base,
                    step,
                    &path,
                    &seen,
                    rest,
                    deep.clone(),
                    ambiguous,
                    out,
                );
            }
            return;
        }
        let own;
        let chain: &[Link] = if !page.lineage.is_empty() {
            &page.lineage
        } else if !rest.is_empty() {
            rest
        } else if !page.bases.is_empty() {
            &[]
        } else {
            own = if is_affix(&page.word) {
                Vec::new()
            } else {
                self.listed_links(&page.lang, &page.word, &path, &seen)
            };
            &own
        };
        let Some((link, rest)) = chain.split_first() else {
            out.push(Walk {
                path,
                deep,
                ambiguous,
            });
            return;
        };
        let step = PathStep {
            rel: link.rel,
            lang: link.to.lang.clone(),
            form: link.to.form.clone(),
            affixes: Vec::new(),
        };
        self.enter(at, &link.to, step, &path, &seen, rest, deep, ambiguous, out);
    }

    /// Kto nazyvajet sju stranicu svojim potomkom, jesli ona sama molczit.
    fn listed_links(
        &self,
        lang: &str,
        word: &str,
        path: &[PathStep],
        seen: &BTreeSet<usize>,
    ) -> Vec<Link> {
        let Some(links) = self.listed.get(&(lang.to_owned(), title_key(lang, word))) else {
            return Vec::new();
        };
        links
            .iter()
            .filter(|l| l.rel == Rel::Built || precedes(l, lang))
            // Za praindoeuropskim slovom stoit toljko praindoeuropskoje.
            .filter(|l| lang != PIE || l.to.lang == PIE)
            .filter(|l| {
                self.resolve(&l.to, None)
                    .is_none_or(|(i, _)| !seen.contains(&i))
                    && !path
                        .iter()
                        .any(|s| s.lang == l.to.lang && s.form == l.to.form)
            })
            // Darovatjelj ili prjedok jest siljnjejszij, czem spisok proizvodnyh.
            .min_by_key(|l| l.rel == Rel::Built)
            .cloned()
            .into_iter()
            .collect()
    }

    fn is_function_word(&self, term: &Term) -> bool {
        let found = self.find(&term.lang, &term.form);
        !found.is_empty()
            && found
                .iter()
                .filter_map(|&i| self.pages.get(i))
                .all(|p| matches!(p.pos.as_str(), "prep" | "particle" | "conj" | "affix"))
    }

    /// Dalsze slova bjez svojej stranicy: prjedok, ktoryj sam nazyvajet jega
    /// potomkom, a inacze to, czto stavjat za nim drugije stranicy.
    fn beyond(&self, term: &Term, path: &[PathStep], seen: &BTreeSet<usize>) -> Option<Link> {
        if term.form.is_empty() || is_affix(&term.form) || term.lang == PIE {
            return None;
        }
        self.listed_links(&term.lang, &term.form, path, seen)
            .into_iter()
            .find(|l| l.rel != Rel::Built)
            .or_else(|| self.following(term, path).cloned())
    }

    /// Czto drugije stranicy stavjat za slovom, ktoroje svojej nje imjet.
    fn following(&self, term: &Term, path: &[PathStep]) -> Option<&Link> {
        self.follows
            .get(&(term.lang.clone(), title_key(&term.lang, &term.form)))?
            .iter()
            .filter(|(l, _)| {
                let key = title_key(&l.to.lang, &l.to.form);
                !path
                    .iter()
                    .any(|s| s.lang == l.to.lang && title_key(&s.lang, &s.form) == key)
            })
            .max_by_key(|(l, n)| (*n, std::cmp::Reverse(&l.to)))
            .map(|(l, _)| l)
    }

    #[allow(clippy::too_many_arguments)]
    fn enter(
        &self,
        from: usize,
        term: &Term,
        step: PathStep,
        path: &[PathStep],
        seen: &BTreeSet<usize>,
        rest: &[Link],
        deep: Vec<(usize, String)>,
        ambiguous: bool,
        out: &mut Vec<Walk>,
    ) {
        let mut path = path.to_vec();
        path.push(step);
        let found = self
            .resolve(term, Some(from))
            .filter(|(i, _)| !seen.contains(i));
        match found {
            Some((next, unsure)) => {
                let mut seen = seen.clone();
                seen.insert(next);
                self.walk(next, path, seen, rest, deep, ambiguous || unsure, out);
            }
            None => match rest.split_first() {
                Some((link, rest)) if path.len() < LONGEST_PATH => {
                    let step = PathStep {
                        rel: link.rel,
                        lang: link.to.lang.clone(),
                        form: link.to.form.clone(),
                        affixes: Vec::new(),
                    };
                    self.enter(
                        from, &link.to, step, &path, seen, rest, deep, ambiguous, out,
                    );
                }
                _ => match self.beyond(term, &path, seen) {
                    Some(link) if path.len() < LONGEST_PATH => {
                        let step = PathStep {
                            rel: link.rel,
                            lang: link.to.lang.clone(),
                            form: link.to.form.clone(),
                            affixes: Vec::new(),
                        };
                        self.enter(from, &link.to, step, &path, seen, &[], deep, ambiguous, out);
                    }
                    _ => out.push(Walk {
                        path,
                        deep,
                        ambiguous,
                    }),
                },
            },
        }
    }

    fn settle(&self, walk: Walk) -> Origin {
        let mut path = walk.path;
        if let Some(end) = path.iter().position(|s| s.lang == PIE) {
            let more = path.iter().skip(end).take_while(|s| s.lang == PIE).count();
            path.truncate(end + more);
        }
        path.dedup_by(|b, a| {
            a.lang == b.lang && title_key(&a.lang, &a.form) == title_key(&b.lang, &b.form)
        });
        let start = path.first().map_or("", |s| s.lang.as_str()).to_owned();
        let moved = path.iter().skip(1).any(|s| s.rel != Rel::Variant);
        let slavic = path
            .iter()
            .rposition(|s| s.lang == PSL && !s.form.is_empty());
        let attested = path.iter().rposition(|s| {
            !s.form.is_empty() && !s.form.starts_with('*') && !s.lang.ends_with("-pro")
        });
        let last = slavic.or(attested);
        // Stranica pjerjed korjenjem nazyvajet i korni svojih pristavok: vjerno
        // toljko to, czto kazzet sam korjenj ili jego prjedki.
        let named = |past: bool| -> BTreeSet<String> {
            walk.deep
                .iter()
                .filter(|(at, _)| !past || last.is_some_and(|l| *at > l))
                .map(|(_, f)| title_key(PIE, f))
                .filter(|f| self.is_root(f))
                .collect()
        };
        let mut deep = named(true);
        let in_path = path.iter().any(|s| s.lang == PIE);
        if deep.is_empty() && !in_path {
            let early = named(false);
            if early.len() == 1 {
                deep = early;
            }
        }
        deep.extend(
            path.iter()
                .filter(|s| s.lang == PIE)
                .map(|s| title_key(PIE, &s.form))
                .filter(|f| self.is_root(f)),
        );
        let root = last.and_then(|i| path.get(i));
        let kind = match root {
            _ if !moved => Kind::Unknown,
            None => Kind::Unknown,
            Some(r) if r.lang == PSL => Kind::Inherited,
            Some(r) if r.lang == start => {
                // Dalje svojego jazyka put toljko do prajazyka: nasljedovano.
                if path.iter().any(|s| s.lang.ends_with("-pro")) {
                    Kind::Inherited
                } else {
                    Kind::Unknown
                }
            }
            Some(r) if family(&r.lang) == family(&start) => Kind::Inherited,
            Some(_) => Kind::Borrowed,
        };
        Origin {
            kind,
            root: root
                .map(|r| format!("{}:{}", r.lang, title_key(&r.lang, &r.form)))
                .unwrap_or_default(),
            path,
            deep,
            ambiguous: walk.ambiguous,
        }
    }

    fn is_root(&self, form: &str) -> bool {
        self.find(PIE, form)
            .iter()
            .filter_map(|&i| self.pages.get(i))
            .any(|p| p.word.ends_with('-'))
    }
}

/// Jazyki, mezz ktorymi put jest nasljedovanije, a nje zaimstvovanije.
pub fn family(lang: &str) -> &str {
    match lang {
        _ if SLAVIC.contains(&lang) => "sla",
        "sk" | "sl" | "mk" | "hsb" | "dsb" | "csb" | "rue" | "pox" | "szl" => "sla",
        _ if ["zle-", "zlw-", "zls-"].iter().any(|b| lang.starts_with(b)) => "sla",
        "ang" | "enm" | "en" => "en",
        other => other,
    }
}

struct Walk {
    path: Vec<PathStep>,
    /// Glubokij korenj i dolgota putjego, gdje stranica jega nazvala.
    deep: Vec<(usize, String)>,
    ambiguous: bool,
}

#[derive(Serialize)]
struct Line<'a> {
    lang: &'a str,
    word: &'a str,
    pos: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    number: Option<u32>,
    gloss: &'a str,
    form: bool,
    sourced: bool,
    origins: Vec<Origin>,
}

/// Piszet korjenj i put kazzdoj stranicy, po odinoj na strocku.
pub fn emit_origins(graph: &Graph, out: &Path) -> Result<String, CompileError> {
    use std::io::Write as _;
    let io = |source| CompileError::Io {
        path: out.display().to_string(),
        source,
    };
    let lines: Vec<String> = (0..graph.pages.len())
        .into_par_iter()
        .filter_map(|i| {
            let p = graph.pages.get(i)?;
            if p.form && !SLAVIC.contains(&p.lang.as_str()) {
                return None;
            }
            serde_json::to_string(&Line {
                lang: &p.lang,
                word: &p.word,
                pos: &p.pos,
                number: p.number,
                gloss: &p.gloss,
                form: p.form,
                sourced: p.sourced(),
                origins: graph.origins(i),
            })
            .ok()
        })
        .collect();
    let mut file = std::io::BufWriter::new(File::create(out).map_err(io)?);
    let mut kinds: BTreeMap<&str, usize> = BTreeMap::new();
    for line in &lines {
        for kind in [
            "\"kind\":\"inherited\"",
            "\"kind\":\"borrowed\"",
            "\"kind\":\"unknown\"",
        ] {
            if line.contains(kind) {
                *kinds.entry(kind).or_default() += 1;
            }
        }
        writeln!(file, "{line}").map_err(io)?;
    }
    Ok(format!("{} pages, {kinds:?}", lines.len()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn graph(pages: &[(&str, &str)]) -> Graph {
        let mut graph = Graph::default();
        for (lang, line) in pages {
            let (page, listed) = read_page(lang, line).unwrap();
            graph.add(page, listed);
        }
        graph
    }

    fn page(word: &str, templates: &str) -> String {
        format!(
            r#"{{"word":"{word}","pos":"noun","senses":[{{"glosses":["x"]}}],"etymology_templates":[{templates}]}}"#
        )
    }

    fn template(name: &str, args: &[&str]) -> String {
        let args: Vec<String> = args
            .iter()
            .enumerate()
            .map(|(i, a)| format!(r#""{}":"{a}""#, i + 1))
            .collect();
        format!(r#"{{"name":"{name}","args":{{{}}}}}"#, args.join(","))
    }

    #[test]
    fn a_borrowed_word_leads_to_the_root_of_its_donor() {
        let vision = page("візія", &template("bor+", &["uk", "la", "vīsiō"]));
        let visio = page("visio", &template("af", &["la", "videō", "-tiō"]));
        let video = page(
            "video",
            &template(
                "etymon",
                &["la", ":inh", "itc-pro:*widēō<ety:der<ine-pro:*weyd->>"],
            ),
        );
        let root = page("*weyd-", "");
        let graph = graph(&[
            ("uk", &vision),
            ("la", &visio),
            ("la", &video),
            (PIE, &root),
        ]);
        let [origin] = graph.origins(0).try_into().unwrap();
        assert_eq!(origin.kind, Kind::Borrowed);
        assert_eq!(origin.root, "la:video");
        assert_eq!(origin.deep, BTreeSet::from(["weyd-".to_owned()]));
        assert_eq!(origin.path[2].affixes, ["-tiō"]);
    }

    #[test]
    fn a_word_without_a_source_has_an_unknown_root() {
        let graph = graph(&[("ru", &page("вобла", ""))]);
        assert_eq!(graph.origins(0)[0].kind, Kind::Unknown);
    }

    #[test]
    fn a_preposition_used_as_a_prefix_is_no_root() {
        let word = page("подложить", &template("af", &["ru", "под", "ложить"]));
        let under = page("под", "").replace("noun", "prep");
        let lay = page("ложить", &template("inh", &["ru", PSL, "*ložiti"]));
        let graph = graph(&[("ru", &word), ("ru", &under), ("ru", &lay)]);
        let origins = graph.origins(0);
        assert_eq!(origins.len(), 1);
        assert_eq!(origins[0].root, "sla-pro:ložiti");
        assert_eq!(origins[0].path[1].affixes, ["под-"]);
    }

    #[test]
    fn a_path_ends_at_the_first_indo_european_explanation() {
        let wait = page(
            "wait",
            &[
                template("der", &["en", "frk", "*wahtu"]),
                template("der", &["en", "gem-pro", "*wahtwō"]),
                template("der", &["en", PIE, "*weǵ-"]),
                template("der", &["en", "gem-pro", "*waitijaną"]),
                template("der", &["en", PIE, "*weyd-"]),
            ]
            .join(","),
        );
        let see = page(
            "ὁράω",
            &[
                template("der", &["grc", PIE, "*wer-"]),
                template("inh", &["grc", "grk-pro", "*worā́ō"]),
            ]
            .join(","),
        );
        let graph = graph(&[("en", &wait), ("grc", &see)]);
        let langs = |page| -> Vec<String> {
            let [origin] = graph.origins(page).try_into().unwrap();
            origin.path.into_iter().map(|s| s.lang).collect()
        };
        assert_eq!(langs(0), ["en", "frk", "gem-pro", PIE]);
        assert_eq!(langs(1), ["grc", "grk-pro", PIE]);
    }

    #[test]
    fn a_language_is_named_by_the_text_of_its_templates() {
        let name = |name: &str, args: &[&str], text: &str| {
            let mut t: RawEtymTemplate = serde_json::from_str(&template(name, args)).unwrap();
            t.expansion = Some(text.to_owned());
            language_name(&t).map(|(code, name)| format!("{code} {name}"))
        };
        assert_eq!(
            name(
                "inh+",
                &["en", "enm", "seen"],
                "Inherited from Middle English seen"
            )
            .unwrap(),
            "enm Middle English"
        );
        assert_eq!(
            name("cog", &["frk", "*wahtu"], "Frankish *wahtu").unwrap(),
            "frk Frankish"
        );
        assert_eq!(name("der", &["en", "la", "visio"], "visio"), None);
    }

    #[test]
    fn a_word_without_a_page_follows_the_ancestor_that_lists_it() {
        let god = page("bóg", &template("inh", &["pl", "zlw-opl", "bóg"]));
        let root = r#"{"word":"bogъ","pos":"noun","senses":[{"glosses":["x"]}],"descendants":[{"lang_code":"zlw-opl","word":"bóg"}]}"#;
        let graph = graph(&[("pl", &god), (PSL, root)]);
        assert_eq!(graph.origins(0)[0].root, "sla-pro:bogъ");
    }

    #[test]
    fn an_indo_european_word_leads_to_the_root_it_is_built_from() {
        let seen = page("visus", &template("inh", &["la", PIE, "*widtós"]));
        let built = page("widtós", &template("af", &[PIE, "*weyd-", "*-tós"]));
        let known = page("scio", &template("inh", &["la", PIE, "*wéydeti"]));
        let bare = page("wéydeti", "");
        let root = r#"{"word":"weyd-","pos":"root","senses":[{"glosses":["to see"]}],"descendants":[{"lang_code":"ine-pro","word":"*wéydeti"}]}"#;
        let graph = graph(&[
            ("la", &seen),
            (PIE, &built),
            ("la", &known),
            (PIE, &bare),
            (PIE, root),
        ]);
        for word in [0, 2] {
            let [origin] = graph.origins(word).try_into().unwrap();
            assert_eq!(origin.deep, BTreeSet::from(["weyd-".to_owned()]));
        }
    }

    #[test]
    fn the_own_analysis_of_a_page_comes_before_the_indo_european_one() {
        let choke = page(
            "dušiti",
            &[
                template("af", &[PSL, "ine-pro:*dʰwes-", "*-iti"]),
                template("af", &[PSL, "*duxъ", "*-iti"]),
            ]
            .join(","),
        );
        let fame = page(
            "slovǫta",
            &template("af", &[PSL, "ine-pro:*ḱlewH-", "*-ǫta"]),
        );
        let graph = graph(&[
            (PSL, &choke),
            (PSL, &page("duxъ", "")),
            (PSL, &fame),
            (PIE, &page("ḱlewH-", "")),
        ]);
        assert_eq!(graph.origins(0)[0].root, "sla-pro:duxъ");
        let fame = &graph.origins(2)[0];
        assert_eq!(fame.root, "sla-pro:slovǫta");
        assert_eq!(fame.deep, BTreeSet::from(["ḱlewH-".to_owned()]));
    }

    #[test]
    fn a_gloss_is_no_part_of_a_word() {
        let west = page(
            "zapadъ",
            &template("deverbal", &[PSL, "*zapadati", "", "to decline"]),
        );
        let both = page("otьnuďь", &template("univ", &[PSL, "*otъ", "*nuďa"]));
        let graph = graph(&[(PSL, &west), (PSL, &both)]);
        assert_eq!(graph.parts(0), ["*zapadati"]);
        assert_eq!(graph.parts(1), ["*otъ", "*nuďa"]);
    }

    #[test]
    fn an_empty_slot_still_counts_in_a_suffix_template() {
        let word = page(
            "gadolinium",
            r#"{"name":"suffix","args":{"1":"en","2":"","3":"ium"}}"#,
        );
        let graph = graph(&[("en", &word)]);
        assert!(graph.parts(0).is_empty());
    }

    #[test]
    fn title_keys_drop_only_what_a_title_lacks() {
        for (lang, form, key) in [
            ("la", "vīsiō", "visio"),
            ("grc", "ῐ̔στορῐ́ᾱ", "ἱστορία"),
            ("ru", "исто́рия", "история"),
            ("ru", "йод", "йод"),
            ("uk", "її́", "її"),
            ("sh", "bȃn", "ban"),
            ("sh", "čȁša", "čaša"),
            ("sa", "वेद॑", "वेद"),
            ("pl", "móc", "móc"),
        ] {
            assert_eq!(
                title_key(lang, form),
                key.nfc().collect::<String>(),
                "{lang}:{form}"
            );
        }
    }
}
