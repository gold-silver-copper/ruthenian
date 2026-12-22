//! Sravniteljnaja grammatika. Konsjervativnostj v sostavi, praviljnostj v
//! vyrazzeniji: vozvraszczajem rozliczija, a nje vsje iskljuczenija.
//! Porjadok jazykov jest rodoslovnyj. Praindojevropjejskije formy jesut
//! vosstanovljeny; mjezzduslavjanskij jazyk jest obrazjec vybora, a nje
//! istocznik slovov. Rusinskogo korpusogo njet: jego paradigmy vyczisljajem.
//!
//! # Sposob izmjerjenijego
//!
//! `tools/measure.py` i `tools/endings.py` czitajut cjelyj korpus
//! `raw-wiktextract-data.jsonl`. Nje vzorec i nje poisk po stroki:
//! porjadok kluczej `JSON` nje jest postojannyj. Vzorec pokazyvajet, czto
//! pravilo czasto djerzzit, no nje czto ono djerzzit vsjegda. Indjeksy
//! `Zaliznyak` (`ru-noun+`, `ru-conj`, `4c+p`) opisujut russkij jazyk i
//! na granici izvljeczenijego konczajut sja.
//!
//! Ot form odnoj lemmy otbraszyvajem znaki udarjenijego. Obszczaja
//! naczaljnaja czastj vsjeh form jest osnova; ostatok jest okonczanije.
//! Pri czerjedovaniji osnovy posljednij soglasnyj popadajet v okonczanije
//! (`ки`, a nje `и`). Dolja okonczanijego sczitajet sja sredi lemm s dannoj
//! jaczejkoj, sovpadjenije padjezzov toljko sredi lemm s obojima formoma.
//!
//! # Tri granicy (§13.1–3)
//!
//! Otlozznyj padjezz samostojatjeljen toljko v jedinstvjennom czisli.
//! V dvojstvjennom czisli sanskrit i starocjerkovnoslavjanskij jazyk pri
//! raznom czisli padjezzov davajetje odni i tje zze tri gruppy. V
//! mnozzestvjennom czisli zvatjeljnyj obyczno sovpadajet s imjenitjeljnym.
//! To tendencijy, a nje tri zakona bjez iskljuczenijev. Rusinskij jazyk
//! djelajet jih pravilami; otdjeljnyje okonczanija vsjudu byli by novostjju.
//!
//! Slavjanskij roditjeljnyj `-a` osnov na `o` jest staryj otlozznyj
//! `*-ōd`. Roditjeljnyj `*-osyo` zziv v `togo`, `dobrogo`. Vozvraszczajem
//! `-a` jego robotu i rozprostranjajem `-ogo` na suszczestvitjeljnyje:
//! `iz doma`, no `domogo`. Mjenjajet sja rozprediljenije, a nje matjerial.
//! Ukrainskij datjeljnyj `-ovi` iz osnov na `u` pokazyvajet takoj pjerjenos.
//! Mjestnyj `*-oi` davajet jatj i czerjez jego `-i`, zvatjeljnyj `*-e`
//! davajet `-je`: `druzi`, no `druzze`. Mjagkaja osnova sljedujet
//! starocjerkovnoslavjanskomu `земли`, `кони`, `поли`, a nje russkomu
//! `земле`, `коне`, `поле`. Piszem `zjemljy` i `zjemlji` rozliczno, hotja
//! slyszym odno: kak pri ogluszeniji na konci, piszem morfologiju.
//!
//! # Cjena vybora (§13.4–7)
//!
//! Njeprjedskazujema nje protivopostavljenostj polnoj i kratkoj formy, a
//! spisok prilagatjeljnyh s kratkoj formoj. Daj obje kazzdomu i spisok
//! isczeznjet. Tak zze `dva doma` jest soglasovanije, a nje upravljenije
//! roditjeljnym padjezzom. No novaja kategorija objazatjeljna: malo form
//! nje znaczit malo rjeszenijev dlja govorjaszczego.
//!
//! Mjezzduslavjanskij jazyk sojedinjajet aorist i imperfekt radi ponjatnosti.
//! Nasza priczina drugaja. Golaja osnova `dvinu` vo vtorom i trjetjem lici
//! aoristogo uzze jest pjervoje lico nastojaszczejego vrjemjenjogo. Bjez
//! aoristogo imperfekt terjajet paru, no trjebujet drugoj osnovy proszedszego
//! vrjemjenjogo (`dvinjah` pri `dvinul`, `govorjah` pri `govoril`). Poetomu
//! ostajet sja svjazka s priczastijem na `-l`; dlja pluskvamperfektogo
//! vstavljajem `byl`. Russkij jazyk opuskajet svjazku, my jeje hranim.
//!
//! `n-` po prjedlozi nje jest nasljedije: `vъn jego` jest stalo `vъ njego`
//! po novoj granici slovov (`sъn`, `kъn` tozze). Tu obrazjec lezzit vnje
//! slavjanskoj vjetvi. Obrazjec jest svjedjetjeljstvo czerty, a nje cjelogo
//! soczetanijego; provjerka ssylki nje zamjenjajet istoriczeskogo dokazatjeljstvogo.
//!
//! Istoczniki: `Fortson 2010`, `Beekes 2011`, `Whitney 1889`, `Lunt 2001`,
//! `Comrie & Corbett 1993`, `Vaillant 1950–77`, `Zaliznyak 1967, 1977/2010`,
//! `Shvedova 1980`, `Timberlake 2004`, `Jakobson 1948`, `Townsend 1975`,
//! `van Steenbergen & Merunka, Interslavic`.

use crate::{Case, Gender, Number, Person};
use Case::*;
use Gender::*;
use Number::*;
use Person::*;

/// Jazyki sravnjenijego. Poljskij jazyk nje vhodit v izmjerjenija.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Language {
    /// Praindojevropjejskij.
    Pie,
    /// Sanskrit.
    Sanskrit,
    /// Starocjerkovnoslavjanskij.
    Ocs,
    /// Russkij.
    Russian,
    /// Ukrainskij.
    Ukrainian,
    /// Bjelorusskij.
    Belarusian,
    /// Poljskij.
    Polish,
    /// Mjezzduslavjanskij.
    Interslavic,
    /// Rusinskij.
    Ruthenian,
}
use Language::*;

/// Stroki korpusogo, russkije zapisi, zapisi `uk/be/cu/sa` vmjestje i rekonstrukcijy `ine-pro`.
pub const CORPUS: [usize; 4] = [10_667_129, 441_629, 124_791, 1_894];

/// Pogrjesznosti vyborki: priznak, vyborka, cjelyj russkij korpus. Doli v tysjacznyh.
/// Iz propuszczennyh kodov devjatj nje poddavalisj rozboru.
pub const SCAN: &[(&str, usize, usize)] = &[
    ("class codes", 117, 226),
    ("codes missed", 109, 0),
    ("unparsed missed codes", 9, 0),
    ("key-order grep", 183, 226),
    ("classes 1-6 per mille", 876, 907),
    ("class 1 labials without epenthesis", 670, 1977),
    ("class 1 labials with epenthesis", 0, 0),
    ("ov -> u", 146, 675),
    ("accent a+b per mille", 930, 947),
];

/// Sostav (§12). Dlja praindojevropjejskogo jazykogo sczitajem tjematiczeskije
/// i atjematiczeskije osnovy; dlja sanskritogo sklonjenija i dlja bjelorusskogo
/// jazykogo klassy glagolov priblizitjeljny. Klass nje jest sprjazzenije.
#[derive(Clone, Copy, Debug)]
pub struct Inventory {
    /// Jazyk.
    pub language: Language,
    /// Polnyje padjezzi.
    pub cases: usize,
    /// Czisla.
    pub numbers: usize,
    /// Rody.
    pub genders: usize,
    /// Sklonjenija.
    pub declensions: usize,
    /// Klassy glagolov.
    pub classes: usize,
    /// Udarjenije.
    pub accent: &'static str,
}

