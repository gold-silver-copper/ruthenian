//! Vzaimno odnoznacznoje pisjmo kirillica↔latinica dlja rusinskogo jazykogo —
//! russkij jazyk latinskimi bukvami.
//!
//! ```
//! use ruthenian_orthography::{Cyrillic, to_latin, to_cyrillic};
//!
//! let c = Cyrillic::parse("подъезд").unwrap();
//! let r = to_latin(&c);
//! assert_eq!(r.as_str(), "pod'jezd");
//! assert_eq!(to_cyrillic(&r).as_str(), "подъезд");
//! ```
//!
//! # Dogovor
//!
//! `to_cyrillic(to_latin(s)) == s` dlja vsjakogo znaczenijego [`Cyrillic`]. To
//! jest vjerno *po postrojeniju*: [`reader`] opredjeljajet, kak sja czitajet
//! rusinskij tjekst, a pisatjelj stavit rozdjelitjelj toczno tam, kdje obratnoje
//! cztjenije jego sobstvjennogo vyhodogo dalo by drugoj tjekst.
//!
//! # Zadanyj alfavit
//!
//! Dogovor djejstvujet toljko nad zadanym alfavitom, potomu nje jest vhodogo,
//! kotoryj molcza prinimajet proizvoljnyj tjekst. [`Cyrillic::parse`]
//! vozvraszczajet [`AlphabetError`] s smjeszczenijem v bajtah i priczinoj;
//! [`to_latin_mixed`] jest snishoditjeljnyj putj i soobszczajet, czto on jest
//! propustil.
//!
//! Alfavit sodjerzzajet tri *kontjekstnyje* pravila, a nje toljko nabor znakov.
//! Po jim obratnoje napravljenije rjeszajet bjez dogadkov, i vsjakoje jest
//! provjerjeno po 41 462 linijama russkoj prozy:
//!
//! * za `ъ` stojajet `е ё ю я и` — potomu `'` pjerjed `j`/`i` jest tvjerdyj znak,
//!   a `'` v drugih mjestah jest czistyj rozdjelitjelj;
//! * `ь` stojajet za soglasnym, a `й` nje stojajet — oba sja piszetje `j`, i tak
//!   czitatjelj otliczajet ja;
//! * za `ж ш ч щ` nje stojajet `э` — za jimi sja piszet `e`, a nje `je`, potomu
//!   `e` za odinjem iz jim sja czitajet obratno kak `е`.
//!
//! I odina bukva stojajet **vnje** alfavitogo: `ё` jest udarnoje `е`
//! (`Unmapped::Yo`), potomu tjekst sja normalizujet pjerjed pjerjevodom. To
//! osvobozzdajet `jo`, i ono jest `j` + `o`; togo trjebujut i `батальон`, i
//! mjagkije okonczanija.
//!
//! # Udarjenije
//!
//! Rusinskoje pisjmo otmjeczajet udarjenije nakladnym akutom. On sja pjerjenosit
//! tuda i obratno i sja ostavajet nad tjem zze glasnym (`писа́ть` ↔ `pisátj`).
//! Napisanije s udarjenijem i napisanije bjez jego jestje **dvje raznaja
//! stroki**; niczto tu nje privodit odino k drugomu. Obycznyj tjekst
//! udarjenijego nje piszet (§2.1, sm. [`STRESS`]).
//!
//! # Jeszcze nje v kodi
//!
//! §2.1 glasit o citatnoj formi dvje vjeszczi, kotoryh tot pakjet nje
//! ispolnjajet (sm. [`Ruthenian`]):
//!
//! * **Zaglavnaja pjervaja bukva otmjeczajet oduszevljennoje
//!   suszczestvitjeljnoje**: `Drug` jest oduszevljennoje, `drug` nje jest. Tot
//!   pakjet toljko sohranjajet rjegistr; czitatj jega jest djelo morfologijy.
//! * **Formy slovoizmjenjenijego jesut vsjegda strocznyje**: `Drug` v
//!   imjenitjeljnom padjezzi jest `drug`. Tot pakjet nje izmjenjajet slovov.
//!
//! Tolkovanije znaka citaty — klas glagologo ili rod suszczestvitjeljnogo —
//! takzze jest djelo morfologijy; tu jest toljko [`Ruthenian::is_marked`].

