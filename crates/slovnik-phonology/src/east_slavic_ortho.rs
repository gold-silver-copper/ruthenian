//! Pjerjevod ukrainskoj i bjelorusskoj kirilicy v rusinskije bukvy `ASCII` i obratno, s otczetom
//! o obratnom pjerjevodi.
//!
//! Modulj dopolnjajet [`ruthenian_orthography`]: tam jest vzaimno odnoznacznyj pjerjevod russkoj
//! kirilicy v rusinskoje pisjmo. Zdjesj sja czitajut ukrainskije bukvy (`г`/`ґ`, `и`, `і`, `ї`,
//! `є`, `е`, `'`) i bjelorusskije bukvy (`і`, `ў`, `ё`, `э`, `е`, `'`; nje jest `щ`, `и`, `ъ`).
//! Obratnoje cztjenije vybirajet samyj dolgij digraf. Razdjelitjelj sja stavit toljko tam, gdje
//! bjez jego cztjenije nje jest odnoznaczno.

use serde::{Deserialize, Serialize};

/// Rjezuljtat pjerjevoda tuda i obratno: ukrainskaja ili bjelorusskaja kiriliczeskaja stroka →
/// rusinskije bukvy `ASCII` → kirilica.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RoundTripReport {
    /// Ishodnaja kiriliczeskaja stroka.
    pub original: String,
    /// Stroka v rusinskih bukvah.
    pub ruthenian: String,
    /// Kiriliczeskaja stroka po obratnom pjerjevodi.
    pub round_tripped: String,
    /// Sovpadajet li obratnyj pjerjevod s ishodnoj strokoj; kazzdyj vid apostrofogo sja sczitajet
    /// kak `'`.
    pub exact: bool,
    /// Opisanija razliczijev; spisok jest pust, jesli `exact` jest `true`.
    pub differences: Vec<String>,
}

/// Klass kiriliczeskoj bukvy. Po jemu sja rjeszajet, kak czitatj `j` i `'`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CharClass {
    /// Glasnaja bukva.
    Vowel,
    /// Soglasnaja bukva.
    Consonant,
    /// Bukva `й`.
    ShortI,
    /// Mjagkij znak `ь`.
    SoftSign,
    /// Apostrof: razdjelitjeljnyj znak kirilicy.
    Apostrophe,
    /// Znak, kotoryj nje jest bukva alfavitogo.
    Neutral,
}

/// Odina kiriliczeskaja bukva i jeje rusinskoje sootvjetstvije.
#[derive(Debug, Clone, Copy)]
struct CyrLetter {
    /// Strocznaja bukva.
    lower: char,
    /// Zaglavnaja bukva.
    upper: char,
    /// Rusinskaja zapisj strocznymi bukvami.
    latin: &'static str,
    /// Klass bukvy.
    class: CharClass,
}

// ---------------------------------------------------------------------------
// Ukrainian
// ---------------------------------------------------------------------------

