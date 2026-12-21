//! Projekcijy kommutativnogo kvadratogo (rusinskij → russkij, ukrainskij,
//! poljskij jazyk) i vspomogatjeljnyje funkcijy sravnjenijego: rasstojanije
//! pravki i normalizacija. Imi tjesty provjerjajut vyvod `psl::derive_psl` po
//! zasvjedjetjeljstvovanym vostocznoslavjanskim i zapadnoslavjanskim potomokam.
//!
//! Projekcija primjenjajet k rusinskoj formi slijanija, kotoryje jest prodjelal
//! jazyk-potomok. Kvadrat kommutirujet, jesli projekcija rusinskoj formy jest
//! ravna zasvjedjetjeljstvovanomu slovu togo jazykogo.

use ruthenian_orthography::{Ruthenian, to_cyrillic};

use crate::east_slavic_ortho::ruthenian_to_uk;
use crate::psl::DerivationTrace;

/// Normalizujet kirilliczeskuju stroku dlja czestnogo sravnjenijego potomokov
/// iz slovarja `Wiktionary`: pjerjevodit bukvy v malyje, ubirajet sostavnyje
/// znaki udarjenijego (akut, gravis, i jeszcze cirkumfljeks, makron i trjemu),
/// zamjenjajet `ё` → `е`, ukrainskoje `ґ` → `г` i apostrofy `’`, `ʼ` → `'`, i
/// ubirajet `*`, `-` i probjely v naczali i v konjeci.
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

/// Primjenjajet k rusinskoj stroci `ASCII` fonologiczeskije slijanija russkogo
/// jazykogo (additivnyje `tcz`/`dzz`/`kcz`/`gzz` → `cz`/`zz`, `zzdzz` → `zzd`,
/// morfonologiczeskoje `jy` → `i`) i pjerjevodit rjezuljtat v russkuju kirillicu
/// funkcijej [`ruthenian_orthography::to_cyrillic`].
///
/// Jesli stroka sja nje razbirajet, funkcija probujet jeszcze raz bjez
/// razdjelitjeljev `'`. Jesli i tak sja nje razbirajet, ona vozvraszczajet
/// stroku po slijanijah, v rusinskom pisjmi.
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

/// Projekcija sljedogo [`DerivationTrace`] v russkuju kirillicu.
/// Zadnjejazycznyje infinitivy `-kti`/`-gti` pjerjevodit v russkoje `-чь`
/// (`pjekti` → `печь`, `mogti` → `мочь`).
pub fn project_trace_to_russian(trace: &DerivationTrace) -> String {
    let mut form = trace.russian_yat_form.clone();
    if let Some(stem) = form.strip_suffix("kti").or_else(|| form.strip_suffix("gti")) {
        form = format!("{stem}czj");
    }
    project_to_russian(&form)
}

/// Slijanija russkogo jazykogo na rusinskoj stroci. Funkcija ubirajet znak
/// citaty `'` v konjeci, pjerjevodit bukvy v malyje, obraszczajet additivnyje
/// soczetanija "smycznyj + palataljnyj soglasnyj" (§2.6, §7.11) v russkije
/// slitnyje refljeksy (`zzdzz` → `zzd`, `tcz` → `cz`, `dzz` → `zz`, `kcz` → `cz`,
/// `gzz` → `zz`) i zamjenjajet `jy` → `i` (mjagkoje okonczanije `-jy`, §3.2).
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

/// Projekcija rusinskogo slovogo `ASCII` v ukrainskuju kirillicu.
///
/// Obraszczajet additivnyje `tcz`/`dzz` → `cz`/`zz`, zamjenjajet `je` po
/// soglasnom na ukrainskoje tvjerdoje `е` (v naczali slovogo i po glasnom `je`
/// dajet `є`), pjerjevodit `i` → `і`, `y` → `и` i ubirajet `ь` v konjeci slovogo
/// po szipjaszczom soglasnom (`ніч`, `миш`).
pub fn project_to_ukrainian(qru: &str) -> String {
    project_to_ukrainian_inner(qru, false)
}