#![forbid(unsafe_code)]
#![cfg_attr(not(test), deny(missing_docs, clippy::missing_docs_in_private_items))]

pub mod alphabet;
pub mod reader;
mod writer;

pub use alphabet::{AlphabetError, STRESS, Unmapped};
pub use reader::Grapheme;

use alphabet::{
    AFTER_HARD_SIGN, Class, SEP, classify_foreign, find_cyrillic, is_hushing, is_neutral,
    ruthenian_char_allowed,
};

/// Stroka, provjerjenaja kak praviljnaja kirillica po zadanomu alfavitu.
///
/// Jako takoj tip jest, sostojanije «znak vnje alfavitogo jest doszel do
/// pjerjevoda» nje mozzno vyrazitj.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cyrillic(String);

/// Stroka, provjerjenaja kak praviljnyj rusinskij tjekst.
///
/// # §2.1 Citatnaja forma hranit to, czego jeje vid nje prjedskazyvajet
///
/// Dva mjesti v citatnoj formi hranitje morfologiju, a nje zvuk. Po jima vsjakoje
/// svojstvo slovoizmjenjenijego sja **czitajet iz citatnoj formy**, i jego nje
/// nado davatj rjadom. Potomu citatnaja forma opisyvajet sama sjebja:
/// `noun(word, case, number)` i `verb(word, person, number, tense)` nje
/// trjebujut niczego drugogo.
///
/// **`'` v konjeci otmjeczajet citatnuju formu, kotoraja nje jest to, czto
/// prjedskazyvajet jeje okonczanije** (sm. [`Ruthenian::is_marked`]). V konjeci
/// slovogo nje jest sljedujuszczego znakogo, potomu pravilo rozdjelitjeljego
/// jest pusto i mjesto jest svobodno:
///
/// | | prjedskazano | s znakom |
/// |---|---|---|
/// | glagol na `-atj` | klas 1 — `czitatj` → `czitaj-` | klas 6 — `pisatj'` → `pisz-` |
/// | suszczestvitjeljnoje na `-j` | muzzskoj rod — `konj` | zzenskij rod — `notczj'` |
/// | suszczestvitjeljnoje na `-a` | zzenskij rod — `zzena` | muzzskoj rod — `sluga'` |
///
/// Odin znak hvatajet, jako vsjakaja dvusmysljennostj jest **dvojiczna** i
/// nikogda trojiczna. Glagol na `-atj` prinadljezzajet klasu 1 ili 6.
/// Suszczestvitjeljnoje na `-j` jest muzzskogo ili zzenskogo rodogo, jako ni
/// odino slovo srjednogo rodogo sja nje konczajet na `j`. Suszczestvitjeljnoje
/// na `-a` jest zzenskogo ili muzzskogo rodogo, jako ni odino slovo srjednogo
/// rodogo sja nje konczajet na `-a`. Kdje okonczanije prjedskazyvajet odin rod
/// bjez iskljuczenijev — `-o`/`-je` jest vsjegda srjednyj rod, a soglasnyj,
/// kotoryj nje jest `j`, vsjegda muzzskoj, — znak nje imjejet zakonnogo mjestogo.
///
/// **Zaglavnaja pjervaja bukva otmjeczajet oduszevljennoje suszczestvitjeljnoje.**
///
/// ```text
/// drug     njeoduszevljennoje
/// Drug     oduszevljennoje      — vizzu druga, a nje vizzu drug
/// ```
///
/// V ostaljnom rjegistr v citatnoj formi jest svobodn, jako mjesto v
/// prjedlozzeniji nje jest svojstvo slovogo. Formy slovoizmjenjenijego jesut
/// **vsjegda strocznyje**: `Drug` v imjenitjeljnom padjezzi jest `drug`, a
/// tjekst, kotoryj trjebujet zaglavnuju bukvu, stavit jeje potom.
///
/// Dva uszczerba, i oba jestje nastojaszcza:
///
/// - **Spisok citatnyh formov nje jest obycznyj tjekst.** V citatnoj formi
///   zaglavnaja bukva znaczit «oduszevljennoje»; v tjeksti ona znaczit naczalo
///   prjedlozzenijego ili sobstvjennoje imja. Dva obyczaja nje mozzno smjeszatj
///   v odinoj stroci, potomu citatnaja forma jest slovarnyj prjedmjet, a nje
///   slovo, gotovoje dlja vstavki.
/// - **Pjerjevod iz kirillicy nje davajet citatnyh formov.** Kirilliczeskoje slovo
///   nje hranit oduszevljennosti v svojem rjegistri — `друг` jest strocznoje i
///   oduszevljennoje, — potomu tot, kto strojit citatnuju formu, sam stavit
///   zaglavnuju bukvu. [`to_latin`] davajet slovo, a nje citatnuju formu.
///
/// Dva czestnaja sljedstviji:
///
/// - **U `'` jestje tjepjerj dvje raboti**, a nje odina. Ona jestje v
///   dopolnitjeljnom rozprjedjeljeniji — rozdjelitjelj stojajet toljko *mjezzdu*
///   bukvami, znak citaty toljko v konjeci, — potomu ni odina stroka nje jest
///   dvusmysljenna. No slova «odin znak, odino pravilo» uzze nje jesut bukvaljno
///   vjerny. Znaczenije znakogo jest odinakovo v vsjakoj czasti rjeczi: *ta
///   citatnaja forma nje jest to, czto prjedskazyvajet jeje okonczanije*. Kakoje
///   imjenno svojstvo to jest, zavisit ot czasti rjeczi, a vyzyvajuszczij kod
///   uzze znajet jeje, jako on vyzyvajet `noun` ili `verb`.
/// - **U znakogo nje jest kirilliczeskogo sootvjetstvijego.** Ni odino
///   kirilliczeskoje slovo nje mozzet datj `'` v konjeci slovogo, jako `ъ`
///   stojajet toljko pjerjed `е ё ю я и`. Potomu znak nikogda nje stojajet v
///   slovi iz kirillicy, i dogovor o obratimosti sja ostavajet cjel v svojej
///   nastojaszczej oblasti. Pjerjevod citatnoj formy *s znakom* obratno v
///   kirillicu prosto nje jest opredjeljen: znak jest sobstvjennyj znak
///   rusinskogo jazykogo, a rusinskoje pisjmo nje jest objazano vyrazzatj sja v
///   czuzzom pisjmi.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ruthenian(String);

