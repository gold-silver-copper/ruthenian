//! Czitatjelj: zzadnoje najdlinnjejszeje sovpadjenije po tablici digrafov.
//!
//! Tot modulj jest jedinstvjennyj istocznik pravdy o tom, kak rusinskaja stroka
//! sja *czitajet*. Pisatjelj jest opredjeljen czerjez jega: pisatjelj stavit
//! rozdjelitjelj toczno tam, kdje tot czitatjelj nje vosstanovil by vhod iz
//! sobstvjennoga vyhoda pisatjeljego. Potomu obratimostj sljedujet iz sama
//! postrojenija, a nje iz poczinki sluczajev po mjeri togo, kak oni sja nahodjat.
//!
//! Czitatjelj ispolnjajet tri pravila iz §2.1 i §2.2:
//!
//! * digrafy `szcz sz cz zz ja je ju` sja czitajut zzadno, najdlinnjejszij
//!   pjervym;
//! * `'` jest tvjerdyj znak pjerjed `j` i `i`, a v drugih mjestah czistyj
//!   rozdjelitjelj: «sljedujuszczij znak naczinajet novuju bukvu»;
//! * odino `j` jest `ь` za soglasnym i `й` v drugih mjestah; `e` za szipjaszczim
//!   soglasnym jest `е`, a nje `э`.

use crate::alphabet::{
    Class, DIGRAPHS, Letter, SEP, STRESS, find_cyrillic, is_hushing, is_neutral,
};

/// Odina jedinica proczitanoj rusinskoj stroki.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Grapheme {
    /// Bukva alfavita.
    Letter {
        /// Kirilliczeskaja bukva v svojem rjegistri.
        cyr: char,
        /// Jest li bukva zaglavna? Rusinskoje napisanije jest zaglavno, jesli
        /// jego pjervyj znak jest zaglavnyj.
        upper: bool,
        /// Stojajet li za bukvoj znak udarjenijego ([`STRESS`])?
        stress: bool,
    },
    /// Czistyj rozdjelitjelj: on govorit «sljedujuszczij znak naczinajet novuju
    /// bukvu» i niczego nje dobavljajet v kirilliczeskij vyhod.
    Separator,
    /// Cifry, znaki prjepinanija, probjely — prohodjat bjez izmjenjenijego.
    Neutral(char),
}

/// Naczinajet li `hay` s `needle`, jesli nje smotrjetj' na rjegistr `ASCII`?
/// `needle` jest napisan strocznymi bukvami. Tak digraf sja nahodit i v
/// `Szcz`, i v `SZCZ`.
fn starts_with_fold(hay: &str, needle: &str) -> bool {
    let mut h = hay.chars();
    for n in needle.chars() {
        match h.next() {
            Some(c) if c.to_ascii_lowercase() == n => {}
            _ => return false,
        }
    }
    true
}

/// Nahodit bukvu, rusinskoje napisanije kotoroj jest odin znak `c`.
///
/// Mjagkij znak jest iskljuczen: i `ь`, i `й` sja piszetje `j`, i vybor mjezzdu
/// jima djelajet [`tokenize`] po prjedyduszczej bukvi, a nje ta tablica.
fn single(c: char) -> Option<&'static Letter> {
    let lc = c.to_ascii_lowercase();
    crate::alphabet::LETTERS
        .iter()
        .find(|l| l.latin.len() == 1 && l.latin.starts_with(lc) && l.class != Class::SoftSign)
}