/// Ukrainskij alfavit i jego rusinskaja zapisj.
///
/// `е` jest `e`, `є` jest `je`; `и` jest `y`, `і` jest `i`, `ї` jest `ji`. `ґ` dajet `g`, kak i
/// `г`; potomu `ґ` sja obratno nje vosstanavlivajet.
const UK_LETTERS: &[CyrLetter] = &[
    CyrLetter {
        lower: 'а',
        upper: 'А',
        latin: "a",
        class: CharClass::Vowel,
    },
    CyrLetter {
        lower: 'б',
        upper: 'Б',
        latin: "b",
        class: CharClass::Consonant,
    },
    CyrLetter {
        lower: 'в',
        upper: 'В',
        latin: "v",
        class: CharClass::Consonant,
    },
    CyrLetter {
        lower: 'г',
        upper: 'Г',
        latin: "g",
        class: CharClass::Consonant,
    },
    CyrLetter {
        lower: 'ґ',
        upper: 'Ґ',
        latin: "g",
        class: CharClass::Consonant,
    },
    CyrLetter {
        lower: 'д',
        upper: 'Д',
        latin: "d",
        class: CharClass::Consonant,
    },
    CyrLetter {
        lower: 'е',
        upper: 'Е',
        latin: "e",
        class: CharClass::Vowel,
    },
    CyrLetter {
        lower: 'є',
        upper: 'Є',
        latin: "je",
        class: CharClass::Vowel,
    },
    CyrLetter {
        lower: 'ж',
        upper: 'Ж',
        latin: "zz",
        class: CharClass::Consonant,
    },
    CyrLetter {
        lower: 'з',
        upper: 'З',
        latin: "z",
        class: CharClass::Consonant,
    },
    CyrLetter {
        lower: 'и',
        upper: 'И',
        latin: "y",
        class: CharClass::Vowel,
    },
    CyrLetter {
        lower: 'і',
        upper: 'І',
        latin: "i",
        class: CharClass::Vowel,
    },
    CyrLetter {
        lower: 'ї',
        upper: 'Ї',
        latin: "ji",
        class: CharClass::Vowel,
    },
    CyrLetter {
        lower: 'й',
        upper: 'Й',
        latin: "j",
        class: CharClass::ShortI,
    },
    CyrLetter {
        lower: 'к',
        upper: 'К',
        latin: "k",
        class: CharClass::Consonant,
    },
    CyrLetter {
        lower: 'л',
        upper: 'Л',
        latin: "l",
        class: CharClass::Consonant,
    },
    CyrLetter {
        lower: 'м',
        upper: 'М',
        latin: "m",
        class: CharClass::Consonant,
    },
    CyrLetter {
        lower: 'н',
        upper: 'Н',
        latin: "n",
        class: CharClass::Consonant,
    },
    CyrLetter {
        lower: 'о',
        upper: 'О',
        latin: "o",
        class: CharClass::Vowel,
    },
    CyrLetter {
        lower: 'п',
        upper: 'П',
        latin: "p",
        class: CharClass::Consonant,
    },
    CyrLetter {
        lower: 'р',
        upper: 'Р',
        latin: "r",
        class: CharClass::Consonant,
    },
    CyrLetter {
        lower: 'с',
        upper: 'С',
        latin: "s",
        class: CharClass::Consonant,
    },
    CyrLetter {
        lower: 'т',
        upper: 'Т',
        latin: "t",
        class: CharClass::Consonant,
    },
    CyrLetter {
        lower: 'у',
        upper: 'У',
        latin: "u",
        class: CharClass::Vowel,
    },
    CyrLetter {
        lower: 'ф',
        upper: 'Ф',
        latin: "f",
        class: CharClass::Consonant,
    },
    CyrLetter {
        lower: 'х',
        upper: 'Х',
        latin: "h",
        class: CharClass::Consonant,
    },
    CyrLetter {
        lower: 'ц',
        upper: 'Ц',
        latin: "c",
        class: CharClass::Consonant,
    },
    CyrLetter {
        lower: 'ч',
        upper: 'Ч',
        latin: "cz",
        class: CharClass::Consonant,
    },
    CyrLetter {
        lower: 'ш',
        upper: 'Ш',
        latin: "sz",
        class: CharClass::Consonant,
    },
    CyrLetter {
        lower: 'щ',
        upper: 'Щ',
        latin: "szcz",
        class: CharClass::Consonant,
    },
    CyrLetter {
        lower: 'ь',
        upper: 'Ь',
        latin: "j",
        class: CharClass::SoftSign,
    },
    CyrLetter {
        lower: 'ю',
        upper: 'Ю',
        latin: "ju",
        class: CharClass::Vowel,
    },
    CyrLetter {
        lower: 'я',
        upper: 'Я',
        latin: "ja",
        class: CharClass::Vowel,
    },
];

/// Rusinskije digrafy dlja obratnogo cztjenijego v ukrainskuju kirilicu; samyj dolgij digraf stoit
/// pjervym. Kazzdaja stroka: digraf, strocznaja bukva, zaglavnaja bukva, klass.
const UK_DIGRAPHS: &[(&str, char, char, CharClass)] = &[
    ("szcz", 'щ', 'Щ', CharClass::Consonant),
    ("sz", 'ш', 'Ш', CharClass::Consonant),
    ("cz", 'ч', 'Ч', CharClass::Consonant),
    ("zz", 'ж', 'Ж', CharClass::Consonant),
    ("ja", 'я', 'Я', CharClass::Vowel),
    ("je", 'є', 'Є', CharClass::Vowel),
    ("ji", 'ї', 'Ї', CharClass::Vowel),
    ("ju", 'ю', 'Ю', CharClass::Vowel),
];

