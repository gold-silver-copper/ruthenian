//! Synchronic Ruthenian phonetics: G2P → IPA (broad and narrow), syllabification
//! (Maximal Onset + Sonority Sequencing within §2.5 `CCCVCC`), phonotactic
//! validation, deterministic nonce-word generation, and corpus phoneme statistics.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// Broad phonemic and narrow phonetic IPA transcription of a Ruthenian word.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IpaTranscription {
    pub input: String,
    pub broad: String,
    pub narrow: String,
    pub syllables_ipa: Vec<String>,
}

/// Detailed phonotactic validation report for a Ruthenian word.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PhonotacticReport {
    pub valid: bool,
    pub word: String,
    pub syllables: Vec<String>,
    pub issues: Vec<String>,
}

/// A phonotactically valid, deterministically generated Ruthenian nonce word.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NonceWord {
    pub word: String,
    pub syllables: Vec<String>,
    pub ipa_broad: String,
    pub ipa_narrow: String,
}

/// Deterministic corpus-level phonological statistics.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PhonemeStats {
    pub word_count: usize,
    pub total_phonemes: usize,
    pub total_syllables: usize,
    pub consonant_count: usize,
    pub vowel_count: usize,
    pub cv_ratio: f64,
    pub mean_syllables_per_word: f64,
    pub phoneme_frequencies: BTreeMap<String, usize>,
    pub onset_clusters: BTreeMap<String, usize>,
    pub coda_clusters: BTreeMap<String, usize>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SegKind {
    Vowel,
    Consonant,
    Separator,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Segment {
    text: String,
    kind: SegKind,
    /// For consonants: whether palatalized (`ʲ`) or inherently palatal.
    soft: bool,
    /// For iotated vowels (`ja`/`je`/`ji`/`jo`/`ju`/`jy`) after vowel/boundary/`'`.
    iotated: bool,
    /// Base vowel symbol (`a`, `e`, `i`, `o`, `u`, `y`) when `kind == Vowel`.
    vowel: Option<char>,
    /// Sonority rank (0..=5).
    sonority: u8,
}

fn is_vowel_char(c: char) -> bool {
    matches!(c, 'a' | 'e' | 'i' | 'o' | 'u' | 'y')
}

fn is_hushing_or_j(c: &str) -> bool {
    matches!(c, "cz" | "szcz" | "zz" | "sz" | "j")
}

fn is_palatalizable(c: &str) -> bool {
    !is_hushing_or_j(c) && c != "c" && c != "dzz"
}

fn consonant_sonority(c: &str) -> u8 {
    match c {
        "p" | "b" | "t" | "d" | "k" | "g" | "c" | "cz" | "dzz" => 0,
        "f" | "v" | "s" | "z" | "sz" | "zz" | "szcz" | "h" => 1,
        "m" | "n" => 2,
        "l" | "r" => 3,
        "j" => 4,
        _ => 1,
    }
}

/// Tokenize a lowercase Ruthenian word (without trailing class mark `'`) into
/// phonological segments, binding palatalization `j` to consonants and decoding
/// iotated vowels (`ja`/`je`/`ji`/`jo`/`ju`/`jy`).
fn tokenize_word(qru: &str) -> Vec<Segment> {
    let clean = qru.trim().trim_end_matches('\'').to_ascii_lowercase();
    let mut segs: Vec<Segment> = Vec::new();
    let mut i = 0;

    while i < clean.len() {
        let rest = &clean[i..];

        // Multi-letter consonants (longest first; note `dzz` is additive affricate §2.2).
        if rest.starts_with("szcz") {
            segs.push(Segment {
                text: "szcz".to_owned(),
                kind: SegKind::Consonant,
                soft: true,
                iotated: false,
                vowel: None,
                sonority: consonant_sonority("szcz"),
            });
            i += 4;
            continue;
        }
        if rest.starts_with("dzz") {
            segs.push(Segment {
                text: "dzz".to_owned(),
                kind: SegKind::Consonant,
                soft: false,
                iotated: false,
                vowel: None,
                sonority: consonant_sonority("dzz"),
            });
            i += 3;
            continue;
        }
        if rest.starts_with("cz") || rest.starts_with("sz") || rest.starts_with("zz") {
            let tok = &rest[..2];
            segs.push(Segment {
                text: tok.to_owned(),
                kind: SegKind::Consonant,
                soft: tok == "cz",
                iotated: false,
                vowel: None,
                sonority: consonant_sonority(tok),
            });
            i += 2;
            continue;
        }

        let Some(c) = rest.chars().next() else {
            break;
        };

        if c == '\'' {
            segs.push(Segment {
                text: "'".to_owned(),
                kind: SegKind::Separator,
                soft: false,
                iotated: false,
                vowel: None,
                sonority: 0,
            });
            i += 1;
            continue;
        }

        if c == 'j' {
            let next_c = rest.get(1..).and_then(|s| s.chars().next());
            if let Some(v) = next_c.filter(|&vc| is_vowel_char(vc)) {
                let prev_is_palatalizable_c = segs
                    .last()
                    .is_some_and(|s| s.kind == SegKind::Consonant && is_palatalizable(&s.text));
                if prev_is_palatalizable_c {
                    if let Some(last) = segs.last_mut() {
                        last.soft = true;
                    }
                    segs.push(Segment {
                        text: format!("j{v}"),
                        kind: SegKind::Vowel,
                        soft: false,
                        iotated: false,
                        vowel: Some(v),
                        sonority: 5,
                    });
                } else {
                    segs.push(Segment {
                        text: format!("j{v}"),
                        kind: SegKind::Vowel,
                        soft: false,
                        iotated: true,
                        vowel: Some(v),
                        sonority: 5,
                    });
                }
                i += 2;
                continue;
            }
            // Bare `j`: soft sign after consonant, else palatal glide `/j/`.
            let prev_is_c = segs.last().is_some_and(|s| s.kind == SegKind::Consonant);
            if prev_is_c {
                if let Some(last) = segs.last_mut() {
                    if is_palatalizable(&last.text) {
                        last.soft = true;
                    }
                    last.text.push('j');
                }
            } else {
                segs.push(Segment {
                    text: "j".to_owned(),
                    kind: SegKind::Consonant,
                    soft: true,
                    iotated: false,
                    vowel: None,
                    sonority: 4,
                });
            }
            i += 1;
            continue;
        }

        if is_vowel_char(c) {
            // Plain `i` softens a preceding palatalizable consonant (§2.2).
            if c == 'i'
                && let Some(last) = segs.last_mut()
                && last.kind == SegKind::Consonant
                && is_palatalizable(last.text.trim_end_matches('j'))
            {
                last.soft = true;
            }
            segs.push(Segment {
                text: c.to_string(),
                kind: SegKind::Vowel,
                soft: false,
                iotated: false,
                vowel: Some(c),
                sonority: 5,
            });
            i += 1;
            continue;
        }

        if c.is_ascii_alphabetic() {
            let s = c.to_string();
            segs.push(Segment {
                sonority: consonant_sonority(&s),
                text: s,
                kind: SegKind::Consonant,
                soft: false,
                iotated: false,
                vowel: None,
            });
            i += 1;
            continue;
        }

        // Ignore punctuation/spaces inside single-word tokenizer.
        i += c.len_utf8();
    }

    segs
}

fn base_consonant(s: &str) -> &str {
    if s == "j" {
        "j"
    } else {
        s.trim_end_matches('j')
    }
}

fn is_voiced_obstruent(c: &str) -> bool {
    matches!(c, "b" | "d" | "g" | "v" | "z" | "zz" | "dzz")
}

/// Obstruents that trigger regressive voicing (in Slavic, `v` undergoes
/// devoicing but does not trigger voicing of a preceding voiceless obstruent).
fn triggers_voicing(c: &str) -> bool {
    matches!(c, "b" | "d" | "g" | "z" | "zz" | "dzz")
}

fn is_voiceless_obstruent(c: &str) -> bool {
    matches!(c, "p" | "t" | "k" | "f" | "s" | "sz" | "cz" | "szcz" | "c" | "h")
}

fn devoice_obstruent(c: &str) -> &'static str {
    match c {
        "b" => "p",
        "d" => "t",
        "g" => "k",
        "v" => "f",
        "z" => "s",
        "zz" => "sz",
        "dzz" => "cz",
        _ => "",
    }
}