impl Cyrillic {
    /// Provjerjajet kirilliczeskuju stroku, i tri kontjekstnyje pravila tozze.
    ///
    /// Otkaz nazyvajet pjervoje njepraviljnoje mjesto: smjeszczenije v bajtah,
    /// znak i priczinu ([`Unmapped`]).
    ///
    /// ```
    /// use ruthenian_orthography::{Cyrillic, Unmapped};
    /// assert!(Cyrillic::parse("вода").is_ok());
    ///
    /// // Latin inside Cyrillic is refused rather than silently transliterated.
    /// let e = Cyrillic::parse("cat дом").unwrap_err();
    /// assert_eq!(e.kind, Unmapped::LatinInCyrillic);
    /// assert_eq!(e.offset, 0);
    ///
    /// // Pre-reform letters are recognized well enough to be named.
    /// assert_eq!(Cyrillic::parse("мѣсто").unwrap_err().kind, Unmapped::PreReform);
    /// ```
    pub fn parse(s: &str) -> Result<Self, AlphabetError> {
        let mut prev: Option<Class> = None;
        let mut prev_char: Option<char> = None;
        for (offset, c) in s.char_indices() {
            if c == STRESS {
                match prev {
                    Some(Class::Vowel) => {}
                    _ => {
                        return Err(AlphabetError {
                            offset,
                            found: c,
                            kind: Unmapped::StrayStress,
                        });
                    }
                }
                continue;
            }
            if c == SEP {
                return Err(AlphabetError {
                    offset,
                    found: c,
                    kind: Unmapped::Apostrophe,
                });
            }
            if is_neutral(c) {
                // A hard sign must be followed by a letter, so a word boundary
                // right after one is just as ill-formed as a wrong letter. The
                // property guard found this hole: `2ъ2` slipped through, because
                // the check below only ran when the next character was a letter.
                if matches!(prev, Some(Class::HardSign)) {
                    return Err(AlphabetError {
                        offset,
                        found: prev_char.unwrap_or('ъ'),
                        kind: Unmapped::HardSignContext,
                    });
                }
                prev = None;
                prev_char = None;
                continue;
            }
            if c == 'ё' || c == 'Ё' {
                return Err(AlphabetError {
                    offset,
                    found: c,
                    kind: Unmapped::Yo,
                });
            }
            let Some(l) = find_cyrillic(c) else {
                return Err(AlphabetError {
                    offset,
                    found: c,
                    kind: classify_foreign(c),
                });
            };

            match l.class {
                Class::SoftSign if !matches!(prev, Some(Class::Consonant)) => {
                    return Err(AlphabetError {
                        offset,
                        found: c,
                        kind: Unmapped::SoftSignContext,
                    });
                }
                Class::ShortI if matches!(prev, Some(Class::Consonant)) => {
                    return Err(AlphabetError {
                        offset,
                        found: c,
                        kind: Unmapped::ShortIContext,
                    });
                }
                _ => {}
            }

            // `ж ш ч щ` are never followed by `э`. Declared, not assumed: the
            // sequence occurs zero times in the 41 462-line corpus, and it is
            // what makes `e` after a hushing consonant read back as `е` rather
            // than `э` — see `is_hushing`.
            if (c == 'э' || c == 'Э') && prev_char.is_some_and(is_hushing) {
                return Err(AlphabetError {
                    offset,
                    found: c,
                    kind: Unmapped::HushingContext,
                });
            }

            // The hard sign constrains what follows it, so it is checked one
            // character late.
            if matches!(prev, Some(Class::HardSign)) {
                if !AFTER_HARD_SIGN.contains(&c) {
                    return Err(AlphabetError {
                        offset,
                        found: prev_char.unwrap_or('ъ'),
                        kind: Unmapped::HardSignContext,
                    });
                }
                // `'` is caseless, so the hard sign's case is recovered from the
                // following letter. Requiring them to agree makes that exact.
                let hard_upper = prev_char == Some('Ъ');
                if hard_upper != c.is_uppercase() {
                    return Err(AlphabetError {
                        offset,
                        found: prev_char.unwrap_or('ъ'),
                        kind: Unmapped::HardSignCase,
                    });
                }
            }

            prev = Some(l.class);
            prev_char = Some(c);
        }

        if matches!(prev, Some(Class::HardSign)) {
            return Err(AlphabetError {
                offset: s.len(),
                found: prev_char.unwrap_or('ъ'),
                kind: Unmapped::HardSignContext,
            });
        }

        Ok(Self(s.to_string()))
    }