/// Czitajet rusinskuju stroku v jedinicy [`Grapheme`].
///
/// `before` jest klas bukvy pjerjed toj strokoj. On jest vazzen, jako odino
/// `j` jest `ь` za soglasnym i `й` v drugih mjestah. Kto czitajet cjeluju stroku,
/// pjerjedavajet `None`; pisatjelj pjerjedavajet nastojaszczij kontjekst, kogda
/// on provjerjajet okno iz dvoma bukvama.
///
/// Porjadok rjeszenijev jest takov:
///
/// 1. njejtraljnyj znak prohodit i sbrasyvajet kontjekst dlja `j`;
/// 2. `e` za `ж ш ч щ` jest `е`, a nje `э` — alfavit zapreszczajet `э` za
///    szipjaszczim soglasnym, potomu to cztjenije jest toczno (§2.2);
/// 3. `'` jest tvjerdyj znak toczno tam, kdje russkoje pisjmo stavit jega, —
///    pjerjed jotirovanym glasnym (`j…`) ili `и` (`i`), — a v drugih mjestah
///    czistyj rozdjelitjelj (§2.1). Rozdjelitjelj nikogda nje jest *nudzzn*
///    pjerjed `j` ili `i`, jako ni odin digraf nje sodjerzzajet ni odinogo iz
///    jima nje v naczali; potomu dva cztjeniji nikogda nje sovpadajetje;
/// 4. digraf iz [`DIGRAPHS`], najdlinnjejszij pjervym, bjez rozliczijego
///    rjegistrogo;
/// 5. odino `j`: `ь` za soglasnym, `й` v drugih mjestah. Alfavit glasit, czto
///    `ь` stojajet toljko za soglasnym, a `й` nikogda, potomu klas
///    prjedyduszczej bukvy rjeszajet to;
/// 6. odina bukva iz tablicy;
/// 7. njeczitajemyj znak prohodit kak njejtraljnyj. [`crate::Ruthenian::parse`]
///    otvjergajet takoj vhod pjerjed tjem; sjuda on prihodit toljko iz vnutrjennym
///    provjerkam oknogo.
pub fn tokenize(s: &str, before: Option<Class>) -> Vec<Grapheme> {
    let mut out = Vec::new();
    let mut prev_class = before;
    // The previous Cyrillic letter, for the hushing rule. `before` gives a class
    // and not a letter, so a probe that begins mid-word cannot use this — which
    // is right: the writer only ever asks about a two-letter window it supplies
    // in full.
    let mut prev_cyr: Option<char> = None;
    let mut i = 0;

    while i < s.len() {
        let rest = &s[i..];
        let c = match rest.chars().next() {
            Some(c) => c,
            None => break,
        };

        if is_neutral(c) {
            out.push(Grapheme::Neutral(c));
            prev_class = None; // a word boundary resets the j-context
            prev_cyr = None;
            i += c.len_utf8();
            continue;
        }

        // `e` after `ж ш ч щ` is `е`, not `э`. The alphabet declares that no
        // hushing consonant is followed by `э`, so this is exact.
        if (c == 'e' || c == 'E') && prev_cyr.is_some_and(is_hushing) {
            let upper = c.is_uppercase();
            let (cyr, class) = cased('е', upper);
            i += c.len_utf8();
            let stress = eat_stress(s, &mut i);
            out.push(Grapheme::Letter { cyr, upper, stress });
            prev_class = Some(class);
            prev_cyr = Some(cyr);
            continue;
        }

        if c == SEP {
            // One glyph, one rule. `'` is the hard sign exactly where Russian
            // writes one — before an iotated vowel (`j…`) or `и` (`i`) — and a
            // pure separator everywhere else. A separator is never *needed*
            // before `j` or `i`, because no digraph contains either in a
            // non-initial position, so the two readings can never collide.
            let next = rest[c.len_utf8()..].chars().next();
            let is_hard_sign = matches!(next, Some('j' | 'J' | 'i' | 'I'));
            if is_hard_sign {
                // `'` is caseless; the hard sign takes the case of the letter it
                // precedes. The alphabet requires the two to agree, so this is
                // exact rather than a guess.
                let upper = next.is_some_and(char::is_uppercase);
                let cyr = if upper { 'Ъ' } else { 'ъ' };
                out.push(Grapheme::Letter {
                    cyr,
                    upper,
                    stress: false,
                });
                prev_class = Some(Class::HardSign);
                prev_cyr = Some(cyr);
            } else {
                out.push(Grapheme::Separator);
                // A separator does not reset the j-context: in `batalj'on` the
                // `j` was already decided, and in `maj'ami` the following `a`
                // is a fresh letter, not a continuation.
            }
            i += c.len_utf8();
            continue;
        }

        // Greedy longest match, case-insensitive.
        let mut matched = None;
        for (lat, cyr) in DIGRAPHS {
            if starts_with_fold(rest, lat) {
                matched = Some((*lat, *cyr));
                break;
            }
        }

        if let Some((lat, cyr)) = matched {
            let upper = c.is_uppercase();
            let (cyr, class) = cased(cyr, upper);
            i += lat.len();
            let stress = eat_stress(s, &mut i);
            out.push(Grapheme::Letter { cyr, upper, stress });
            prev_class = Some(class);
            prev_cyr = Some(cyr);
            continue;
        }

        if c == 'j' || c == 'J' {
            // The one decision the reference guessed at. Here it is a rule: the
            // alphabet declares that `ь` only follows a consonant and `й` never
            // does, so the preceding class settles it.
            let soft = matches!(prev_class, Some(Class::Consonant));
            let base = if soft { 'ь' } else { 'й' };
            let upper = c.is_uppercase();
            let (cyr, class) = cased(base, upper);
            i += c.len_utf8();
            let stress = eat_stress(s, &mut i);
            out.push(Grapheme::Letter { cyr, upper, stress });
            prev_class = Some(class);
            prev_cyr = Some(cyr);
            continue;
        }

        if let Some(l) = single(c) {
            let upper = c.is_uppercase();
            let (cyr, class) = cased(l.lower, upper);
            i += c.len_utf8();
            let stress = eat_stress(s, &mut i);
            out.push(Grapheme::Letter { cyr, upper, stress });
            prev_class = Some(class);
            prev_cyr = Some(cyr);
            continue;
        }

        // Unreadable input. `Ruthenian::parse` rejects it before we get here;
        // reached only through the internal window checks, where passing it
        // through unchanged keeps the comparison honest.
        out.push(Grapheme::Neutral(c));
        prev_class = None;
        i += c.len_utf8();
    }

    out
}

