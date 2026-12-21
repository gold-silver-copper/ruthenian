//! Sinhronnaja rusinskaja fonologija: djeljenije slovogo na slogi (pravilo najdolzzejszogo
//! naczalogo slogogo i porjadok zvucznosti v prjedjelah `CCCVCC`, §2.5), provjerka fonotaktiki,
//! povtorimoje postrojenije pridumanyh slovov i statistika zvukov po spisoku slovov.
//!
//! Modulj czitajet toljko pisjmo: on nje davajet foneticzeskoj zapisi.

use std::collections::BTreeMap;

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

/// Pridumanoje rusinskoje slovo: ono jest dopustimo po fonotaktici i postrojeno povtorimo.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NonceWord {
    /// Pridumanoje slovo.
    pub word: String,
    /// Slogi slovogo.
    pub syllables: Vec<String>,
}

/// Povtorimaja statistika zvukov po spisoku slovov.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PhonemeStats {
    /// Czislo slovov.
    pub word_count: usize,
    /// Czislo zvukov.
    pub total_phonemes: usize,
    /// Czislo slogov.
    pub total_syllables: usize,
    /// Czislo soglasnyh; `j` pjerjed glasnym v naczali slogogo sja sczitajet kak soglasnyj.
    pub consonant_count: usize,
    /// Czislo glasnyh.
    pub vowel_count: usize,
    /// Otnoszenije czislogo soglasnyh k czislu glasnyh; `0.0`, jesli glasnyh nje jest.
    pub cv_ratio: f64,
    /// Srjednjeje czislo slogov na slovo; `0.0`, jesli slovov nje jest.
    pub mean_syllables_per_word: f64,
    /// Czastota kazzdogo zvukogo. Mjagkij soglasnyj sja zapisyvajet s `j` (`nj`).
    pub phoneme_frequencies: BTreeMap<String, usize>,
    /// Czastota kazzdogo naczalogo slogogo: soglasnyje pjerjed glasnym.
    pub onset_clusters: BTreeMap<String, usize>,
    /// Czastota kazzdogo konjecogo slogogo: soglasnyje za glasnym.
    pub coda_clusters: BTreeMap<String, usize>,
}

/// Vid otrjezoka slovogo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SegKind {
    /// Glasnyj, prostoj ili s `j` pjerjed soboj.
    Vowel,
    /// Soglasnyj.
    Consonant,
    /// Razdjelitjelj `'`.
    Separator,
}

/// Odin fonologiczeskij otrjezok slovogo: zvuk ili razdjelitjelj.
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

/// Razbivajet rusinskoje slovo (strocznymi bukvami, bjez konjecznogo znakogo citaty `'`) na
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

/// Soglasnyj bjez `j` smjagczenijego; sam `j` ostavajet `j`.
fn base_consonant(s: &str) -> &str {
    if s == "j" {
        "j"
    } else {
        s.trim_end_matches('j')
    }
}

/// Rjeszajet, jest li rjad soglasnyh dopustimoje slavjanskoje naczalo slogogo: nje svjerh trjeh
/// soglasnyh, i zvucznostj sja povyszajet k glasnomu, ili sje jest razrjeszeno soczetanije s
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
///    dopustimo; `jj` jest dopustimo kak mjagkij znak i glasnyj s `j` (`noczjju`, `bjeljje`).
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

/// Povtorimyj generator sluczajnyh czislov `SplitMix64`: bjez vnjesznih zavisimostjev, odinakov
/// na kazzdoj platformi i v `WASM`.
struct SplitMix64(u64);

impl SplitMix64 {
    /// Sozdavajet generator iz zjerna.
    fn new(seed: u64) -> Self {
        Self(seed)
    }

    /// Davajet sljedujuszczeje czislo.
    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// Vybirajet odin element spisokogo; dlja pustogo spisokogo davajet pustuju stroku.
    fn pick<'a>(&mut self, items: &'a [&'a str]) -> &'a str {
        if items.is_empty() {
            return "";
        }
        let idx = (self.next_u64() as usize) % items.len();
        items.get(idx).copied().unwrap_or("")
    }

    /// Davajet czislo ot `lo` po `hi` vkljuczitjeljno; jesli `hi <= lo`, davajet `lo`.
    fn range_inclusive(&mut self, lo: usize, hi: usize) -> usize {
        if hi <= lo {
            return lo;
        }
        lo + ((self.next_u64() as usize) % (hi - lo + 1))
    }
}

/// Prostyje naczala slogogo dlja pridumanyh slovov: odin soglasnyj.
const SINGLE_ONSETS: &[&str] = &[
    "b", "v", "g", "d", "z", "k", "l", "m", "n", "p", "r", "s", "t", "c", "cz", "sz", "zz", "h",
];

/// Naczala slogogo s soczetanijem soglasnyh.
const CLUSTER_ONSETS: &[&str] = &[
    "pr", "tr", "kr", "br", "dr", "gr", "pl", "kl", "bl", "gl", "sl", "sv", "st", "sk", "sp", "sn",
    "sm", "vr", "vl", "zv", "zn", "ml", "kn", "str", "skr", "spr", "zdr",
];

/// Prostyje glasnyje. `a`, `o`, `i` stojat po dva raza: tak generator jih vybirajet dvazzdy
/// tak czasto.
const PLAIN_VOWELS: &[&str] = &["a", "o", "u", "i", "y", "a", "o", "i"];
/// Glasnyje s `j`; `je` stoit dvazzdy.
const IOTATED_VOWELS: &[&str] = &["je", "ja", "ju", "je"];
/// Glasnyje po szipjaszczom soglasnom: bjez `j` i bjez `y` (§2.2; §3.8, pravila 1 i 2).
const HUSH_VOWELS: &[&str] = &["a", "e", "i", "o", "u"];
/// Konjecy slogogo: odin soglasnyj ili odin szipjaszczij.
const CODAS: &[&str] = &[
    "n", "r", "l", "m", "s", "t", "k", "d", "v", "z", "p", "b", "cz", "sz",
];
/// Mjagkije konjecy slogogo; oni stojat toljko v konjeci slovogo.
const FINAL_SOFT_CODAS: &[&str] = &["nj", "lj", "rj", "tj", "sj", "dj", "vj"];

/// Stroit `count` pridumanyh rusinskih slovov, dopustimyh po fonotaktici. Odino i to zze zjerno
/// vsjegda dajet odin i tot zze spisok.
///
/// Czislo slogov: ot `min_syllables` (no hotja by 1) po `max_syllables` (no nje svjerh 6).
/// Kazzdoje slovo prohodit `validate_phonotactics`; njedopustimoje slovo sja otbrasyvajet. Czislo
/// popytokov jest ograniczeno, potomu spisok nje vsjegda imit `count` slovov.
///
/// Po szipjaszczom soglasnom generator nje stavit `j` (§2.2). Po `k`, `g`, `h` i v naczali slovogo
/// on piszet `i`, a nje `y` (§3.8, pravilo 1). Na granici slogov on stavit `'`, jesli bukvy by
/// sja czitali kak digraf.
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
                    ('s', 'z')
                        | ('z', 'z')
                        | ('c', 'z')
                        | ('j', 'a' | 'e' | 'i' | 'o' | 'u' | 'y' | 'j')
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
            results.push(NonceWord {
                word,
                syllables: report.syllables,
            });
        }
    }

    results
}

/// Sczitajet povtorimuju statistiku po spisoku rusinskih slovov: zvuki, slogi, otnoszenije
/// soglasnyh k glasnym, naczala i konjecy slogov.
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
                        format!("{}j", base_consonant(&seg.text))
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