fn voice_obstruent(c: &str) -> &'static str {
    match c {
        "p" => "b",
        "t" => "d",
        "k" => "g",
        "f" => "v",
        "s" => "z",
        "sz" => "zz",
        "cz" => "dzz",
        "c" => "dz",
        "h" => "gh",
        _ => "",
    }
}

fn consonant_to_ipa(base: &str, soft: bool) -> String {
    let mut s = match base {
        "c" => "t͡s".to_owned(),
        "dz" => "d͡z".to_owned(),
        "cz" => "t͡ɕ".to_owned(),
        "dzz" => "d͡ʒ".to_owned(),
        "sz" => "ʂ".to_owned(),
        "zz" => "ʐ".to_owned(),
        "szcz" => "ɕː".to_owned(),
        "h" => "x".to_owned(),
        "gh" => "ɣ".to_owned(),
        other => other.to_owned(),
    };
    if soft && is_palatalizable(base) && base != "dz" && base != "gh" {
        s.push('ʲ');
    }
    s
}

fn vowel_to_ipa(v: char, iotated: bool, after_soft_jy: bool) -> String {
    let sym = match v {
        'a' => "a",
        'e' => "e",
        'i' => "i",
        'o' => "o",
        'u' => "u",
        'y' => {
            if after_soft_jy {
                "i"
            } else {
                "ɨ"
            }
        }
        _ => "",
    };
    if iotated {
        format!("j{sym}")
    } else {
        sym.to_owned()
    }
}