/// Jesli na mjesti `i` stojajet znak udarjenijego, pjerjehodit czerjez jega i
/// vozvraszczajet `true`. Udarjenije prinadljezzajet bukvi pjerjed jim.
fn eat_stress(s: &str, i: &mut usize) -> bool {
    if s[*i..].starts_with(STRESS) {
        *i += STRESS.len_utf8();
        true
    } else {
        false
    }
}

/// Davajet bukvi iz tablicy jeje rjegistr. `lower` vsjegda prihodit iz tablicy
/// sootvjetstvija, potomu poisk nje mozzet nje najti bukvy. No funkcija
/// vozvraszczajet zapasnoje znaczenije, a nje paniku, jako «togo nje mozzet
/// bytj» nje jest priczina ostavljatj paniku na putji, otkrytom dlja
/// vnjesznogo vhodogo.
fn cased(lower: char, upper: bool) -> (char, Class) {
    match find_cyrillic(lower) {
        Some(l) => (if upper { l.upper } else { l.lower }, l.class),
        None => (lower, Class::Consonant),
    }
}

/// Piszet proczitanyje jedinicy obratno kak kirilliczeskuju stroku.
///
/// Rozdjelitjelj niczego nje piszet; znak udarjenijego stojajet za svojej
/// bukvoj.
pub fn to_string(graphemes: &[Grapheme]) -> String {
    let mut s = String::new();
    for g in graphemes {
        match g {
            Grapheme::Letter { cyr, stress, .. } => {
                s.push(*cyr);
                if *stress {
                    s.push(STRESS);
                }
            }
            Grapheme::Separator => {}
            Grapheme::Neutral(c) => s.push(*c),
        }
    }
    s
}