/// Ot istoriczeskogo koncogo osnovy k rodu. V russkom jazyci klass
/// zadavajet posljednjaja bukva; v bjelorusskom jazyci ostajut sja
/// njesklonjajemyje slova. V sanskriti ton jest vjediczeskij.
#[rustfmt::skip]
pub const INVENTORIES: &[Inventory] = &[
    Inventory { language: Pie, cases: 8, numbers: 3, genders: 3, declensions: 2, classes: 2, accent: "tonovoje podvizznoje" },
    Inventory { language: Sanskrit, cases: 8, numbers: 3, genders: 3, declensions: 8, classes: 10, accent: "tonovoje" },
    Inventory { language: Ocs, cases: 7, numbers: 3, genders: 3, declensions: 8, classes: 5, accent: "podvizznoje" },
    Inventory { language: Russian, cases: 6, numbers: 2, genders: 3, declensions: 8, classes: 16, accent: "podvizznoje" },
    Inventory { language: Ukrainian, cases: 7, numbers: 2, genders: 3, declensions: 4, classes: 13, accent: "podvizznoje" },
    Inventory { language: Belarusian, cases: 6, numbers: 2, genders: 3, declensions: 3, classes: 2, accent: "podvizznoje s akanijem" },
    Inventory { language: Interslavic, cases: 6, numbers: 2, genders: 3, declensions: 3, classes: 2, accent: "nje zadano" },
    Inventory { language: Ruthenian, cases: 8, numbers: 3, genders: 3, declensions: 3, classes: 6, accent: "postojannoje njepisanoje" },
];

/// Svjedjetjeljstvo. Nulj izmjerjeny jest nje to zze, czto otsutstvije dannyh.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Evidence {
    /// Czislo form ili procent po zagolovku tablicy.
    Count(u32),
    /// Zasvjedjetjeljstvovano bjez czislogo.
    Present,
    /// Njet dannyh dlja jaczejki.
    Missing,
}
use Evidence::{Count as C, Missing as M, Present as P};

/// Porjadok stolbjecov trjeh tablic izmjerjenijev nizze.
pub const SOURCES: [Language; 6] = [Pie, Sanskrit, Ocs, Russian, Ukrainian, Belarusian];

/// Formy po padjezzam (§1.1). Russkij i bjelorusskij zvatjeljnyj jesut ostatki.
#[rustfmt::skip]
pub const CASES: &[(Case, [Evidence; 6])] = &[
    (Nominative, [C(3906),C(23138),C(6004),P,C(35961),C(7941)]),
    (Accusative, [C(3757),C(21174),C(6142),P,C(25838),C(5505)]),
    (Genitive, [C(1851),C(19075),C(6417),P,C(51542),C(11233)]),
    (Dative, [C(2638),C(17638),C(6135),P,C(31654),C(5501)]),
    (Instrumental, [C(2343),C(21269),C(6165),P,C(25185),C(6519)]),
    (Locative, [C(2745),C(18512),C(6187),P,C(31034),C(5512)]),
    (Vocative, [C(3698),C(23227),C(6186),C(40),C(25180),C(21)]),
    (Ablative, [C(2614),C(18656),M,M,M,M]),
];

/// Formy po czislam (§1.4). Dvojstvjennoje czislo v sanskriti tak zze
/// czasto, kak jedinstvjennoje; v starocjerkovnoslavjanskom jazyci okolo trjeti.
#[rustfmt::skip]
pub const NUMBERS: &[(Number, [Evidence; 6])] = &[
    (Singular,[C(14968),C(144285),C(97919),P,P,C(29799)]),
    (Dual,[C(9052),C(143771),C(77714),M,M,M]),
    (Plural,[C(15403),C(153641),C(92189),P,P,C(38248)]),
];

/// Suszczestvitjeljnyje po rodam (§1.5). V prajazyci dolja srjednjogo rodogo boljsze.
pub const GENDERS: &[(Gender, [u32; 6])] = &[
    (Masculine, [113, 3356, 153, 105388, 11204, 1365]),
    (Feminine, [104, 1556, 114, 73791, 11142, 1365]),
    (Neuter, [115, 1962, 87, 27363, 3031, 367]),
];

/// Pary padjezzov v porjadoci stolbjecov.
pub const PAIRS: [(Case, Case); 6] = [
    (Ablative, Dative),
    (Ablative, Genitive),
    (Dative, Instrumental),
    (Genitive, Locative),
    (Nominative, Accusative),
    (Nominative, Vocative),
];

/// Procent sovpadjenijev po param (§1.2). Rusinskij rjad sczitajem na
/// czetyrjeh obrazcah [`PARADIGMS`], a nje na pridumannom korpusi.
#[rustfmt::skip]
pub const SYNCRETISM: &[(Language, Number, [Evidence; 6])] = &[
    (Pie, Singular, [C(0), C(68), C(0), C(0), C(29), C(45)]),
    (Pie, Dual, [M, M, M, M, C(100), C(100)]),
    (Pie, Plural, [C(100), C(0), C(0), C(0), C(19), C(100)]),
    (Sanskrit, Singular, [C(0), C(35), C(0), C(0), C(27), C(5)]),
    (Sanskrit, Dual, [C(100), C(0), C(100), C(100), C(99), C(99)]),
    (Sanskrit, Plural, [C(100), C(0), C(0), C(0), C(40), C(99)]),
    (Ocs, Singular, [M, M, C(0), C(14), C(74), C(21)]),
    (Ocs, Dual, [M, M, C(99), C(99), C(100), C(99)]),
    (Ocs, Plural, [M, M, C(0), C(0), C(54), C(90)]),
    (Russian, Singular, [M, M, C(0), C(23), C(49), C(0)]),
    (Russian, Plural, [M, M, C(0), M, C(72), M]),
    (Ukrainian, Singular, [M, M, C(0), C(25), C(50), C(14)]),
    (Ukrainian, Plural, [M, M, C(0), C(1), C(74), C(99)]),
    (Belarusian, Singular, [M, M, C(0), C(18), C(49), M]),
    (Belarusian, Plural, [M, M, C(0), C(1), C(72), M]),
    (Ruthenian, Singular, [C(25), C(50), C(0), C(25), C(75), C(25)]),
    (Ruthenian, Dual, [C(100), C(0), C(100), C(100), C(100), C(100)]),
    (Ruthenian, Plural, [C(100), C(0), C(0), C(0), C(100), C(100)]),
];

/// Russkije lemmy (§12.1). Czasticznyj, vtoroj mjestnyj i sczetnaja forma
/// vmjestje davajut summu bjez ostatkov zvatjeljnogo padjezzogo. To summa
/// po priznakam, nje objazatjeljno czislo rozlicznyh slovov.
pub const RUSSIAN_LEMMAS: &[(&str, usize)] = &[
    ("partitive", 206),
    ("second locative", 199),
    ("count form", 31),
    ("three marginal forms", 436),
    ("vocative relics", 40),
    ("accent c-f", 1393),
    ("primed", 72),
    ("mobile total", 1465),
    ("heteroclitics (approx.)", 15),
    ("indeclinable", 1193),
    ("plural only", 460),
    ("singular only", 1543),
    ("defective total", 2003),
    ("adjectives", 9999),
    ("soft adjectives", 155),
    ("short adjectives", 4571),
    ("imperfective", 5517),
    ("perfective", 4902),
    ("reflexive", 3182),
];

/// Drugije velicziny: priznak, jedinica, veliczina. Rjady iz polnogo
/// russkogo korpusogo kromi oznaczennyh inacze.
pub const MEASURES: &[(&str, &str, usize)] = &[
    ("Zaliznyak dictionary (approx.)", "entries", 110000),
    ("stress", "patterns", 6),
    ("primed stress", "patterns", 4),
    ("soft adjectives", "per mille", 16),
    ("classes 7-16", "per mille", 93),
    ("reflexive per cell (approx.)", "percent", 20),
    ("OCS dual (approx.)", "percent", 30),
    ("PIE indicative", "forms", 7325),
    ("PIE optative", "forms", 3854),
    ("PIE subjunctive", "forms", 3686),
    ("marginal cases", "types", 4),
    ("gerunds", "types", 2),
    ("surface conjugations", "types", 2),
    ("Ukrainian surface conjugations", "types", 2),
    ("Belarusian surface conjugations", "types", 2),
    ("Interslavic surface conjugations", "types", 2),
    ("PIE moods beyond imperative", "types", 3),
    ("Sanskrit moods beyond imperative", "types", 3),
];

