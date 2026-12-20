//! A conservative, one-word-lookahead East Slavic transducer. Only Cyrillic
//! words are counted; intervening text is copied and only whitespace carries
//! government across a gap. This is not syntactic disambiguation (§9.2): e.g.
//! Russian `в` alone cannot justify turning an accusative into a locative.

use crate::Pos;
use ruthenian_core::{Case, Number, fallback::is_unreadable, noun};
use ruthenian_orthography::to_latin_mixed;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum EastSlavicLang {
    Ru,
    Uk,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct TransducerLexicon {
    forms: BTreeMap<EastSlavicLang, BTreeMap<String, String>>,
    lemmas: BTreeMap<EastSlavicLang, BTreeMap<String, (String, Pos)>>,
}

impl TransducerLexicon {
    /// Literal target surface form; overrides even a productive analysis.
    pub fn insert_form(&mut self, lang: EastSlavicLang, source: &str, target: &str) {
        self.forms
            .entry(lang)
            .or_default()
            .insert(source.to_lowercase(), target.into());
    }

    /// Target citation form (including any §2.1 markers). Nouns can be
    /// recovered from inflected source forms and declined in context.
    pub fn insert_lemma(&mut self, lang: EastSlavicLang, source: &str, target: &str, pos: Pos) {
        self.lemmas
            .entry(lang)
            .or_default()
            .insert(source.to_lowercase(), (target.into(), pos));
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TransductionMethod {
    Lexicon,
    MorphRule,
    Fallback,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct TransducedToken {
    pub source: String,
    pub target: String,
    pub method: TransductionMethod,
    pub rule_notes: Vec<String>,
}

#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct TransductionStats {
    pub total: usize,
    /// Includes successful reinflection of a dictionary lemma.
    pub lexicon: usize,
    pub morph_rule: usize,
    pub fallback: usize,
}

#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct TransductionResult {
    pub output: String,
    pub tokens: Vec<TransducedToken>,
    pub stats: TransductionStats,
}

#[derive(Clone, Copy)]
enum Government {
    Source,
    Place,
    Pair,
}

impl Government {
    fn features(self) -> (Case, Number, &'static str) {
        match self {
            Self::Source => (
                Case::Ablative,
                Number::Singular,
                "source genitive → ablative",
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

fn governor(lang: EastSlavicLang, word: &str) -> Option<(&'static str, Government)> {
    use EastSlavicLang::{Ru, Uk};
    use Government::{Pair, Place, Source};
    Some(match (lang, word) {
        (Ru, "из") | (Uk, "з" | "із") => ("iz", Source),
        (Ru, "от") | (Uk, "від") => ("ot", Source),
        (Ru, "с") => ("s", Source),
        (_, "в") | (Uk, "у") => ("v", Place),
        (_, "на") => ("na", Place),
        (_, "о") => ("o", Place),
        (_, "при") => ("pri", Place),
        (_, "два") => ("dva", Pair),
        (Ru, "две") | (Uk, "дві") => ("dvje", Pair),
        (Ru, "оба") | (Uk, "обидва") => ("oba", Pair),
        (Ru, "обе") | (Uk, "обидві") => ("obje", Pair),
        _ => return None,
    })
}

// Adapt Ukrainian vowels to the orthography crate's Russian input alphabet.
// Keep the two-letter ї explicit, including after a Ukrainian apostrophe.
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
fn candidates(lang: EastSlavicLang, word: &str, gov: Government) -> Vec<String> {
    use EastSlavicLang::{Ru, Uk};
    use Government::{Pair, Place, Source};
    let Some(last) = word.chars().next_back() else {
        return vec![];
    };
    let Some(stem) = word.strip_suffix(last).filter(|s| !s.is_empty()) else {
        return vec![];
    };
    let mut forms = Vec::new();
    let endings: &[&str] = match (gov, lang, last) {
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
        (Ru, "сн") => forms.push("сон".into()),
        (Ru, "отц") => forms.push("отец".into()),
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

fn infer_lemma(lang: EastSlavicLang, source: &str) -> String {
    // Lexically conditioned reflexes cannot be inferred from spelling (§2.6).
    match (lang, source) {
        (EastSlavicLang::Ru, "лес") => "lis".into(),
        (EastSlavicLang::Uk, "дім") => "dom".into(),
        (EastSlavicLang::Uk, "книга") => "kniga".into(),
        _ => latin(lang, source),
    }
}

type Analysis = (String, TransductionMethod, Vec<String>);

fn analyze(
    lang: EastSlavicLang,
    word: &str,
    lex: &TransducerLexicon,
    previous: Option<Government>,
    marker: Option<&str>,
) -> Option<Analysis> {
    use TransductionMethod::{Lexicon, MorphRule};
    if let Some(surface) = lex.forms.get(&lang).and_then(|forms| forms.get(word)) {
        return Some((surface.clone(), Lexicon, vec!["exact form".into()]));
    }
    let lookup = |s: &str| lex.lemmas.get(&lang)?.get(s);
    if let Some((lemma, pos)) = lookup(word) {
        let surface = if matches!(pos, Pos::Noun) {
            noun(lemma, Case::Nominative, Number::Singular)
        } else {
            lemma.clone()
        };
        return (!is_unreadable(&surface)).then(|| (surface, Lexicon, vec!["exact lemma".into()]));
    }
    if let Some(target) = marker {
        return Some((target.into(), MorphRule, vec!["government marker".into()]));
    }
    // Outside government preserve the source -a of these reduced forms;
    // no claim about possession vs. origin can be made from -a alone.
    let gov = match (previous, lang, word) {
        (None, EastSlavicLang::Ru, "сна" | "отца") => Government::Source,
        _ => previous?,
    };
    let forms = candidates(lang, word, gov);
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
    let note = if previous.is_none() {
        "restore invariant stem"
    } else {
        note
    };
    (!is_unreadable(&target)).then(|| (target, method, vec![format!("{lemma}: {note}")]))
}

fn restore_case(source: &str, target: &mut str) {
    if source.chars().all(char::is_uppercase) {
        target.make_ascii_uppercase();
    } else if source.starts_with(char::is_uppercase) {
        if let Some(first) = target.get_mut(..1) {
            first.make_ascii_uppercase();
        }
    }
}

fn cyrillic(c: char) -> bool {
    ('\u{0400}'..='\u{052f}').contains(&c) && c.is_alphabetic()
}

pub fn transduce_east_slavic(
    text: &str,
    source_lang: EastSlavicLang,
    lex: &TransducerLexicon,
) -> TransductionResult {
    let mut result = TransductionResult::default();
    let mut previous = None;
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if !cyrillic(c) {
            result.output.push(c);
            if !c.is_whitespace() {
                previous = None;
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
        let marker = governor(source_lang, &word);
        let (target, method, rule_notes) = if let Some((mut target, method, notes)) = analyze(
            source_lang,
            &word,
            lex,
            previous,
            marker.map(|(target, _)| target),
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
        previous = marker.map(|(_, gov)| gov);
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
            (Ru, "из дома, из леса, от бога", "iz doma, iz lisa, ot boga"),
            (Ru, "в доме, в руке, о друге", "v domi, v ruci, o druzi"),
            (Ru, "два дома, две книги", "dva doma, dvje knizi"),
            (Ru, "сна, отца", "sona, otjeca"),
            (Uk, "з лісу, від бога", "iz lisa, ot boga"),
            (Uk, "в руці, дві книги", "v ruci, dvje knizi"),
        ] {
            let result = transduce_east_slavic(text, lang, &lex);
            assert_eq!(result.output, expected);
            assert_eq!(result.stats.morph_rule, result.tokens.len());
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