/// Projekcija sljedogo [`DerivationTrace`] v ukrainskuju kirillicu.
/// Razliczajet jatj (`*ě` → ukrainskoje `і`) i iskonnoje `*i` (ukrainskoje `и`)
/// po poljem `trace.has_yat` i `trace.ukrainian_yat_form`, a takzze primjenjajet
/// ukrainskuju vokalizaciju `l → v` v tautosilogiczeskih soczetanijah
/// `*TъlT`/`*TьlT` (`*vьlkъ` → `вовк`, `*pъlnъ` → `повн`).
/// Jesli `is_verb` jest istina, ona pjerjevodit infinitiv na `-tj`/`-ti` v
/// ukrainskij infinitiv na `-ти` (`pjekti` → `пекти`, `vidjetj` → `видіти`).
pub fn project_trace_to_ukrainian(trace: &DerivationTrace, is_verb: bool) -> String {
    // Compare `trace.ukrainian_yat_form` (yat -> i) with `trace.output` (yat -> je/e)
    // when yat is present so original *i maps to Ukrainian `и` while yat *ě maps to `і`.
    let mut qru = if trace.has_yat {
        mark_non_yat_i(&trace.ukrainian_yat_form, &trace.output)
    } else {
        trace.output.replace('i', "y")
    };

    // Ukrainian syllable-coda *l -> v vocalization in tautosyllabic *TъlT/*TьlT (*vьlkъ -> вовк).
    if trace.steps.iter().any(|s| s.rule == "tautosyllabic_ul") {
        let mut voc = String::with_capacity(qru.len());
        let chars: Vec<char> = qru.chars().collect();
        let mut idx = 0;
        while let Some(&c) = chars.get(idx) {
            if c == 'o'
                && chars.get(idx + 1) == Some(&'l')
                && chars.get(idx + 2).is_some_and(|&n| {
                    n.is_ascii_alphabetic() && !matches!(n, 'a' | 'e' | 'i' | 'o' | 'u' | 'y' | 'j')
                })
            {
                voc.push_str("ov");
                idx += 2;
                continue;
            }
            voc.push(c);
            idx += 1;
        }
        qru = voc;
    }

    if is_verb {
        if let Some(stem) = qru.strip_suffix("tj").or_else(|| qru.strip_suffix("ti")) {
            qru = format!("{stem}ty");
        }
    }

    project_to_ukrainian_inner(&qru, true)
}

/// Pomjeczajet `i`, kotoroje nje jest iz jatja. Funkcija prohodit rusinskuju
/// formu i formu s russkim jatjem vmjestje. Gdje i ta, i drugaja forma nosit `i`,
/// tam jest iskonnoje `*i`, i funkcija piszet `y` (ukrainskoje `и`). Gdje
/// russkaja forma nosit `je` ili `e`, tam jest jatj, i `i` sja nje mjenjajet
/// (ukrainskoje `і`).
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

/// Obszczaja czastj ukrainskih projekcijev: slijanija funkcijy
/// [`apply_russian_mergers`], `je` po soglasnom → `e`, bjez `j` v konjeci slovogo
/// po szipjaszczom soglasnom, potom ukrainskoje pisjmo [`ruthenian_to_uk`] i
/// normalizacija. Znaczenije `already_mapped_i` govorit, czto vyzyvajuszczaja
/// funkcija uzze jest razliczila `i` i `y` po etimologiji; tjepjerj ono niczego
/// nje mjenjajet.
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
            let prev = if idx > 0 {
                chars.get(idx - 1).copied()
            } else {
                None
            };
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

/// Pribliznaja projekcija rusinskoj stroki `ASCII` v poljskoje pisjmo, dlja
/// sravnjenijego mjezzdu vjetvjami v kommutativnom kvadrati. Ona obraszczajet
/// vostocznoslavjanskoje polnoglasije v zapadnoslavjanskuju mjetatjezu (`oro` →
/// `ro`, `olo` → `ło`, `jerje` → `rze`) i zamjenjajet additivnyje i
/// vostocznoslavjanskije palataljnyje refljeksy na poljskije (`tcz` → `c`,
/// `dzz` → `dz`, `zz` → `ż`, `h` → `ch`, `v` → `w`, `je` → `ie`, `nj` → `ń`,
/// `rj` → `rz` i t. d.). Soczetanije `szcz` uzze sovpadajet s poljskim.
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

/// Tocznoje rasstojanije pravki (`Levenshtein`) po znakom `Unicode`: skoljko
/// vstavkov, udaljenijev i zamjenov pjerjevodit stroku `a` v stroku `b`. Funkcija
/// jest djetjerminirovana i nikogda nje padajet.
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
            let del = prev
                .get(j + 1)
                .copied()
                .unwrap_or(usize::MAX)
                .saturating_add(1);
            let ins = curr.get(j).copied().unwrap_or(usize::MAX).saturating_add(1);
            let sub = prev
                .get(j)
                .copied()
                .unwrap_or(usize::MAX)
                .saturating_add(cost);
            if let Some(slot) = curr.get_mut(j + 1) {
                *slot = del.min(ins).min(sub);
            }
        }
        std::mem::swap(&mut prev, &mut curr);
    }

    prev.last().copied().unwrap_or(0)
}