/// Jaczejka dannyh ob okonczanijah. Procent lemm ili toljko svjedjetjeljstvo.
pub type Ending = (&'static str, Evidence);

/// Padjezz suszczestvitjeljnogo, vkljuczaja pobocznyje russkije.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Slot {
    /// Obszczij padjezz.
    Common(Case),
    /// Vtoroj mjestnyj.
    SecondLocative,
    /// Czasticznyj.
    Partitive,
}
use Slot::*;

/// Glavnyje okonczanija (§1.3): jazyk, rod, padjezz, czislo, varianty.
/// Praindojevropjejskij i sanskritskij rjady tjematiczeskije. Znak `=`
/// znaczit sovpadjenije s imjenitjeljnym, `∅` jest pustoje okonczanije.
#[rustfmt::skip]
pub const NOUN_ENDINGS: &[(Language, Gender, Slot, Number, &[Ending])] = &[
    (Ocs, Masculine, Common(Nominative), Singular, &[("ъ", C(35))]),
    (Ocs, Masculine, Common(Nominative), Dual, &[("a", C(36))]),
    (Ocs, Masculine, Common(Nominative), Plural, &[("i", C(46))]),
    (Ocs, Masculine, Common(Vocative), Singular, &[("e", C(34)), ("če", C(35))]),
    (Ocs, Masculine, Common(Vocative), Dual, &[("a", P)]),
    (Ocs, Masculine, Common(Vocative), Plural, &[("i", C(45))]),
    (Ocs, Masculine, Common(Accusative), Singular, &[("ъ", C(35))]),
    (Ocs, Masculine, Common(Accusative), Dual, &[("a", P)]),
    (Ocs, Masculine, Common(Accusative), Plural, &[("y", C(37))]),
    (Ocs, Masculine, Common(Genitive), Singular, &[("a", C(37))]),
    (Ocs, Masculine, Common(Genitive), Dual, &[("u", C(38))]),
    (Ocs, Masculine, Common(Genitive), Plural, &[("ъ", C(36))]),
    (Ocs, Masculine, Common(Dative), Singular, &[("u", C(37))]),
    (Ocs, Masculine, Common(Dative), Dual, &[("oma", C(33))]),
    (Ocs, Masculine, Common(Dative), Plural, &[("omъ", C(33))]),
    (Ocs, Masculine, Common(Instrumental), Singular, &[("omь", C(33))]),
    (Ocs, Masculine, Common(Instrumental), Dual, &[("oma", C(33))]),
    (Ocs, Masculine, Common(Instrumental), Plural, &[("y", C(35))]),
    (Ocs, Masculine, Common(Locative), Singular, &[("ě", C(34))]),
    (Ocs, Masculine, Common(Locative), Dual, &[("u", C(38))]),
    (Ocs, Masculine, Common(Locative), Plural, &[("ěxъ", C(33))]),
    (Ocs, Feminine, Common(Nominative), Singular, &[("a", C(50))]),
    (Ocs, Feminine, Common(Nominative), Dual, &[("i", C(51)), ("ě", C(42))]),
    (Ocs, Feminine, Common(Vocative), Singular, &[("o", C(42)), ("i", C(30))]),
    (Ocs, Feminine, Common(Accusative), Singular, &[("ǫ", C(52))]),
    (Ocs, Feminine, Common(Accusative), Dual, &[("i", P), ("ě", P)]),
    (Ocs, Feminine, Common(Genitive), Singular, &[("y", C(42)), ("i", C(29))]),
    (Ocs, Feminine, Common(Genitive), Dual, &[("u", C(53))]),
    (Ocs, Feminine, Common(Dative), Singular, &[("i", C(50)), ("ě", C(42))]),
    (Ocs, Feminine, Common(Dative), Dual, &[("ama", C(52))]),
    (Ocs, Feminine, Common(Instrumental), Singular, &[("ojǫ", C(42))]),
    (Ocs, Feminine, Common(Instrumental), Dual, &[("ama", P)]),
    (Ocs, Feminine, Common(Locative), Singular, &[("i", C(51)), ("ě", C(42))]),
    (Ocs, Feminine, Common(Locative), Dual, &[("u", P)]),
    (Russian, Masculine, Common(Nominative), Singular, &[("∅", C(74))]),
    (Russian, Masculine, Common(Nominative), Plural, &[("y", C(52)), ("i", C(31))]),
    (Russian, Feminine, Common(Nominative), Singular, &[("a", C(37))]),
    (Russian, Feminine, Common(Nominative), Plural, &[("i", C(38)), ("y", C(28))]),
    (Russian, Neuter, Common(Nominative), Singular, &[("e", C(66)), ("o", C(20))]),
    (Russian, Neuter, Common(Nominative), Plural, &[("ja", C(63)), ("a", C(20))]),
    (Russian, Masculine, Common(Accusative), Singular, &[("∅", C(50)), ("a", C(24))]),
    (Russian, Masculine, Common(Accusative), Plural, &[("y", C(36)), ("ov", C(23))]),
    (Russian, Feminine, Common(Accusative), Singular, &[("u", C(37))]),
    (Russian, Feminine, Common(Accusative), Plural, &[("i", C(35))]),
    (Russian, Neuter, Common(Accusative), Singular, &[("=", P)]),
    (Russian, Neuter, Common(Accusative), Plural, &[("=", P)]),
    (Russian, Masculine, Common(Genitive), Singular, &[("a", C(74)), ("ja", C(8))]),
    (Russian, Masculine, Common(Genitive), Plural, &[("ov", C(71))]),
    (Russian, Feminine, Common(Genitive), Singular, &[("i", C(40)), ("y", C(28))]),
    (Russian, Feminine, Common(Genitive), Plural, &[("∅", C(36))]),
    (Russian, Neuter, Common(Genitive), Singular, &[("ja", C(63)), ("a", C(23))]),
    (Russian, Neuter, Common(Genitive), Plural, &[("i", C(62)), ("∅", C(21))]),
    (Russian, Masculine, Common(Dative), Singular, &[("u", C(74))]),
    (Russian, Masculine, Common(Dative), Plural, &[("am", C(77))]),
    (Russian, Feminine, Common(Dative), Singular, &[("e", C(39)), ("i", C(29))]),
    (Russian, Feminine, Common(Dative), Plural, &[("am", C(36))]),
    (Russian, Neuter, Common(Dative), Singular, &[("ju", C(63))]),
    (Russian, Neuter, Common(Dative), Plural, &[("jam", C(63))]),
    (Russian, Masculine, Common(Instrumental), Singular, &[("om", C(72)), ("em", C(10))]),
    (Russian, Masculine, Common(Instrumental), Plural, &[("ami", C(77))]),
    (Russian, Feminine, Common(Instrumental), Singular, &[("oj", C(30)), ("ej", C(24))]),
    (Russian, Feminine, Common(Instrumental), Plural, &[("ami", C(36))]),
    (Russian, Neuter, Common(Instrumental), Singular, &[("em", C(66))]),
    (Russian, Neuter, Common(Instrumental), Plural, &[("jami", C(63))]),
    (Russian, Masculine, Common(Locative), Singular, &[("e", C(83))]),
    (Russian, Masculine, Common(Locative), Plural, &[("ah", C(77))]),
    (Russian, Feminine, Common(Locative), Singular, &[("e", C(39)), ("i", C(29))]),
    (Russian, Feminine, Common(Locative), Plural, &[("ah", C(36))]),
    (Russian, Neuter, Common(Locative), Singular, &[("i", C(62))]),
    (Russian, Neuter, Common(Locative), Plural, &[("jah", C(63))]),
    (Russian, Masculine, SecondLocative, Singular, &[("u", C(81))]),
    (Russian, Feminine, SecondLocative, Singular, &[("i", C(100))]),
    (Russian, Masculine, Partitive, Singular, &[("u", C(77))]),
    (Russian, Masculine, Common(Vocative), Singular, &[("če", C(27)), ("e", C(17))]),
    (Russian, Feminine, Common(Vocative), Singular, &[("∅", C(44)), ("o", C(33))]),
    (Ukrainian, Masculine, Common(Nominative), Singular, &[("∅", C(70))]),
    (Ukrainian, Masculine, Common(Nominative), Plural, &[("y", C(66)), ("i", C(12))]),
    (Ukrainian, Feminine, Common(Nominative), Singular, &[("a", C(28)), ("ja", C(24))]),
    (Ukrainian, Masculine, Common(Vocative), Singular, &[("e", C(51)), ("u", C(18))]),
    (Ukrainian, Masculine, Common(Vocative), Plural, &[("=", C(99))]),
    (Ukrainian, Feminine, Common(Vocative), Singular, &[("o", C(25)), ("je", C(16))]),
    (Ukrainian, Masculine, Common(Accusative), Singular, &[("∅", C(49)), ("a", C(20))]),
    (Ukrainian, Masculine, Common(Accusative), Plural, &[("y", C(46)), ("iv", C(23))]),
    (Ukrainian, Feminine, Common(Accusative), Singular, &[("u", C(28)), ("ju", C(24))]),
    (Ukrainian, Masculine, Common(Genitive), Singular, &[("a", C(41)), ("u", C(27))]),
    (Ukrainian, Masculine, Common(Genitive), Plural, &[("iv", C(76))]),
    (Ukrainian, Feminine, Common(Genitive), Singular, &[("i", C(29)), ("y", C(25))]),
    (Ukrainian, Masculine, Common(Dative), Singular, &[("ovi", C(65))]),
    (Ukrainian, Masculine, Common(Dative), Plural, &[("am", C(70))]),
    (Ukrainian, Feminine, Common(Dative), Singular, &[("i", C(55))]),
    (Ukrainian, Masculine, Common(Instrumental), Singular, &[("om", C(65))]),
    (Ukrainian, Masculine, Common(Instrumental), Plural, &[("amy", C(70))]),
    (Ukrainian, Feminine, Common(Instrumental), Singular, &[("oju", C(26))]),
    (Ukrainian, Masculine, Common(Locative), Singular, &[("i", C(27)), ("u", C(22)), ("ovi", C(19))]),
    (Ukrainian, Masculine, Common(Locative), Plural, &[("ah", C(70))]),
    (Ukrainian, Feminine, Common(Locative), Singular, &[("i", C(55))]),
    (Sanskrit, Masculine, Common(Nominative), Singular, &[("aḥ", P)]),
    (Sanskrit, Masculine, Common(Nominative), Dual, &[("au", P)]),
    (Sanskrit, Masculine, Common(Nominative), Plural, &[("āḥ", P)]),
    (Sanskrit, Masculine, Common(Vocative), Singular, &[("a", P)]),
    (Sanskrit, Masculine, Common(Vocative), Dual, &[("au", P)]),
    (Sanskrit, Masculine, Common(Vocative), Plural, &[("āḥ", P)]),
    (Sanskrit, Masculine, Common(Accusative), Singular, &[("am", P)]),
    (Sanskrit, Masculine, Common(Accusative), Dual, &[("au", P)]),
    (Sanskrit, Masculine, Common(Accusative), Plural, &[("ān", P)]),
    (Sanskrit, Masculine, Common(Genitive), Singular, &[("asya", P)]),
    (Sanskrit, Masculine, Common(Genitive), Dual, &[("ayoḥ", P)]),
    (Sanskrit, Masculine, Common(Genitive), Plural, &[("ānām", P)]),
    (Sanskrit, Masculine, Common(Ablative), Singular, &[("āt", P)]),
    (Sanskrit, Masculine, Common(Ablative), Dual, &[("ābhyām", P)]),
    (Sanskrit, Masculine, Common(Ablative), Plural, &[("ebhyaḥ", P)]),
    (Sanskrit, Masculine, Common(Dative), Singular, &[("āya", P)]),
    (Sanskrit, Masculine, Common(Dative), Dual, &[("ābhyām", P)]),
    (Sanskrit, Masculine, Common(Dative), Plural, &[("ebhyaḥ", P)]),
    (Sanskrit, Masculine, Common(Instrumental), Singular, &[("ena", P)]),
    (Sanskrit, Masculine, Common(Instrumental), Dual, &[("ābhyām", P)]),
    (Sanskrit, Masculine, Common(Instrumental), Plural, &[("aiḥ", P)]),
    (Sanskrit, Masculine, Common(Locative), Singular, &[("e", P)]),
    (Sanskrit, Masculine, Common(Locative), Dual, &[("ayoḥ", P)]),
    (Sanskrit, Masculine, Common(Locative), Plural, &[("eṣu", P)]),
    (Pie, Masculine, Common(Nominative), Singular, &[("os", P)]),
    (Pie, Masculine, Common(Vocative), Singular, &[("e", C(29))]),
    (Pie, Masculine, Common(Accusative), Singular, &[("om", P)]),
    (Pie, Masculine, Common(Genitive), Singular, &[("osyo", P)]),
    (Pie, Masculine, Common(Ablative), Singular, &[("ōd", P)]),
    (Pie, Masculine, Common(Dative), Singular, &[("ōi", P)]),
    (Pie, Masculine, Common(Instrumental), Singular, &[("oh₁", P)]),
    (Pie, Masculine, Common(Locative), Singular, &[("oi", P)]),
    (Pie, Masculine, Common(Nominative), Dual, &[("oh₁", C(32))]),
    (Pie, Masculine, Common(Vocative), Dual, &[("oh₁", C(32))]),
    (Pie, Masculine, Common(Accusative), Dual, &[("oh₁", C(32))]),
    (Pie, Masculine, Common(Nominative), Plural, &[("ōs", P)]),
    (Pie, Masculine, Common(Accusative), Plural, &[("ons", P)]),
    (Pie, Masculine, Common(Genitive), Plural, &[("ōm", P)]),
    (Pie, Masculine, Common(Ablative), Plural, &[("obʰos", P)]),
    (Pie, Masculine, Common(Dative), Plural, &[("obʰos", P)]),
    (Pie, Masculine, Common(Instrumental), Plural, &[("ōis", P)]),
    (Pie, Masculine, Common(Locative), Plural, &[("oisu", P)]),
    (Ocs, Neuter, Common(Vocative), Singular, &[("o", C(45))]),
    (Sanskrit, Neuter, Common(Vocative), Singular, &[("∅", C(84))]),
];