/// Determine whether a consonant slice forms a legal Slavic syllable onset
/// (≤ 3 consonant phonemes, obeying Sonority Sequencing or permissible `s/z/sz/v`
/// extrametrical initial clusters).
fn is_valid_onset(cluster: &[&Segment]) -> bool {
    match cluster.len() {
        0 | 1 => true,
        2 => {
            let Some(a) = cluster.first() else { return false };
            let Some(b) = cluster.get(1) else { return false };
            let ba = base_consonant(&a.text);
            let bb = base_consonant(&b.text);
            if ba == bb {
                return false;
            }
            if a.sonority < b.sonority {
                return true;
            }
            // Slavic allows sibilant/labiodental + obstruent (`st`, `sk`, `sp`, `sv`, `zd`, `zg`, `szk`, `vd`, `vz`)
            // and stop + stop (`pt`, `kt`, `gd`, `tk`, `db`).
            matches!(ba, "s" | "z" | "sz" | "zz" | "v" | "f") && b.sonority <= 2
                || (a.sonority == 0 && b.sonority == 0 && matches!((ba, bb), ("p", "t") | ("k", "t") | ("t", "k") | ("g", "d") | ("k", "n")))
        }
        3 => {
            let Some(a) = cluster.first() else { return false };
            let Some(b) = cluster.get(1) else { return false };
            let Some(c) = cluster.get(2) else { return false };
            let ba = base_consonant(&a.text);
            // Classic Slavic CCC onsets: sibilant/v + stop + liquid/nasal/v (`str`, `skr`, `spr`, `zdr`, `skl`, `spl`, `stv`, `vzg`, `vstr`).
            matches!(ba, "s" | "z" | "sz" | "v") && b.sonority <= 1 && c.sonority >= 2
        }
        _ => false,
    }
}

