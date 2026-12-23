use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use ruthenian_orthography::Ruthenian;
use slovnik_interface::{
    DECLARED_TOKENS, LemmaPos, Source, all_lemmas, build_ui_qru_catalog, generate_strings,
    render_strings_json,
};
use slovnik_ling::{Lexicon, Pos, check_sentence};
use slovnik_phonology::{cited_neuter, derive_adjective, derive_psl, generate_ocs_doublet};

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn has_hushing_j_vowel(word: &str) -> bool {
    let low = word.to_ascii_lowercase();
    for h in ["szcz", "cz", "sz", "zz"] {
        let mut from = 0;
        while let Some(pos) = low[from..].find(h) {
            let after = from + pos + h.len();
            if let Some(rest) = low.get(after..)
                && let Some(after_j) = rest.strip_prefix('j')
                && after_j.chars().next().is_some_and(|c| "aeiouy".contains(c))
            {
                return true;
            }
            from = after;
        }
    }
    false
}

/// Split a generated interface string into alphabetic word tokens, skipping
/// `{placeholder}` interpolations.
fn extract_words(text: &str) -> Vec<String> {
    let mut cleaned = String::with_capacity(text.len());
    let mut in_brace = false;
    for ch in text.chars() {
        match ch {
            '{' => in_brace = true,
            '}' => {
                in_brace = false;
                cleaned.push(' ');
            }
            _ if !in_brace => cleaned.push(ch),
            _ => {}
        }
    }
    cleaned
        .split(|c: char| {
            !c.is_alphabetic()
                && c != '\''
                && c != '0'
                && c != '1'
                && c != '2'
                && c != '3'
                && c != '4'
                && c != '5'
                && c != '6'
                && c != '7'
                && c != '8'
                && c != '9'
        })
        .filter(|w| w.chars().any(char::is_alphabetic))
        .map(str::to_owned)
        .collect()
}

/// Every string that `index.html` asks for exists; a missing one shows its raw key.
#[test]
fn the_page_asks_only_for_strings_that_exist() {
    let page = fs::read_to_string(repo_root().join("site/index.html")).unwrap();
    let strings = render_strings_json();
    let words = page
        .split("word:")
        .skip(1)
        .filter_map(|s| s.split('"').next());
    let keys: Vec<String> = words
        .map(|key| format!("example.{key}"))
        .chain(
            page.split("data-i18n=\"")
                .skip(1)
                .filter_map(|s| Some(s.split('"').next()?.to_owned())),
        )
        .collect();
    assert!(keys.len() > 5, "{keys:?}");
    for key in keys {
        assert!(strings.contains(&format!("\"{key}\":")), "{key}");
    }
}

/// (a) The published `site/ui/strings.json` equals what the code generates.
#[test]
fn published_strings_json_matches_generator() {
    let fresh = render_strings_json();
    let published = fs::read_to_string(repo_root().join("site/ui/strings.json"))
        .expect("site/ui/strings.json must exist; run `cargo run -p slovnik-interface`");
    assert_eq!(
        fresh, published,
        "site/ui/strings.json is stale: run `cargo run -p slovnik-interface`"
    );
}

