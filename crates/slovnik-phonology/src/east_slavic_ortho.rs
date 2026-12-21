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

/// Opisuje tablicu alfavitogo i pravila obratnogo cztjenijego odinogo jazykogo.
struct Codec {
    /// Tablica bukvov alfavitogo.
    letters: &'static [CyrLetter],
    /// Rusinskije digrafy dlja obratnogo cztjenijego; samyj dolgij stoit pjervym.
    digraphs: &'static [(&'static str, &'static str, &'static str, CharClass)],
    /// Slogi, pjerjed kotorymi `'` po soglasnom jest kiriliczeskij apostrof.
    apostrophe_before: &'static [&'static str],
    /// Bukva, kotoraja pri pjerjevodi slivajetsja s drugoj bukvoj (naprimjer, `ґ` → `г`).
    lossy_merge: Option<(char, char, char, &'static str)>,
    /// Jest li v alfaviti `ў`, razliczajemoje ot `у` czislom razdjelitjeljev.
    has_short_u: bool,
}

/// Strojit zapisj odinoj bukvy alfavitogo.
const fn letter(lower: char, upper: char, latin: &'static str, class: CharClass) -> CyrLetter {
    CyrLetter {
        lower,
        upper,
        latin,
        class,
    }
}

/// Ukrainskij alfavit i jego rusinskaja zapisj.
///
/// `е` jest `e`, `є` jest `je`; `и` jest `y`, `і` jest `i`, `ї` jest `ji`. `ґ` dajet `g`, kak i
/// `г`; potomu `ґ` sja obratno nje vosstanavlivajet.
const UK_LETTERS: &[CyrLetter] = &[
    letter('а', 'А', "a", CharClass::Vowel),
    letter('б', 'Б', "b", CharClass::Consonant),
    letter('в', 'В', "v", CharClass::Consonant),
    letter('г', 'Г', "g", CharClass::Consonant),
    letter('ґ', 'Ґ', "g", CharClass::Consonant),
    letter('д', 'Д', "d", CharClass::Consonant),
    letter('е', 'Е', "e", CharClass::Vowel),
    letter('є', 'Є', "je", CharClass::Vowel),
    letter('ж', 'Ж', "zz", CharClass::Consonant),
    letter('з', 'З', "z", CharClass::Consonant),
    letter('и', 'И', "y", CharClass::Vowel),
    letter('і', 'І', "i", CharClass::Vowel),
    letter('ї', 'Ї', "ji", CharClass::Vowel),
    letter('й', 'Й', "j", CharClass::ShortI),
    letter('к', 'К', "k", CharClass::Consonant),
    letter('л', 'Л', "l", CharClass::Consonant),
    letter('м', 'М', "m", CharClass::Consonant),
    letter('н', 'Н', "n", CharClass::Consonant),
    letter('о', 'О', "o", CharClass::Vowel),
    letter('п', 'П', "p", CharClass::Consonant),
    letter('р', 'Р', "r", CharClass::Consonant),
    letter('с', 'С', "s", CharClass::Consonant),
    letter('т', 'Т', "t", CharClass::Consonant),
    letter('у', 'У', "u", CharClass::Vowel),
    letter('ф', 'Ф', "f", CharClass::Consonant),
    letter('х', 'Х', "h", CharClass::Consonant),
    letter('ц', 'Ц', "c", CharClass::Consonant),
    letter('ч', 'Ч', "cz", CharClass::Consonant),
    letter('ш', 'Ш', "sz", CharClass::Consonant),
    letter('щ', 'Щ', "szcz", CharClass::Consonant),
    letter('ь', 'Ь', "j", CharClass::SoftSign),
    letter('ю', 'Ю', "ju", CharClass::Vowel),
    letter('я', 'Я', "ja", CharClass::Vowel),
];

/// Pravila pjerjevoda ukrainskoj kirilicy i obratnogo cztjenijego.
const UK_CODEC: Codec = Codec {
    letters: UK_LETTERS,
    digraphs: &[
        ("szcz", "щ", "Щ", CharClass::Consonant),
        ("sz", "ш", "Ш", CharClass::Consonant),
        ("cz", "ч", "Ч", CharClass::Consonant),
        ("zz", "ж", "Ж", CharClass::Consonant),
        ("ja", "я", "Я", CharClass::Vowel),
        ("je", "є", "Є", CharClass::Vowel),
        ("ji", "ї", "Ї", CharClass::Vowel),
        ("ju", "ю", "Ю", CharClass::Vowel),
    ],
    apostrophe_before: &["ja", "je", "ju", "ji"],
    lossy_merge: Some((
        'ґ',
        'Ґ',
        'г',
        "Ukrainian ґ/Ґ merges with г/Г into Ruthenian g/G",
    )),
    has_short_u: false,
};

