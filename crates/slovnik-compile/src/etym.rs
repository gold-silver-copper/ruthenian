//! Etymology template and Polish `Etymology tree` parsers for Layers 1, 2, and 3.
//!
//! Extracts:
//! - Upward Proto-Slavic inheritance (`{{inh|...|sla-pro|*...}}`, Polish `Etymology tree`
//!   `Proto-Slavic *...` lines)
//! - Classical learned loans (`la`, `LL.`, `ML.`, `NL.`, `la-lat`, `la-med`, `la-new`,
//!   `grc`, `el`, `sa`) from `bor`/`bor+`/`lbor`/`der`/`ety`/`etymon`
//! - Morphological affixation & compounding (`af`/`affix`/`prefix`/`suffix`/`com`/`compound`)
//!   for deterministic Layer 2 derivation replay onto known Ruthenian roots.

use slovnik_phonology::normalize_psl;

use crate::raw::{RawEntry, RawEtymTemplate};

/// Classical source language for §12.3 Layer 3 learned loans.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClassicalLang {
    Latin,
    Greek,
    Sanskrit,
}

impl ClassicalLang {
    pub fn from_code(code: &str) -> Option<Self> {
        match code.trim() {
            "la" | "LL." | "ML." | "NL." | "EL." | "VL." | "la-lat" | "la-med" | "la-new"
            | "la-ecc" | "la-vul" => Some(Self::Latin),
            "grc" | "el" | "gkm" | "grc-koi" => Some(Self::Greek),
            "sa" => Some(Self::Sanskrit),
            _ => None,
        }
    }

    pub const fn prefix(self) -> &'static str {
        match self {
            Self::Latin => "la",
            Self::Greek => "grc",
            Self::Sanskrit => "sa",
        }
    }
}

/// Extracted classical etymon from `etymology_templates` or `etymology_text`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClassicalEtymon {
    pub lang: ClassicalLang,
    pub word: String,
    pub via_template: String,
}

/// Extracted affixation or compound derivation structure from `etymology_templates`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AffixEtymon {
    pub kind: &'static str,
    pub parts: Vec<String>,
}

fn clean_etymon_term(raw: &str) -> String {
    raw.split('<')
        .next()
        .unwrap_or(raw)
        .split('#')
        .next()
        .unwrap_or(raw)
        .trim()
        .to_owned()
}

/// Extract a Proto-Slavic etymon (`normalized_psl`) from `etymology_templates`
/// (`inh`/`inh+`/`der`/`ety`/`etymon`) OR from Polish/English `Etymology tree` headers!
pub fn extract_psl_etymon(entry: &RawEntry) -> Option<String> {
    // 1. Check structured templates
    for tpl in &entry.etymology_templates {
        let name = tpl.name.as_str();
        if matches!(name, "inh" | "inh+" | "der" | "der+" | "bor" | "bor+")
            && tpl.arg_str("2") == Some("sla-pro")
            && let Some(term) = tpl.arg_str("3")
        {
            let clean = clean_etymon_term(term);
            let norm = normalize_psl(&clean);
            if !norm.is_empty() {
                return Some(norm);
            }
        }
        if matches!(name, "ety" | "etymon") {
            // Look for `sla-pro:*...` in numbered args
            for idx in 2..=12 {
                let key = idx.to_string();
                if let Some(val) = tpl.arg_str(&key)
                    && let Some(rest) = val.strip_prefix("sla-pro:")
                {
                    let clean = clean_etymon_term(rest);
                    let norm = normalize_psl(&clean);
                    if !norm.is_empty() {
                        return Some(norm);
                    }
                }
            }
        }
    }

    // 2. Check Polish (and other) `Etymology tree` headers in `etymology_text`!
    // In Polish.jsonl, 47,316 entries have `Etymology tree\n...Proto-Slavic *...\n`.
    if let Some(ref text) = entry.etymology_text
        && text.starts_with("Etymology tree")
    {
        // Take the LAST `Proto-Slavic *...` line in the tree (closest ancestor to the word!).
        let mut last_psl: Option<String> = None;
        for line in text.lines().take(40) {
            let trimmed = line.trim();
            if let Some(rest) = trimmed.strip_prefix("Proto-Slavic ") {
                let candidate = rest
                    .split_whitespace()
                    .next()
                    .unwrap_or("")
                    .trim_end_matches(['?', ',', ';', '.']);
                // Skip pure affixes like `*-ьje` if we already found a root
                if candidate.starts_with("*-") || candidate.ends_with('-') {
                    continue;
                }
                let norm = normalize_psl(candidate);
                if !norm.is_empty() {
                    last_psl = Some(norm);
                }
            }
        }
        if last_psl.is_some() {
            return last_psl;
        }
    }

    None
}