/// Syllabify a Ruthenian word using the Maximal Onset Principle + Sonority
/// Sequencing Principle within §2.5's `CCCVCC` ceiling.
pub fn syllabify(qru: &str) -> Vec<String> {
    let segs = tokenize_word(qru);
    let vowel_positions: Vec<usize> = segs
        .iter()
        .enumerate()
        .filter_map(|(idx, s)| (s.kind == SegKind::Vowel).then_some(idx))
        .collect();

    if vowel_positions.is_empty() {
        let trimmed = qru.trim().trim_end_matches('\'');
        return if trimmed.is_empty() {
            Vec::new()
        } else {
            vec![trimmed.to_ascii_lowercase()]
        };
    }

    // Determine syllable start indices in `segs`.
    let mut starts = Vec::with_capacity(vowel_positions.len());
    starts.push(0);

    for pair in vowel_positions.windows(2) {
        let Some(&v1) = pair.first() else { continue };
        let Some(&v2) = pair.get(1) else { continue };

        // Intervocalic segments (excluding pure separators when evaluating clusters).
        let between_indices: Vec<usize> = ((v1 + 1)..v2)
            .filter(|&k| segs.get(k).is_some_and(|s| s.kind == SegKind::Consonant))
            .collect();

        if between_indices.is_empty() {
            // Hiatus: split right before `v2` (or separator before `v2`).
            starts.push(v1 + 1);
            continue;
        }

        // Maximal Onset: try largest suffix of `between_indices` (up to 3) that is a valid onset
        // while keeping coda ≤ 2 when possible.
        let mut chosen_split_pos = between_indices.len(); // fallback: all in coda
        let max_onset = between_indices.len().min(3);
        for onset_len in (1..=max_onset).rev() {
            let split_at = between_indices.len() - onset_len;
            let coda_len = split_at;
            if coda_len > 2 && onset_len < 3 {
                continue;
            }
            let onset_segs: Vec<&Segment> = between_indices
                .get(split_at..)
                .unwrap_or(&[])
                .iter()
                .filter_map(|&k| segs.get(k))
                .collect();
            if is_valid_onset(&onset_segs) {
                chosen_split_pos = split_at;
                break;
            }
        }
        // If no onset kept coda <= 2, pick longest valid onset unconditionally.
        if chosen_split_pos == between_indices.len() {
            for onset_len in (1..=max_onset).rev() {
                let split_at = between_indices.len() - onset_len;
                let onset_segs: Vec<&Segment> = between_indices
                    .get(split_at..)
                    .unwrap_or(&[])
                    .iter()
                    .filter_map(|&k| segs.get(k))
                    .collect();
                if is_valid_onset(&onset_segs) {
                    chosen_split_pos = split_at;
                    break;
                }
            }
        }

        let seg_boundary = between_indices
            .get(chosen_split_pos)
            .copied()
            .unwrap_or(v2);
        starts.push(seg_boundary);
    }

    let mut out = Vec::with_capacity(starts.len());
    for (idx, &start) in starts.iter().enumerate() {
        let end = starts.get(idx + 1).copied().unwrap_or(segs.len());
        let mut syl = String::new();
        for seg in segs.get(start..end).unwrap_or(&[]) {
            syl.push_str(&seg.text);
        }
        out.push(syl);
    }
    out
}

/// Convert a Ruthenian word (or space-separated words) to broad phonemic `/.../`
/// and narrow phonetic `[...]` IPA transcriptions.
pub fn to_ipa(qru: &str) -> IpaTranscription {
    let words: Vec<&str> = qru.split_whitespace().collect();
    if words.len() > 1 {
        let mut broad_parts = Vec::with_capacity(words.len());
        let mut narrow_parts = Vec::with_capacity(words.len());
        let mut syls = Vec::new();
        for w in words {
            let sub = to_ipa_single_word(w);
            broad_parts.push(sub.broad.trim_matches('/').to_owned());
            narrow_parts.push(sub.narrow.trim_matches(['[', ']']).to_owned());
            syls.extend(sub.syllables_ipa);
        }
        return IpaTranscription {
            input: qru.to_owned(),
            broad: format!("/{}/", broad_parts.join(" ")),
            narrow: format!("[{}]", narrow_parts.join(" ")),
            syllables_ipa: syls,
        };
    }
    to_ipa_single_word(qru)
}

