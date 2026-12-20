//! Commuting-square merger projections (Ruthenian → Russian, Ukrainian, Polish)
//! and edit-distance / comparison helpers for evaluating `psl::derive_psl`
//! against attested East and West Slavic descendants.

use ruthenian_orthography::{Ruthenian, to_cyrillic};

use crate::east_slavic_ortho::ruthenian_to_uk;
use crate::psl::DerivationTrace;

/// Normalize a Cyrillic string for fair comparison across Wiktionary descendants:
/// lowercases, strips combining stress marks (acute/grave), maps `ё` → `е`,
/// maps Ukrainian `ґ` → `г`, and trims leading/trailing `*`, `-`, and whitespace.
pub fn normalize_cyrillic_for_compare(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.trim().trim_matches(|ch| ch == '*' || ch == '-').chars() {
        if matches!(c as u32, 0x0300 | 0x0301 | 0x0302 | 0x0304 | 0x0308) {
            continue;
        }
        let mapped = match c {
            'ё' | 'Ё' => 'е',
            'ґ' | 'Ґ' => 'г',
            '’' | '\u{02BC}' => '\'',
            other => {
                for lc in other.to_lowercase() {
                    out.push(lc);
                }
                continue;
            }
        };
        out.push(mapped);
    }
    out
}

/// Apply Ruthenian → Russian phonological mergers on a Ruthenian ASCII string
/// (additive `tcz`/`dzz`/`kcz`/`gzz` → `cz`/`zz`, `zzdzz` → `zzd`, morphophonemic
/// `jy`/`ji` after consonant → `i`) and convert to Russian Cyrillic via
/// [`ruthenian_orthography::to_cyrillic`].
pub fn project_to_russian(qru: &str) -> String {
    let merged = apply_russian_mergers(qru);
    let cyr = match Ruthenian::parse(&merged) {
        Ok(parsed) => to_cyrillic(&parsed).as_str().to_owned(),
        Err(_) => {
            // Fallback token-by-token conversion if a non-standard sequence occurs.
            let stripped = merged.replace('\'', "");
            match Ruthenian::parse(&stripped) {
                Ok(parsed) => to_cyrillic(&parsed).as_str().to_owned(),
                Err(_) => merged,
            }
        }
    };
    normalize_cyrillic_for_compare(&cyr)
}

/// Yat-aware commuting-square projection from a [`DerivationTrace`] to Russian
/// Cyrillic: reverses Ruthenian's Ukrainian yat reflex (`*ě → i`) back to
/// Russian's yat merger (`*ě → je/e`) using `trace.russian_yat_form`, then
/// applies [`project_to_russian`].
pub fn project_trace_to_russian(trace: &DerivationTrace) -> String {
    project_to_russian(&trace.russian_yat_form)
}

fn apply_russian_mergers(qru: &str) -> String {
    let mut s = qru.trim().trim_end_matches('\'').to_ascii_lowercase();
    // Reverse additive stop + palatal (§2.6, §7.11) to Russian merged reflexes.
    s = s.replace("zzdzz", "zzd");
    s = s.replace("tcz", "cz");
    s = s.replace("dzz", "zz");
    s = s.replace("kcz", "cz");
    s = s.replace("gzz", "zz");
    // Morphophonemic soft endings `-jy` -> `-i` after consonants.
    let mut out = String::with_capacity(s.len());
    let bytes = s.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes.get(i) == Some(&b'j') && bytes.get(i + 1) == Some(&b'y') {
            out.push('i');
            i += 2;
            continue;
        }
        if let Some(ch) = s.get(i..).and_then(|rest| rest.chars().next()) {
            out.push(ch);
            i += ch.len_utf8();
        } else {
            break;
        }
    }
    out
}

/// Project a Ruthenian ASCII word to Ukrainian Cyrillic.
///
/// Reverses additive `tcz`/`dzz` → `cz`/`zz`, converts `je` after consonant to
/// Ukrainian hard `е` (while keeping word-initial / post-vocalic `je` as `є`),
/// converts `i` → `і`, `y` → `и`, and drops word-final `ь` after hushing
/// consonants (`ніч`, `миш`).
pub fn project_to_ukrainian(qru: &str) -> String {
    project_to_ukrainian_inner(qru, false)
}

/// Yat-aware commuting-square projection from a [`DerivationTrace`] to Ukrainian
/// Cyrillic: distinguishes yat-derived `i` (Ukrainian `і`) from original `*i`
/// (Ukrainian `и`) using `trace.has_yat` and `trace.russian_yat_form`, and maps
/// infinitive `-tj` to Ukrainian `-ти`.
pub fn project_trace_to_ukrainian(trace: &DerivationTrace, is_verb: bool) -> String {
    // Compare `trace.output` (yat -> i) with `trace.russian_yat_form` (yat -> je/e)
    // when yat is present so original *i maps to Ukrainian `и` while yat *ě maps to `і`.
    let mut qru = if trace.has_yat {
        // Reconstruct a tagged form where non-yat `i` becomes `y` (Ukrainian `и`)
        // and yat-derived `i` stays `i` (Ukrainian `і`).
        mark_non_yat_i(&trace.output, &trace.russian_yat_form)
    } else {
        // No yat in etymon: every `i` came from Proto-Slavic *i -> Ukrainian `и` (y).
        trace.output.replace('i', "y")
    };

    if is_verb {
        if trace.normalized.ends_with("ěti") && qru.ends_with("jetj") {
            let cut = qru.len().saturating_sub(4);
            let after_cons = qru
                .get(..cut)
                .and_then(|prefix| prefix.chars().last())
                .is_some_and(|p| {
                    p.is_ascii_alphabetic()
                        && !matches!(p, 'a' | 'e' | 'i' | 'o' | 'u' | 'y' | 'j')
                });
            if after_cons {
                qru.truncate(cut);
                qru.push_str("ity");
            } else {
                qru.truncate(qru.len().saturating_sub(3));
                qru.push_str("ity");
            }
        } else if qru.ends_with("tj") {
            qru.truncate(qru.len().saturating_sub(2));
            qru.push_str("ty");
        }
    }

    project_to_ukrainian_inner(&qru, true)
}

