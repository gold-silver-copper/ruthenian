//! Zvukovyje zakony rusinskogo jazyka: istoriczeskaja i sovrjemjennaja fonologija
//! (§2, §7.11, §12.3).
//!
//! Pakjet soderzzajet:
//! - [`psl`] — vyvod rusinskoj formy iz praslavjanskoj po zvukovym zakonam
//!   (§2.6), zapisanym na jazyci pakjetogo `sound-law`;
//! - [`grade`] — stupjeni glasnogo v praslavjanskom korjenji;
//! - [`ocs_doublet`] — knizznyj dubljet (§2.6a);
//! - [`loans`] — prisposobljenije zaimstvovanijev (§12.3);
//! - [`commuting`] — projekcijy kommutativnogo kvadratogo v russkij, ukrainskij i
//!   poljskij jazyk;
//! - [`east_slavic_ortho`] — vostocznoslavjanskoje pisjmo;
//! - [`phonetics`] — sovrjemjennaja fonologija (§2);
//! - [`playground`] — zzivaja pisocznica zvukovyh zakonov.
//!
//! # Tri osi jazyka
//!
//! Rusinskij jazyk nje jest vsjudu ravno konsjervativn i ravno praviljn.
//! On jest konsjervativn v odinom izmjerjeniji i sljedujet russkomu
//! jazyku v drugom:
//!
//! | | sljedujet | potomu czto |
//! |---|---|---|
//! | **grammatika** | starocjerkovnoslavjanskomu jazyku | konsjervativnostj jest potraczena na katjegorijy: padjezzi, czisla, vrjemjy, sistjemu klitikov |
//! | **fonologija** | russkomu jazyku | vjetvj jazykogo jest slyszna v jego refljeksah — `golova`, a nje `glava` |
//! | **slovarj** | vostocznoslavjanskim jazykam s russkim v cjentri, i jeszcze knizznomu sloju | §12 |
//!
//! Sjej pakjet jest srjednaja stroka tablicy. **Fonologija sljedujet russkomu
//! jazyku.** Iz sjega pravila jestje dva iskljuczeniji: **jatj** i **vtoraja
//! palatalizacija**. Russkij jazyk jest utratil i to, i drugoje. Grammatika
//! starocjerkovnoslavjanskogo tipa bjez jeju nje sposobna razliczatj vosjemj
//! padjezzov (§2.4, §3.1). Trjetoje otstupljenije jest additivnyj refljeks
//! `*tj`, `*dj` (§2.6); ono jest prinjato radi prozracznosti korjenjego, a nje
//! radi grammaticzeskoj katjegorijy.
//!
//! # Svojstva kodogo
//!
//! Vjesj kod pakjetogo jest bjez `unsafe` (`#![forbid(unsafe_code)]`) i nikogda
//! nje padajet (bjez `panic`). On jest na 100% djetjerminirovan: toljko
//! `BTreeMap`/`BTreeSet`, bjez `HashMap`, bjez sistjemnyh czasov i bjez
//! sluczajnyh czislov operacionnoj sistjemy. On rabotajet v `WASM` i sovsjem nje
//! primjenjajet `std::fs`.

#![forbid(unsafe_code)]
#![cfg_attr(not(test), deny(missing_docs, clippy::missing_docs_in_private_items))]

/// Projekcijy kommutativnogo kvadratogo: iz rusinskoj formy v russkuju,
/// ukrainskuju i poljskuju, i sravnjenije s zasvjedjetjeljstvovanymi potomokami.
pub mod commuting;
/// Vostocznoslavjanskoje pisjmo: ukrainskaja i bjelorusskaja kirillica v
/// rusinskij alfavit i obratno, s provjerkoj obratimosti.
pub mod east_slavic_ortho;
/// Stupjeni glasnogo v korjenji: `*tekti` → `*tokъ`, `*nesti` → `*nositi`.
pub mod grade;
/// Prisposobljenije zaimstvovanijev iz latinska i grjeczeska jazyka, iz
/// sanskrita i iz novym jevropjejskim jazykom (§12.3).
pub mod loans;
/// Knizznyj dubljet: starocjerkovnoslavjanskaja forma rusinskogo slovogo po
/// pravilu (§2.6a).
pub mod ocs_doublet;
/// Sovrjemjennaja fonologija: slogi, fonotaktika, statistika fonjemov i
/// vydumanyje slova (§2).
pub mod phonetics;
/// Zzivaja pisocznica: poljzovatjelj piszet sobstvjennyje zvukovyje zakony i vidit sljed
/// vyvodogo.
pub mod playground;
/// Vyvod rusinskoj formy iz praslavjanskoj po zvukovym zakonam (§2.6).
pub mod psl;