    /// Provjerjenaja stroka kak `&str`.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl Ruthenian {
    /// Provjerjajet rusinskuju stroku.
    ///
    /// Stroka jest praviljna, jesli vsjakij znak vhodit v alfavit iz §2.1:
    /// bukvy `a`–`z` bjez `q`, `w`, `x`, rozdjelitjelj `'`, znak udarjenijego i
    /// njejtraljnyje znaki. Odino `'` v konjeci jest znak citaty; dva `'` v
    /// konjeci nje jestje ni rozdjelitjelj, ni znak citaty, potomu stroka sja
    /// otvjergajet.
    ///
    /// ```
    /// use ruthenian_orthography::{Ruthenian, Unmapped};
    /// assert!(Ruthenian::parse("pod'jezd").is_ok());
    /// assert_eq!(Ruthenian::parse("quiz").unwrap_err().kind, Unmapped::NotInAlphabet);
    /// assert_eq!(Ruthenian::parse("дом").unwrap_err().kind, Unmapped::CyrillicInLatin);
    /// ```
    pub fn parse(s: &str) -> Result<Self, AlphabetError> {
        // A word-final `'` is the class mark (§2.1), not the
        // separator: word-finally there is no next letter for the separator rule
        // to be about, so the position is free and carries morphology instead.
        // Two of them is neither, so it is rejected rather than half-read.
        if s.ends_with(SEP) && s[..s.len() - SEP.len_utf8()].ends_with(SEP) {
            return Err(AlphabetError {
                offset: s.len() - SEP.len_utf8(),
                found: SEP,
                kind: Unmapped::Apostrophe,
            });
        }
        for (offset, c) in s.char_indices() {
            if ruthenian_char_allowed(c) {
                continue;
            }
            let kind = if find_cyrillic(c).is_some() || (c as u32) >= 0x0400 {
                Unmapped::CyrillicInLatin
            } else if c.is_control() {
                Unmapped::Control
            } else {
                Unmapped::NotInAlphabet
            };
            return Err(AlphabetError {
                offset,
                found: c,
                kind,
            });
        }
        Ok(Self(s.to_string()))
    }