/// Nahodit ukrainskuju bukvu po strocznomu ili zaglavnomu znaku.
fn find_uk(c: char) -> Option<&'static CyrLetter> {
    UK_LETTERS.iter().find(|l| l.lower == c || l.upper == c)
}

/// Jest li znak apostrof: `'`, `U+2019` ili `U+02BC`.
fn is_apostrophe(c: char) -> bool {
    matches!(c, '\'' | '\u{2019}' | '\u{02BC}')
}

/// Sja naczinajet li stroka `hay` strokoj `needle`, bjez razliczijego zaglavnyh i strocznyh
/// bukvov `ASCII`. `needle` jest zapisana strocznymi bukvami.
fn starts_with_ascii_fold(hay: &str, needle: &str) -> bool {
    let mut h = hay.chars();
    for n in needle.chars() {
        match h.next() {
            Some(c) if c.to_ascii_lowercase() == n => {}
            _ => return false,
        }
    }
    true
}

/// Dobavljajet rusinskuju zapisj bukvy v nuzznom registri: strocznymi bukvami; cilikom
/// zaglavnymi bukvami, jesli ciloje slovo jest zaglavnoje; inaczeje toljko s pjervoj zaglavnoj
/// bukvoj (`Щ` → `Szcz`).
fn push_cased(lat: &str, upper: bool, all_upper: bool, out: &mut String) {
    if !upper {
        out.push_str(lat);
    } else if all_upper {
        for c in lat.chars() {
            out.push(c.to_ascii_uppercase());
        }
    } else {
        let mut cs = lat.chars();
        if let Some(first) = cs.next() {
            out.push(first.to_ascii_uppercase());
            out.push_str(cs.as_str());
        }
    }
}

/// Provjerjajet, czitajet li obratnyj pjerjevod paru sosjednih bukvov vjerno bjez
/// razdjelitjeljego. Jesli nje, pjerjevod stavit `'` mjezzdu jima. `before` jest klass bukvy
/// pjerjed paroj. `ґ` sja sravnivajet kak `г`.
fn uk_reads_back_pair(prev: &CyrLetter, cur: &CyrLetter, before: Option<CharClass>) -> bool {
    let mut probe = String::with_capacity(12);
    probe.push_str(prev.latin);
    probe.push_str(cur.latin);
    let decoded = decode_uk_chars(&probe, before);
    let expected_prev = if prev.lower == 'ґ' { 'г' } else { prev.lower };
    let expected_cur = if cur.lower == 'ґ' { 'г' } else { cur.lower };
    decoded.len() == 2
        && decoded.first().copied() == Some(expected_prev)
        && decoded.get(1).copied() == Some(expected_cur)
}