fn to_ipa_single_word(qru: &str) -> IpaTranscription {
    let segs = tokenize_word(qru);

    // Broad transcription (phonemic, no final devoicing or voicing assimilation).
    let mut broad_body = String::new();
    for (idx, seg) in segs.iter().enumerate() {
        match seg.kind {
            SegKind::Separator => {}
            SegKind::Consonant => {
                let base = base_consonant(&seg.text);
                broad_body.push_str(&consonant_to_ipa(base, seg.soft));
            }
            SegKind::Vowel => {
                if let Some(v) = seg.vowel {
                    let after_soft_jy = v == 'y'
                        && idx > 0
                        && segs.get(idx - 1).is_some_and(|p| p.kind == SegKind::Consonant && p.soft);
                    broad_body.push_str(&vowel_to_ipa(v, seg.iotated, after_soft_jy));
                }
            }
        }
    }

    // Narrow transcription: apply regressive voicing assimilation & word-final obstruent devoicing.
    let mut narrow_bases: Vec<String> = segs
        .iter()
        .map(|s| base_consonant(&s.text).to_owned())
        .collect();

    // Right-to-left voicing assimilation across obstruent clusters.
    let mut last_obstruent_state: Option<bool> = None; // Some(true)=voiced, Some(false)=voiceless
    let mut seen_trailing_segment = false;
    for idx in (0..segs.len()).rev() {
        let Some(seg) = segs.get(idx) else { continue };
        match seg.kind {
            SegKind::Separator => {}
            SegKind::Vowel => {
                last_obstruent_state = None;
                seen_trailing_segment = true;
            }
            SegKind::Consonant => {
                let base = narrow_bases.get(idx).map(String::as_str).unwrap_or("");
                if !seen_trailing_segment {
                    // Word-final obstruent devoicing (§2.5).
                    if is_voiced_obstruent(base) {
                        let dev = devoice_obstruent(base);
                        if !dev.is_empty()
                            && let Some(slot) = narrow_bases.get_mut(idx)
                        {
                            *slot = dev.to_owned();
                        }
                        last_obstruent_state = Some(false);
                    } else if is_voiceless_obstruent(base) {
                        last_obstruent_state = Some(false);
                    } else {
                        last_obstruent_state = None;
                    }
                    seen_trailing_segment = true;
                } else {
                    match last_obstruent_state {
                        Some(false) if is_voiced_obstruent(base) => {
                            let dev = devoice_obstruent(base);
                            if !dev.is_empty()
                                && let Some(slot) = narrow_bases.get_mut(idx)
                            {
                                *slot = dev.to_owned();
                            }
                        }
                        Some(true) if is_voiceless_obstruent(base) => {
                            let voi = voice_obstruent(base);
                            if !voi.is_empty()
                                && let Some(slot) = narrow_bases.get_mut(idx)
                            {
                                *slot = voi.to_owned();
                            }
                        }
                        _ => {
                            if triggers_voicing(base) {
                                last_obstruent_state = Some(true);
                            } else if is_voiceless_obstruent(base) {
                                last_obstruent_state = Some(false);
                            } else {
                                last_obstruent_state = None;
                            }
                        }
                    }
                }
            }
        }
    }

    let mut narrow_body = String::new();
    for (idx, seg) in segs.iter().enumerate() {
        match seg.kind {
            SegKind::Separator => {}
            SegKind::Consonant => {
                let base = narrow_bases.get(idx).map(String::as_str).unwrap_or("");
                narrow_body.push_str(&consonant_to_ipa(base, seg.soft));
            }
            SegKind::Vowel => {
                if let Some(v) = seg.vowel {
                    let after_soft_jy = v == 'y'
                        && idx > 0
                        && segs.get(idx - 1).is_some_and(|p| p.kind == SegKind::Consonant && p.soft);
                    narrow_body.push_str(&vowel_to_ipa(v, seg.iotated, after_soft_jy));
                }
            }
        }
    }

    let syllables_ipa: Vec<String> = syllabify(qru)
        .into_iter()
        .map(|syl| {
            let sub_segs = tokenize_word(&syl);
            let mut out = String::new();
            for (idx, seg) in sub_segs.iter().enumerate() {
                match seg.kind {
                    SegKind::Separator => {}
                    SegKind::Consonant => {
                        out.push_str(&consonant_to_ipa(base_consonant(&seg.text), seg.soft));
                    }
                    SegKind::Vowel => {
                        if let Some(v) = seg.vowel {
                            let after_soft_jy = v == 'y'
                                && idx > 0
                                && sub_segs
                                    .get(idx - 1)
                                    .is_some_and(|p| p.kind == SegKind::Consonant && p.soft);
                            out.push_str(&vowel_to_ipa(v, seg.iotated, after_soft_jy));
                        }
                    }
                }
            }
            out
        })
        .collect();

    IpaTranscription {
        input: qru.to_owned(),
        broad: format!("/{broad_body}/"),
        narrow: format!("[{narrow_body}]"),
        syllables_ipa,
    }
}