/// Dvojstvjennoje czislo vsjeh rodov (§1.4) po trjem gruppam:
/// imjenitjeljnyj, roditjeljnyj, datjeljnyj s sovpadajuszczimi padjezzami.
#[rustfmt::skip]
pub const DUAL_ENDINGS: &[(Language, Case, &[Ending])] = &[
    (Pie,Nominative,&[("oh₁",C(32))]),
    (Sanskrit,Nominative,&[("au",C(40)),("e",C(32))]),
    (Sanskrit,Genitive,&[("yoḥ",C(84))]),
    (Sanskrit,Dative,&[("bhyām",C(73))]),
    (Ocs,Genitive,&[("u",C(46))]),
    (Ocs,Dative,&[("oma",C(25)),("ama",C(17))]),
];

/// Vrjemja glagologo dlja tablicy licznyh okonczanijev.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tense {
    /// Nastojaszczeje.
    Present,
    /// Proszedszeje.
    Past,
    /// Aorist.
    Aorist,
    /// Imperfekt.
    Imperfect,
    /// Buduszczeje.
    Future,
}

/// Licznyje okonczanija (§5.2). V aoristi dany formy svjazki.
#[rustfmt::skip]
pub const PERSONAL_ENDINGS: &[(Language, Tense, Person, Number, &[Ending])] = &[
    (Pie, Tense::Present, First, Singular, &[("oh₂", C(61))]),
    (Pie, Tense::Present, First, Dual, &[("owos", C(62))]),
    (Pie, Tense::Present, First, Plural, &[("omos", C(62))]),
    (Pie, Tense::Present, Second, Singular, &[("esi", C(62))]),
    (Pie, Tense::Present, Second, Dual, &[("etes", C(65))]),
    (Pie, Tense::Present, Second, Plural, &[("ete", C(62))]),
    (Pie, Tense::Present, Third, Singular, &[("eti", C(61))]),
    (Pie, Tense::Present, Third, Dual, &[("etes", C(65))]),
    (Pie, Tense::Present, Third, Plural, &[("onti", C(62))]),
    (Ocs, Tense::Present, First, Singular, &[("ǫ", C(44)), ("jǫ", C(13))]),
    (Ocs, Tense::Present, First, Dual, &[("evě", C(40))]),
    (Ocs, Tense::Present, First, Plural, &[("emъ", C(40))]),
    (Ocs, Tense::Present, Second, Singular, &[("eši", C(40)), ("iši", C(22))]),
    (Ocs, Tense::Present, Second, Dual, &[("eta", C(40))]),
    (Ocs, Tense::Present, Second, Plural, &[("ete", C(40))]),
    (Ocs, Tense::Present, Third, Singular, &[("etъ", C(40)), ("itъ", C(22))]),
    (Ocs, Tense::Present, Third, Dual, &[("ete", C(40))]),
    (Ocs, Tense::Present, Third, Plural, &[("ǫtъ", C(40)), ("ętъ", C(22))]),
    (Russian, Tense::Present, First, Singular, &[("ju", C(65)), ("u", C(4))]),
    (Russian, Tense::Present, First, Plural, &[("em", C(64)), ("im", C(7))]),
    (Russian, Tense::Present, Second, Singular, &[("esh", C(64)), ("ish", C(7))]),
    (Russian, Tense::Present, Second, Plural, &[("ete", C(64)), ("ite", C(7))]),
    (Russian, Tense::Present, Third, Singular, &[("et", C(64)), ("it", C(7))]),
    (Russian, Tense::Present, Third, Plural, &[("jut", C(61)), ("jat", C(5))]),
    (Pie, Tense::Past, First, Singular, &[("om", P)]),
    (Pie, Tense::Past, Second, Singular, &[("es", P)]),
    (Ocs, Tense::Aorist, First, Singular, &[("běxъ", P)]),
    (Ocs, Tense::Aorist, Second, Singular, &[("bě", P)]),
    (Ocs, Tense::Aorist, Third, Singular, &[("bě", P)]),
    (Ocs, Tense::Aorist, First, Dual, &[("běxově", P)]),
    (Ocs, Tense::Aorist, Second, Dual, &[("běsta", P)]),
    (Ocs, Tense::Aorist, Third, Dual, &[("běste", P)]),
    (Ocs, Tense::Aorist, First, Plural, &[("běxomъ", P)]),
    (Ocs, Tense::Aorist, Second, Plural, &[("běste", P)]),
    (Ocs, Tense::Aorist, Third, Plural, &[("běšę", P)]),
    (Ocs, Tense::Imperfect, First, Singular, &[("ěaxъ", P)]),
    (Ocs, Tense::Imperfect, Second, Singular, &[("ěaše", P)]),
    (Ocs, Tense::Imperfect, Third, Singular, &[("ěaše", P)]),
    (Ocs, Tense::Imperfect, First, Plural, &[("ěaxomъ", P)]),
    (Ocs, Tense::Imperfect, Third, Plural, &[("ěaxǫ", P)]),
    (Sanskrit, Tense::Future, First, Singular, &[("āmi", P)]),
    (Sanskrit, Tense::Future, Second, Singular, &[("si", P)]),
    (Sanskrit, Tense::Future, Third, Singular, &[("ti", P)]),
    (Sanskrit, Tense::Future, First, Dual, &[("āvaḥ", P)]),
    (Sanskrit, Tense::Future, Second, Dual, &[("thaḥ", P)]),
    (Sanskrit, Tense::Future, Third, Dual, &[("taḥ", P)]),
    (Sanskrit, Tense::Future, First, Plural, &[("āmaḥ", P)]),
    (Sanskrit, Tense::Future, Second, Plural, &[("tha", P)]),
    (Sanskrit, Tense::Future, Third, Plural, &[("nti", P)]),
];