/// Pjerjevodit ukrainskij kiriliczeskij tjekst v rusinskije bukvy `ASCII`.
///
/// Kazzdyj vid apostrofogo sja stanovit `'`. Znaki, kotoryje nje jesut ukrainskije bukvy, prohodjat
/// bjez izmjenjenijego. Slovo, v kotorom kazzdaja bukva jest zaglavnaja i bukvov jest hotja by
/// dvje, ostavajet zaglavnoje cilikom.
pub fn uk_to_ruthenian(uk: &str) -> String {
    let mut out = String::with_capacity(uk.len() * 2);
    let chars: Vec<char> = uk.chars().collect();
    let mut idx = 0;

    while let Some(&c) = chars.get(idx) {
        if is_apostrophe(c) {
            out.push('\'');
            idx += 1;
            continue;
        }
        if find_uk(c).is_none() {
            out.push(c);
            idx += 1;
            continue;
        }

        // Collect a contiguous Ukrainian letter run (allowing interior apostrophe to split cleanly).
        let start = idx;
        while chars.get(idx).is_some_and(|&ch| find_uk(ch).is_some()) {
            idx += 1;
        }
        let run = chars.get(start..idx).unwrap_or(&[]);
        let all_upper = run.len() >= 2
            && run
                .iter()
                .all(|&ch| find_uk(ch).is_some_and(|l| l.upper == ch));

        for (i, &ch) in run.iter().enumerate() {
            if let Some(letter) = find_uk(ch) {
                if i > 0
                    && let Some(prev) = run.get(i - 1).and_then(|&p| find_uk(p))
                {
                    let before = if i >= 2 {
                        run.get(i - 2).and_then(|&b| find_uk(b)).map(|l| l.class)
                    } else {
                        None
                    };
                    if !uk_reads_back_pair(prev, letter, before) {
                        out.push('\'');
                    }
                }
                let upper = ch == letter.upper;
                push_cased(letter.latin, upper, all_upper, &mut out);
            }
        }
    }
    out
}

/// Czitajet rusinskuju stroku i vozvraszczajet ukrainskije kiriliczeskije znaki. `initial_prev`
/// jest klass znakogo pjerjed strokoj.
///
/// `'` pjerjed `ja`, `je`, `ju`, `ji` po soglasnom jest ukrainskij apostrof. Inaczeje `'` jest
/// toljko razdjelitjelj i znakogo nje dajet. `j` po soglasnom jest `ь`, inaczeje `й`. Digrafy sja
/// czitajut pjervymi.
fn decode_uk_chars(s: &str, initial_prev: Option<CharClass>) -> Vec<char> {
    let mut out = Vec::new();
    let mut prev_class = initial_prev;
    let mut i = 0;

    while i < s.len() {
        let rest = &s[i..];
        let Some(c) = rest.chars().next() else {
            break;
        };

        if c == '\'' {
            let next_rest = &rest[c.len_utf8()..];
            let next_is_iotated = starts_with_ascii_fold(next_rest, "ja")
                || starts_with_ascii_fold(next_rest, "je")
                || starts_with_ascii_fold(next_rest, "ju")
                || starts_with_ascii_fold(next_rest, "ji");
            if next_is_iotated && matches!(prev_class, Some(CharClass::Consonant)) {
                out.push('\'');
                prev_class = Some(CharClass::Apostrophe);
            }
            // Otherwise pure separator: contributes no character and does not reset word context.
            i += c.len_utf8();
            continue;
        }

        if !c.is_ascii_alphabetic() {
            out.push(c);
            prev_class = None;
            i += c.len_utf8();
            continue;
        }

        let mut matched_digraph = None;
        for &(lat, lo, up, cls) in UK_DIGRAPHS {
            if starts_with_ascii_fold(rest, lat) {
                matched_digraph = Some((lat.len(), if c.is_uppercase() { up } else { lo }, cls));
                break;
            }
        }
        if let Some((len, cyr, cls)) = matched_digraph {
            out.push(cyr);
            prev_class = Some(cls);
            i += len;
            continue;
        }

        let lc = c.to_ascii_lowercase();
        let upper = c.is_uppercase();
        if lc == 'j' {
            let (cyr, cls) = if matches!(prev_class, Some(CharClass::Consonant)) {
                (if upper { 'Ь' } else { 'ь' }, CharClass::SoftSign)
            } else {
                (if upper { 'Й' } else { 'й' }, CharClass::ShortI)
            };
            out.push(cyr);
            prev_class = Some(cls);
            i += c.len_utf8();
            continue;
        }

        if let Some(letter) = UK_LETTERS.iter().find(|l| {
            l.latin.len() == 1
                && l.latin.starts_with(lc)
                && l.lower != 'ґ'
                && l.class != CharClass::SoftSign
        }) {
            out.push(if upper { letter.upper } else { letter.lower });
            prev_class = Some(letter.class);
        } else {
            out.push(c);
            prev_class = Some(CharClass::Neutral);
        }
        i += c.len_utf8();
    }

    out
}