pub use commuting::{
    levenshtein_chars, normalize_cyrillic_for_compare, project_to_polish_approx,
    project_to_russian, project_to_ukrainian, project_trace_to_russian, project_trace_to_ukrainian,
};
pub use east_slavic_ortho::{
    RoundTripReport, be_to_ruthenian, ruthenian_to_be, ruthenian_to_uk, uk_to_ruthenian,
    verify_be_round_trip, verify_uk_round_trip,
};
pub use grade::{GradeWord, YatSource, grade_words, yat_source};
pub use loans::{
    LoanAdaptation, LoanDeclension, LoanGender, adapt_greek, adapt_latin, adapt_modern_ipa,
    adapt_sanskrit,
};
pub use ocs_doublet::{DoubletResult, generate_ocs_doublet, is_eligible_for_ocs_doublet};
pub use phonetics::{
    NonceWord, PhonemeStats, PhonotacticReport, generate_nonce_words, phoneme_stats, syllabify,
    validate_phonotactics,
};
pub use playground::{PlaygroundOutput, PlaygroundWordResult, run_custom_rules};
pub use psl::{
    DerivationStep, DerivationTrace, PslOverride, derive_psl, derive_psl_ablate,
    derive_psl_mechanical, normalize_psl, psl_overrides, psl_program, sound_law_label,
};