/// (b) Every word of every generated string (and `build_ui_qru_catalog`) passes
/// `ruthenian_orthography::Ruthenian::parse` and §3.8 rule 2, or is in `DECLARED_TOKENS`.
#[test]
fn every_word_passes_orthography_or_is_declared_token() {
    let tokens: BTreeSet<&str> = DECLARED_TOKENS.iter().copied().collect();
    let mut all_texts: Vec<(String, String)> = generate_strings().into_iter().collect();

    let catalog = build_ui_qru_catalog();
    all_texts.push(("ui_qru.lang".into(), catalog.lang));
    for (k, v) in catalog.pos {
        all_texts.push((format!("ui_qru.pos.{k}"), v));
    }
    for (k, v) in catalog.layers {
        all_texts.push((format!("ui_qru.layers.{k}"), v));
    }
    for (k, v) in catalog.layer_short {
        all_texts.push((format!("ui_qru.layer_short.{k}"), v));
    }
    for (i, v) in catalog.tiers.into_iter().enumerate() {
        all_texts.push((format!("ui_qru.tiers.{i}"), v));
    }
    for (i, v) in catalog.confidence.into_iter().enumerate() {
        all_texts.push((format!("ui_qru.confidence.{i}"), v));
    }
    for (k, v) in catalog.cases {
        all_texts.push((format!("ui_qru.cases.{k}"), v));
    }
    for (k, v) in catalog.numbers {
        all_texts.push((format!("ui_qru.numbers.{k}"), v));
    }
    for (k, v) in catalog.genders {
        all_texts.push((format!("ui_qru.genders.{k}"), v));
    }
    for (k, v) in catalog.languages {
        all_texts.push((format!("ui_qru.languages.{k}"), v));
    }

    let mut bad = Vec::new();
    for (key, value) in all_texts {
        for word in extract_words(&value) {
            if tokens.contains(word.as_str()) {
                continue;
            }
            if !word.is_ascii() {
                bad.push(format!("{key}: non-ASCII word `{word}` in `{value}`"));
                continue;
            }
            let alpha_only = word.trim_matches(|c: char| !c.is_ascii_alphabetic() && c != '\'');
            if tokens.contains(alpha_only) {
                continue;
            }
            if let Err(err) = Ruthenian::parse(alpha_only) {
                bad.push(format!("{key}: `{word}` failed Ruthenian::parse: {err:?}"));
            } else if has_hushing_j_vowel(alpha_only) {
                bad.push(format!(
                    "{key}: `{word}` violates hushing+j+vowel rule (§3.8)"
                ));
            }
        }
    }
    assert!(bad.is_empty(), "orthography failures:\n{}", bad.join("\n"));
}

/// (c) The yat law holds: every Proto-Slavic lemma matches `derive_psl` (or
/// `generate_ocs_doublet`), and no generated word equals a differing `russian_yat_form`.
#[test]
fn yat_law_holds_and_no_russian_yat_variant_appears() {
    let mut forbidden_ru_yats: BTreeMap<String, String> = BTreeMap::new();
    for lemma in all_lemmas() {
        let derive = |proto: &str| match lemma.spec.pos {
            LemmaPos::Noun => derive_psl(&cited_neuter(proto)),
            LemmaPos::Adjective => derive_adjective(proto),
            _ => derive_psl(proto),
        };
        match lemma.spec.source {
            Source::Psl(proto) => {
                let trace = derive(proto);
                assert_eq!(
                    lemma.base_form, trace.output,
                    "{:?} ({proto}): base form must equal derive_psl output",
                    lemma.spec.id
                );
                if trace.russian_yat_form != trace.output {
                    forbidden_ru_yats.insert(
                        trace.russian_yat_form.to_ascii_lowercase(),
                        format!("{proto} -> {}", trace.output),
                    );
                }
            }
            Source::PslOcs(proto) => {
                let trace = derive(proto);
                let doublet = generate_ocs_doublet(&trace.output);
                assert!(doublet.eligible);
                assert_eq!(
                    lemma.base_form, doublet.learned,
                    "{:?} ({proto}): base form must equal OCS doublet output",
                    lemma.spec.id
                );
                if trace.russian_yat_form != trace.output {
                    forbidden_ru_yats.insert(
                        trace.russian_yat_form.to_ascii_lowercase(),
                        format!("{proto} -> {}", trace.output),
                    );
                }
            }
            _ => {}
        }
    }

    let mut violations = Vec::new();
    for (key, value) in generate_strings() {
        for word in extract_words(&value) {
            let low = word.trim_end_matches('\'').to_ascii_lowercase();
            if let Some(law) = forbidden_ru_yats.get(&low) {
                violations.push(format!("{key}: word `{word}` is russian_yat_form of {law}"));
            }
        }
    }
    assert!(
        violations.is_empty(),
        "Russian-yat forms found:\n{}",
        violations.join("\n")
    );
}