/// Pjerjevodit rusinskij tjekst `ASCII` v ukrainskuju kirilicu.
pub fn ruthenian_to_uk(qru: &str) -> String {
    decode_uk_chars(qru, None).into_iter().collect()
}

/// Provodit ukrainskuju kirilicu tuda i obratno (kirilica → rusinskije bukvy `ASCII` → kirilica)
/// i soobszczajet rjezuljtat.
///
/// Odina potjerja jest izvjestna: `ґ`/`Ґ` sja slivajet s `г`/`Г` v rusinskom `g`/`G`.
pub fn verify_uk_round_trip(uk: &str) -> RoundTripReport {
    let normalized_orig: String = uk
        .chars()
        .map(|c| if is_apostrophe(c) { '\'' } else { c })
        .collect();
    let ruthenian = uk_to_ruthenian(uk);
    let round_tripped = ruthenian_to_uk(&ruthenian);
    let exact = normalized_orig == round_tripped;
    let mut differences = Vec::new();
    if !exact {
        if uk.contains('ґ') || uk.contains('Ґ') {
            differences.push("Ukrainian ґ/Ґ merges with г/Г into Ruthenian g/G".to_owned());
        }
        if differences.is_empty() {
            differences.push(format!(
                "expected `{normalized_orig}`, got `{round_tripped}`"
            ));
        }
    }
    RoundTripReport {
        original: uk.to_owned(),
        ruthenian,
        round_tripped,
        exact,
        differences,
    }
}

// ---------------------------------------------------------------------------
// Belarusian
// ---------------------------------------------------------------------------

/// Bjelorusskij alfavit i jego rusinskaja zapisj.
///
/// `е` jest `je`, `ё` jest `jo`, `э` jest `e`. `ў` dajet `u`, kak i `у`; jih razliczajet
/// razdjelitjelj.
const BE_LETTERS: &[CyrLetter] = &[
    CyrLetter {
        lower: 'а',
        upper: 'А',
        latin: "a",
        class: CharClass::Vowel,
    },
    CyrLetter {
        lower: 'б',
        upper: 'Б',
        latin: "b",
        class: CharClass::Consonant,
    },
    CyrLetter {
        lower: 'в',
        upper: 'В',
        latin: "v",
        class: CharClass::Consonant,
    },
    CyrLetter {
        lower: 'г',
        upper: 'Г',
        latin: "g",
        class: CharClass::Consonant,
    },
    CyrLetter {
        lower: 'д',
        upper: 'Д',
        latin: "d",
        class: CharClass::Consonant,
    },
    CyrLetter {
        lower: 'е',
        upper: 'Е',
        latin: "je",
        class: CharClass::Vowel,
    },
    CyrLetter {
        lower: 'ё',
        upper: 'Ё',
        latin: "jo",
        class: CharClass::Vowel,
    },
    CyrLetter {
        lower: 'ж',
        upper: 'Ж',
        latin: "zz",
        class: CharClass::Consonant,
    },
    CyrLetter {
        lower: 'з',
        upper: 'З',
        latin: "z",
        class: CharClass::Consonant,
    },
    CyrLetter {
        lower: 'і',
        upper: 'І',
        latin: "i",
        class: CharClass::Vowel,
    },
    CyrLetter {
        lower: 'й',
        upper: 'Й',
        latin: "j",
        class: CharClass::ShortI,
    },
    CyrLetter {
        lower: 'к',
        upper: 'К',
        latin: "k",
        class: CharClass::Consonant,
    },
    CyrLetter {
        lower: 'л',
        upper: 'Л',
        latin: "l",
        class: CharClass::Consonant,
    },
    CyrLetter {
        lower: 'м',
        upper: 'М',
        latin: "m",
        class: CharClass::Consonant,
    },
    CyrLetter {
        lower: 'н',
        upper: 'Н',
        latin: "n",
        class: CharClass::Consonant,
    },
    CyrLetter {
        lower: 'о',
        upper: 'О',
        latin: "o",
        class: CharClass::Vowel,
    },
    CyrLetter {
        lower: 'п',
        upper: 'П',
        latin: "p",
        class: CharClass::Consonant,
    },
    CyrLetter {
        lower: 'р',
        upper: 'Р',
        latin: "r",
        class: CharClass::Consonant,
    },
    CyrLetter {
        lower: 'с',
        upper: 'С',
        latin: "s",
        class: CharClass::Consonant,
    },
    CyrLetter {
        lower: 'т',
        upper: 'Т',
        latin: "t",
        class: CharClass::Consonant,
    },
    CyrLetter {
        lower: 'у',
        upper: 'У',
        latin: "u",
        class: CharClass::Vowel,
    },
    CyrLetter {
        lower: 'ў',
        upper: 'Ў',
        latin: "u",
        class: CharClass::Consonant,
    },
    CyrLetter {
        lower: 'ф',
        upper: 'Ф',
        latin: "f",
        class: CharClass::Consonant,
    },
    CyrLetter {
        lower: 'х',
        upper: 'Х',
        latin: "h",
        class: CharClass::Consonant,
    },
    CyrLetter {
        lower: 'ц',
        upper: 'Ц',
        latin: "c",
        class: CharClass::Consonant,
    },
    CyrLetter {
        lower: 'ч',
        upper: 'Ч',
        latin: "cz",
        class: CharClass::Consonant,
    },
    CyrLetter {
        lower: 'ш',
        upper: 'Ш',
        latin: "sz",
        class: CharClass::Consonant,
    },
    CyrLetter {
        lower: 'ы',
        upper: 'Ы',
        latin: "y",
        class: CharClass::Vowel,
    },
    CyrLetter {
        lower: 'ь',
        upper: 'Ь',
        latin: "j",
        class: CharClass::SoftSign,
    },
    CyrLetter {
        lower: 'э',
        upper: 'Э',
        latin: "e",
        class: CharClass::Vowel,
    },
    CyrLetter {
        lower: 'ю',
        upper: 'Ю',
        latin: "ju",
        class: CharClass::Vowel,
    },
    CyrLetter {
        lower: 'я',
        upper: 'Я',
        latin: "ja",
        class: CharClass::Vowel,
    },
];