/// Validate a Ruthenian word against the §2.1–§2.5 orthography and phonotactic rules.
pub fn validate_phonotactics(qru: &str) -> PhonotacticReport {
    let trimmed = qru.trim();
    let mut issues = Vec::new();

    if trimmed.is_empty() {
        issues.push("empty word".to_owned());
        return PhonotacticReport {
            valid: false,
            word: qru.to_owned(),
            syllables: Vec::new(),
            issues,
        };
    }

    // 1. Character inventory check (Ruthenian ASCII only; no q, w, x, non-ASCII).
    if let Err(err) = ruthenian_orthography::Ruthenian::parse(trimmed) {
        issues.push(format!("invalid Ruthenian orthography: {err}"));
    }

    let lower = trimmed.trim_end_matches('\'').to_ascii_lowercase();

    // 2. No `j` after hushing consonant before a vowel (§2.2, §3.8 rule 2) and no `jj`
    //    except morphological soft-sign + iotated vowel (`noczjju`, `bjeljje`).
    for hush in ["szcz", "cz", "zz", "sz"] {
        for v in ['a', 'e', 'i', 'o', 'u', 'y'] {
            let illegal = format!("{hush}j{v}");
            if lower.contains(&illegal) {
                issues.push(format!(
                    "illegal palatal glide `{illegal}` after hushing consonant `{hush}`"
                ));
            }
        }
    }
    if lower.contains("jjj") {
        issues.push("triple `j` sequence `jjj` is illegal".to_owned());
    }

    // 3. No triple identical letters (note `zz` is one phoneme `ж`, so `zzz` is illegal).
    let chars: Vec<char> = lower.chars().collect();
    for win in chars.windows(3) {
        if win.first() == win.get(1) && win.get(1) == win.get(2)
            && let Some(&c) = win.first()
        {
            issues.push(format!("triple repeated character `{c}{c}{c}`"));
        }
    }

    // 4. Syllabify and verify §2.5 `CCCVCC` template.
    let syllables = syllabify(&lower);
    let has_any_vowel = lower.chars().any(is_vowel_char);
    // Only the three single-letter nonsyllabic Slavic clitic prepositions (`v`, `s`, `k`)
    // are permitted without a vocalic nucleus.
    let is_nonsyllabic_clitic = matches!(lower.as_str(), "v" | "s" | "k");
    if !has_any_vowel && !is_nonsyllabic_clitic {
        issues.push("word has no vocalic nucleus".to_owned());
    }

    for syl in &syllables {
        let segs = tokenize_word(syl);
        if let Some(v_pos) = segs.iter().position(|s| s.kind == SegKind::Vowel) {
            let onset_count = segs
                .get(..v_pos)
                .unwrap_or(&[])
                .iter()
                .filter(|s| s.kind == SegKind::Consonant)
                .count();
            let coda_count = segs
                .get((v_pos + 1)..)
                .unwrap_or(&[])
                .iter()
                .filter(|s| s.kind == SegKind::Consonant)
                .count();
            if onset_count > 3 {
                issues.push(format!(
                    "syllable `{syl}` exceeds CCC onset limit ({onset_count} consonants)"
                ));
            }
            if coda_count > 2 {
                issues.push(format!(
                    "syllable `{syl}` exceeds CC coda limit ({coda_count} consonants)"
                ));
            }
        }
    }

    PhonotacticReport {
        valid: issues.is_empty(),
        word: qru.to_owned(),
        syllables,
        issues,
    }
}

/// Deterministic SplitMix64 PRNG (zero external dependencies, identical across platforms/WASM).
struct SplitMix64(u64);