/// (d) Every phrase passes `slovnik_ling::check_sentence` (agreement and government),
/// except for explicitly named constructs that `syntax.rs` does not cover.
#[test]
fn every_phrase_passes_syntax_checker() {
    // Constructs that `slovnik_ling::syntax::check_sentence` does not cover:
    // 1. `substantivized_adj_after_prep`: `syntax.rs` only accepts `Pos::Noun | Pos::Pronoun`
    //    as prepositional heads, not substantivized adjectives/participles (`s podljezzajuszczim`,
    //    `po szipjaszczih`, `dlja russkogo`, `Na glavnuju`).
    // 2. `indeclinable_token_after_prep`: a declared acronym/morpheme/placeholder after a
    //    preposition (`v VASM`, `na -yj ili -ij`, `na -tj ili -ti`, `dlja {val}`).
    // 3. `demonstrative_after_prep`: `po tomu` (demonstrative pronoun used as conjunction).
    // 4. `hyphenated_loan_compound`: `viki-statjy` (hyphenated prefix before a noun).
    // 5. `bare_preposition_title`: `Nje v slovarji` / `po pjati slojem` (oblique numeral `pjati`
    //    before a noun, or `po` + `dative plural` soft noun `slojem` vs `syntax.rs` analyzer).
    let uncovered: BTreeMap<&str, &str> = BTreeMap::from([
        (
            "syntax.issue.order",
            "cited_clitics_in_list: li, by, ..., sja",
        ),
        (
            "home.tools_morph_desc",
            "indeclinable_token_after_prep: v VASM",
        ),
    ]);

    let mut lexicon = Lexicon::new();
    for lemma in all_lemmas() {
        let pos = match lemma.spec.pos {
            LemmaPos::Noun => Pos::Noun,
            LemmaPos::Adjective => Pos::Adjective,
            LemmaPos::Verb => Pos::Verb,
            LemmaPos::Invariable => Pos::Adverb,
        };
        lexicon.entry(lemma.citation).or_default().push(pos);
    }
    let tokens: BTreeSet<&str> = DECLARED_TOKENS.iter().copied().collect();
    let mut unexpected = Vec::new();
    let mut stale_allowlist = Vec::new();

    for (key, value) in generate_strings() {
        // Strip symbols, section markers, placeholders, and non-Ruthenian technical tokens
        // so `check_sentence` inspects the Ruthenian clauses cleanly.
        let mut cleaned = String::new();
        for segment in value.split([
            '·', '—', '(', ')', '/', '|', '×', '→', '←', '✓', '✗', '☦', '≡', '╬', '…', '"',
        ]) {
            let mut words = Vec::new();
            for raw in segment.split_whitespace() {
                if raw.starts_with('{') || raw.contains('{') || raw.starts_with('§') {
                    continue;
                }
                let bare =
                    raw.trim_matches(|c: char| !c.is_ascii_alphabetic() && c != '\'' && c != '-');
                if bare.is_empty()
                    || bare.chars().all(|c| !c.is_ascii_alphabetic())
                    || tokens.contains(bare)
                    || raw.ends_with('.') && bare.len() <= 6 && key.contains("abbr")
                {
                    continue;
                }
                words.push(raw);
            }
            if !words.is_empty() {
                if !cleaned.is_empty() {
                    cleaned.push_str(". ");
                }
                cleaned.push_str(&words.join(" "));
            }
        }

        let report = check_sentence(&cleaned, &lexicon);
        if report.issues.is_empty() {
            if let Some(reason) = uncovered.get(key.as_str()) {
                stale_allowlist.push(format!("{key} ({reason}) now passes cleanly"));
            }
        } else if !uncovered.contains_key(key.as_str()) {
            let summary: Vec<String> = report
                .issues
                .iter()
                .map(|it| {
                    let tok = report
                        .tokens
                        .get(it.index)
                        .map(String::as_str)
                        .unwrap_or("?");
                    format!("{tok}:{}({})", it.code, it.message)
                })
                .collect();
            unexpected.push(format!("{key}: `{cleaned}` -> {}", summary.join("; ")));
        }
    }

    assert!(
        unexpected.is_empty(),
        "syntax check issues:\n{}",
        unexpected.join("\n")
    );
    assert!(
        stale_allowlist.is_empty(),
        "stale uncovered allowlist entries:\n{}",
        stale_allowlist.join("\n")
    );
}