/// Rusinskije digrafy dlja obratnogo cztjenijego v bjelorusskuju kirilicu; samyj dolgij digraf
/// stoit pjervym. `szcz` sja czitajet kak `шч`: bjelorusskij alfavit nje imit bukvy `щ`.
const BE_DIGRAPHS: &[(&str, &str, &str, CharClass)] = &[
    ("szcz", "шч", "ШЧ", CharClass::Consonant),
    ("sz", "ш", "Ш", CharClass::Consonant),
    ("cz", "ч", "Ч", CharClass::Consonant),
    ("zz", "ж", "Ж", CharClass::Consonant),
    ("ja", "я", "Я", CharClass::Vowel),
    ("je", "е", "Е", CharClass::Vowel),
    ("jo", "ё", "Ё", CharClass::Vowel),
    ("ju", "ю", "Ю", CharClass::Vowel),
];

/// Nahodit bjelorusskuju bukvu po strocznomu ili zaglavnomu znaku.
fn find_be(c: char) -> Option<&'static CyrLetter> {
    BE_LETTERS.iter().find(|l| l.lower == c || l.upper == c)
}

/// Provjerjajet, czitajet li obratnyj pjerjevod paru sosjednih bjelorusskih bukvov vjerno bjez
/// razdjelitjeljego. Dlja `ў` proba stavit tje zze razdjelitjeli, czto i pjerjevod.
fn be_reads_back_pair(prev: &CyrLetter, cur: &CyrLetter, before: Option<CharClass>) -> bool {
    let mut probe = String::with_capacity(14);
    if prev.lower == 'ў' {
        match before {
            Some(CharClass::Vowel) => {}
            Some(CharClass::ShortI | CharClass::SoftSign) => probe.push_str("''"),
            _ => probe.push('\''),
        }
    }
    probe.push_str(prev.latin);
    probe.push_str(cur.latin);
    let decoded = decode_be_chars(&probe, before);
    decoded.len() == 2
        && decoded.first().copied() == Some(prev.lower)
        && decoded.get(1).copied() == Some(cur.lower)
}