/// Bjelorusskij alfavit i jego rusinskaja zapisj.
///
/// `е` jest `je`, `ё` jest `jo`, `э` jest `e`. `ў` dajet `u`, kak i `у`; jih razliczajet
/// razdjelitjelj.
const BE_LETTERS: &[CyrLetter] = &[
    letter('а', 'А', "a", CharClass::Vowel),
    letter('б', 'Б', "b", CharClass::Consonant),
    letter('в', 'В', "v", CharClass::Consonant),
    letter('г', 'Г', "g", CharClass::Consonant),
    letter('д', 'Д', "d", CharClass::Consonant),
    letter('е', 'Е', "je", CharClass::Vowel),
    letter('ё', 'Ё', "jo", CharClass::Vowel),
    letter('ж', 'Ж', "zz", CharClass::Consonant),
    letter('з', 'З', "z", CharClass::Consonant),
    letter('і', 'І', "i", CharClass::Vowel),
    letter('й', 'Й', "j", CharClass::ShortI),
    letter('к', 'К', "k", CharClass::Consonant),
    letter('л', 'Л', "l", CharClass::Consonant),
    letter('м', 'М', "m", CharClass::Consonant),
    letter('н', 'Н', "n", CharClass::Consonant),
    letter('о', 'О', "o", CharClass::Vowel),
    letter('п', 'П', "p", CharClass::Consonant),
    letter('р', 'Р', "r", CharClass::Consonant),
    letter('с', 'С', "s", CharClass::Consonant),
    letter('т', 'Т', "t", CharClass::Consonant),
    letter('у', 'У', "u", CharClass::Vowel),
    letter('ў', 'Ў', "u", CharClass::Consonant),
    letter('ф', 'Ф', "f", CharClass::Consonant),
    letter('х', 'Х', "h", CharClass::Consonant),
    letter('ц', 'Ц', "c", CharClass::Consonant),
    letter('ч', 'Ч', "cz", CharClass::Consonant),
    letter('ш', 'Ш', "sz", CharClass::Consonant),
    letter('ы', 'Ы', "y", CharClass::Vowel),
    letter('ь', 'Ь', "j", CharClass::SoftSign),
    letter('э', 'Э', "e", CharClass::Vowel),
    letter('ю', 'Ю', "ju", CharClass::Vowel),
    letter('я', 'Я', "ja", CharClass::Vowel),
];

/// Pravila pjerjevoda bjelorusskoj kirilicy i obratnogo cztjenijego.
/// `szcz` sja czitajet kak `шч`: bjelorusskij alfavit nje imit bukvy `щ`.
const BE_CODEC: Codec = Codec {
    letters: BE_LETTERS,
    digraphs: &[
        ("szcz", "шч", "ШЧ", CharClass::Consonant),
        ("sz", "ш", "Ш", CharClass::Consonant),
        ("cz", "ч", "Ч", CharClass::Consonant),
        ("zz", "ж", "Ж", CharClass::Consonant),
        ("ja", "я", "Я", CharClass::Vowel),
        ("je", "е", "Е", CharClass::Vowel),
        ("jo", "ё", "Ё", CharClass::Vowel),
        ("ju", "ю", "Ю", CharClass::Vowel),
    ],
    apostrophe_before: &["ja", "je", "jo", "ju", "i"],
    lossy_merge: None,
    has_short_u: true,
};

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

/// Dobavljajet rusinskuju zapisj bukvy v nuzznom registri: strocznymi bukvami; cjelikom
/// zaglavnymi bukvami, jesli cjeloje slovo jest zaglavnoje; inaczeje toljko s pjervoj zaglavnoj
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

/// Razdjelitjelj pjerjed bjelorusskim `ў` po klassu prjedyduszczej bukvy.
fn short_u_prefix(prev: Option<CharClass>) -> &'static str {
    match prev {
        Some(CharClass::Vowel) => "",
        Some(CharClass::ShortI | CharClass::SoftSign) => "''",
        _ => "'",
    }
}