impl SplitMix64 {
    fn new(seed: u64) -> Self {
        Self(seed)
    }

    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    fn pick<'a>(&mut self, items: &'a [&'a str]) -> &'a str {
        if items.is_empty() {
            return "";
        }
        let idx = (self.next_u64() as usize) % items.len();
        items.get(idx).copied().unwrap_or("")
    }

    fn range_inclusive(&mut self, lo: usize, hi: usize) -> usize {
        if hi <= lo {
            return lo;
        }
        lo + ((self.next_u64() as usize) % (hi - lo + 1))
    }
}

const SINGLE_ONSETS: &[&str] = &[
    "b", "v", "g", "d", "z", "k", "l", "m", "n", "p", "r", "s", "t", "c", "cz", "sz", "zz", "h",
];

const CLUSTER_ONSETS: &[&str] = &[
    "pr", "tr", "kr", "br", "dr", "gr", "pl", "kl", "bl", "gl", "sl", "sv", "st", "sk", "sp",
    "sn", "sm", "vr", "vl", "zv", "zn", "ml", "kn", "str", "skr", "spr", "zdr",
];

const PLAIN_VOWELS: &[&str] = &["a", "o", "u", "i", "y", "a", "o", "i"];
const IOTATED_VOWELS: &[&str] = &["je", "ja", "ju", "je"];
const HUSH_VOWELS: &[&str] = &["a", "e", "i", "o", "u"];
const CODAS: &[&str] = &["n", "r", "l", "m", "s", "t", "k", "d", "v", "z", "p", "b", "cz", "sz"];
const FINAL_SOFT_CODAS: &[&str] = &["nj", "lj", "rj", "tj", "sj", "dj", "vj"];

/// Generate `count` deterministic, phonotactically valid Ruthenian nonce words.
pub fn generate_nonce_words(
    seed: u64,
    count: usize,
    min_syllables: usize,
    max_syllables: usize,
) -> Vec<NonceWord> {
    let min_s = min_syllables.max(1);
    let max_s = max_syllables.max(min_s).min(6);
    let mut rng = SplitMix64::new(seed);
    let mut results = Vec::with_capacity(count);
    let mut attempts = 0usize;
    let max_attempts = count.saturating_mul(20).max(50);

    while results.len() < count && attempts < max_attempts {
        attempts += 1;
        let num_syl = rng.range_inclusive(min_s, max_s);
        let mut word = String::new();

        for syl_idx in 0..num_syl {
            // Onset selection
            let onset = if syl_idx == 0 && (rng.next_u64() % 7) == 0 {
                ""
            } else if (rng.next_u64() % 4) == 0 {
                rng.pick(CLUSTER_ONSETS)
            } else {
                rng.pick(SINGLE_ONSETS)
            };

            // Avoid digraph collision across syllable boundary (e.g. `s` + `z` -> `sz`, `z` + `z` -> `zz`, `c` + `z` -> `cz`).
            if let (Some(prev_ch), Some(first_ch)) = (word.chars().last(), onset.chars().next())
                && matches!(
                    (prev_ch, first_ch),
                    ('s', 'z') | ('z', 'z') | ('c', 'z') | ('j', 'a' | 'e' | 'i' | 'o' | 'u' | 'y' | 'j')
                )
            {
                word.push('\'');
            }
            // Avoid double identical consonant across syllable boundary.
            if let (Some(prev_ch), Some(first_ch)) = (word.chars().last(), onset.chars().next())
                && prev_ch == first_ch
                && !is_vowel_char(prev_ch)
            {
                continue;
            }

            word.push_str(onset);

            // Vowel selection obeying §2.2 (no `j` after hushing consonants).
            let ends_hush = onset.ends_with("cz")
                || onset.ends_with("sz")
                || onset.ends_with("zz")
                || onset.ends_with("szcz");
            let vowel = if ends_hush {
                rng.pick(HUSH_VOWELS)
            } else if (rng.next_u64() % 4) == 0 {
                rng.pick(IOTATED_VOWELS)
            } else {
                rng.pick(PLAIN_VOWELS)
            };
            // Avoid `y` after velars `k`, `g`, `h` (§3.8 rule 1) or empty onset.
            let vowel = if vowel == "y"
                && (onset.is_empty()
                    || onset.ends_with('k')
                    || onset.ends_with('g')
                    || onset.ends_with('h'))
            {
                "i"
            } else {
                vowel
            };
            word.push_str(vowel);

            // Optional coda: ~50% on final syllable, ~20% on internal syllables.
            let want_coda = if syl_idx + 1 == num_syl {
                (rng.next_u64() % 2) == 0
            } else {
                (rng.next_u64() % 5) == 0
            };
            if want_coda {
                let coda = if syl_idx + 1 == num_syl && (rng.next_u64() % 5) == 0 {
                    rng.pick(FINAL_SOFT_CODAS)
                } else {
                    rng.pick(CODAS)
                };
                word.push_str(coda);
            }
        }

        let report = validate_phonotactics(&word);
        if report.valid && !word.is_empty() {
            let ipa = to_ipa(&word);
            results.push(NonceWord {
                word,
                syllables: report.syllables,
                ipa_broad: ipa.broad,
                ipa_narrow: ipa.narrow,
            });
        }
    }

    results
}

/// Compute deterministic phoneme, syllable, CV-ratio, and onset/coda cluster
/// statistics over a slice of Ruthenian words.
pub fn phoneme_stats(words: &[&str]) -> PhonemeStats {
    let mut phoneme_frequencies: BTreeMap<String, usize> = BTreeMap::new();
    let mut onset_clusters: BTreeMap<String, usize> = BTreeMap::new();
    let mut coda_clusters: BTreeMap<String, usize> = BTreeMap::new();
    let mut total_phonemes = 0usize;
    let mut total_syllables = 0usize;
    let mut consonant_count = 0usize;
    let mut vowel_count = 0usize;

    for &word in words {
        let segs = tokenize_word(word);
        for seg in &segs {
            match seg.kind {
                SegKind::Separator => {}
                SegKind::Consonant => {
                    consonant_count += 1;
                    total_phonemes += 1;
                    let key = if seg.soft && is_palatalizable(base_consonant(&seg.text)) {
                        format!("{}ʲ", base_consonant(&seg.text))
                    } else {
                        base_consonant(&seg.text).to_owned()
                    };
                    *phoneme_frequencies.entry(key).or_insert(0) += 1;
                }
                SegKind::Vowel => {
                    if seg.iotated {
                        consonant_count += 1;
                        total_phonemes += 1;
                        *phoneme_frequencies.entry("j".to_owned()).or_insert(0) += 1;
                    }
                    if let Some(v) = seg.vowel {
                        vowel_count += 1;
                        total_phonemes += 1;
                        *phoneme_frequencies.entry(v.to_string()).or_insert(0) += 1;
                    }
                }
            }
        }

        let syls = syllabify(word);
        total_syllables += syls.len();
        for syl in &syls {
            let s_segs = tokenize_word(syl);
            if let Some(v_pos) = s_segs.iter().position(|s| s.kind == SegKind::Vowel) {
                let onset: String = s_segs
                    .get(..v_pos)
                    .unwrap_or(&[])
                    .iter()
                    .filter(|s| s.kind == SegKind::Consonant)
                    .map(|s| base_consonant(&s.text))
                    .collect();
                if !onset.is_empty() {
                    *onset_clusters.entry(onset).or_insert(0) += 1;
                }
                let coda: String = s_segs
                    .get((v_pos + 1)..)
                    .unwrap_or(&[])
                    .iter()
                    .filter(|s| s.kind == SegKind::Consonant)
                    .map(|s| base_consonant(&s.text))
                    .collect();
                if !coda.is_empty() {
                    *coda_clusters.entry(coda).or_insert(0) += 1;
                }
            }
        }
    }

    let word_count = words.len();
    let cv_ratio = if vowel_count == 0 {
        0.0
    } else {
        consonant_count as f64 / vowel_count as f64
    };
    let mean_syllables_per_word = if word_count == 0 {
        0.0
    } else {
        total_syllables as f64 / word_count as f64
    };

    PhonemeStats {
        word_count,
        total_phonemes,
        total_syllables,
        consonant_count,
        vowel_count,
        cv_ratio,
        mean_syllables_per_word,
        phoneme_frequencies,
        onset_clusters,
        coda_clusters,
    }
}
