//! Sinhronnaja rusinskaja fonologija: djeljenije slovogo na slogi (pravilo najdolzzejszogo
//! naczalogo slogogo i porjadok zvucznosti v prjedjelah `CCCVCC`, §2.5), provjerka fonotaktiki,
//! povtorimoje postrojenije pridumanyh slovov i statistika zvukov po spisoku slovov.
//!
//! Modulj czitajet toljko pisjmo: on nje davajet foneticzeskoj zapisi.

use serde::{Deserialize, Serialize};

/// Podrobnyj otczet o provjerci fonotaktiki odinogo rusinskogo slovogo.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PhonotacticReport {
    /// Jest li slovo dopustimo: `true`, jesli spisok naruszenijev jest pust.
    pub valid: bool,
    /// Slovo v tom vidi, v kotorom ono jest poluczeno.
    pub word: String,
    /// Slogi slovogo.
    pub syllables: Vec<String>,
    /// Spisok naruszenijev; on jest pust, jesli slovo jest dopustimo.
    pub issues: Vec<String>,
}

/// Vid otrjezoka slovogo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SegKind {
    /// Glasnyj, prostoj ili s `j` pjerjed soboj.
    Vowel,
    /// Soglasnyj.
    Consonant,
    /// Rozdjelitjelj `'`.
    Separator,
}

/// Odin fonologiczeskij otrjezok slovogo: zvuk ili rozdjelitjelj.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Segment {
    /// Bukvy otrjezoka tak, kak oni stojat v slovi.
    text: String,
    /// Vid otrjezoka.
    kind: SegKind,
    /// Dlja soglasnogo: jest li on mjagkij (smjagczen ili vsjegda mjagkij).
    soft: bool,
    /// Dlja glasnogo s `j` (`ja`/`je`/`ji`/`jo`/`ju`/`jy`) po glasnom, v naczali slovogo ili po
    /// `'`: zdjesj `j` jest otdjeljnyj zvuk.
    iotated: bool,
    /// Osnovnoj glasnyj (`a`, `e`, `i`, `o`, `u`, `y`), kogda `kind == Vowel`.
    vowel: Option<char>,
    /// Stupjenj zvucznosti (`0..=5`).
    sonority: u8,
}

impl Segment {
    /// Strojit soglasnyj otrjezok s zvucznostju po tablici.
    fn cons(text: impl Into<String>, soft: bool) -> Self {
        let text = text.into();
        let sonority = consonant_sonority(&text);
        Self {
            text,
            kind: SegKind::Consonant,
            soft,
            iotated: false,
            vowel: None,
            sonority,
        }
    }

    /// Strojit glasnyj otrjezok.
    fn vowel(text: impl Into<String>, vowel: char, iotated: bool) -> Self {
        Self {
            text: text.into(),
            kind: SegKind::Vowel,
            soft: false,
            iotated,
            vowel: Some(vowel),
            sonority: 5,
        }
    }

    /// Strojit znak rozdjelitjeljego `'`.
    fn sep() -> Self {
        Self {
            text: "'".to_owned(),
            kind: SegKind::Separator,
            soft: false,
            iotated: false,
            vowel: None,
            sonority: 0,
        }
    }
}

/// Jest li bukva glasnaja: `a`, `e`, `i`, `o`, `u`, `y` (§2.3).
fn is_vowel_char(c: char) -> bool {
    matches!(c, 'a' | 'e' | 'i' | 'o' | 'u' | 'y')
}

/// Jest li soglasnyj szipjaszczij (`cz`, `szcz`, `zz`, `sz`) ili `j`. Sji pjatj soglasnyh nje
/// imjat pary «tvjerdyj i mjagkij» (§2.2).
fn is_hushing_or_j(c: &str) -> bool {
    matches!(c, "cz" | "szcz" | "zz" | "sz" | "j")
}

/// Imit li soglasnyj mjagkuju paru. Kod iskljuczajet szipjaszczije soglasnyje, `j`, a takzze `c`
/// i `dzz`.
fn is_palatalizable(c: &str) -> bool {
    !is_hushing_or_j(c) && c != "c" && c != "dzz"
}

/// Stupjenj zvucznosti soglasnogo: smycznyje soglasnyje i affrikaty 0, szczelevyje 1, nosovyje
/// 2, plavnyje 3, `j` 4. Glasnyj imit 5. Njeizvjestnyj soglasnyj poluczajet 1.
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