impl Codec {
    /// Nahodit bukvu v tablici alfavitogo po strocznomu ili zaglavnomu znaku.
    fn find(&self, c: char) -> Option<&'static CyrLetter> {
        self.letters.iter().find(|l| l.lower == c || l.upper == c)
    }

    /// Privodit strocznuju bukvu k jeje obratnomu obrazu (naprimjer, `ґ` → `г`).
    fn canonical(&self, c: char) -> char {
        match self.lossy_merge {
            Some((from, _, to, _)) if c == from => to,
            _ => c,
        }
    }

    /// Provjerjajet, czitajet li obratnyj pjerjevod paru sosjednih bukvov vjerno bjez
    /// razdjelitjeljego. Jesli nje, pjerjevod stavit `'` mjezzdu jima.
    fn reads_back_pair(
        &self,
        prev: &CyrLetter,
        cur: &CyrLetter,
        before: Option<CharClass>,
    ) -> bool {
        let mut probe = String::with_capacity(14);
        if self.has_short_u && prev.lower == 'ў' {
            probe.push_str(short_u_prefix(before));
        }
        probe.push_str(prev.latin);
        probe.push_str(cur.latin);
        let decoded = self.decode_chars(&probe, before);
        decoded.len() == 2
            && decoded.first().copied() == Some(self.canonical(prev.lower))
            && decoded.get(1).copied() == Some(self.canonical(cur.lower))
    }

    /// Pjerjevodit kiriliczeskuju stroku v rusinskije bukvy `ASCII`.
    fn encode(&self, input: &str) -> String {
        let mut out = String::with_capacity(input.len() * 2);
        let chars: Vec<char> = input.chars().collect();
        let mut idx = 0;

        while let Some(&c) = chars.get(idx) {
            if is_apostrophe(c) {
                out.push('\'');
                idx += 1;
                continue;
            }
            if self.find(c).is_none() {
                out.push(c);
                idx += 1;
                continue;
            }

            let start = idx;
            while chars.get(idx).is_some_and(|&ch| self.find(ch).is_some()) {
                idx += 1;
            }
            let run = chars.get(start..idx).unwrap_or(&[]);
            let all_upper = run.len() >= 2
                && run
                    .iter()
                    .all(|&ch| self.find(ch).is_some_and(|l| l.upper == ch));

            for (i, &ch) in run.iter().enumerate() {
                if let Some(letter) = self.find(ch) {
                    if self.has_short_u && letter.lower == 'ў' {
                        let prev_cls = i
                            .checked_sub(1)
                            .and_then(|p| run.get(p))
                            .and_then(|&p| self.find(p))
                            .map(|l| l.class);
                        out.push_str(short_u_prefix(prev_cls));
                    } else if i > 0
                        && let Some(prev) = run.get(i - 1).and_then(|&p| self.find(p))
                    {
                        let before = if i >= 2 {
                            run.get(i - 2).and_then(|&b| self.find(b)).map(|l| l.class)
                        } else {
                            None
                        };
                        if !self.reads_back_pair(prev, letter, before) {
                            out.push('\'');
                        }
                    }
                    push_cased(letter.latin, ch == letter.upper, all_upper, &mut out);
                }
            }
        }
        out
    }

    /// Czitajet rusinskuju stroku i vozvraszczajet kiriliczeskije znaki. `initial_prev`
    /// jest klass znakogo pjerjed strokoj.
    fn decode_chars(&self, s: &str, initial_prev: Option<CharClass>) -> Vec<char> {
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
                let next_is_iotated = self
                    .apostrophe_before
                    .iter()
                    .any(|p| starts_with_ascii_fold(next_rest, p));
                if next_is_iotated && matches!(prev_class, Some(CharClass::Consonant)) {
                    out.push('\'');
                    prev_class = Some(CharClass::Apostrophe);
                    sep_count = 0;
                } else {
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

            if let Some(&(lat, lo, up, cls)) = self
                .digraphs
                .iter()
                .find(|&&(lat, _, _, _)| starts_with_ascii_fold(rest, lat))
            {
                let cyr_str = if c.is_uppercase() { up } else { lo };
                let all_caps = rest
                    .get(..lat.len())
                    .is_some_and(|tok| tok.chars().all(char::is_uppercase));
                if cyr_str.chars().count() == 2 && !all_caps && c.is_uppercase() {
                    let mut cs = cyr_str.chars();
                    if let Some(first) = cs.next() {
                        out.push(first);
                    }
                    for ch in cs {
                        out.extend(ch.to_lowercase());
                    }
                } else {
                    out.extend(cyr_str.chars());
                }
                prev_class = Some(cls);
                sep_count = 0;
                i += lat.len();
                continue;
            }

            let lc = c.to_ascii_lowercase();
            let upper = c.is_uppercase();
            if lc == 'j' {
                let (cyr, cls) =
                    if matches!(prev_class, Some(CharClass::Consonant)) && sep_count == 0 {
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

            if self.has_short_u && lc == 'u' {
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

            let merged = self.lossy_merge.map(|(lo, _, _, _)| lo);
            if let Some(letter) = self.letters.iter().find(|l| {
                l.latin.len() == 1
                    && l.latin.starts_with(lc)
                    && Some(l.lower) != merged
                    && !(self.has_short_u && l.lower == 'ў')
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

    /// Provodit kirilicu tuda i obratno i soobszczajet rjezuljtat.
    fn verify_round_trip(&self, src: &str) -> RoundTripReport {
        let normalized_orig: String = src
            .chars()
            .map(|c| if is_apostrophe(c) { '\'' } else { c })
            .collect();
        let ruthenian = self.encode(src);
        let round_tripped: String = self.decode_chars(&ruthenian, None).into_iter().collect();
        let exact = normalized_orig == round_tripped;
        let mut differences = Vec::new();
        if !exact {
            if let Some((lo, up, _, msg)) = self.lossy_merge
                && (src.contains(lo) || src.contains(up))
            {
                differences.push(msg.to_owned());
            }
            if differences.is_empty() {
                differences.push(format!(
                    "expected `{normalized_orig}`, got `{round_tripped}`"
                ));
            }
        }
        RoundTripReport {
            original: src.to_owned(),
            ruthenian,
            round_tripped,
            exact,
            differences,
        }
    }
}

/// Pjerjevodit ukrainskij kiriliczeskij tjekst v rusinskije bukvy `ASCII`.
///
/// Kazzdyj vid apostrofogo sja stanovit `'`. Znaki, kotoryje nje jesut ukrainskije bukvy, prohodjat
/// bjez izmjenjenijego. Slovo, v kotorom kazzdaja bukva jest zaglavnaja i bukvov jest hotja by
/// dvje, ostavajet zaglavnoje cjelikom.
pub fn uk_to_ruthenian(uk: &str) -> String {
    UK_CODEC.encode(uk)
}

/// Pjerjevodit rusinskij tjekst `ASCII` v ukrainskuju kirilicu.
pub fn ruthenian_to_uk(qru: &str) -> String {
    UK_CODEC.decode_chars(qru, None).into_iter().collect()
}

/// Provodit ukrainskuju kirilicu tuda i obratno (kirilica → rusinskije bukvy `ASCII` → kirilica)
/// i soobszczajet rjezuljtat.
///
/// Odina potjerja jest izvjestna: `ґ`/`Ґ` sja slivajet s `г`/`Г` v rusinskom `g`/`G`.
pub fn verify_uk_round_trip(uk: &str) -> RoundTripReport {
    UK_CODEC.verify_round_trip(uk)
}

/// Pjerjevodit bjelorusskij kiriliczeskij tjekst v rusinskije bukvy `ASCII`.
///
/// `ў` po glasnom dajet `u`; pri sjem `у` po glasnom poluczajet razdjelitjelj `'`, cztoby
/// `ruthenian_to_be` razliczal `ў` i `у`. `ў` v naczali slovogo, otdjeljno ili po soglasnom
/// dajet `'u`. Prjamo po `й`/`ь` on dajet `''u`: tam odin `'u` uzze otliczajet `йу`/`ьу` ot `ю`.
/// Tak `ў` prohodit tuda i obratno odnoznaczno na 100 % v kazzdom polozzeniji, i toljko
/// rusinskimi bukvami `ASCII`. `ш` + `ч` dajet `szcz` i obratno sja czitajet kak `шч`.
pub fn be_to_ruthenian(be: &str) -> String {
    BE_CODEC.encode(be)
}

/// Pjerjevodit rusinskij tjekst `ASCII` v bjelorusskuju kirilicu.
pub fn ruthenian_to_be(qru: &str) -> String {
    BE_CODEC.decode_chars(qru, None).into_iter().collect()
}

/// Provodit bjelorusskuju kirilicu tuda i obratno (kirilica → rusinskije bukvy `ASCII` →
/// kirilica) i soobszczajet rjezuljtat.
pub fn verify_be_round_trip(be: &str) -> RoundTripReport {
    BE_CODEC.verify_round_trip(be)
}