/// Pjerjevodit bjelorusskij kiriliczeskij tjekst v rusinskije bukvy `ASCII`.
///
/// `ў` po glasnom dajet `u`; pri sjem `у` po glasnom poluczajet razdjelitjelj `'`, cztoby
/// `ruthenian_to_be` razliczal `ў` i `у`. `ў` v naczali slovogo, otdjeljno ili po soglasnom
/// dajet `'u`. Prjamo po `й`/`ь` on dajet `''u`: tam odin `'u` uzze otliczajet `йу`/`ьу` ot `ю`.
/// Tak `ў` prohodit tuda i obratno odnoznaczno na 100 % v kazzdom polozzeniji, i toljko
/// rusinskimi bukvami `ASCII`. `ш` + `ч` dajet `sz'cz` i nikogda nje sovpadajet s `szcz`.
pub fn be_to_ruthenian(be: &str) -> String {
    let mut out = String::with_capacity(be.len() * 2);
    let chars: Vec<char> = be.chars().collect();
    let mut idx = 0;

    while let Some(&c) = chars.get(idx) {
        if is_apostrophe(c) {
            out.push('\'');
            idx += 1;
            continue;
        }
        if find_be(c).is_none() {
            out.push(c);
            idx += 1;
            continue;
        }

        let start = idx;
        while chars.get(idx).is_some_and(|&ch| find_be(ch).is_some()) {
            idx += 1;
        }
        let run = chars.get(start..idx).unwrap_or(&[]);
        let all_upper = run.len() >= 2
            && run
                .iter()
                .all(|&ch| find_be(ch).is_some_and(|l| l.upper == ch));

        for (i, &ch) in run.iter().enumerate() {
            if let Some(letter) = find_be(ch) {
                if i == 0 {
                    if letter.lower == 'ў' {
                        out.push('\'');
                    }
                } else if let Some(prev) = run.get(i - 1).and_then(|&p| find_be(p)) {
                    if letter.lower == 'ў' {
                        match prev.class {
                            CharClass::Vowel => {}
                            CharClass::ShortI | CharClass::SoftSign => out.push_str("''"),
                            _ => out.push('\''),
                        }
                    } else {
                        let before = if i >= 2 {
                            run.get(i - 2).and_then(|&b| find_be(b)).map(|l| l.class)
                        } else {
                            None
                        };
                        if !be_reads_back_pair(prev, letter, before) {
                            out.push('\'');
                        }
                    }
                }
                let upper = ch == letter.upper;
                push_cased(letter.latin, upper, all_upper, &mut out);
            }
        }
    }
    out
}