/// Extract a Classical (Latin / Ancient Greek / Sanskrit) etymon for §12.3 Layer 3.
pub fn extract_classical_etymon(entry: &RawEntry) -> Option<ClassicalEtymon> {
    // Check explicit loan templates first (`bor`, `bor+`, `lbor`, `slbor`, `ubor`, `der`, `ety`, `etymon`).
    let mut best: Option<ClassicalEtymon> = None;

    for tpl in &entry.etymology_templates {
        let name = tpl.name.as_str();
        if matches!(
            name,
            "bor" | "bor+" | "lbor" | "slbor" | "ubor" | "der" | "der+" | "learned borrowing"
        ) {
            if let Some(src_code) = tpl.arg_str("2")
                && let Some(cl) = ClassicalLang::from_code(src_code)
                && let Some(term) = tpl.arg_str("3")
            {
                let clean = clean_etymon_term(term);
                if !clean.is_empty() && !clean.starts_with('-') && !clean.ends_with('-') {
                    let cand = ClassicalEtymon {
                        lang: cl,
                        word: clean,
                        via_template: name.to_owned(),
                    };
                    // Prefer direct `bor`/`lbor` over distant `der`
                    if matches!(
                        name,
                        "bor" | "bor+" | "lbor" | "slbor" | "learned borrowing"
                    ) {
                        return Some(cand);
                    }
                    if best.is_none() {
                        best = Some(cand);
                    }
                }
            }
        } else if matches!(name, "ety" | "etymon") {
            let mut is_borrowing_ctx = false;
            for idx in 2..=12 {
                let key = idx.to_string();
                let Some(val) = tpl.arg_str(&key) else {
                    continue;
                };
                if val.starts_with(':') {
                    is_borrowing_ctx = matches!(
                        val,
                        ":bor" | ":lbor" | ":slbor" | ":ubor" | ":der" | ":from"
                    );
                    continue;
                }
                if let Some((code, term)) = val.split_once(':')
                    && let Some(cl) = ClassicalLang::from_code(code)
                {
                    let clean = clean_etymon_term(term);
                    if !clean.is_empty() && !clean.starts_with('-') && !clean.ends_with('-') {
                        let cand = ClassicalEtymon {
                            lang: cl,
                            word: clean,
                            via_template: format!("{name}({code})"),
                        };
                        if is_borrowing_ctx {
                            return Some(cand);
                        }
                        if best.is_none() {
                            best = Some(cand);
                        }
                    }
                }
            }
        }
    }

    best
}

fn collect_numbered_parts(tpl: &RawEtymTemplate, start: usize) -> Vec<String> {
    let mut parts = Vec::new();
    for idx in start..=8 {
        let key = idx.to_string();
        if let Some(val) = tpl.arg_str(&key) {
            let clean = clean_etymon_term(val);
            if !clean.is_empty() && !clean.starts_with(':') {
                // Strip optional `lang:` prefix inside `ety`
                let stripped = clean
                    .split_once(':')
                    .map_or(clean.as_str(), |(_, rhs)| rhs)
                    .trim()
                    .to_owned();
                if !stripped.is_empty() {
                    parts.push(stripped);
                }
            }
        }
    }
    parts
}

/// Extract morphological derivation structure (`af`, `affix`, `prefix`, `suffix`,
/// `com`, `compound`, `confix`, or `ety` `:af`/`:afeq`) for Layer 2 replay.
pub fn extract_affix_etymon(entry: &RawEntry) -> Option<AffixEtymon> {
    for tpl in &entry.etymology_templates {
        match tpl.name.as_str() {
            "af" | "affix" | "surf" | "surface analysis" => {
                let parts = collect_numbered_parts(tpl, 2);
                if parts.len() >= 2 {
                    return Some(AffixEtymon { kind: "af", parts });
                }
            }
            "pre" | "prefix" => {
                let mut parts = collect_numbered_parts(tpl, 2);
                if parts.len() >= 2 {
                    if let Some(first) = parts.first_mut()
                        && !first.ends_with('-')
                    {
                        first.push('-');
                    }
                    return Some(AffixEtymon {
                        kind: "prefix",
                        parts,
                    });
                }
            }
            "suf" | "suffix" => {
                let mut parts = collect_numbered_parts(tpl, 2);
                if parts.len() >= 2 {
                    if let Some(last) = parts.last_mut()
                        && !last.starts_with('-')
                    {
                        *last = format!("-{last}");
                    }
                    return Some(AffixEtymon {
                        kind: "suffix",
                        parts,
                    });
                }
            }
            "com" | "compound" => {
                let parts = collect_numbered_parts(tpl, 2);
                if parts.len() >= 2 {
                    return Some(AffixEtymon {
                        kind: "compound",
                        parts,
                    });
                }
            }
            "confix" => {
                let mut parts = collect_numbered_parts(tpl, 2);
                if parts.len() >= 3 {
                    if let Some(first) = parts.first_mut()
                        && !first.ends_with('-')
                    {
                        first.push('-');
                    }
                    if let Some(last) = parts.last_mut()
                        && !last.starts_with('-')
                    {
                        *last = format!("-{last}");
                    }
                    return Some(AffixEtymon {
                        kind: "confix",
                        parts,
                    });
                }
            }
            "ety" | "etymon" => {
                let mut saw_af = false;
                let mut parts = Vec::new();
                for idx in 2..=10 {
                    let key = idx.to_string();
                    if let Some(val) = tpl.arg_str(&key) {
                        if matches!(val, ":af" | ":afeq" | ":com") {
                            saw_af = true;
                            continue;
                        }
                        if val.starts_with(':') {
                            saw_af = false;
                            continue;
                        }
                        if saw_af {
                            let clean = clean_etymon_term(val);
                            let stripped = clean
                                .split_once(':')
                                .map_or(clean.as_str(), |(_, rhs)| rhs)
                                .trim()
                                .to_owned();
                            if !stripped.is_empty() {
                                parts.push(stripped);
                            }
                        }
                    }
                }
                if parts.len() >= 2 {
                    return Some(AffixEtymon {
                        kind: "ety_af",
                        parts,
                    });
                }
            }
            _ => {}
        }
    }
    None
}