/// Rozbivajet rusinskoje slovo (strocznymi bukvami, bjez konczenogo znakogo citaty `'`) na
/// fonologiczeskije otrjezoki. `j` smjagczenijego sja svjazyvajet s soglasnym; glasnyj s `j`
/// (`ja`/`je`/`ji`/`jo`/`ju`/`jy`) sja czitajet kak odin otrjezok.
///
/// Dolgije soglasnyje sja czitajut pjervymi: `szcz`, `dzz`, potom `cz`, `sz`, `zz`. Prostoje `i`
/// smjagczajet soglasnyj pjerjed soboj (§2.2).
fn tokenize_word(qru: &str) -> Vec<Segment> {
    let clean = qru.trim().trim_end_matches('\'').to_ascii_lowercase();
    let mut segs: Vec<Segment> = Vec::new();
    let mut i = 0;

    while i < clean.len() {
        let rest = &clean[i..];

        // Multi-letter consonants (longest first; note `dzz` is additive affricate §2.2).
        if let Some(&(tok, soft)) = [
            ("szcz", true),
            ("dzz", false),
            ("cz", true),
            ("sz", false),
            ("zz", false),
        ]
        .iter()
        .find(|&&(tok, _)| rest.starts_with(tok))
        {
            segs.push(Segment::cons(tok, soft));
            i += tok.len();
            continue;
        }

        let Some(c) = rest.chars().next() else {
            break;
        };

        if c == '\'' {
            segs.push(Segment::sep());
            i += 1;
            continue;
        }

        if c == 'j' {
            if let Some(v) = rest
                .get(1..)
                .and_then(|s| s.chars().next())
                .filter(|&vc| is_vowel_char(vc))
            {
                let softens_prev = segs
                    .last()
                    .is_some_and(|s| s.kind == SegKind::Consonant && is_palatalizable(&s.text));
                if softens_prev && let Some(last) = segs.last_mut() {
                    last.soft = true;
                }
                segs.push(Segment::vowel(format!("j{v}"), v, !softens_prev));
                i += 2;
                continue;
            }
            // Bare `j`: soft sign after consonant, else palatal glide `/j/`.
            if let Some(last) = segs.last_mut().filter(|s| s.kind == SegKind::Consonant) {
                if is_palatalizable(&last.text) {
                    last.soft = true;
                }
                last.text.push('j');
            } else {
                segs.push(Segment::cons("j", true));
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
            segs.push(Segment::vowel(c.to_string(), c, false));
            i += 1;
            continue;
        }

        if c.is_ascii_alphabetic() {
            segs.push(Segment::cons(c.to_string(), false));
            i += 1;
            continue;
        }

        // Ignore punctuation/spaces inside single-word tokenizer.
        i += c.len_utf8();
    }

    segs
}

/// Soglasnyj bjez `j` smjagczenijego; sam `j` ostavajet `j`.
fn base_consonant(s: &str) -> &str {
    if s == "j" {
        "j"
    } else {
        s.trim_end_matches('j')
    }
}

/// Rjeszajet, jest li rjad soglasnyh dopustimoje slavjanskoje naczalo slogogo: nje svjerh trjeh
/// soglasnyh, i zvucznostj sja povyszajet k glasnomu, ili sje jest rozrjeszeno soczetanije s
/// naczaljnym `s`/`z`/`sz`/`v`.
///
/// V pari odinakovyje soglasnyje nje jesut dopustimy. Dopustimy jesut: `s`, `z`, `sz`, `zz`,
/// `v`, `f` pjerjed szumnym ili nosovym soglasnym; pary smycznyh `pt`, `kt`, `tk`, `gd`; `kn`.
/// V trojci: `s`, `z`, `sz` ili `v`, potom szumnyj soglasnyj, potom sonornyj.
fn is_valid_onset(cluster: &[&Segment]) -> bool {
    match cluster.len() {
        0 | 1 => true,
        2 => {
            let Some(a) = cluster.first() else {
                return false;
            };
            let Some(b) = cluster.get(1) else {
                return false;
            };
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
                || (a.sonority == 0
                    && b.sonority == 0
                    && matches!(
                        (ba, bb),
                        ("p", "t") | ("k", "t") | ("t", "k") | ("g", "d") | ("k", "n")
                    ))
        }
        3 => {
            let Some(a) = cluster.first() else {
                return false;
            };
            let Some(b) = cluster.get(1) else {
                return false;
            };
            let Some(c) = cluster.get(2) else {
                return false;
            };
            let ba = base_consonant(&a.text);
            // Classic Slavic CCC onsets: sibilant/v + stop + liquid/nasal/v (`str`, `skr`, `spr`, `zdr`, `skl`, `spl`, `stv`, `vzg`, `vstr`).
            matches!(ba, "s" | "z" | "sz" | "v") && b.sonority <= 1 && c.sonority >= 2
        }
        _ => false,
    }
}

/// Djelit rusinskoje slovo na slogi po pravilu najdolzzejszogo naczalogo slogogo i po porjadku
/// zvucznosti, v prjedjelah `CCCVCC` (§2.5).
///
/// Mjezzdu dvoma glasnyma naczalo sljedujuszczogo slogogo poluczajet samyj dolgij dopustimyj
/// rjad soglasnyh, no nje svjerh trjeh. Konjec slogogo pri sjem hranit nje svjerh dvu
/// soglasnyh, jesli sje jest vozmozzno. Dva glasnaja rjadom sja djelitje mjezzdu soboj. Slovo
/// bjez glasnogo jest odin slog.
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

        let seg_boundary = between_indices.get(chosen_split_pos).copied().unwrap_or(v2);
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

/// Provjerjajet rusinskoje slovo po pravilom pisjmogo i fonotaktiki §2.1–§2.5.
///
/// 1. Toljko rusinskije bukvy `ASCII`: nje `q`, `w`, `x`.
/// 2. `j` nje stoit mjezzdu szipjaszczim i glasnym (§2.2; §3.8, pravilo 2). `jjj` nje jest
///    dopustimo; `jj` jest dopustimo kak mjagkij znak i glasnyj s `j` (`notczjju`, `bjeljje`).
/// 3. Tri odinakovyje bukvy podrjad nje jesut dopustimy.
/// 4. Kazzdyj slog stoit v prjedjelah `CCCVCC` (§2.5). Slovo imit glasnyj; iskljuczenije jesut
///    toljko prjedlogi `v`, `s`, `k`.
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
    //    except morphological soft-sign + iotated vowel (`notczjju`, `bjeljje`).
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
        if win.first() == win.get(1)
            && win.get(1) == win.get(2)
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