/// Czitajet rusinskuju stroku i vozvraszczajet bjelorusskije kiriliczeskije znaki. `initial_prev`
/// jest klass znakogo pjerjed strokoj.
///
/// Funkcija sczitajet razdjelitjeli pjerjed `u`. Po glasnom `u` bjez razdjelitjeljego jest `ў`;
/// po `й`/`ь` `ў` trjebujet dva razdjelitjelja; inaczeje odin. `'` pjerjed `ja`, `je`, `jo`,
/// `ju`, `i` po soglasnom jest bjelorusskij apostrof.
fn decode_be_chars(s: &str, initial_prev: Option<CharClass>) -> Vec<char> {
    let mut out = Vec::new();
    let mut prev_class = initial_prev;
    let mut sep_count: u8 = 0;
    let mut i = 0;

    while i < s.len() {
        let rest = &s[i..];
        let Some(c) = rest.chars().next() else {
            break;
        };

        if c == '\'' {
            let next_rest = &rest[c.len_utf8()..];
            let next_is_iotated = starts_with_ascii_fold(next_rest, "ja")
                || starts_with_ascii_fold(next_rest, "je")
                || starts_with_ascii_fold(next_rest, "jo")
                || starts_with_ascii_fold(next_rest, "ju")
                || starts_with_ascii_fold(next_rest, "i");
            if next_is_iotated && matches!(prev_class, Some(CharClass::Consonant)) {
                out.push('\'');
                prev_class = Some(CharClass::Apostrophe);
                sep_count = 0;
            } else {
                // Pure separator: disambiguates digraphs and marks `у`/`ў` inversions.
                sep_count = sep_count.saturating_add(1);
            }
            i += c.len_utf8();
            continue;
        }

        if !c.is_ascii_alphabetic() {
            out.push(c);
            prev_class = None;
            sep_count = 0;
            i += c.len_utf8();
            continue;
        }

        let mut matched_digraph = None;
        for &(lat, lo, up, cls) in BE_DIGRAPHS {
            if starts_with_ascii_fold(rest, lat) {
                let text = if c.is_uppercase() { up } else { lo };
                matched_digraph = Some((lat.len(), text, cls));
                break;
            }
        }
        if let Some((len, cyr_str, cls)) = matched_digraph {
            let all_caps = rest
                .get(..len)
                .is_some_and(|tok| tok.chars().all(char::is_uppercase));
            if cyr_str.chars().count() == 2 && !all_caps && c.is_uppercase() {
                let mut cs = cyr_str.chars();
                if let Some(first) = cs.next() {
                    out.push(first);
                }
                for ch in cs {
                    for lc in ch.to_lowercase() {
                        out.push(lc);
                    }
                }
            } else {
                for ch in cyr_str.chars() {
                    out.push(ch);
                }
            }
            prev_class = Some(cls);
            sep_count = 0;
            i += len;
            continue;
        }

        let lc = c.to_ascii_lowercase();
        let upper = c.is_uppercase();
        if lc == 'j' {
            let (cyr, cls) = if matches!(prev_class, Some(CharClass::Consonant)) {
                (if upper { 'Ь' } else { 'ь' }, CharClass::SoftSign)
            } else {
                (if upper { 'Й' } else { 'й' }, CharClass::ShortI)
            };
            out.push(cyr);
            prev_class = Some(cls);
            sep_count = 0;
            i += c.len_utf8();
            continue;
        }

        if lc == 'u' {
            let is_short_u = match prev_class {
                Some(CharClass::Vowel) => sep_count == 0,
                Some(CharClass::ShortI | CharClass::SoftSign) => sep_count >= 2,
                _ => sep_count >= 1,
            };
            let (cyr, cls) = if is_short_u {
                (if upper { 'Ў' } else { 'ў' }, CharClass::Consonant)
            } else {
                (if upper { 'У' } else { 'у' }, CharClass::Vowel)
            };
            out.push(cyr);
            prev_class = Some(cls);
            sep_count = 0;
            i += c.len_utf8();
            continue;
        }

        if let Some(letter) = BE_LETTERS.iter().find(|l| {
            l.latin.len() == 1
                && l.latin.starts_with(lc)
                && l.lower != 'ў'
                && l.class != CharClass::SoftSign
        }) {
            out.push(if upper { letter.upper } else { letter.lower });
            prev_class = Some(letter.class);
        } else {
            out.push(c);
            prev_class = Some(CharClass::Neutral);
        }
        sep_count = 0;
        i += c.len_utf8();
    }

    out
}

/// Pjerjevodit rusinskij tjekst `ASCII` v bjelorusskuju kirilicu.
pub fn ruthenian_to_be(qru: &str) -> String {
    decode_be_chars(qru, None).into_iter().collect()
}

/// Provodit bjelorusskuju kirilicu tuda i obratno (kirilica → rusinskije bukvy `ASCII` →
/// kirilica) i soobszczajet rjezuljtat.
pub fn verify_be_round_trip(be: &str) -> RoundTripReport {
    let normalized_orig: String = be
        .chars()
        .map(|c| if is_apostrophe(c) { '\'' } else { c })
        .collect();
    let ruthenian = be_to_ruthenian(be);
    let round_tripped = ruthenian_to_be(&ruthenian);
    let exact = normalized_orig == round_tripped;
    let mut differences = Vec::new();
    if !exact {
        differences.push(format!(
            "expected `{normalized_orig}`, got `{round_tripped}`"
        ));
    }
    RoundTripReport {
        original: be.to_owned(),
        ruthenian,
        round_tripped,
        exact,
        differences,
    }
}