    /// Cjelaja provjerjenaja stroka kak `&str`, s znakom citaty, jesli on jest.
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Imjejet li ta citatnaja forma znak v konjeci slovogo (§2.1)?
    ///
    /// Znak govorit, czto citatnaja forma **nje jest to, czto prjedskazyvajet
    /// jeje okonczanije**. Kakoje svojstvo to jest, zavisit ot czasti rjeczi, a
    /// vyzyvajuszczij kod uzze znajet jeje: dlja glagologo na `-atj` to jest klas
    /// 6, a nje 1 (`pisatj'`); dlja suszczestvitjeljnogo na `-j` zzenskij rod, a
    /// nje muzzskoj (`notczj'`); dlja suszczestvitjeljnogo na `-a` muzzskoj rod,
    /// a nje zzenskij (`sluga'`).
    ///
    /// Tot pakjet soobszczajet o znaci; tolkovatj jega jest djelo morfologijy.
    ///
    /// ```
    /// use ruthenian_orthography::Ruthenian;
    /// assert!(Ruthenian::parse("pisatj'").unwrap().is_marked());
    /// assert!(Ruthenian::parse("notczj'").unwrap().is_marked());
    /// assert!(!Ruthenian::parse("czitatj").unwrap().is_marked());
    /// // A word-internal separator is not a mark.
    /// assert!(!Ruthenian::parse("pod'jezd").unwrap().is_marked());
    /// ```
    pub fn is_marked(&self) -> bool {
        self.0.ends_with(SEP)
    }

    /// Slovo bjez znakogo citaty.
    ///
    /// Znak jest morfologija, a nje zvuk: u jego nje jest ni proiznoszenijego,
    /// ni kirilliczeskogo sootvjetstvijego. Potomu vsjakij kod, izze rabotajet
    /// s *slovom*, — i [`to_cyrillic`] tozze — vidit to znaczenije, a nje
    /// [`as_str`](Self::as_str).
    ///
    /// Funkcija **nje** izmjenjajet rjegistrogo. Zaglavnaja pjervaja bukva
    /// otmjeczajet oduszevljennoje suszczestvitjeljnoje (§2.1, §3.7). To tozze
    /// jest morfologija, no jeje hranit rjegistr, kotoryj uzze jest v pisjmi, a
    /// nje otdjeljnyj znak.
    ///
    /// ```
    /// use ruthenian_orthography::Ruthenian;
    /// assert_eq!(Ruthenian::parse("pisatj'").unwrap().word(), "pisatj");
    /// assert_eq!(Ruthenian::parse("czitatj").unwrap().word(), "czitatj");
    /// assert_eq!(Ruthenian::parse("pod'jezd").unwrap().word(), "pod'jezd");
    /// ```
    pub fn word(&self) -> &str {
        self.0.strip_suffix(SEP).unwrap_or(&self.0)
    }
}

