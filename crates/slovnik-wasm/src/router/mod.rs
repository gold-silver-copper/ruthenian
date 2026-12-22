#![forbid(unsafe_code)]
use ruthenian_ast as ast;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use slovnik_ling::{self as ling, Pos};
use slovnik_phonology as ph;
use std::collections::BTreeMap;
mod conversion;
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

#[derive(Deserialize)]
#[serde(untagged)]
enum Tokens {
    Text(String),
    List(Vec<String>),
}
impl Tokens {
    fn words(&self) -> Vec<&str> {
        match self {
            Self::Text(text) => text.split_whitespace().collect(),
            Self::List(words) => words.iter().map(String::as_str).collect(),
        }
    }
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
    "inflect_verb" { lemma: String, hidden_stem: Option<char> } => morphology::verb_table(&lemma, hidden_stem),
    "inflect_pronoun" {
        kind: String, person: Option<Value>, number: Option<String>, gender: Option<String>
    } => morphology::pronouns(&kind, person, number, gender),
    "inflect_numeral" { value: u64 } => Ok(morphology::numerals(value)),
    "analyze_form" {
        surface: String, known_lemmas: Option<BTreeMap<String, Vec<Pos>>>
    } => Ok(json!(ling::analyze_form(&surface, known_lemmas.as_ref()))),
    "derive_psl" { proto: String } => Ok(derivation(ph::derive_psl(&proto))),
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
    "run_rule_playground" { rules_text: String, words: Tokens } => {
        Ok(json!(ph::run_custom_rules(&rules_text, &words.words())?))
    },
    "generate_word_family" { root: String, pos: Pos } => Ok(json!(ling::generate_word_family(&root, pos))),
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
    "compound" { left: String, right: String } => Ok(syllables(&ling::compound(&left, &right))),
    "syllabify" { word: String } => Ok(syllables(&word)),
    "generate_nonce" { seed: u64, count: usize, min_syllables: usize, max_syllables: usize } => {
        if count > 200 || !(1..=6).contains(&min_syllables) || !(min_syllables..=6).contains(&max_syllables) {
            return Err("expected count <= 200 and 1 <= min_syllables <= max_syllables <= 6".into());
        }
        Ok(json!(ph::generate_nonce_words(seed, count, min_syllables, max_syllables)))
    },
    "phoneme_stats" { text: String } => {
        Ok(json!(ph::phoneme_stats(&text.split_whitespace().collect::<Vec<_>>())))
    },
    "ortho_convert" { script: String, direction: String, text: String, mode: Option<String> } => {
        conversion::ortho(&script, &direction, &text, mode.as_deref())
    },
    "mt_transduce" {
        source_lang: ling::EastSlavicLang, text: String, lexicon: Option<ling::TransducerLexicon>
    } => Ok(json!(ling::transduce_east_slavic(&text, source_lang, &lexicon.unwrap_or_default()))),
    "syntax_check" { sentence: String } => Ok(json!(ling::check_sentence(&sentence))),
    "syntax_fix" { sentence: String } => Ok(json!(ling::fix_sentence(&sentence))),
    "clitic_place" { clause: Tokens, clitics: Tokens } => {
        Ok(json!(ling::place_clitics(&clause.words(), &clitics.words())))
    },
    "generate_sentence" { seed: u64, spec: Option<ling::SentenceSpec> } => {
        Ok(json!(ling::generate_sentence(seed, spec.unwrap_or_default())))
    },
    "pcfp_compute" { paradigms: Vec<ling::ParadigmTable> } => {
        if paradigms.first().is_some_and(|p| p.cells.len() > 512) {
            return Err("at most 512 PCFP columns".into());
        }
        Ok(json!(ling::compute_pcfp(&paradigms)))
    },
    "corpus_analyze" { text: String } => Ok(json!(ling::analyze_corpus(&text))),
    "kwic_search" { text: String, query: String, window: Option<usize>, limit: Option<usize> } => {
        let window = window.unwrap_or(5);
        let limit = limit.unwrap_or(100);
        if window > 256 || limit > 10_000 {
            return Err("expected KWIC window <= 256 and limit <= 10000".into());
        }
        Ok(json!(ling::kwic_concordance(&text, &query, window, limit)))
    },
    "dialectometry_compute" { names: Vec<String>, lists: Vec<Vec<String>> } => {
        if names.len() != lists.len() || !(1..=128).contains(&names.len()) {
            return Err("expected 1..128 names and one word list per name".into());
        }
        let matrix = ling::distance_matrix(&lists);
        Ok(json!({
            "matrix": matrix, "tree": ling::neighbor_joining(&names, &matrix),
            "points": ling::classical_mds(&names, &matrix)
        }))
    },
    "typology_profile" {} => Ok(json!({
        "profile": ling::typology_profile(), "complexity": ling::analyze_morph_complexity()
    })),
    "translate_en_to_qru" { text: String } => {
        let lex = ling::EnQruLexicon::new();
        Ok(json!({ "output": ling::translate_en_to_qru(&text, &lex) }))
    },
    "realize_ast" {
        clause: ast::Clause<ast::Lexeme>,
        register: Option<ast::Register>,
        script: Option<ast::Script>,
        capitalize: Option<bool>
    } => {
        let cfg = ast::RealizeConfig {
            register: register.unwrap_or(ast::Register::Plain),
            script: script.unwrap_or(ast::Script::Latin),
            capitalize: capitalize.unwrap_or(true),
        };
        let realized = ast::realize_clause(&clause, &ast::DirectLexicon, &cfg);
        let check = ling::check_sentence(&realized.latin);
        let scansion = ast::scansion_marks(&ast::scansion(&realized));
        Ok(json!({ "realized": realized, "check": check, "scansion": scansion }))
    },
    "optimize_meter" {
        clause: ast::Clause<ast::Lexeme>,
        foot: ast::Foot,
        feet: usize,
        rhyme_tail: Option<String>,
        register: Option<ast::Register>,
        script: Option<ast::Script>
    } => {
        if !(1..=16).contains(&feet) {
            return Err("expected 1 <= feet <= 16".into());
        }
        let cfg = ast::RealizeConfig {
            register: register.unwrap_or(ast::Register::Plain),
            script: script.unwrap_or(ast::Script::Latin),
            capitalize: true,
        };
        let spec = ast::MeterSpec { foot, feet, rhyme_tail };
        Ok(json!(ast::optimize_meter(&clause, &ast::DirectLexicon, &cfg, &spec)))
    },
    "ast_showcase" {} => Ok(json!(ast::build_showcase())),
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
    "optimize_stanza" {
        clauses: Vec<ast::Clause<ast::Lexeme>>,
        foot: ast::Foot,
        feet: usize,
        rhyme: Option<ast::RhymeScheme>,
        rhyme_len: Option<usize>,
        register: Option<ast::Register>,
        script: Option<ast::Script>
    } => {
        if !(1..=16).contains(&clauses.len()) {
            return Err("expected 1 <= clauses.len() <= 16".into());
        }
        if !(1..=16).contains(&feet) {
            return Err("expected 1 <= feet <= 16".into());
        }
        let rhyme_len = rhyme_len.unwrap_or(2);
        if rhyme_len > 8 {
            return Err("expected rhyme_len <= 8".into());
        }
        let cfg = ast::RealizeConfig {
            register: register.unwrap_or(ast::Register::Plain),
            script: script.unwrap_or(ast::Script::Latin),
            capitalize: true,
        };
        let spec = ast::StanzaSpec {
            foot,
            feet,
            rhyme: rhyme.unwrap_or(ast::RhymeScheme::None),
            rhyme_len,
        };
        Ok(json!(ast::optimize_stanza(&clauses, &ast::DirectLexicon, &cfg, &spec)))
    },
    "kornjeslov_showcase" {} => Ok(json!(ast::build_kornjeslov_showcase())),
    "kornjeslov_ablate" {
        id: String,
        skip: Vec<String>
    } => {
        ast::ablate_kornjeslov_root(&id, &skip)
            .map(|r| json!(r))
            .ok_or_else(|| format!("unknown or non-ablatable root: {id}"))
    },
}