fn mark_non_yat_i(ruthenian: &str, russian_yat: &str) -> String {
    // Align greedily: wherever `ruthenian` has `i` and `russian_yat` has `i` at
    // the corresponding cursor, it was original *i -> `y`; where `russian_yat`
    // has `je` or `e`, it was yat *ě -> `i`.
    let r_chars: Vec<char> = ruthenian.chars().collect();
    let ru_chars: Vec<char> = russian_yat.chars().collect();
    let mut out = String::with_capacity(ruthenian.len());
    let mut i = 0;
    let mut j = 0;

    while let Some(&rc) = r_chars.get(i) {
        let ruc = ru_chars.get(j).copied();
        if rc == 'i' {
            if ruc == Some('i') {
                out.push('y');
                i += 1;
                j += 1;
            } else if ruc == Some('j') && ru_chars.get(j + 1) == Some(&'e') {
                out.push('i');
                i += 1;
                j += 2;
            } else if ruc == Some('e') {
                out.push('i');
                i += 1;
                j += 1;
            } else {
                out.push('i');
                i += 1;
                if j < ru_chars.len() {
                    j += 1;
                }
            }
        } else {
            out.push(rc);
            i += 1;
            if ruc == Some(rc) {
                j += 1;
            }
        }
    }
    out
}

fn project_to_ukrainian_inner(qru: &str, already_mapped_i: bool) -> String {
    let mut s = apply_russian_mergers(qru);
    if !already_mapped_i {
        // Without etymology, Ruthenian `i` maps to Ukrainian `і` via `ruthenian_to_uk`.
    }
    // In Ukrainian, `е` (not `є`) follows a consonant for Proto-Slavic *e.
    let mut uk_lat = String::with_capacity(s.len());
    let chars: Vec<char> = s.chars().collect();
    let mut idx = 0;
    while let Some(&c) = chars.get(idx) {
        if c == 'j' && chars.get(idx + 1) == Some(&'e') {
            let prev = if idx > 0 { chars.get(idx - 1).copied() } else { None };
            let after_consonant = prev.is_some_and(|p| {
                p.is_ascii_alphabetic() && !matches!(p, 'a' | 'e' | 'i' | 'o' | 'u' | 'y' | 'j')
            });
            if after_consonant {
                uk_lat.push('e');
            } else {
                uk_lat.push_str("je");
            }
            idx += 2;
            continue;
        }
        uk_lat.push(c);
        idx += 1;
    }

    // Drop word-final `j` after hushing consonants (`ніч`, `миш`, `піч`).
    for hush in ["szczj", "czj", "szj", "zzj"] {
        if uk_lat.ends_with(hush) {
            uk_lat.pop();
            break;
        }
    }

    // Ukrainian `о` in closed syllables stays as-is here; convert via Ukrainian encoder.
    s = ruthenian_to_uk(&uk_lat);
    normalize_cyrillic_for_compare(&s)
}

/// Approximate projection from Ruthenian ASCII to Polish orthography for
/// cross-branch comparison in the commuting square.
pub fn project_to_polish_approx(qru: &str) -> String {
    let mut s = qru.trim().trim_end_matches('\'').to_ascii_lowercase();
    // Reverse East Slavic pleophony -> West Slavic metathesis (approx).
    s = s.replace("oro", "ro");
    s = s.replace("olo", "ło");
    s = s.replace("jerje", "rze");
    // Additive & East Slavic palatals -> Polish reflexes (`szcz` already matches Polish).
    s = s.replace("tcz", "c");
    s = s.replace("dzz", "dz");
    s = s.replace("zz", "ż");
    s = s.replace("h", "ch");
    s = s.replace("v", "w");
    s = s.replace("je", "ie");
    s = s.replace("ja", "ia");
    s = s.replace("ju", "iu");
    s = s.replace("lj", "l");
    s = s.replace("nj", "ń");
    s = s.replace("rj", "rz");
    s = s.replace("tj", "ć");
    s = s.replace("sj", "ś");
    s = s.replace("zj", "ź");
    s = s.replace('\'', "");
    s
}

/// Exact Unicode-scalar Levenshtein edit distance (deterministic, zero panics).
pub fn levenshtein_chars(a: &str, b: &str) -> usize {
    let av: Vec<char> = a.chars().collect();
    let bv: Vec<char> = b.chars().collect();
    if av.is_empty() {
        return bv.len();
    }
    if bv.is_empty() {
        return av.len();
    }

    let mut prev: Vec<usize> = (0..=bv.len()).collect();
    let mut curr = vec![0usize; bv.len() + 1];

    for (i, &ac) in av.iter().enumerate() {
        if let Some(slot) = curr.first_mut() {
            *slot = i + 1;
        }
        for (j, &bc) in bv.iter().enumerate() {
            let cost = usize::from(ac != bc);
            let del = prev.get(j + 1).copied().unwrap_or(usize::MAX).saturating_add(1);
            let ins = curr.get(j).copied().unwrap_or(usize::MAX).saturating_add(1);
            let sub = prev.get(j).copied().unwrap_or(usize::MAX).saturating_add(cost);
            if let Some(slot) = curr.get_mut(j + 1) {
                *slot = del.min(ins).min(sub);
            }
        }
        std::mem::swap(&mut prev, &mut curr);
    }

    prev.last().copied().unwrap_or(0)
}