/// Osnova pjerjed suffiksom, izze jest imjel jer v naczali. Dva zakona:
///
/// 1. Osnova na soglasnyj i `l r m n` poluczajet glasnyj mjezzdu jima, kogda jer suffiksogo jest
///    padl pjerjed `n`, `k` ili `c`: `jadro` → `jadjernyj`, `pjesnja` → `pjesjenka`. Po `k g h`
///    glasnyj jest `o`: `kukla` → `kukoljnyj`, `okno` → `okonnyj`. Pjerjed `-sk-` i `-stv-` to
///    djelajet toljko `n`: `rovjenstvo`, no `bodrstvo`. Grupa, izze zvucznostj padajet, glasnogo
///    nje trjebujet: `forma` → `formnyj`. Mjagkij znak pokazyvajet jer: `pisjmo` → `pisjemnyj`,
///    `poljza` → `poljeznyj`, `sudjba` → `sudjebnyj`.
/// 2. `ь` (`*-ьnъ`, `*-ьnikъ`, `*-ьskъ`, `*-ьstvo`, `*-ьcь`) jest umjagczil `l`, i mjagkostj
///    ostajet: `djelo` → `djeljnyj`. `-ka` jest `*-ъka` i nje mjagczit: `palka`.
///
/// Glagoljnoje `-nu-` jest `*-nǫ-`, bjez jera. `polnyj` jest `*pьlnъ`: tam suffiksa njet.
///
/// ```
/// use ruthenian_orthography::before_jer;
/// for (stem, suffix, before) in [
///     ("jadr", "nyj", "jadjer"),
///     ("korablj", "nyj", "korabjelj"),
///     ("kukl", "ka", "kukol"),
///     ("okn", "nyj", "okon"),
///     ("okn", "cje", "okon"),
///     ("vjesn", "nyj", "vjesjen"),
///     ("vojn", "nyj", "vojen"),
///     ("rovn", "stvo", "rovjen"),
///     ("bodr", "stvo", "bodr"),
///     ("form", "nyj", "form"),
///     ("pisjm", "nyj", "pisjem"),
///     ("poljz", "nyj", "poljez"),
///     ("sudjb", "nyj", "sudjeb"),
///     ("djel", "nyj", "djelj"),
///     ("sjel", "sk", "sjelj"),
///     ("pal", "ka", "pal"),
///     ("dom", "nyj", "dom"),
/// ] {
///     assert_eq!(before_jer(stem, suffix), before);
/// }
/// ```
pub fn before_jer(stem: &str, suffix: &str) -> String {
    let starts = |heads: &[&str]| heads.iter().any(|s| suffix.starts_with(s));
    let nasal = starts(&["n"]) && !starts(&["nu"]);
    let before_n = nasal || starts(&["sk", "stv"]);
    let before_liquid = nasal || starts(&["k", "ce", "ca", "cj"]);
    let full = open_cluster(stem, before_n, before_liquid);
    before_front_jer(full.as_deref().unwrap_or(stem), suffix)
}

/// Toljko vtoroj zakon iz [`before_jer`]: mjagkoje `l` pjerjed suffiksom, izze jest imjel `ь`.
pub fn before_front_jer(stem: &str, suffix: &str) -> String {
    let front = !suffix.starts_with("nu")
        && ["n", "sk", "stv", "c"]
            .iter()
            .any(|s| suffix.starts_with(s));
    if front && stem.ends_with('l') {
        format!("{stem}j")
    } else {
        stem.to_owned()
    }
}