fn has_three_lower_ascii(s: &str) -> bool {
    let mut run = 0usize;
    for ch in s.chars() {
        if ch.is_ascii_lowercase() {
            run += 1;
            if run >= 3 {
                return true;
            }
        } else {
            run = 0;
        }
    }
    false
}

/// Extract text nodes outside tags from an HTML fragment (dropping `<...>` tags).
fn html_visible_text(html: &str) -> String {
    let mut out = String::new();
    let mut in_tag = false;
    let mut quote: Option<char> = None;
    let bytes = html.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if !in_tag && html[i..].starts_with("<!--") {
            if let Some(end) = html[i + 4..].find("-->") {
                i += 4 + end + 3;
                continue;
            }
        }
        let ch = html[i..].chars().next().unwrap();
        let len = ch.len_utf8();
        if in_tag {
            if let Some(q) = quote {
                if ch == q {
                    quote = None;
                }
            } else if ch == '"' || ch == '\'' {
                quote = Some(ch);
            } else if ch == '>' {
                in_tag = false;
                out.push(' ');
            }
        } else if ch == '<' {
            in_tag = true;
            out.push(' ');
        } else {
            out.push(ch);
        }
        i += len;
    }
    out
}

/// Extract raw string literals and template text chunks from a JS source file,
/// skipping comments and `${...}` expressions inside template literals.
/// Returns `(line_no, literal_text, is_template_chunk, prev_context)`.
fn extract_js_literals(src: &str) -> Vec<(usize, String, bool, String)> {
    let mut out = Vec::new();
    let chars: Vec<char> = src.chars().collect();
    let n = chars.len();
    let mut i = 0;
    let mut line = 1usize;
    // Stack of brace depths for nested template expressions `${ ... }`.
    let mut tpl_braces: Vec<usize> = Vec::new();

    let prev_ctx = |idx: usize| -> String {
        let start = idx.saturating_sub(40);
        chars[start..idx].iter().collect()
    };

    while i < n {
        let c = chars[i];
        if c == '\n' {
            line += 1;
            i += 1;
            continue;
        }
        // Line comment
        if c == '/' && i + 1 < n && chars[i + 1] == '/' {
            while i < n && chars[i] != '\n' {
                i += 1;
            }
            continue;
        }
        // Block comment
        if c == '/' && i + 1 < n && chars[i + 1] == '*' {
            i += 2;
            while i + 1 < n && !(chars[i] == '*' && chars[i + 1] == '/') {
                if chars[i] == '\n' {
                    line += 1;
                }
                i += 1;
            }
            i = (i + 2).min(n);
            continue;
        }
        // Regex literal heuristic: `/` after operator/open/return/keyword
        if c == '/' {
            let before: String = chars[i.saturating_sub(24)..i].iter().collect();
            let trimmed = before.trim_end();
            if trimmed.ends_with(['(', '=', ',', ':', '[', '!', '?', '&', '|', ';', '{'])
                || trimmed.ends_with("return")
            {
                i += 1;
                let mut in_class = false;
                while i < n && chars[i] != '\n' {
                    if chars[i] == '\\' {
                        i += 2;
                        continue;
                    }
                    if chars[i] == '[' {
                        in_class = true;
                    } else if chars[i] == ']' {
                        in_class = false;
                    } else if chars[i] == '/' && !in_class {
                        i += 1;
                        while i < n && chars[i].is_ascii_alphabetic() {
                            i += 1;
                        }
                        break;
                    }
                    i += 1;
                }
                continue;
            }
        }
        // Track braces inside `${...}`
        if !tpl_braces.is_empty() {
            if c == '{' {
                *tpl_braces.last_mut().unwrap() += 1;
                i += 1;
                continue;
            }
            if c == '}' {
                let top = tpl_braces.last_mut().unwrap();
                if *top == 0 {
                    tpl_braces.pop();
                    // Resume template chunk!
                    let start_line = line;
                    let ctx = prev_ctx(i);
                    i += 1;
                    let mut buf = String::new();
                    while i < n {
                        if chars[i] == '\\' && i + 1 < n {
                            buf.push(chars[i]);
                            buf.push(chars[i + 1]);
                            i += 2;
                            continue;
                        }
                        if chars[i] == '`' {
                            i += 1;
                            break;
                        }
                        if chars[i] == '$' && i + 1 < n && chars[i + 1] == '{' {
                            tpl_braces.push(0);
                            i += 2;
                            break;
                        }
                        if chars[i] == '\n' {
                            line += 1;
                        }
                        buf.push(chars[i]);
                        i += 1;
                    }
                    out.push((start_line, buf, true, ctx));
                    continue;
                }
                *top -= 1;
                i += 1;
                continue;
            }
        }
        // Single or double quoted string
        if c == '\'' || c == '"' {
            let quote = c;
            let start_line = line;
            let ctx = prev_ctx(i);
            i += 1;
            let mut buf = String::new();
            while i < n && chars[i] != quote {
                if chars[i] == '\\' && i + 1 < n {
                    buf.push(chars[i]);
                    buf.push(chars[i + 1]);
                    i += 2;
                    continue;
                }
                if chars[i] == '\n' {
                    line += 1;
                }
                buf.push(chars[i]);
                i += 1;
            }
            if i < n {
                i += 1;
            }
            out.push((start_line, buf, false, ctx));
            continue;
        }
        // Template literal start
        if c == '`' {
            let start_line = line;
            let ctx = prev_ctx(i);
            i += 1;
            let mut buf = String::new();
            while i < n {
                if chars[i] == '\\' && i + 1 < n {
                    buf.push(chars[i]);
                    buf.push(chars[i + 1]);
                    i += 2;
                    continue;
                }
                if chars[i] == '`' {
                    i += 1;
                    break;
                }
                if chars[i] == '$' && i + 1 < n && chars[i + 1] == '{' {
                    tpl_braces.push(0);
                    i += 2;
                    break;
                }
                if chars[i] == '\n' {
                    line += 1;
                }
                buf.push(chars[i]);
                i += 1;
            }
            out.push((start_line, buf, true, ctx));
            continue;
        }
        i += 1;
    }
    out
}