/// Stjepjenj sohranjenijego kategorijy.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    /// Polnaja.
    Full,
    /// Njet.
    Absent,
    /// Opisatjeljnaja.
    Analytic,
    /// Njeobjazatjeljnaja.
    Optional,
    /// Voznikajet.
    Emerging,
    /// Ostatki ili ograniczennoje upotrjebljenije.
    Limited,
}
use Status::*;

/// Porjadok stolbjecov tablicy kategorij. Mjezzduslavjanskij jazyk hranit
/// zvatjeljnuju formu, no nje sczitajet jeje padjezzom.
pub const COLUMNS: [Language; 7] = [
    Pie,
    Sanskrit,
    Ocs,
    Russian,
    Ukrainian,
    Belarusian,
    Interslavic,
];

/// Kategorijy (§2–6). Vid v slavjanskih jazykah zamjenjajet czastj
/// protivopostavljenijev vrjemjenjogo i naklonjenijego. Srjednij zalog
/// ustupajet mjesto vozvratnoj formi. Ukrainskij jazyk prjedpoczitajet
/// otnositjeljnoje prjedlozzenije priczastiju nastojaszczejego vrjemjenjogo.
#[rustfmt::skip]
pub const CATEGORIES: &[(&str, [Status; 7])] = &[
    ("agreement", [Full, Full, Full, Full, Full, Full, Full]),
    ("nominal adjective declension", [Full, Full, Full, Full, Limited, Limited, Absent]),
    ("long/short adjectives", [Absent, Absent, Full, Full, Limited, Limited, Absent]),
    ("synthetic comparative", [Full, Full, Full, Full, Full, Full, Full]),
    ("superlative", [Absent, Full, Full, Analytic, Full, Full, Full]),
    ("three persons", [Full, Full, Full, Full, Full, Full, Full]),
    ("dual personal", [Full, Full, Full, Absent, Absent, Absent, Absent]),
    ("free clitics", [Full, Full, Full, Absent, Absent, Absent, Full]),
    ("post-prepositional n-", [Absent, Absent, Full, Full, Full, Full, Full]),
    ("reflexive", [Full, Full, Full, Full, Full, Full, Full]),
    ("animacy", [Absent, Absent, Full, Full, Full, Full, Full]),
    ("present", [Full, Full, Full, Full, Full, Full, Full]),
    ("aorist", [Full, Full, Full, Absent, Absent, Absent, Optional]),
    ("imperfect", [Full, Full, Full, Absent, Absent, Absent, Optional]),
    ("perfect", [Full, Full, Analytic, Absent, Absent, Absent, Full]),
    ("past (l-participle)", [Absent, Absent, Full, Full, Full, Full, Full]),
    ("future", [Full, Full, Analytic, Full, Full, Full, Full]),
    ("conditional", [Absent, Full, Full, Full, Full, Full, Full]),
    ("imperative", [Full, Full, Full, Full, Full, Full, Full]),
    ("subjunctive", [Full, Full, Absent, Absent, Absent, Absent, Absent]),
    ("optative", [Full, Full, Absent, Absent, Absent, Absent, Absent]),
    ("injunctive", [Full, Full, Absent, Absent, Absent, Absent, Absent]),
    ("middle voice", [Full, Full, Absent, Absent, Absent, Absent, Absent]),
    ("passive", [Full, Full, Full, Full, Full, Full, Full]),
    ("aspect", [Absent, Absent, Emerging, Full, Full, Full, Full]),
    ("supine", [Absent, Absent, Full, Absent, Absent, Absent, Optional]),
    ("present active", [Full, Full, Full, Full, Limited, Limited, Full]),
    ("past active", [Full, Full, Full, Full, Full, Full, Full]),
    ("present passive", [Full, Full, Full, Full, Limited, Limited, Full]),
    ("past passive", [Full, Full, Full, Full, Full, Full, Full]),
    ("gerund / absolutive", [Absent, Full, Full, Full, Full, Full, Full]),
    ("declines", [Full, Full, Full, Full, Full, Full, Full]),
];

/// Upravljenije po czislitjeljnom (§4). Pjervoje czislo gruppy, posljednjeje
/// czislo gruppy, pravilo. Vjerhnjaja granica bjez koncogo jest `u64::MAX`.
/// Russkoje iskljuczenije imit silu prjezzdje obszczego pravila.
#[rustfmt::skip]
pub const NUMERALS: &[(Language, u64, u64, &str)] = &[
    (Pie,1,4,"agreement"),(Pie,5,u64::MAX,"nominal"),
    (Sanskrit,1,4,"agreement"),(Sanskrit,5,u64::MAX,"declined, no agreement"),
    (Ocs,1,1,"agreement"),(Ocs,2,2,"dual"),(Ocs,3,4,"agreement"),(Ocs,5,u64::MAX,"feminine i-stem + genitive"),
    (Russian,11,14,"genitive plural"),(Russian,1,1,"agreement"),(Russian,2,4,"genitive singular"),(Russian,5,u64::MAX,"genitive plural"),
    (Ukrainian,1,1,"agreement"),(Ukrainian,2,4,"nominative plural"),(Ukrainian,5,u64::MAX,"genitive plural"),
    (Belarusian,1,1,"agreement"),(Belarusian,2,4,"nominative plural"),(Belarusian,5,u64::MAX,"genitive plural"),
    (Interslavic,1,1,"agreement"),(Interslavic,2,4,"nominative plural"),(Interslavic,5,u64::MAX,"genitive plural"),
];