/// Glasnyj v konjeczni grupi osnovy: `n` go trjebujet v `before_n`, `l r m` v `before_liquid`.
/// Drugoj soglasnyj go trjebujet toljko po mjagkom znaku, izze jest ostatok jera.
fn open_cluster(stem: &str, before_n: bool, before_liquid: bool) -> Option<String> {
    let (hard, soft) = match stem.strip_suffix('j') {
        Some(hard) => (hard, "j"),
        None => (stem, ""),
    };
    let sonorant = hard.chars().last()?;
    let head = hard.strip_suffix(sonorant)?;
    let vowels = ['a', 'e', 'i', 'o', 'u', 'y'];
    let last = head.chars().last().filter(|c| !vowels.contains(c))?;
    let soft_sign = head
        .strip_suffix('j')
        .is_some_and(|h| !h.is_empty() && !h.ends_with(vowels));
    let opens = match sonorant {
        'n' => (before_n || before_liquid) && last != 'n',
        'l' | 'r' => before_liquid && !matches!(last, 'l' | 'r' | 'n'),
        'm' => before_liquid && !matches!(last, 'l' | 'r' | 'n' | 'm'),
        'b' | 'z' | 'c' | 'd' | 't' | 'g' | 'k' => before_liquid && soft_sign,
        _ => false,
    };
    let hush = ["j", "cz", "sz", "zz"].iter().any(|h| head.ends_with(h));
    let vowel = match last {
        _ if hush => "e",
        'k' | 'g' | 'h' => "o",
        _ => "je",
    };
    opens.then(|| format!("{head}{vowel}{sonorant}{soft}"))
}

/// Kirillica → rusinskoje pisjmo.
///
/// Sootvjetstvije jest vzaimno odnoznaczno dlja vsjakogo kirilliczeskogo slovogo
/// (§2.1), potomu jazyki-istoczniki sja czitajut mjehaniczeski. Funkcija davajet
/// slovo, a nje citatnuju formu: ona nikogda nje stavit znakogo citaty i nje
/// izmjenjajet rjegistrogo.
///
/// ```
/// use ruthenian_orthography::{Cyrillic, to_latin};
/// let latin = |s: &str| to_latin(&Cyrillic::parse(s).unwrap()).as_str().to_string();
///
/// assert_eq!(latin("Щука"), "Szczuka");
/// assert_eq!(latin("ЩУКА"), "SZCZUKA");   // the reference produced "SzczUKA"
/// assert_eq!(latin("Ийон"), "Ijon");      // `jo` is `j` + `o`; there is no `ё`
/// assert_eq!(latin("батальон"), "bataljon");
/// assert_eq!(latin("шчи"), "sz'czi");     // ш + ч, not щ
/// assert_eq!(latin("щи"), "szczi");
/// assert_eq!(latin("жена"), "zzena");     // no `j` after a hushing consonant
/// ```
pub fn to_latin(s: &Cyrillic) -> Ruthenian {
    Ruthenian(writer::write(&s.0))
}

/// Rusinskoje pisjmo → kirillica.
///
/// Funkcija pjerjevodit *slovo* ([`Ruthenian::word`]), potomu znak citaty sja
/// otbrasyvajet. Dvje citatnaja formi, raznaja toljko znakom, imjejetje odinu
/// kirilliczeskuju formu. To nje naruszajet dogovorogo: on govorit o
/// kirilliczeskih strokah, a [`to_latin`] nikogda nje stavit znakogo citaty.
///
/// ```
/// use ruthenian_orthography::{Ruthenian, to_cyrillic};
/// let cyr = |s: &str| to_cyrillic(&Ruthenian::parse(s).unwrap()).as_str().to_string();
///
/// assert_eq!(cyr("pod'jezd"), "подъезд");
/// assert_eq!(cyr("podjezd"), "подезд");   // the pair stays distinct
/// assert_eq!(cyr("s'zadi"), "сзади");
/// ```
pub fn to_cyrillic(s: &Ruthenian) -> Cyrillic {
    // Converts the WORD, so the class mark is dropped by intent rather than by
    // accident. The reader would discard a word-final separator anyway — there is
    // no next letter for it to separate — so this is a statement of purpose, not
    // a behaviour change, and the guard says so rather than claiming a witness it
    // does not have.
    //
    // Two lemmas differing only in the mark therefore share a Cyrillic form. That
    // is not a round-trip failure: the contract quantifies over Cyrillic strings
    // and `to_latin` never emits a mark. A caller needing the distinction asks
    // `Ruthenian::is_marked` before converting.
    Cyrillic(reader::to_string(&reader::tokenize(s.word(), None)))
}