/// (e) Scan `site/index.html` and all converted `site/js/*.js` files for any
/// remaining interface literal containing a lowercase ASCII word of 3+ letters
/// outside `t(...)` keys, CSS classes, identifiers, routes, declared tokens,
/// and explicit documented exclusions.
#[test]
fn site_files_contain_no_unconverted_interface_literals() {
    let root = repo_root();
    let string_keys: BTreeSet<String> = generate_strings().into_keys().collect();
    let declared_tokens: BTreeSet<&str> = DECLARED_TOKENS.iter().copied().collect();

    // 1. Scan `site/index.html` visible text nodes.
    let html = fs::read_to_string(root.join("site/index.html")).expect("read site/index.html");
    let visible = html_visible_text(&html);
    let mut bad = Vec::new();
    for word in visible
        .split(|c: char| !c.is_ascii_alphabetic())
        .filter(|w| !w.is_empty())
    {
        if has_three_lower_ascii(word) && !declared_tokens.contains(word) {
            bad.push(format!(
                "site/index.html: unconverted visible text `{word}`"
            ));
        }
    }

    // 2. Explicit exclusions for JS code literals (technical identifiers, DOM/CSS
    //    tokens, WASM op names, routes/legacy aliases, and linguistic playground presets).
    let js_technical: BTreeSet<&str> = [
        // Inspection controls, operation names and grammar declaration identifiers.
        "wiki-content",
        "nearest",
        "focus",
        "Arrow",
        "summary",
        "ArrowDown",
        "ArrowUp",
        "data-match",
        "id=\"sec-pos-",
        "data-pos=\"",
        "data-target",
        "sti",
        "inflect_verb",
        "ortho_convert",
        "from_qru",
        "grc",
        "ocs_doublet",
        "adapt_loan",
        "run_rule_playground",
        "derive_root",
        "derive_children",
        "grade_words",
        "mt_transduce",
        "derive_psl_ablate",
        "mt_lexicon",
        "button[data-speak]",
        "button[data-skip]",
        "render_",
        "clean_",
        // Web Audio & Ruthenian §2 grapheme technical identifiers in voice.js
        "szcz",
        "tcz",
        "dzz",
        "lowpass",
        "sawtooth",
        "sine",
        "bandpass",
        "suspended",
        "afterbegin",
        "toggle",
        "beforeend",
        "[data-word]",
        "psl.rs",
        "psl",
        "grammar",
        "table",
        "l_participle",
        "imperative",
        "ending",
        "a.wikilink, [data-cell], [data-law], [data-category]",
        "aria-expanded",
        "aside",
        "inspection",
        // DOM / CSS / JS / Web API tokens
        "scroll",
        "utf-8",
        "en-US",
        "string",
        "number",
        "object",
        "undefined",
        "true",
        "false",
        "click",
        "input",
        "submit",
        "keydown",
        "hashchange",
        "resize",
        "open",
        "active",
        "enter",
        "ready",
        "error",
        "wasm-line",
        "wasm-line ready",
        "wasm-line error",
        "aria-pressed",
        "aria-label",
        "placeholder",
        "content",
        "href",
        "Enter",
        "Escape",
        "BUTTON",
        "INPUT",
        "TEXTAREA",
        "SELECT",
        "prefers-reduced-motion",
        "reduce",
        "start",
        "end",
        "none",
        "struck",
        "row-accent",
        "err-box",
        "said-box",
        "dim",
        "bone",
        "gold",
        "copper",
        "mono",
        "wikilink",
        "wiki-tab",
        "search-row",
        "layer-tag",
        "btn",
        "btn active",
        "l-ocs",
        "l-l1",
        "l-l2",
        "l-l3",
        "l-l4",
        "l-l5",
        "amp",
        "lt",
        "gt",
        "quot",
        "rgba",
        "crates",
        "szcz",
        // WASM ops, API payload keys, grammatical feature enum keys, station names
        "ping",
        "inflect_",
        "analyze_form",
        "derive_psl",
        "derive_adjective",
        "syllabify",
        "syntax_check",
        "Nominative",
        "Vocative",
        "Accusative",
        "Genitive",
        "Ablative",
        "Dative",
        "Instrumental",
        "Locative",
        "Singular",
        "Dual",
        "Plural",
        "Masculine",
        "Feminine",
        "Neuter",
        "First",
        "Second",
        "Third",
        "Animate",
        "Inanimate",
        "Definite",
        "Indefinite",
        "Noun",
        "Verb",
        "Adjective",
        "Adverb",
        "Pronoun",
        "Preposition",
        "Conjunction",
        "Numeral",
        "Particle",
        "noun",
        "verb",
        "adj",
        "adjective",
        "adv",
        "pron",
        "pronoun",
        "num",
        "numeral",
        "prep",
        "conj",
        "particle",
        "long",
        "short",
        "personal",
        "clitic",
        "reflexive",
        "this",
        "that",
        "moj",
        "tvoj",
        "svoj",
        "nasz",
        "vasz",
        "who",
        "what",
        "whose",
        "which",
        "what_kind",
        "relative",
        "host",
        "position",
        "order",
        "government",
        "dual",
        "negation",
        "definiteness",
        "agreement",
        "case",
        "gender",
        "person",
        "const",
        "static",
        "struct",
        "enum",
        "variant",
        "field",
        "rule",
        "type",
        "trait",
        "mod",
        "macro",
        "impl",
        "featured_entries",
        "bible_parallel",
        "colexification",
        "Layer",
        "Layer1OcsDoublet",
        "Layer2",
        "Layer3",
        "Layer4",
        "Layer5",
        "ruthenian-core",
        "lib.rs",
        "_other",
        "ui_qru.json",
        "colophon.json",
        "search/manifest.json",
        "entries/manifest.json",
        "crates/",
        "/src/",
        // Route identifiers and explicit legacy route aliases
        "main",
        "word",
        "special",
        "appendix",
        "glavnaja",
        "slovo",
        "statja",
        "paradigma",
        "zakon",
        "poisk",
        "random",
        "sklonjenije",
        "fonologija",
        "sintaksis",
        "grammatika",
        "biblija",
        "kolofon",
        "Spjecialjnoje:",
        "Prilozzjenije:",
        "Sluczajnaja",
        "lexicography",
        "morphology",
        "historical",
        "phonetics",
        "orthography",
        "derivation",
        "syntax",
        "corpus",
        "colophon",
        "infotheory",
        // Station JSON backward-compat key fallbacks in appendix.js
        // Explicit linguistic playground preset inputs in special.js & appendix.js
        "pjekti",
        "dom",
        "Drug",
        "drug",
        "notczj'",
        "notczj",
        "sluga'",
        "zzena",
        "okno",
        "polje",
        "konj",
        "golova",
        "dobryj",
        "novyj",
        "svjetlyj",
        "sladkij",
        "pisatj'",
        "czitatj",
        "govoritj",
        "vidjetj'",
        "njesti",
        "mogti",
        "idti",
        "jesti",
        "bytj",
        "doma",
        "gorod",
        "djenj",
        "svjet",
        "svjetcza",
        "mjedzza",
        "moloko",
        "*golvà",
        "*gordъ",
        "*dьnь",
        "*světъ",
        "*svěťa",
        "*medja",
        "*noťь",
        "*melko",
        "sz'czi",
        "szczi",
        "pod'jezd",
        "V naczali sotvoril Bog njebo i zjemlju.",
        "ta dobraja kniga",
        "*ta dobra kniga",
        "*iz domogo",
        "iz doma",
        "ta dobraja knizi jestje",
        "*dva doma jesut",
        "dobrjejszij brata",
        // Loanword & sound-law rule playground presets in grammar.js & special.js
        "natio",
        "Zeitgeist",
        "noun fem inan",
        "przyjaźń",
        "budoucnost",
        "(jest (korjenj star) (istocznik (kogo (mn (slovo nov)))))\n\
         (rjecz (hranitj drjevo smysl) (davatj grammatika (mn forma)))\n\
         (jesli (kakov smysl njejasjen) (! (pokazyvatj (mn variant))))\n\
         (byl (czitatj (zz ja) (knjiga (izze (byl (davatj ty izze))))))",
        "systema",
        "philosophia",
        "logos",
        "yoga",
        "pal: k => cz / _ i",
        "ruki boki",
        "pal: g => zz / _ i",
        "nogi bogi",
        "shift: k => g",
        "kolo ruka",
        "syntax_fix",
        "syntax_lemmas",
        "adverb",
        "write",
        "ast_reader",
        "orv",
        "zle",
        "ort",
        "kornjeslov",
        // Root page: stages, outcomes and its data file.
        "sla-pro",
        "ine-bsl-pro",
        "ine-pro",
        "roots",
        "grade",
        "inflect_noun",
        "korjenj",
        "jadro",
        "sla-pro:",
        "hit",
        "other_root",
        "unsourced",
        "gap",
        "root.outcome.",
        "[data-depth]",
        "[data-open]",
        "all",
        "keep",
        "change",
        "json",
        "div",
        "button",
        "Plain",
        "Liturgical",
        "Latin",
        "Cyrillic",
        // Prefix of a guessed root in the data, not shown text.
        "root:",
        // Operations and playground presets of `library.js`.
        "lib_word",
        "lib_stored",
        "lib_write",
        "lib_read",
        "(vidjetj ja (zvjezda mal))",
        "(ljubitj ja (kniga (czitatj Bratr izze)))",
        "(spatj (Kot czern 3))",
        "(know I truth)",
        "Moja sjestra ljubit svoj staryj dom.",
        "Czto vidisz?",
    ]
    .into_iter()
    .collect();

    // All JS files in `site/js/` are converted — zero deferred files remain.
    let js_files = [
        "site/js/app.js",
        "site/js/appendix.js",
        "site/js/article.js",
        "site/js/atlas.js",
        "site/js/data.js",
        "site/js/grammar.js",
        "site/js/inspect.js",
        "site/js/library.js",
        "site/js/root.js",
        "site/js/special.js",
        "site/js/strings.js",
        "site/js/voice.js",
        "site/js/wasm.js",
    ];

    for rel in js_files {
        let src = fs::read_to_string(root.join(rel)).unwrap_or_else(|e| panic!("read {rel}: {e}"));
        for (line, lit, is_tpl, ctx) in extract_js_literals(&src) {
            let trimmed = lit.trim();
            if trimmed.is_empty() {
                continue;
            }
            // Skip module imports and file/URL paths.
            if ctx.contains("import ")
                || ctx.contains("from ")
                || ctx.contains("new URL(")
                || ctx.contains("fetch(")
                || ctx.contains("createWasmClient(")
                || ctx.contains("createDataClient(")
                || ctx.contains("querySelector")
                || ctx.contains("getElementById(")
                || ctx.contains("matchMedia(")
                || trimmed.starts_with("./")
                || trimmed.starts_with("../")
                || trimmed.starts_with("stations/")
                || trimmed.starts_with("search/")
                || trimmed.starts_with("entries/")
                || trimmed.starts_with("corpus/")
                || trimmed.starts_with('#')
                || trimmed.starts_with('.')
            {
                continue;
            }
            // Verify literal `t('...')` keys exist in `strings.json`, then skip them.
            if string_keys.contains(trimmed) {
                continue;
            }
            if trimmed.starts_with("gram.abbr.")
                || trimmed == "ui.lang."
                || trimmed.starts_with("gram.pos.")
                || trimmed.starts_with("grammar.kind.")
                || trimmed.starts_with("morph.pron.")
                || trimmed.starts_with("syntax.issue.")
                || trimmed.starts_with("example.")
            {
                continue;
            }
            if js_technical.contains(trimmed) || declared_tokens.contains(trimmed) {
                continue;
            }
            // Skip pure HTML attribute bridges between `${...}` inside an open tag (`" class="`, `" width="`, `" style="..." aria-label="`).
            if is_tpl
                && lit.starts_with('"')
                && (lit.ends_with("=\"") || lit.ends_with("='"))
                && !lit.contains('>')
            {
                continue;
            }
            // For HTML fragments (in template chunks or quoted strings), scan ONLY visible text outside HTML tags!
            let inspect = if lit.contains('<') || (is_tpl && lit.contains('>')) {
                // If this chunk starts in the middle of an opening tag (e.g. `" class="...">${x}`),
                // drop everything up to the closing `>` first.
                let slice = match (lit.find('>'), lit.find('<')) {
                    (Some(gt), Some(lt)) if gt < lt => &lit[gt + 1..],
                    (Some(gt), None) => &lit[gt + 1..],
                    _ => lit.as_str(),
                };
                // Also drop any trailing partial opening tag starting with `<`.
                let slice = if let Some(lt) = slice.rfind('<') {
                    if !slice[lt..].contains('>') {
                        &slice[..lt]
                    } else {
                        slice
                    }
                } else {
                    slice
                };
                html_visible_text(slice)
            } else if is_tpl {
                // Non-HTML template chunk (URL/class/attribute builder like `#/${x}/${y}` or `btn ${x}`)
                if trimmed.starts_with("HTTP ")
                    || trimmed.starts_with("sec-pos-")
                    || trimmed.starts_with("g-")
                    || trimmed.ends_with(".json")
                {
                    continue;
                }
                lit.clone()
            } else {
                lit.clone()
            };

            for word in inspect
                .split(|c: char| !c.is_ascii_alphabetic() && c != '\'')
                .filter(|w| !w.is_empty())
            {
                let bare = word.trim_matches('\'');
                if !has_three_lower_ascii(bare) {
                    continue;
                }
                if declared_tokens.contains(bare) || js_technical.contains(bare) {
                    continue;
                }
                bad.push(format!(
                    "{rel}:{line}: unconverted literal word `{word}` in `{trimmed}`"
                ));
            }
        }
    }

    assert!(
        bad.is_empty(),
        "unconverted interface literals found:\n{}",
        bad.join("\n")
    );
}