/// Istoriczeskije osnovy (§1.6–7, §5.3). Rod v slavjanskih jazykah
/// postjepjenno zamjenjajet klass osnovy. Czerjedovanije `e/o/∅` i bjeglyj
/// glasnyj pokazyvajut, kak mjenjajet sja osnova pri slovoizminjeniji.
pub const STEMS: &[(Language, &str, &[&str])] = &[
    (Pie, "noun", &["o", "consonant", "i", "u", "r", "n"]),
    (
        Sanskrit,
        "noun",
        &["a", "ā", "i", "ī", "u", "ū", "ṛ", "consonant"],
    ),
    (
        Ocs,
        "noun",
        &["o", "jo", "a", "ja", "i", "u", "consonant", "ū"],
    ),
    (
        Russian,
        "graphic stem families",
        &["plain consonant", "ь", "velar", "sibilant", "ц", "vowel/й"],
    ),
    (
        Pie,
        "present",
        &["root", "ye/o", "nasal infix", "reduplicated"],
    ),
    (
        Sanskrit,
        "derived",
        &["causative", "desiderative", "intensive"],
    ),
];

/// Drugije obrazcy (§2, §3, §6–11). Narjeczije iz prilagatjeljnogo
/// prodolzzajet vinitjeljnyj srjednjogo rodogo. Prjedlogi iz narjecznyh
/// czastic stali upravljatj padjezzami; upravljenije jest slovarnoje.
/// Sojuzy, czasticy i mjezzdomjetija nje sklonjajut sja.
pub const EXAMPLES: &[(Language, &str, &[&str])] = &[
    (
        Russian,
        "long masculine nom/gen/dat/ins/loc",
        &["yj", "ogo", "omu", "ym", "om"],
    ),
    (
        Russian,
        "soft masculine",
        &["ij", "jego", "jemu", "im", "jem"],
    ),
    (Russian, "feminine nom/oblique/acc", &["aja", "oj", "uju"]),
    (Russian, "neuter nom/acc", &["oje"]),
    (
        Russian,
        "plural nom/gen-loc/dat/ins",
        &["yje", "yh", "ym", "ymi"],
    ),
    (Ocs, "indefinite/definite", &["dobrъ", "dobrъjь"]),
    (Ocs, "clitics", &["mę", "tę", "sę"]),
    (Sanskrit, "clitics", &["mā", "tvā", "naḥ"]),
    (Russian, "present active", &["uszczij", "jaszczij"]),
    (Russian, "past active", &["vszij"]),
    (Russian, "present passive", &["jemyj", "imyj"]),
    (Russian, "past passive", &["nnyj", "jonnyj", "tyj"]),
    (Russian, "gerunds", &["ja", "v"]),
    (Russian, "reflexive", &["sja", "sj"]),
    (Russian, "adverbs", &["o", "e"]),
    (Russian, "particles", &["že", "li", "by", "-to"]),
    (Sanskrit, "particles", &["ca", "vā", "hi"]),
];

/// Sudjba czerty v rusinskom jazyci.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    /// Vosstanovljena.
    Restored,
    /// Sohranjena.
    Kept,
    /// Ustranjena.
    Removed,
    /// Nje prinjata.
    NotAdopted,
    /// Obrazjec rozprostranjen na cjelyj klass.
    Regularized,
}
use Action::*;

/// Rjeszenije i jego osnovanije. Pri ustranjeniji ili otkazi ukazan jazyk,
/// v kotorom suszczestvujet otvjergnutaja czerta. Pri uporjadoczeniji
/// ukazan obrazjec, a nje utvjerzzdenije, czto on uzze obszczij zakon tam.
#[derive(Clone, Copy, Debug)]
pub struct Decision {
    /// Mjesto v grammatici.
    pub section: &'static str,
    /// Czerta ili obrazjec.
    pub feature: &'static str,
    /// Czto djelajet rusinskij jazyk.
    pub action: Action,
    /// Kdje najdjen obrazjec.
    pub precedent: &'static [Language],
    /// Czto prihodit sja uczitj ili terjatj.
    pub cost: &'static str,
}