/// Otrjezok vhodogo, kotoryj [`to_latin_mixed`] jest ostavil bjez
/// izmjenjenijego.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SkippedSpan {
    /// Smjeszczenije naczalogo otrjezokogo v bajtah.
    pub start: usize,
    /// Smjeszczenije konjecogo otrjezokogo v bajtah; sam konjec nje vhodit v otrjezok.
    pub end: usize,
    /// Priczina, po kotoroj otrjezok nje jest pjerjevjedjen.
    pub kind: Unmapped,
}

/// Snishoditjeljnyj putj: pjerjevodit najdlinnjejszije rjady znakov zadanogo
/// alfavitogo, ostavljajet ostaljnoje toczno po bajtam i soobszczajet, czto on
/// jest propustil.
///
/// Tip vozvrata jest prostoj `String`, a nje [`Ruthenian`], i to jest naroczno:
/// smjeszanyj vyhod sodjerzzajet tjekst, o kotorom tot pakjet niczego nje
/// utvjerzzdajet, potomu on nje vhodit v dogovor o obratimosti. Kogda ta
/// garantija jest nudzzna, sljedujet vyzyvatj [`to_latin`].
///
/// ```
/// use ruthenian_orthography::to_latin_mixed;
/// let (out, skipped) = to_latin_mixed("cat дом");
/// assert_eq!(out, "cat dom");
/// assert_eq!(skipped.len(), 1);      // the Latin run is reported, not converted
/// assert_eq!((skipped[0].start, skipped[0].end), (0, 3));
/// ```
pub fn to_latin_mixed(s: &str) -> (String, Vec<SkippedSpan>) {
    let mut out = String::with_capacity(s.len() * 2);
    let mut skipped: Vec<SkippedSpan> = Vec::new();
    let mut buf = String::new();
    let flush = |buf: &mut String, out: &mut String| {
        if !buf.is_empty() {
            out.push_str(&writer::write(buf));
            buf.clear();
        }
    };

    for (offset, c) in s.char_indices() {
        if find_cyrillic(c).is_some() || c == STRESS {
            buf.push(c);
            continue;
        }
        flush(&mut buf, &mut out);
        if is_neutral(c) {
            out.push(c);
            continue;
        }
        let kind = classify_foreign(c);
        out.push(c);
        match skipped.last_mut() {
            Some(last) if last.end == offset && last.kind == kind => {
                last.end = offset + c.len_utf8();
            }
            _ => skipped.push(SkippedSpan {
                start: offset,
                end: offset + c.len_utf8(),
                kind,
            }),
        }
    }
    flush(&mut buf, &mut out);
    (out, skipped)
}

/// Zadanyj sostav alfavitogo, kotoryj mozzno spraszivatj.
pub struct Alphabet;

impl Alphabet {
    /// Vhodit li tot znak v zadanyj alfavit, na odinoj ili na drugoj storoni?
    pub fn contains(c: char) -> bool {
        c == STRESS
            || c == SEP
            || is_neutral(c)
            || find_cyrillic(c).is_some()
            || ruthenian_char_allowed(c)
    }

    /// Napisanija iz njeskoljkih znakov, najdlinnjejszeje pjervym, — tot
    /// porjadok opredjeljajet zzadnoje cztjenije.
    pub fn digraphs() -> &'static [(&'static str, char)] {
        alphabet::DIGRAPHS
    }

    /// Vsjakaja kirilliczeskaja bukva alfavitogo, strocznaja.
    pub fn letters() -> impl Iterator<Item = char> {
        alphabet::LETTERS.iter().map(|l| l.lower)
    }
}