/// Skladyvajet razlozzenyje posljedovatjeljnosti `Unicode NFD` (osnovnaja bukva
/// i sostavnyje znaki) v slitnyje bukvy `NFC`. Pokryvajet znaki, nuzznyje dlja
/// praslavjanskogo, latinskogo i grjeczeskogo jazykogo, dlja sanskritogo v zapisi
/// `IAST` i dlja novyh jevropjejskih zaimstvovanijev. Funkcija nje zavisit ot
/// drugim pakjetom i nikogda nje padajet.
///
/// Posljedovatjeljnosti s njeskoljkimi znakami (`o` + `U+0328` + `U+0304` → `ǭ`,
/// `r` + `U+0323` + `U+0304` → `ṝ`, `e` + `U+030C` + `U+0300` → `ě` + `U+0300`)
/// funkcija obrabatyvajet tak: snaczala ona skladyvajet strukturnyje
/// (fonjemnyje) znaki, potom znaki dolgoty i udarjenijego. Znaki, kotoryje sja nje
/// skladyvajut (naprimjer `U+0325`, slogovoj kruzzok pod bukvoj), jesut
/// sohranjeny v svojem porjadoci.
pub(crate) fn compose_nfd(s: &str) -> String {
    /// Istina, jesli `c` jest sostavnoj diakriticzeskij znak
    /// (`U+0300`–`U+036F`).
    fn is_combining_mark(c: char) -> bool {
        matches!(c as u32, 0x0300..=0x036F)
    }

    /// Skladyvajet bukvu `base` so strukturnym znakom `mark`, to jest so
    /// znakom, kotoryj mjenjajet fonjemu: gaczek (praslavjanskij jatj i
    /// palataljnyje soglasnyje), hvostik (praslavjanskije nosovyje glasnyje),
    /// akut na `s`, toczka snizu i toczka svjerhu (sanskrit), tiljda na `n`,
    /// sjedilj (novyje jevropjejskije zaimstvovanija). Vozvraszczajet `None`,
    /// jesli takoj slitnoj bukvy v tablici nje jest.
    fn compose_structural(base: char, mark: char) -> Option<char> {
        match (base, mark) {
            // Caron (U+030C) — Proto-Slavic yat & palatals
            ('e', '\u{030C}') => Some('ě'),
            ('E', '\u{030C}') => Some('Ě'),
            ('c', '\u{030C}') => Some('č'),
            ('C', '\u{030C}') => Some('Č'),
            ('s', '\u{030C}') => Some('š'),
            ('S', '\u{030C}') => Some('Š'),
            ('z', '\u{030C}') => Some('ž'),
            ('Z', '\u{030C}') => Some('Ž'),
            ('t', '\u{030C}') => Some('ť'),
            ('T', '\u{030C}') => Some('Ť'),
            ('d', '\u{030C}') => Some('ď'),
            ('D', '\u{030C}') => Some('Ď'),
            ('l', '\u{030C}') => Some('ľ'),
            ('L', '\u{030C}') => Some('Ľ'),
            ('n', '\u{030C}') => Some('ň'),
            ('N', '\u{030C}') => Some('Ň'),
            ('r', '\u{030C}') => Some('ř'),
            ('R', '\u{030C}') => Some('Ř'),
            // Ogonek (U+0328) — Proto-Slavic nasal vowels
            ('e', '\u{0328}') => Some('ę'),
            ('E', '\u{0328}') => Some('Ę'),
            ('o', '\u{0328}') => Some('ǫ'),
            ('O', '\u{0328}') => Some('Ǫ'),
            ('ō', '\u{0328}') => Some('ǭ'),
            ('Ō', '\u{0328}') => Some('Ǭ'),
            // Acute on s (U+0301) — Slavic *ś and Sanskrit ś
            ('s', '\u{0301}') => Some('ś'),
            ('S', '\u{0301}') => Some('Ś'),
            // Dot below (U+0323) — Sanskrit IAST retroflexes & syllabic liquids
            ('r', '\u{0323}') => Some('ṛ'),
            ('R', '\u{0323}') => Some('Ṛ'),
            ('l', '\u{0323}') => Some('ḷ'),
            ('L', '\u{0323}') => Some('Ḷ'),
            ('m', '\u{0323}') => Some('ṃ'),
            ('M', '\u{0323}') => Some('Ṃ'),
            ('h', '\u{0323}') => Some('ḥ'),
            ('H', '\u{0323}') => Some('Ḥ'),
            ('n', '\u{0323}') => Some('ṇ'),
            ('N', '\u{0323}') => Some('Ṇ'),
            ('t', '\u{0323}') => Some('ṭ'),
            ('T', '\u{0323}') => Some('Ṭ'),
            ('d', '\u{0323}') => Some('ḍ'),
            ('D', '\u{0323}') => Some('Ḍ'),
            ('s', '\u{0323}') => Some('ṣ'),
            ('S', '\u{0323}') => Some('Ṣ'),
            // Dot above (U+0307) — Sanskrit IAST anusvara & velar nasal
            ('m', '\u{0307}') => Some('ṁ'),
            ('M', '\u{0307}') => Some('Ṁ'),
            ('n', '\u{0307}') => Some('ṅ'),
            ('N', '\u{0307}') => Some('Ṅ'),
            // Tilde on n (U+0303) — Sanskrit palatal nasal ñ
            ('n', '\u{0303}') => Some('ñ'),
            ('N', '\u{0303}') => Some('Ñ'),
            // Cedilla (U+0327) — modern European loans
            ('c', '\u{0327}') => Some('ç'),
            ('C', '\u{0327}') => Some('Ç'),
            _ => None,
        }
    }

    /// Skladyvajet bukvu `base` so znakom dolgoty ili udarjenijego `mark`:
    /// makron (dolgije glasnyje sanskritogo, latinskogo i grjeczeskogo jazykogo), kratka,
    /// akut, gravis, cirkumfljeks, tiljda, trjema. Vozvraszczajet `None`, jesli
    /// takoj slitnoj bukvy v tablici nje jest.
    fn compose_length_or_accent(base: char, mark: char) -> Option<char> {
        match (base, mark) {
            // Macron (U+0304) — Sanskrit / Latin / Greek long vowels
            ('a', '\u{0304}') => Some('ā'),
            ('A', '\u{0304}') => Some('Ā'),
            ('e', '\u{0304}') => Some('ē'),
            ('E', '\u{0304}') => Some('Ē'),
            ('i', '\u{0304}') => Some('ī'),
            ('I', '\u{0304}') => Some('Ī'),
            ('o', '\u{0304}') => Some('ō'),
            ('O', '\u{0304}') => Some('Ō'),
            ('u', '\u{0304}') => Some('ū'),
            ('U', '\u{0304}') => Some('Ū'),
            ('y', '\u{0304}') => Some('ȳ'),
            ('Y', '\u{0304}') => Some('Ȳ'),
            ('ǫ', '\u{0304}') => Some('ǭ'),
            ('Ǫ', '\u{0304}') => Some('Ǭ'),
            ('ṛ', '\u{0304}') => Some('ṝ'),
            ('Ṛ', '\u{0304}') => Some('Ṝ'),
            ('ḷ', '\u{0304}') => Some('ḹ'),
            ('Ḷ', '\u{0304}') => Some('Ḹ'),
            // Breve (U+0306)
            ('a', '\u{0306}') => Some('ă'),
            ('A', '\u{0306}') => Some('Ă'),
            ('e', '\u{0306}') => Some('ĕ'),
            ('E', '\u{0306}') => Some('Ĕ'),
            ('i', '\u{0306}') => Some('ĭ'),
            ('I', '\u{0306}') => Some('Ĭ'),
            ('o', '\u{0306}') => Some('ŏ'),
            ('O', '\u{0306}') => Some('Ŏ'),
            ('u', '\u{0306}') => Some('ŭ'),
            ('U', '\u{0306}') => Some('Ŭ'),
            // Acute (U+0301)
            ('a', '\u{0301}') => Some('á'),
            ('A', '\u{0301}') => Some('Á'),
            ('e', '\u{0301}') => Some('é'),
            ('E', '\u{0301}') => Some('É'),
            ('i', '\u{0301}') => Some('í'),
            ('I', '\u{0301}') => Some('Í'),
            ('o', '\u{0301}') => Some('ó'),
            ('O', '\u{0301}') => Some('Ó'),
            ('u', '\u{0301}') => Some('ú'),
            ('U', '\u{0301}') => Some('Ú'),
            ('y', '\u{0301}') => Some('ý'),
            ('Y', '\u{0301}') => Some('Ý'),
            ('r', '\u{0301}') => Some('ŕ'),
            ('R', '\u{0301}') => Some('Ŕ'),
            ('l', '\u{0301}') => Some('ĺ'),
            ('L', '\u{0301}') => Some('Ĺ'),
            // Grave (U+0300)
            ('a', '\u{0300}') => Some('à'),
            ('A', '\u{0300}') => Some('À'),
            ('e', '\u{0300}') => Some('è'),
            ('E', '\u{0300}') => Some('È'),
            ('i', '\u{0300}') => Some('ì'),
            ('I', '\u{0300}') => Some('Ì'),
            ('o', '\u{0300}') => Some('ò'),
            ('O', '\u{0300}') => Some('Ò'),
            ('u', '\u{0300}') => Some('ù'),
            ('U', '\u{0300}') => Some('Ù'),
            ('y', '\u{0300}') => Some('ỳ'),
            ('Y', '\u{0300}') => Some('Ỳ'),
            ('n', '\u{0300}') => Some('ǹ'),
            ('N', '\u{0300}') => Some('Ǹ'),
            // Circumflex (U+0302)
            ('a', '\u{0302}') => Some('â'),
            ('A', '\u{0302}') => Some('Â'),
            ('e', '\u{0302}') => Some('ê'),
            ('E', '\u{0302}') => Some('Ê'),
            ('i', '\u{0302}') => Some('î'),
            ('I', '\u{0302}') => Some('Î'),
            ('o', '\u{0302}') => Some('ô'),
            ('O', '\u{0302}') => Some('Ô'),
            ('u', '\u{0302}') => Some('û'),
            ('U', '\u{0302}') => Some('Û'),
            ('y', '\u{0302}') => Some('ŷ'),
            ('Y', '\u{0302}') => Some('Ŷ'),
            // Tilde (U+0303)
            ('a', '\u{0303}') => Some('ã'),
            ('A', '\u{0303}') => Some('Ã'),
            ('e', '\u{0303}') => Some('ẽ'),
            ('E', '\u{0303}') => Some('Ẽ'),
            ('i', '\u{0303}') => Some('ĩ'),
            ('I', '\u{0303}') => Some('Ĩ'),
            ('o', '\u{0303}') => Some('õ'),
            ('O', '\u{0303}') => Some('Õ'),
            ('u', '\u{0303}') => Some('ũ'),
            ('U', '\u{0303}') => Some('Ũ'),
            ('y', '\u{0303}') => Some('ỹ'),
            ('Y', '\u{0303}') => Some('Ỹ'),
            // Diaeresis (U+0308)
            ('a', '\u{0308}') => Some('ä'),
            ('A', '\u{0308}') => Some('Ä'),
            ('e', '\u{0308}') => Some('ë'),
            ('E', '\u{0308}') => Some('Ë'),
            ('i', '\u{0308}') => Some('ï'),
            ('I', '\u{0308}') => Some('Ï'),
            ('o', '\u{0308}') => Some('ö'),
            ('O', '\u{0308}') => Some('Ö'),
            ('u', '\u{0308}') => Some('ü'),
            ('U', '\u{0308}') => Some('Ü'),
            _ => None,
        }
    }

    let mut out = String::with_capacity(s.len());
    let mut iter = s.chars().peekable();
    let mut marks: Vec<char> = Vec::new();

    while let Some(mut base) = iter.next() {
        if is_combining_mark(base) {
            out.push(base);
            continue;
        }
        if !iter.peek().is_some_and(|&c| is_combining_mark(c)) {
            out.push(base);
            continue;
        }

        marks.clear();
        while let Some(&m) = iter.peek() {
            if is_combining_mark(m) {
                marks.push(m);
                iter.next();
            } else {
                break;
            }
        }

        // Pass 1: compose structural/phonemic diacritics first.
        let mut idx = 0;
        while idx < marks.len() {
            if let Some(&m) = marks.get(idx)
                && let Some(composed) = compose_structural(base, m)
            {
                base = composed;
                marks.remove(idx);
                continue;
            }
            idx += 1;
        }

        // Pass 2: compose length/accent diacritics.
        let mut idx = 0;
        while idx < marks.len() {
            if let Some(&m) = marks.get(idx)
                && let Some(composed) = compose_length_or_accent(base, m)
            {
                base = composed;
                marks.remove(idx);
                continue;
            }
            idx += 1;
        }

        out.push(base);
        for &m in &marks {
            out.push(m);
        }
    }

    out
}

/// Provjerjajet tri uslovija: stroka `s` nje jest pusta; ona soderzzajet hotja
/// by odinu bukvu `ASCII`; kazzdyj jeje znak vhodit v rusinskij alfavit (§2.1:
/// `a`–`z` bjez `q`, `w`, `x`, i jeszcze `'`, `-` i probjel).
pub fn is_valid_ruthenian_ascii(s: &str) -> bool {
    !s.is_empty()
        && s.chars().any(|c| c.is_ascii_alphabetic())
        && s.chars().all(|c| {
            if c == '\'' || c == '-' || c == ' ' {
                true
            } else if c.is_ascii_alphabetic() {
                !matches!(c.to_ascii_lowercase(), 'q' | 'w' | 'x')
            } else {
                false
            }
        })
}
