#![forbid(unsafe_code)]
use ruthenian_ast as ast;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use slovnik_ling::{self as ling, Pos};
use slovnik_phonology as ph;
use std::collections::BTreeMap;
mod conversion;
mod library;
mod morphology;

type Response = Result<Value, String>;

#[derive(Serialize)]
#[serde(untagged)]
enum Envelope {
    Success { ok: bool, data: Value },
    Failure { ok: bool, error: String },
}

/// Every operation accepts a JSON object and returns `{ok,data}` or `{ok,error}`.
pub fn dispatch_json(op: &str, req_json: &str) -> String {
    let response = match route(op, req_json) {
        Ok(data) => Envelope::Success { ok: true, data },
        Err(error) => Envelope::Failure { ok: false, error },
    };
    serde_json::to_string(&response)
        .unwrap_or_else(|_| r#"{"ok":false,"error":"serialization failed"}"#.into())
}

// Keep discovery, request schemas and dispatch together. Deserialize directly
// from the request so large texts and word lists need no intermediate JSON tree.
macro_rules! routes {
    ($($name:literal { $($field:ident : $ty:ty),* $(,)? } => $body:expr),* $(,)?) => {
        const OPS: &[&str] = &[$($name),*];

        fn route(op: &str, request: &str) -> Response {
            if !request.trim_start().starts_with('{') {
                return Err("expected a JSON object".into());
            }
            match op {
                $($name => {
                    #[derive(Deserialize)]
                    struct Request { $($field: $ty),* }
                    let Request { $($field),* } = serde_json::from_str(request)
                        .map_err(|e| e.to_string())?;
                    $body
                },)*
                _ => Err(format!("unknown operation: {op}")),
            }
        }
    };
}

fn syllables(word: &str) -> Value {
    json!({
        "word": word,
        "syllables": ph::syllabify(word), "phonotactics": ph::validate_phonotactics(word)
    })
}

/// Derived words whose seam changes carry the Ruthenian name of their rule.
fn derived(words: Vec<ling::DerivedWord>) -> Value {
    words
        .into_iter()
        .map(|word| {
            let changes: Vec<Value> = word
                .changes
                .iter()
                .map(|c| labelled(&c.rule, &c.before, &c.after))
                .collect();
            let mut row = json!(word);
            if let Some(map) = row.as_object_mut() {
                map.insert("changes".into(), changes.into());
            }
            row
        })
        .collect()
}

fn labelled(rule: &str, before: &str, after: &str) -> Value {
    json!({"rule": rule, "law": ph::sound_law_label(rule), "before": before, "after": after})
}

fn derivation(trace: ph::DerivationTrace) -> Value {
    let word = &trace.output;
    // The laws that fired, named in Ruthenian, with the forms in ASCII; a
    // step whose forms read the same is not shown.
    let steps: Vec<Value> = trace
            .steps
            .iter()
            .filter_map(|step| {
                let before = ling::sanitize_ruthenian_ascii(&step.before).to_ascii_lowercase();
                let after = ling::sanitize_ruthenian_ascii(&step.after).to_ascii_lowercase();
                (!before.eq_ignore_ascii_case(&after)).then(|| {
                    json!({"rule": step.rule, "law": ph::sound_law_label(&step.rule), "before": before, "after": after})
                })
            })
            .collect();
    json!({
        "trace": trace,
        "steps": steps,
        "russian": ph::project_trace_to_russian(&trace),
        "ukrainian": ph::project_trace_to_ukrainian(&trace, word.ends_with("tj")),
        "polish": ph::project_to_polish_approx(word),
        "doublet": ph::is_eligible_for_ocs_doublet(word).then(|| ph::generate_ocs_doublet(word))
    })
}

routes! {
    "ping" {} => Ok(json!({"version": env!("CARGO_PKG_VERSION"), "ops": OPS})),
    "inflect_noun" { lemma: String } => morphology::noun_table(&lemma),
    "inflect_adj" { lemma: String } => morphology::adj_table(&lemma),
    "inflect_verb" { lemma: String } => morphology::verb_table(&lemma),
    "inflect_pronoun" {
        kind: String, person: Option<Value>, number: Option<String>, gender: Option<String>
    } => morphology::pronouns(&kind, person, number, gender),
    "inflect_numeral" { value: u64 } => Ok(morphology::numerals(value)),
    "analyze_form" {
        surface: String, known_lemmas: Option<BTreeMap<String, Vec<Pos>>>
    } => Ok(json!(ling::analyze_form(&surface, known_lemmas.as_ref()))),
    "derive_psl" { proto: String } => Ok(derivation(ph::derive_psl(&proto))),
    "derive_adjective" { proto: String, skip: Option<Vec<String>> } => {
        Ok(derivation(ph::derive_adjective_ablate(&proto, &skip.unwrap_or_default())))
    },
    "derive_psl_ablate" { proto: String, skip: Vec<String> } => {
        let mut result = derivation(ph::derive_psl_ablate(&proto, &skip));
        if let Some(map) = result.as_object_mut() {
            map.insert("skipped".into(), json!(skip));
        }
        Ok(result)
    },
    "ocs_doublet" { word: String } => Ok(json!(ph::generate_ocs_doublet(&word))),
    "adapt_loan" {
        source_lang: String, lemma: String, genitive: Option<String>, ipa: Option<String>,
        pos: Option<String>
    } => conversion::loan(
        &source_lang, &lemma, genitive.as_deref(), ipa.as_deref(), pos.as_deref().unwrap_or("noun")
    ),
    "derive_root" { root: String, steps: usize } => {
        if !(1..=ling::MAX_ROOT_STEPS).contains(&steps) {
            return Err(format!("expected 1 <= steps <= {}", ling::MAX_ROOT_STEPS));
        }
        Ok(derived(ling::derive_root(&root, steps)))
    },
    "derive_children" { word: String, pos: Pos, path: Vec<String> } => {
        Ok(derived(ling::derive_children(&word, pos, &path)))
    },
    "grade_words" { stem: String, yat: Option<ph::YatSource> } => {
        let words = ph::grade_words(&stem, yat.unwrap_or(ph::YatSource::Unknown));
        Ok(words
            .into_iter()
            .map(|word| {
                let steps: Vec<Value> = word
                    .steps
                    .iter()
                    .map(|s| labelled(&s.rule, &s.before, &s.after))
                    .collect();
                json!({"proto": word.proto, "affix": word.affix, "verb": word.verb, "steps": steps})
            })
            .collect())
    },
    "syllabify" { word: String } => Ok(syllables(&word)),
    "ortho_convert" { script: String, direction: String, text: String, mode: Option<String> } => {
        conversion::ortho(&script, &direction, &text, mode.as_deref())
    },
    "mt_transduce" {
        source_lang: ling::EastSlavicLang, text: String, lexicon: Option<ling::TransducerLexicon>
    } => Ok(json!(ling::transduce_east_slavic(&text, source_lang, &lexicon.unwrap_or_default()))),
    "syntax_lemmas" { sentence: String } => Ok(json!(ling::candidate_lemmas(&sentence))),
    "syntax_check" { sentence: String, lexicon: ling::Lexicon } => {
        Ok(json!(ling::check_sentence(&sentence, &lexicon)))
    },
    "syntax_fix" { sentence: String, lexicon: ling::Lexicon } => {
        Ok(json!(ling::fix_sentence(&sentence, &lexicon)))
    },
    "write" { source: String } => {
        let mut out = Vec::new();
        for node in ast::sexpr::parse(&source)? {
            let sentence = ast::sexpr::sentence(&node).map_err(|e| format!("{e}\n{node}"))?;
            let text = ast::realize_sentence(&sentence, &ast::DirectLexicon, &ast::RealizeConfig::default());
            out.push(text.latin);
        }
        Ok(json!(out))
    },
    "lib_stored" {} => Ok(library::stored()),
    "lib_word" { word: String, etymons: Vec<String> } => Ok(library::word(&word, &etymons)),
    "lib_write" { source: String } => Ok(library::write(&source)),
    "lib_read" { text: String } => Ok(library::read(&text)),
    "ast_reader" {
        register: Option<ast::Register>,
        script: Option<ast::Script>
    } => {
        let cfg = ast::RealizeConfig {
            register: register.unwrap_or(ast::Register::Plain),
            script: script.unwrap_or(ast::Script::Latin),
            capitalize: true,
        };
        Ok(json!(ast::build_reader_works(&cfg)))
    },
}