/// Vybory (§13). To, czto v odnom jazyci jest toljko u czasti slovov,
/// v rusinskom mozzet bytj objazatjeljno dlja vsjeh.
#[rustfmt::skip]
pub const DECISIONS: &[Decision] = &[
    Decision { section: "§2.1", feature: "postojannoje udarjenije", action: Regularized, precedent: &[Russian], cost: "mjesto slovarnoje" },
    Decision { section: "§2.1", feature: "njepisanoje udarjenije", action: Kept, precedent: &[Interslavic], cost: "pisjmo nje ukazyvajet mjesto" },
    Decision { section: "§2.4", feature: "vtoraja palatalizacija", action: Kept, precedent: &[Ukrainian, Ocs], cost: "czerjedovanije osnovy" },
    Decision { section: "§2.5", feature: "pisjmo po morfologiji", action: Kept, precedent: &[Russian], cost: "napisano nje kak slyszno" },
    Decision { section: "§2.6", feature: "jatj: je v korjenjah, -i v okonczanijah", action: Kept, precedent: &[Russian, Ukrainian], cost: "raznyj refljeks v korjenji i v okonczaniji" },
    Decision { section: "§3.1", feature: "otlozznyj padjezz", action: Restored, precedent: &[Pie, Sanskrit], cost: "objazatjeljnaja jaczejka" },
    Decision { section: "§3.1", feature: "otlozznyj ravjen datjeljnomu v dvojstvjennom czisli", action: Regularized, precedent: &[Sanskrit], cost: "njet osoboj formy" },
    Decision { section: "§3.1", feature: "otlozznyj ravjen datjeljnomu v mnozzestvjennom czisli", action: Regularized, precedent: &[Pie, Sanskrit], cost: "njet osoboj formy" },
    Decision { section: "§3.1", feature: "zvatjeljnyj padjezz", action: Restored, precedent: &[Ocs, Ukrainian], cost: "objazatjeljnaja jaczejka" },
    Decision { section: "§3.1", feature: "zvatjeljnyj ravjen imjenitjeljnomu vnje jedinstvjennogo czislogo", action: Regularized, precedent: &[Ocs, Sanskrit], cost: "sovpadjenije form" },
    Decision { section: "§3.1", feature: "dvojstvjennoje czislo", action: Restored, precedent: &[Pie, Sanskrit, Ocs], cost: "tri formy na imja" },
    Decision { section: "§3.1", feature: "tri gruppy dvojstvjennogo czislogo", action: Regularized, precedent: &[Ocs, Sanskrit], cost: "sovpadjenije padjezzov" },
    Decision { section: "§3.2", feature: "tri sklonjenija", action: Regularized, precedent: &[Belarusian, Interslavic], cost: "pravila pisjmogo" },
    Decision { section: "§3.2", feature: "mjestnyj mjagkih osnov na -i", action: Kept, precedent: &[Ocs], cost: "rozliczije -jy i -ji toljko na pisjmi" },
    Decision { section: "§3.3", feature: "roditjeljnyj na -ogo po mjestoimjeniju", action: Regularized, precedent: &[Ocs, Russian, Ukrainian], cost: "pjerjenos na imjena" },
    Decision { section: "§3.3", feature: "otlozznyj na -a iz *-ōd", action: Restored, precedent: &[Pie], cost: "sovpadjenije s dvojstvjennym czislom" },
    Decision { section: "§3.3", feature: "zvatjeljnyj na -je", action: Kept, precedent: &[Ocs, Ukrainian], cost: "czerjedovanije osnovy" },
    Decision { section: "§3.4", feature: "zvatjeljnyj srjednjogo rodogo ravjen imjenitjeljnomu", action: Kept, precedent: &[Ocs, Sanskrit], cost: "sovpadjenije form" },
    Decision { section: "§3.5", feature: "zvatjeljnyj na -o", action: Kept, precedent: &[Ocs, Ukrainian], cost: "osobaja forma" },
    Decision { section: "§3.7", feature: "oduszevljennostj", action: Kept, precedent: &[Russian, Ukrainian, Belarusian, Interslavic], cost: "slovarnaja pomjetka" },
    Decision { section: "§3.8", feature: "roditjeljnyj mnozzestvjennogo czislogo na -ov", action: Regularized, precedent: &[Russian], cost: "posli mjagkogo soglasnogo -ev" },
    Decision { section: "§3.9", feature: "bjeglyj glasnyj", action: Removed, precedent: &[Russian], cost: "novyje soczetanija soglasnyh" },
    Decision { section: "§3.9", feature: "raznosklonjajemyje slova", action: Removed, precedent: &[Russian], cost: "terjajut sja staryje osnovy" },
    Decision { section: "§3.9", feature: "pobocznyje padjezzi", action: Removed, precedent: &[Russian], cost: "czastj raboty pjerjehodit k otlozznomu" },
    Decision { section: "§3.9", feature: "probjely v czislah", action: Removed, precedent: &[Russian], cost: "formy bjez obycznogo znaczenijego" },
    Decision { section: "§4", feature: "oprjedjeljonnostj polnoj i kratkoj formoj", action: Restored, precedent: &[Ocs], cost: "obje paradigmy objazatjeljny" },
    Decision { section: "§4", feature: "obje formy kazzdomu prilagatjeljnomu", action: Regularized, precedent: &[Ocs], cost: "dva nabora okonczanijev" },
    Decision { section: "§4", feature: "mjagkije prilagatjeljnyje", action: Removed, precedent: &[Russian], cost: "utrata rozliczijego osnov" },
    Decision { section: "§5.1", feature: "dvojstvjennyje mjestoimjenija", action: Restored, precedent: &[Ocs, Sanskrit, Pie], cost: "osobyje slova" },
    Decision { section: "§5.1", feature: "forma bjez n- po prjedlozi", action: Restored, precedent: &[Pie, Sanskrit], cost: "njet slavjanskogo obrazcogo" },
    Decision { section: "§5.1", feature: "n- po prjedlozi", action: NotAdopted, precedent: &[Ocs, Russian, Ukrainian, Belarusian, Interslavic], cost: "rozryv s slavjanskoj normoj" },
    Decision { section: "§5.1a", feature: "svobodnyje mjestoimjennyje klitiki", action: Restored, precedent: &[Ocs, Sanskrit, Interslavic], cost: "vtoroj rjad form" },
    Decision { section: "§5.2", feature: "vozvratnaja klitika", action: Kept, precedent: &[Ocs, Interslavic], cost: "otdjeljnoje slovo" },
    Decision { section: "§6", feature: "soglasovanije s dva", action: Restored, precedent: &[Ocs], cost: "dvojstvjennoje czislo objazatjeljno" },
    Decision { section: "§6", feature: "tri i czetyrje s imjenitjeljnym mnozzestvjennogo czislogo", action: Kept, precedent: &[Ukrainian, Belarusian], cost: "otliczije ot russka upravljenija" },
    Decision { section: "§6", feature: "pjatj s roditjeljnym mnozzestvjennogo czislogo", action: Kept, precedent: &[Russian, Ukrainian], cost: "upravljenije vmjesto soglasovanijego" },
    Decision { section: "§7.1", feature: "aorist", action: Removed, precedent: &[Ocs], cost: "njet prostogo proszedszego vrjemjenjogo" },
    Decision { section: "§7.1", feature: "imperfekt", action: Removed, precedent: &[Ocs], cost: "njet protivopostavljenijego dvuh prostyh form" },
    Decision { section: "§7.1", feature: "opisatjeljnoje buduszczeje", action: Kept, precedent: &[Ocs, Russian], cost: "vspomogatjeljnyj glagol" },
    Decision { section: "§7.1", feature: "opisatjeljnyj perfekt", action: Kept, precedent: &[Ocs], cost: "svjazka objazatjeljna" },
    Decision { section: "§7.1", feature: "srjednij zalog", action: NotAdopted, precedent: &[Pie, Sanskrit], cost: "jego rabotu djelajet vozvratnaja forma" },
    Decision { section: "§7.2", feature: "vid", action: Kept, precedent: &[Russian, Ukrainian, Belarusian, Interslavic], cost: "para hranit sja v slovari" },
    Decision { section: "§7.2", feature: "dvuvidovyje glagoly i suppljetivnyje pary", action: Removed, precedent: &[Russian], cost: "otdjeljnyje statji" },
    Decision { section: "§7.3", feature: "dve osnovy", action: Kept, precedent: &[Russian], cost: "vtoraja osnova po klassu" },
    Decision { section: "§7.3", feature: "klassy ot pjervogo do szestogo", action: Regularized, precedent: &[Russian], cost: "ostaljnyje osnovy mjenjajut sja" },
    Decision { section: "§7.4", feature: "dvojstvjennoje czislo glagologo", action: Restored, precedent: &[Ocs, Sanskrit], cost: "tri licznyje jaczejki" },
    Decision { section: "§7.7", feature: "pluskvamperfekt", action: Kept, precedent: &[Ocs], cost: "pribavljajet sja byl" },
    Decision { section: "§7.9", feature: "polnaja svjazka", action: Restored, precedent: &[Ocs], cost: "otdjeljnaja paradigma" },
    Decision { section: "§7.11", feature: "jotacija", action: Kept, precedent: &[Russian], cost: "czerjedovanije soglasnyh" },
    Decision { section: "§7.12", feature: "priczastija i djejepriczastija", action: Kept, precedent: &[Russian, Ocs], cost: "njeskoljko osnov" },
    Decision { section: "§7.12", feature: "udvojenoje n", action: Removed, precedent: &[Russian], cost: "utrata rozliczijego na pisjmi" },
    Decision { section: "§10.1a", feature: "vtoroje mjesto klitikov", action: Restored, precedent: &[Pie, Ocs], cost: "ograniczenije porjadokogo slovov" },
    Decision { section: "§12.3", feature: "sklonjenije zaimstvovanij", action: Regularized, precedent: &[Russian], cost: "novyje formy vmjesto njeizmjennyh slovov" },
    Decision { section: "§13", feature: "supin", action: NotAdopted, precedent: &[Ocs], cost: "cjelj vyrazzajet sja inacze" },
    Decision { section: "§13", feature: "dolgota glasnyh", action: NotAdopted, precedent: &[Sanskrit], cost: "utrata rozliczijego" },
];

/// Paradigmy (§11, §13.3). Slovo, rozlicznyje formy v kazzdom czisli,
/// summa po czislam i czislo rozlicznyh napisanijev vo vsjej paradigmi.
/// `doma` jest odna stroka, no ona stojit v dvu czislu.
pub const PARADIGMS: &[(&str, [usize; 3], usize, usize)] = &[
    ("dom", [7, 3, 5], 15, 12),
    ("okno", [6, 3, 5], 14, 10),
    ("zzena", [6, 3, 5], 14, 11),
    ("noczj'", [3, 3, 5], 11, 9),
];

/// Tvjordaja osnova `dom-` (§13.3). Okonczanija v porjadoci [`Number::ALL`].
/// Oduszevljennostj mjenjajet vinitjeljnyj padjezz, no nje dvojstvjennoje czislo.
pub const DOM: &[(Case, [&str; 3])] = &[
    (Nominative, ["", "a", "y"]),
    (Vocative, ["je", "a", "y"]),
    (Accusative, ["", "a", "y"]),
    (Genitive, ["ogo", "u", "ov"]),
    (Ablative, ["a", "oma", "om"]),
    (Dative, ["u", "oma", "om"]),
    (Instrumental, ["om", "oma", "ami"]),
    (Locative, ["i", "u", "ah"]),
];

/// Soglasovanije i upravljenije (§13.6). To vybor jaczejki v imjenitjeljnom
/// soczetaniji, nje obszczaja funkcija dlja vsjeh padjezzov.
pub const COUNTED: &[(u64, Case, Number, &str)] = &[
    (2, Nominative, Dual, "dva doma"),
    (3, Nominative, Plural, "tri domy"),
    (5, Genitive, Plural, "pjatj domov"),
];

/// Okonczanija pjervogo sprjazzenijego (§13.5) po licam, vnutri po czislam.
/// Prjezznije `-jem` jest zamjenjeno na `-jemy` po §7.4.
pub const NON_PAST: [[&str; 3]; 3] = [
    ["u", "jevje", "jemy"],
    ["jesz", "jeta", "jetje"],
    ["jet", "jetje", "ut"],
];

/// Odno prostoje vrjemja i tri opisatjeljnyh: buduszczeje, perfekt i
/// pluskvamperfekt. Dva posljednjih jesut proszedszije.
pub const TENSES: [(&str, &str); 4] = [
    ("njeproszedszeje", "czitaju"),
    ("buduszczeje", "budu czitatj"),
    ("perfekt", "jesm czital"),
    ("pluskvamperfekt", "jesm byl czital"),
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lemma::{Declension, Nominal};
    use crate::{Noun, noun, verb, verb_paradigm};
    use std::collections::HashSet;

    #[test]
    fn nothing_is_invented() {
        assert!(!DECISIONS.is_empty());
        for d in DECISIONS {
            assert!(
                d.section.starts_with('§') && !d.feature.is_empty() && !d.cost.is_empty(),
                "{d:?}"
            );
            assert!(!d.precedent.is_empty(), "{d:?}");
            for &language in d.precedent {
                assert!(COLUMNS.contains(&language) || language == Polish, "{d:?}");
            }
            if d.action == Regularized {
                assert!(
                    d.precedent.iter().any(|l| !matches!(l, Pie | Ruthenian)),
                    "{d:?}"
                );
            }
        }
    }

    #[test]
    fn precedents_agree_with_comparative_rows() {
        for (feature, category, expected) in [
            ("dvojstvjennyje mjestoimjenija", "dual personal", Full),
            ("svobodnyje mjestoimjennyje klitiki", "free clitics", Full),
            (
                "forma bjez n- po prjedlozi",
                "post-prepositional n-",
                Absent,
            ),
            ("n- po prjedlozi", "post-prepositional n-", Full),
            ("oduszevljennostj", "animacy", Full),
            ("vid", "aspect", Full),
            ("opisatjeljnyj perfekt", "perfect", Analytic),
            ("aorist", "aorist", Full),
            ("imperfekt", "imperfect", Full),
            ("srjednij zalog", "middle voice", Full),
            ("supin", "supine", Full),
        ] {
            let decision = DECISIONS.iter().find(|d| d.feature == feature).unwrap();
            let (_, statuses) = CATEGORIES
                .iter()
                .find(|(name, _)| *name == category)
                .unwrap();
            for language in decision.precedent {
                let col = COLUMNS.iter().position(|l| l == language).unwrap();
                assert_eq!(statuses[col], expected, "{feature}: {language:?}");
            }
        }
    }

    #[test]
    fn marginal_and_defective_counts_reconcile() {
        let n = |label| {
            RUSSIAN_LEMMAS
                .iter()
                .find(|(name, _)| *name == label)
                .unwrap()
                .1
        };
        assert_eq!(
            n("partitive") + n("second locative") + n("count form"),
            n("three marginal forms")
        );
        assert_eq!(n("accent c-f") + n("primed"), n("mobile total"));
        assert_eq!(n("plural only") + n("singular only"), n("defective total"));
    }

    #[test]
    fn inventory_is_the_engines() {
        let row = INVENTORIES
            .iter()
            .find(|r| r.language == Ruthenian)
            .unwrap();
        assert_eq!(row.cases, Case::ALL.len());
        assert_eq!(row.numbers, Number::ALL.len());
        assert_eq!(row.genders, Gender::ALL.len());
        assert_eq!(row.classes, crate::verb::Class::ALL.len());
        let observed: HashSet<_> = PARADIGMS
            .iter()
            .map(
                |&(lemma, ..)| match Nominal::read(lemma).unwrap().declension {
                    Declension::I => 1,
                    Declension::II => 2,
                    Declension::III => 3,
                },
            )
            .collect();
        assert_eq!(row.declensions, observed.len());
    }

    #[test]
    fn count_written_forms_both_ways() {
        for &(lemma, by_number, sum, distinct) in PARADIGMS {
            let cells = Noun::new(lemma).paradigm();
            assert_eq!(cells.len(), 24);
            let counts = Number::ALL.map(|number| {
                cells
                    .iter()
                    .filter(|(_, n, _)| *n == number)
                    .map(|(_, _, s)| s)
                    .collect::<HashSet<_>>()
                    .len()
            });
            assert_eq!(by_number, counts, "{lemma}");
            assert_eq!(sum, counts.iter().sum::<usize>());
            assert_eq!(
                distinct,
                cells
                    .iter()
                    .map(|(_, _, s)| s)
                    .collect::<HashSet<_>>()
                    .len(),
                "{lemma}"
            );
        }
    }

    #[test]
    fn syncretism_is_measured_within_a_number() {
        for n in Number::ALL {
            let actual = PAIRS.map(|(a, b)| {
                let equal = PARADIGMS
                    .iter()
                    .filter(|(lemma, ..)| noun(lemma, a, n) == noun(lemma, b, n))
                    .count();
                C((100 * equal / PARADIGMS.len()) as u32)
            });
            assert!(
                SYNCRETISM.contains(&(Ruthenian, n, actual)),
                "{n:?} {actual:?}"
            );
        }
        for &(language, number, rates) in SYNCRETISM {
            let [abl_dat, _, dat_ins, gen_loc, nom_acc, nom_voc] = rates;
            if matches!(language, Pie | Sanskrit | Ruthenian) && number == Plural {
                assert_eq!(abl_dat, C(100));
            }
            if matches!(language, Sanskrit | Ocs | Ruthenian) && number == Dual {
                for rate in [dat_ins, gen_loc, nom_acc, nom_voc] {
                    assert!(matches!(rate, C(99..=100)));
                }
            }
            if number == Plural && nom_voc != M {
                assert!(matches!(nom_voc, C(90..=100)));
            }
        }
    }

    #[test]
    fn restored_endings_and_numeral_examples() {
        assert_eq!(DOM.len(), Case::ALL.len());
        for (&(case, endings), expected) in DOM.iter().zip(Case::ALL) {
            assert_eq!(case, expected);
            for (number, ending) in Number::ALL.into_iter().zip(endings) {
                assert_eq!(noun("dom", case, number), format!("dom{ending}"));
            }
        }
        for (number, form) in Number::ALL.into_iter().zip(["doma", "doma", "domov"]) {
            assert_eq!(noun("Dom", Accusative, number), form);
        }
        for &(value, case, number, example) in COUNTED {
            let numeral = crate::numeral(value, Nominative, Masculine, crate::Animacy::Inanimate);
            assert_eq!(format!("{numeral} {}", noun("dom", case, number)), example);
        }
        assert_eq!(noun("drug", Locative, Singular), "druzi");
        assert_eq!(noun("drug", Vocative, Singular), "druzze");
        assert_eq!(noun("zjemlja", Genitive, Singular), "zjemljy");
        assert_eq!(noun("zjemlja", Locative, Singular), "zjemlji");
    }

    #[test]
    fn one_synthetic_three_analytic() {
        use crate::{bytj, future_auxiliary, infinitive, l_participle};
        let word = "czitatj";
        let copula = bytj(First, Singular);
        let past = l_participle(word, Masculine, Singular);
        let was = l_participle("bytj", Masculine, Singular);
        let forms = [
            verb(word, First, Singular),
            format!("{} {}", future_auxiliary(First, Singular), infinitive(word)),
            format!("{copula} {past}"),
            format!("{copula} {was} {past}"),
        ];
        assert_eq!(TENSES.map(|(_, form)| form), forms);
    }

    #[test]
    fn personal_endings_and_dual_cost() {
        let forms = verb_paradigm("dvinutj");
        assert_eq!(forms.len(), 9);
        for (person, endings) in Person::ALL.into_iter().zip(NON_PAST) {
            for (number, ending) in Number::ALL.into_iter().zip(endings) {
                assert_eq!(verb("dvinutj", person, number), format!("dvin{ending}"));
            }
        }
        assert_eq!(
            forms
                .iter()
                .map(|(_, _, s)| s)
                .collect::<HashSet<_>>()
                .len(),
            8
        );
        assert_eq!(
            forms
                .iter()
                .filter(|(_, n, _)| *n == Dual)
                .map(|(_, _, s)| s)
                .collect::<HashSet<_>>()
                .len(),
            3
        );
        assert_eq!(
            verb("dvinutj", Third, Dual),
            verb("dvinutj", Second, Plural)
        );
    }
}
