//! Slovarj osnovnyh slovov intjerfjejsogo.
//!
//! Kazzdoje slovo jest objavljeno odin raz vmisti s jego istocznikom:
//! praslavjanskim etimonom (`slovnik_phonology::derive_psl`), knizznym
//! dubljetom §2.6a (`slovnik_phonology::generate_ocs_doublet`),
//! zaimstvovanijem (`slovnik_phonology::loans`), proizvodnym slovom iz
//! drugogo objavljenogo slovogo (`slovnik_ling::derive`) ili priczastijem /
//! porjadkovym czislitjeljnym (`ruthenian_core`).

use ruthenian_core::{
    comparative, ordinal, past_active_participle, past_passive_participle,
    present_active_participle, present_passive_participle, superlative,
};
use slovnik_ling::{Pos, compound, generate_word_family};
use slovnik_phonology::{
    DerivationTrace, adapt_greek, adapt_latin, adapt_modern_ipa, adapt_sanskrit, derive_psl,
    generate_ocs_doublet,
};

/// Czastj riczi objavljenogo slovogo intjerfjejsogo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LemmaPos {
    /// Suszczestvitjeljnoje.
    Noun,
    /// Prilagatjeljnoje (osnova dlja `ruthenian_core::adjective`).
    Adjective,
    /// Glagol (infinitiv dlja `ruthenian_core::verb`).
    Verb,
    /// Njeizminjajemyje slova: prjedlog, sojuz, czastica, nariczije.
    Invariable,
}

/// Znak citatnoj formy §2.1, kotoryj jest prilozen k vyvodu istocznikogo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mark {
    /// Ostavitj citatnuju formu tak, kak jeje dajet istocznik.
    Inherit,
    /// Njeoduszevljennoje suszczestvitjeljnoje (strocznaja pjervaja bukva).
    Inanimate,
    /// Oduszevljennoje suszczestvitjeljnoje (vjelikaja pjervaja bukva §2.1).
    Animate,
    /// Znak citaty `'` na konjeci §2.1 (zzenskij rod III na `-j`, klass 6 glagologo).
    Marked,
}

/// Vid priczastijego dlja vyvodogo iz glagologo (§7.12).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParticipleKind {
    /// Djejstvitjeljnoje nastojaszczego vrjemjy.
    PresentActive,
    /// Djejstvitjeljnoje proszedszego vrjemjy.
    PastActive,
    /// Stradatjeljnoje nastojaszczego vrjemjy.
    PresentPassive,
    /// Stradatjeljnoje proszedszego vrjemjy.
    PastPassive,
}

/// Istocznik vyvodogo citatnoj formy po pravilam jazykogo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source {
    /// Praslavjanskij etimon czerjez `slovnik_phonology::derive_psl`.
    Psl(&'static str),
    /// Knizznyj dubljet §2.6a: `derive_psl` i `generate_ocs_doublet`.
    PslOcs(&'static str),
    /// Latinskoje zaimstvovanije czerjez `slovnik_phonology::adapt_latin`.
    Latin {
        /// Latinskaja citatnaja forma.
        lemma: &'static str,
        /// Njeobjazatjeljnyj roditjeljnyj padjezz dlja kosvjennoj osnovy.
        genitive: Option<&'static str>,
        /// Priznak czasti riczi dlja `adapt_latin`.
        pos: &'static str,
    },
    /// Grjeczeskoje zaimstvovanije czerjez `slovnik_phonology::adapt_greek`.
    Greek {
        /// Grjeczeskaja citatnaja forma.
        lemma: &'static str,
        /// Priznak czasti riczi dlja `adapt_greek`.
        pos: &'static str,
    },
    /// Sanskritskoje zaimstvovanije czerjez `slovnik_phonology::adapt_sanskrit`.
    Sanskrit {
        /// Sanskritskaja citatnaja forma v zapisi `IAST`.
        lemma: &'static str,
        /// Priznak czasti riczi dlja `adapt_sanskrit`.
        pos: &'static str,
    },
    /// Novoje zaimstvovanije po napisaniju czerjez `adapt_modern_ipa("", spelling, pos)`.
    Modern {
        /// Napisanije istocznikogo.
        spelling: &'static str,
        /// Priznak czasti riczi.
        pos: &'static str,
    },
    /// Slovoobrazovanije czerjez `slovnik_ling::generate_word_family`.
    Affix {
        /// Ishodnoje objavlennoje slovo.
        base: LemmaId,
        /// Affiks v zapisi `DerivedWord::rule` (`po-`, `-nije`, `-n-`, `-sk-` i t. d.).
        rule: &'static str,
        /// Czastj riczi proizvodnogo slovogo.
        target_pos: Pos,
    },
    /// Slovoslozzenije czerjez `slovnik_ling::compound`.
    Compound {
        /// Livoje slovo.
        left: LemmaId,
        /// Pravoje slovo.
        right: LemmaId,
    },
    /// Priczastije ot objavljenogo glagologo (§7.12).
    Participle {
        /// Glagol, ot kotorogo sja strojit priczastije.
        verb: LemmaId,
        /// Vid priczastijego.
        kind: ParticipleKind,
    },
    /// Porjadkovoje czislitjeljnoje (§6.5) czerjez `ruthenian_core::ordinal`.
    Ordinal(u64),
    /// Stjepjenj sravnjenijego prilagatjeljnogo (§4.3).
    Degree {
        /// Ishodnoje prilagatjeljnoje.
        base: LemmaId,
        /// Istina dlja prjevoshodnoj stjepjeni, lozz dlja sravnitjeljnoj.
        superlative: bool,
    },
}

/// Opisannoje slovo v tablicji osnovnyh slovov.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LemmaSpec {
    /// Postojannoje imja slovogo.
    pub id: LemmaId,
    /// Czastj riczi.
    pub pos: LemmaPos,
    /// Istocznik vyvodogo.
    pub source: Source,
    /// Znak citatnoj formy §2.1.
    pub mark: Mark,
}

/// Rjezuljtat vyvodogo odinogo slovogo po pravilam.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedLemma {
    /// Specifikacija slovogo.
    pub spec: LemmaSpec,
    /// Czistyj vyvod istocznikogo (do prilozenijego znakov citaty).
    pub base_form: String,
    /// Gotovaja citatnaja forma ili osnova prilagatjeljnogo dlja `ruthenian_core`.
    pub citation: String,
    /// Slid praslavjanskogo vyvodogo, jesli istocznik jest `Psl` ili `PslOcs`.
    pub psl_trace: Option<DerivationTrace>,
}

/// Zakrytyj spisok vsjeh slovov intjerfjejsogo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum LemmaId {
    // --- Prjedlogi, sojuzy, czasticy, nariczjja ---
    /// Prjedlog `v`.
    V,
    /// Prjedlog `na`.
    Na,
    /// Prjedlog `po`.
    Po,
    /// Prjedlog `iz`.
    Iz,
    /// Prjedlog `ot`.
    Ot,
    /// Prjedlog `s`.
    S,
    /// Prjedlog `k`.
    K,
    /// Prjedlog `bjez`.
    Bjez,
    /// Prjedlog `dlja`.
    Dlja,
    /// Prjedlog `o`.
    O,
    /// Prjedlog `pri`.
    Pri,
    /// Prjedlog `do`.
    Do,
    /// Sojuz `i`.
    I,
    /// Sojuz `ili`.
    Ili,
    /// Sojuz `a`.
    A,
    /// Czastica otricanijego `nje`.
    Nje,
    /// Czastica `ni`.
    Ni,
    /// Czastica `da`.
    Da,
    /// Otricanije `nit`.
    Nit,
    /// Czastica `li`.
    Li,
    /// Czastica `by`.
    By,
    /// Nariczije `tu`.
    Tu,
    /// Nariczije `sdi`.
    Sdi,
    /// Czastica `toljko`.
    Toljko,
    /// Nariczije `vmisti`.
    Vmisti,
    /// Nariczije `nizze`.
    Nizze,
    /// Nariczije `tako`.
    Tako,
    /// Mistoimjenije `vjesj`.
    Vjesj,

    // --- Slavjanskije suszczestvitjeljnyje ---
    /// `slovo`.
    Slovo,
    /// `slovnik`.
    Slovnik,
    /// `slovarj`.
    Slovarj,
    /// `golova`.
    Golova,
    /// `glava`.
    Glava,
    /// `strana`.
    Strana,
    /// `statjja`.
    Statjja,
    /// `zakon`.
    Zakon,
    /// `zvuk`.
    Zvuk,
    /// `pismo`.
    Pismo,
    /// `padjezz`.
    Padjezz,
    /// `czislo`.
    Czislo,
    /// `rod`.
    Rod,
    /// `lico`.
    Lico,
    /// `vid`.
    Vid,
    /// `vrjemja`.
    Vrjemja,
    /// `misto`.
    Misto,
    /// `imja`.
    Imja,
    /// `imjenjje`.
    Imjenjje,
    /// `glagol`.
    Glagol,
    /// `prjedlog`.
    Prjedlog,
    /// `juz`.
    Juz,
    /// `czastj'`.
    Czastj,
    /// `riczj'`.
    Riczj,
    /// `osnova`.
    Osnova,
    /// `pravilo`.
    Pravilo,
    /// `oszibka`.
    Oszibka,
    /// `sloj`.
    Sloj,
    /// `svoboda`.
    Svoboda,
    /// `naczalo`.
    Naczalo,
    /// `korjenj`.
    Korjenj,
    /// `kniga`.
    Kniga,
    /// `slog`.
    Slog,
    /// `znak`.
    Znak,
    /// `vis`.
    Vis,
    /// `klitj'`.
    Klitj,
    /// `pjerjehod`.
    Pjerjehod,
    /// `pjerjevod`.
    Pjerjevod,
    /// `svojstvo`.
    Svojstvo,
    /// `polje`.
    Polje,
    /// `istok`.
    Istok,
    /// `obhvat`.
    Obhvat,
    /// `sbor`.
    Sbor,
    /// `gruz`.
    Gruz,
    /// `konjec`.
    Konjec,
    /// `osob`.
    Osob,
    /// `djenj`.
    Djenj,
    /// `jadro`.
    Jadro,
    /// `udar`.
    Udar,
    /// `opora`.
    Opora,
    /// `obraz`.
    Obraz,
    /// `Potomok`.
    Potomok,
    /// `cjerkovj'`.
    Cjerkovj,
    /// `svit`.
    Svit,
    /// `lis`.
    Lis,
    /// `Drug`.
    Drug,
    /// `noczj'`.
    Noczj,
    /// `svjetcza`.
    Svjetcza,
    /// `muzzj`.
    Muzzj,
    /// `zzena`.
    Zzena,
    /// `srjeda`.
    Srjeda,
    /// `poisk`.
    Poisk,
    /// `razbor`.
    Razbor,
    /// `vyvod`.
    Vyvod,
    /// `zapusk`.
    Zapusk,
    /// `porjadok`.
    Porjadok,
    /// `svod`.
    Svod,
    /// `vhod`.
    Vhod,
    /// `pridil`.
    Pridil,
    /// `razdil`.
    Razdil,
    /// `cipj'`.
    Cipj,
    /// `zapas`.
    Zapas,
    /// `priznak`.
    Priznak,
    /// `nariczije`.
    Nariczije,
    /// `jazyk`.
    Jazyk,
    /// `suszczestvo`.
    Suszczestvo,
    /// `jedinstvo`.
    Jedinstvo,
    /// `dvoj`.
    Dvoj,
    /// `mnog`.
    Mnog,
    /// `orudjje`.
    Orudjje,
    /// `polotno`.
    Polotno,
    /// `oblik`.
    Oblik,
    /// `spis`.
    Spis,
    /// `zapros`.
    Zapros,
    /// `otvit`.
    Otvit,
    /// `mira`.
    Mira,
    /// `uslov`.
    Uslov,
    /// `kolik`.
    Kolik,
    /// `vistj'`.
    Vistj,
    /// `rusin`.
    Rusin,
    /// `rusj`.
    Rusj,
    /// `ukrajina`.
    Ukrajina,
    /// `bolgar`.
    Bolgar,
    /// `czeh`.
    Czeh,
    /// `sjerb`.
    Sjerb,
    /// `horvat`.
    Horvat,
    /// `slovin`.
    Slovin,
    /// `glas`.
    Glas,
    /// `pjatj` (osnova dlja slozzenijego).
    Pjatj,
    /// `dva` (osnova dlja slozzenijego).
    Dva,
    /// `mir` (dlja `dvumirnyj`).
    Mir,
    /// `rjad`.
    Rjad,
    /// `mjezzda` (dlja `mjezzdomjetije`).
    Mjezzda,
    /// `mjet`.
    Mjet,

    // --- Slavjanskije glagoly ---
    /// `bytj`.
    Bytj,
    /// `czitatj`.
    Czitatj,
    /// `pisatj'`.
    Pisatj,
    /// `znatj`.
    Znatj,
    /// `vidjetj`.
    Vidjetj,
    /// `svidjetj`.
    Svidjetj,
    /// `iskatj'`.
    Iskatj,
    /// `naidti`.
    Naidti,
    /// `idti`.
    Idti,
    /// `proidti`.
    Proidti,
    /// `otkrytj`.
    Otkrytj,
    /// `vjesti`.
    Vjesti,
    /// `vvjesti`.
    Vvjesti,
    /// `viritj`.
    Viritj,
    /// `strojitj`.
    Strojitj,
    /// `bratj`.
    Bratj,
    /// `minitj`.
    Minitj,
    /// `pravitj`.
    Pravitj,
    /// `naruszitj`.
    Naruszitj,
    /// `dilitj`.
    Dilitj,
    /// `opridilitj`.
    Opridilitj,
    /// `trjebovatj`.
    Trjebovatj,
    /// `stojatj`.
    Stojatj,
    /// `kazatj'`.
    Kazatj,
    /// `mititj`.
    Mititj,
    /// `pustitj`.
    Pustitj,
    /// `datj`.
    Datj,
    /// `davatj`.
    Davatj,
    /// `zvatj`.
    Zvatj,
    /// `vinitj`.
    Vinitj,
    /// `roditj`.
    Roditj,
    /// `tvoritj`.
    Tvoritj,
    /// `lagatj`.
    Lagatj,
    /// `lozzitj`.
    Lozzitj,
    /// `prjedlozzitj`.
    Prjedlozzitj,
    /// `klonitj`.
    Klonitj,
    /// `ravnitj`.
    Ravnitj,
    /// `gruzitj`.
    Gruzitj,
    /// `ljezzatj`.
    Ljezzatj,
    /// `djerzzatj`.
    Djerzzatj,
    /// `sdjerzzatj`.
    Sdjerzzatj,
    /// `znaczitj`.
    Znaczitj,
    /// `szipjetj`.
    Szipjetj,
    /// `dokazatj'`.
    Dokazatj,
    /// `pozzalovatj`.
    Pozzalovatj,
    /// `privyszatj`.
    Privyszatj,
    /// `svjerszitj`.
    Svjerszitj,
    /// `ukazatj'`.
    Ukazatj,
    /// `otricatj`.
    Otricatj,
    /// `sovpadatj`.
    Sovpadatj,
    /// `vkljuczitj`.
    Vkljuczitj,
    /// `vykljuczitj`.
    Vykljuczitj,
    /// `otnositj`.
    Otnositj,
    /// `obratitj`.
    Obratitj,
    /// `vratitj`.
    Vratitj,
    /// `oduszitj`.
    Oduszitj,
    /// `povjelitj`.
    Povjelitj,
    /// `sprjaczj`.
    Sprjaczj,
    /// `vyrazitj`.
    Vyrazitj,
    /// `pojatj`.
    Pojatj,
    /// `imjenitj`.
    Imjenitj,
    /// `smotritj`.
    Smotritj,
    /// `jasnitj`.
    Jasnitj,
    /// `pridskazatj'`.
    Pridskazatj,
    /// `zaimstvovatj` (ot `za-` + `imjetj`? Ispoljzujem `prijatj` ili `zajmatj`).
    Zajmatj,

    // --- Slavjanskije prilagatjeljnyje ---
    /// `dobr`.
    Dobr,
    /// `nov`.
    Nov,
    /// `star`.
    Star,
    /// `blizok`.
    Blizok,
    /// `zziv`.
    Zziv,
    /// `cil`.
    Cil,
    /// `poln`.
    Poln,
    /// `kratok`.
    Kratok,
    /// `prost`.
    Prost,
    /// `czast`.
    Czast,
    /// `bil`.
    Bil,
    /// `nuzzen`.
    Nuzzen,
    /// `dolzzen`.
    Dolzzen,
    /// `toczen`.
    Toczen,
    /// `mgnovjen`.
    Mgnovjen,
    /// `svrimjen`.
    Svrimjen,
    /// `in`.
    In,
    /// `drug` (prilagatjeljnoje `drugoj`).
    DrugAdj,
    /// `tak`.
    Tak,
    /// `sluczajen`.
    Sluczajen,
    /// `vozmozzen`.
    Vozmozzen,
    /// `otlozzen`.
    Otlozzen,
    /// `knizzen`.
    Knizzen,
    /// `davjen`.
    Davjen,
    /// `sobstvjen`.
    Sobstvjen,
    /// `dvojen`.
    Dvojen,
    /// `jedinczen`.
    Jedinczen,
    /// `objeszczj`.
    Objeszczj,
    /// `buduczj`.
    Buduczj,
    /// `proszedsz`.
    Proszedsz,
    /// `gotov`.
    Gotov,
    /// `virjen`.
    Virjen,
    /// `razliczen`.
    Razliczen,
    /// `jasjen`.
    Jasjen,

    // --- Zaimstvovanija (grjeczeskije, latinskije, sanskritskije, novyje) ---
    /// `grammatika`.
    Grammatika,
    /// `tipologija`.
    Tipologija,
    /// `biblija`.
    Biblija,
    /// `kolofon`.
    Kolofon,
    /// `fonologija`.
    Fonologija,
    /// `sintaksis`.
    Sintaksis,
    /// `ortografija`.
    Ortografija,
    /// `entropija`.
    Entropija,
    /// `etimologija`.
    Etimologija,
    /// `kategorija`.
    Kategorija,
    /// `dialektometrija`.
    Dialektometrija,
    /// `sinkretizm`.
    Sinkretizm,
    /// `sinonim`.
    Sinonim,
    /// `grafik`.
    Grafik,
    /// `stih`.
    Stih,
    /// `isoglossa`.
    Isoglossa,
    /// `kriptografija`.
    Kriptografija,
    /// `fonetika`.
    Fonetika,
    /// `lemma`.
    Lemma,
    /// `shema`.
    Shema,
    /// `etimon`.
    Etimon,
    /// `sinod`.
    Sinod,
    /// `apostrof`.
    Apostrof,
    /// `paradigma`.
    Paradigma,
    /// `forma`.
    Forma,
    /// `klitika`.
    Klitika,
    /// `norma`.
    Norma,
    /// `tekst`.
    Tekst,
    /// `kodeks`.
    Kodeks,
    /// `modul`.
    Modul,
    /// `funkcija`.
    Funkcija,
    /// `navigacija`.
    Navigacija,
    /// `adaptacija`.
    Adaptacija,
    /// `kompilacija`.
    Kompilacija,
    /// `operacija`.
    Operacija,
    /// `koleksifikacija`.
    Koleksifikacija,
    /// `klasifikacija`.
    Klasifikacija,
    /// `realisacija`.
    Realisacija,
    /// `kompeticija`.
    Kompeticija,
    /// `konkordacija`.
    Konkordacija,
    /// `struktura`.
    Struktura,
    /// `konstanta`.
    Konstanta,
    /// `tip`.
    Tip,
    /// `afiks`.
    Afiks,
    /// `morfema`.
    Morfema,
    /// `grafema`.
    Grafema,
    /// `artikul`.
    Artikul,
    /// `metrika`.
    Metrika,
    /// `infinitiv`.
    Infinitiv,
    /// `kontekst`.
    Kontekst,
    /// `kompilator`.
    Kompilator,
    /// `fonotaktika`.
    Fonotaktika,
    /// `dialekt`.
    Dialekt,
    /// `korpus`.
    Korpus,
    /// `klas`.
    Klas,
    /// `tabula`.
    Tabula,
    /// `karta`.
    Karta,
    /// `nacija`.
    Nacija,
    /// `automaton`.
    Automaton,
    /// `komentari`.
    Komentari,
    /// `citacija`.
    Citacija,
    /// `autonom`.
    Autonom,
    /// `paralel`.
    Paralel,
    /// `klasik`.
    Klasik,
    /// `latin`.
    Latin,
    /// `grek`.
    Grek,
    /// `anglia`.
    Anglia,
    /// `baltik`.
    Baltik,
    /// `ind`.
    Ind,
    /// `europa`.
    Europa,
    /// `samskrit`.
    Samskrit,
    /// `hasz`.
    Hasz,
    /// `bit`.
    Bit,
    /// `rank`.
    Rank,
    /// `viki`.
    Viki,
    /// `mjenu`.
    Mjenu,
    /// `makro`.
    Makro,
    /// `filtjer`.
    Filtjer,
    /// `oktjet`.
    Oktjet,

    // --- Proizvodnyje slova (`Affix`, `Compound`, `Participle`, `Ordinal`, `Degree`) ---
    /// `sojuz` (`so-` + `juz`).
    Sojuz,
    /// `stranica` (`strana` + `-ica`).
    Stranica,
    /// `glavnyj` (`glava` + `-n-`).
    Glavnyj,
    /// `osobnyj` (`osob` + `-n-`).
    Osobnyj,
    /// `svobodnyj` (`svoboda` + `-n-`).
    Svobodnyj,
    /// `slojnyj` (`sloj` + `-n-`).
    Slojnyj,
    /// `pjatislojnyj` (`pjatj` + `slojnyj`).
    Pjatislojnyj,
    /// `prilozzitj` (`pri-` + `lozzitj`).
    Prilozzitj,
    /// `prilozzenije` (`prilozzitj` + `-nije`).
    Prilozzenije,
    /// `prjedlozzenije` (`prjedlozzitj` + `-nije`).
    Prjedlozzenije,
    /// `sklonitj` (`s-` + `klonitj`).
    Sklonitj,
    /// `sklonjenije` (`sklonitj` + `-nije`).
    Sklonjenije,
    /// `sravnitj` (`s-` + `ravnitj`).
    Sravnitj,
    /// `sravnjenije` (`sravnitj` + `-nije`).
    Sravnjenije,
    /// `znanije` (`znatj` + `-nije`).
    Znanije,
    /// `jazykoznanije` (`jazyk` + `znanije`).
    Jazykoznanije,
    /// `izminitj` (`iz-` + `minitj`).
    Izminitj,
    /// `izminjenije` (`izminitj` + `-nije`).
    Izminjenije,
    /// `slovoizminjenije` (`slovo` + `izminjenije`).
    Slovoizminjenije,
    /// `obrazovatj` (`obraz` + `-ova-`).
    Obrazovatj,
    /// `obrazovanije` (`obrazovatj` + `-nije`).
    Obrazovanije,
    /// `slovoobrazovanije` (`slovo` + `obrazovanije`).
    Slovoobrazovanije,
    /// `izbratj` (`iz-` + `bratj`).
    Izbratj,
    /// `izbrat` (stradatjeljnoje priczastije ot `izbratj`).
    Izbratyj,
    /// `zagruzitj` (`za-` + `gruzitj`).
    Zagruzitj,
    /// `zagruzka` (`zagruzitj` + `-ka` czerjez `gruz`? Ispoljzujem `zagruzjenije`).
    Zagruzjenije,
    /// `zagruzjen` (priczastije ot `zagruzitj`).
    Zagruzjenyj,
    /// `proviritj` (`pro-` + `viritj`).
    Proviritj,
    /// `provirjen` (priczastije ot `proviritj`).
    Provirjenyj,
    /// `provirjenije` (`proviritj` + `-nije`).
    Provirjenije,
    /// `postrojitj` (`po-` + `strojitj`).
    Postrojitj,
    /// `postrojen` (priczastije ot `postrojitj`).
    Postrojenyj,
    /// `razbratj` (`raz-` + `bratj`).
    Razbratj,
    /// `vyvjesti` (`vy-` + `vjesti`).
    Vyvjesti,
    /// `proczitatj` (`pro-` + `czitatj`).
    Proczitatj,
    /// `proczitan` (priczastije ot `proczitatj`).
    Proczitanyj,
    /// `czitanije` (`czitatj` + `-nije`).
    Czitanije,
    /// `napisatj` (`na-` + `pisatj'`).
    Napisatj,
    /// `napisanije` (`napisatj` + `-nije`).
    Napisanije,
    /// `razdilitj` (`raz-` + `dilitj`).
    Razdilitj,
    /// `razdiljenije` (`razdilitj` + `-nije`).
    Razdiljenije,
    /// `opridiljenije` (`opridilitj` + `-nije`).
    Opridiljenije,
    /// `opridilitjelj` (`opridilitj` + `-tjelj`).
    Opridilitjelj,
    /// `naruszenije` (`naruszitj` + `-nije`).
    Naruszenije,
    /// `naruszen` (priczastije ot `naruszitj`).
    Naruszenyj,
    /// `soglas` (`so-` + `glas`).
    Soglas,
    /// `soglasovatj` (`soglas` + `-ova-`).
    Soglasovatj,
    /// `soglasovanije` (`soglasovatj` + `-nije`).
    Soglasovanije,
    /// `soglasovan` (priczastije ot `soglasovatj`).
    Soglasovanyj,
    /// `uprav` (`u-` + `pravitj`).
    Upravitj,
    /// `upravljenije` (`upravitj` + `-nije`).
    Upravljenije,
    /// `podljezzatj` (`pod-` + `ljezzatj`).
    Podljezzatj,
    /// `podljezzajuszcz` (priczastije ot `podljezzatj`).
    Podljezzaszczij,
    /// `szipjaszcz` (priczastije ot `szipjetj`).
    Szipjaszczij,
    /// `naidjen` (priczastije ot `naidti`).
    Naidjenyj,
    /// `pokazatj` (`po-` + `kazatj'`).
    Pokazatj,
    /// `pokazan` (priczastije ot `pokazatj`).
    Pokazanyj,
    /// `otmititj` (`ot-` + `mititj`).
    Otmititj,
    /// `otmitjen` (priczastije ot `otmititj`).
    Otmitjenyj,
    /// `propustitj` (`pro-` + `pustitj`).
    Propustitj,
    /// `propustjen` (priczastije ot `propustitj`).
    Propustjenyj,
    /// `davan` (priczastije ot `davatj`).
    Davanyj,
    /// `dat` (priczastije ot `datj`).
    Datyj,
    /// `svjerszen` (priczastije ot `svjerszitj`).
    Svjerszenyj,
    /// `oduszen` (priczastije ot `oduszitj`).
    Oduszenyj,
    /// `njeoduszenyj` (`nje-` + `oduszenyj`).
    Njeoduszenyj,
    /// `njeproszedszij` (`nje-` + `proszedsz`).
    Njeproszedszij,
    /// `njevozmozzenyj` (`nje-` + `vozmozzen`).
    Njevozmozzenyj,
    /// `njeizvistnyj` (`nje-` + `izvistnyj`).
    Njeizvistnyj,
    /// `vistnyj` (`vistj` + `-n-`).
    Vistnyj,
    /// `njeopridiljenyj` (`nje-` + `opridiljenyj`).
    Njeopridiljenyj,
    /// `opridiljen` (priczastije ot `opridilitj`).
    Opridiljenyj,
    /// `czastica` (`czastj` + `-ica`).
    Czastica,
    /// `klitka` (`klitj` + `-ka`).
    Klitka,
    /// `istocznik` (`istok` + `-nik`, njeoduszevljennoje).
    Istocznik,
    /// `sborka` (`sbor` + `-ka`).
    Sborka,
    /// `svodka` (`svod` + `-ka`).
    Svodka,
    /// `dvojnik` (`dvoj` + `-nik`, njeoduszevljennoje).
    Dvojnik,
    /// `dvojstvo` (`dvoj` + `-stvo`).
    Dvojstvo,
    /// `mnozzstvo` (`mnog` + `-stvo`).
    Mnozzstvo,
    /// `jedinstvjennyj` (`jedinstvo` + `-jenn-`).
    Jedinstvjennyj,
    /// `dvojstvjennyj` (`dvojstvo` + `-jenn-`).
    Dvojstvjennyj,
    /// `mnozzstvjennyj` (`mnozzstvo` + `-jenn-`).
    Mnozzstvjennyj,
    /// `polnostj'` (`poln` + `-ostj`).
    Polnostj,
    /// `tocznostj'` (`toczen` + `-ostj`).
    Tocznostj,
    /// `czastostj'` (`czast` + `-ostj`).
    Czastostj,
    /// `sootvit` (`so-` + `otvit`).
    Sootvit,
    /// `sootvitstvo` (`sootvit` + `-stvo`).
    Sootvitstvo,
    /// `koliczstvo` (`kolik` + `-stvo`).
    Koliczstvo,
    /// `koliczstvnyj` (`koliczstvo` + `-n-`).
    Koliczstvnyj,
    /// `porjadkov` (`porjadok` + `-ov-`).
    Porjadkovyj,
    /// `rodstvo` (`rod` + `-stvo`).
    Rodstvo,
    /// `rodstvjennyj` (`rodstvo` + `-jenn-`).
    Rodstvjennyj,
    /// `svidjetjelj` (`svidjetj` + `-tjelj`).
    Svidjetjelj,
    /// `svidjetjelstvo` (`svidjetj` + `-tjeljstvo`).
    Svidjetjelstvo,
    /// `dokazatjelstvo` (`dokazatj` + `-tjeljstvo`).
    Dokazatjelstvo,
    /// `znaczenije` (`znaczitj` + `-nije`).
    Znaczenije,
    /// `sdjerzzanije` (`sdjerzzatj` + `-nije`).
    Sdjerzzanije,
    /// `sostojanije` (`so-` + `stojanije`).
    Stojanije,
    /// `sostojanije` (`so-` + `stojanije`).
    Sostojanije,
    /// `rasstojanije` (`raz-` + `stojatj` + `-nije`).
    Razstojatj,
    /// `razstojanije`.
    Razstojanije,
    /// `sovpadanije` (`sovpadatj` + `-nije`).
    Sovpadanije,
    /// `otricanije` (`otricatj` + `-nije`).
    Otricanije,
    /// `vyrazzenije` (`vyrazitj` + `-nije`).
    Vyrazzenije,
    /// `pojanije` (`pojatj` + `-nije`).
    Pojanije,
    /// `udarjenije` (`udar` + `-i-` + `-nije`).
    Udaritj,
    /// `udarjenije`.
    Udarjenije,
    /// `udarnyj` (`udar` + `-n-`).
    Udarnyj,
    /// `pridskazanije` (`pridskazatj` + `-nije`).
    Pridskazanije,
    /// `zaimstvovanije` (`zajmatj` + `-nije`).
    Zajmanije,
    /// `mistoimjenjje` (`misto` + `imjenjje`).
    Mistoimjenjje,
    /// `mjezzdomjet` (`mjezzda` + `mjet`).
    Mjezzdomjet,
    /// `czislitj` (`czislo` + `-i-`).
    Czislitj,
    /// `pjerjeczislitj` (`pjerje-` + `czislitj`).
    Pjerjeczislitj,
    /// `pjerjeczisljenije` (`pjerjeczislitj` + `-nije`).
    Pjerjeczisljenije,
    /// `czislitjelj` (`czislitj` + `-tjelj`).
    Czislitjelj,
    /// `czislitjelnyj` (`czislitjelj` + `-n-`).
    Czislitjelnyj,
    /// `prilagatj` (`pri-` + `lagatj`).
    Prilagatj,
    /// `prilagatjelj` (`prilagatj` + `-tjelj`).
    Prilagatjelj,
    /// `prilagatjelnyj` (`prilagatjelj` + `-n-`).
    Prilagatjelnyj,
    /// `suszczestvitj` (`suszczestvo` + `-i-`).
    Suszczestvitj,
    /// `suszczestvitjelj` (`suszczestvitj` + `-tjelj`).
    Suszczestvitjelj,
    /// `suszczestvitjelnyj` (`suszczestvitjelj` + `-n-`).
    Suszczestvitjelnyj,
    /// `imjenitjelj` (`imjenitj` + `-tjelj`).
    Imjenitjelj,
    /// `imjenitjelnyj` (`imjenitjelj` + `-n-`).
    Imjenitjelnyj,
    /// `zvatjelj` (`zvatj` + `-tjelj`).
    Zvatjelj,
    /// `zvatjelnyj` (`zvatjelj` + `-n-`).
    Zvatjelnyj,
    /// `vinitjelj` (`vinitj` + `-tjelj`).
    Vinitjelj,
    /// `vinitjelnyj` (`vinitjelj` + `-n-`).
    Vinitjelnyj,
    /// `roditjelj` (`roditj` + `-tjelj`).
    Roditjelj,
    /// `roditjelnyj` (`roditjelj` + `-n-`).
    Roditjelnyj,
    /// `datjelj` (`datj` + `-tjelj`).
    Datjelj,
    /// `datjelnyj` (`datjelj` + `-n-`).
    Datjelnyj,
    /// `tvoritjelj` (`tvoritj` + `-tjelj`).
    Tvoritjelj,
    /// `tvoritjelnyj` (`tvoritjelj` + `-n-`).
    Tvoritjelnyj,
    /// `mistnyj` (`misto` + `-n-`).
    Mistnyj,
    /// `povjelitjelj` (`povjelitj` + `-tjelj`).
    Povjelitjelj,
    /// `povjelitjelnyj` (`povjelitjelj` + `-n-`).
    Povjelitjelnyj,
    /// `ukazatjelj` (`ukazatj` + `-tjelj`).
    Ukazatjelj,
    /// `ukazatjelnyj` (`ukazatjelj` + `-n-`).
    Ukazatjelnyj,
    /// `sravnitjelj` (`sravnitj` + `-tjelj`).
    Sravnitjelj,
    /// `sravnitjelnyj` (`sravnitjelj` + `-n-`).
    Sravnitjelnyj,
    /// `otnositjelj` (`otnositj` + `-tjelj`).
    Otnositjelj,
    /// `otnositjelnyj` (`otnositjelj` + `-n-`).
    Otnositjelnyj,
    /// `obratnyj` (`obratitj` -> `obrat`? Ispoljzujem `vrat` + `-n-`).
    Vratnyj,
    /// `vozvratnyj` (`so-` + `vratnyj` ili `vratnyj`).
    Sovratnyj,
    /// `muzzskij` (`muzzj` + `-sk-`).
    Muzzskij,
    /// `zzenskij` (`zzena` + `-sk-`).
    Zzenskij,
    /// `srjednyj` (`srjeda` + `-n-`).
    Srjednyj,
    /// `licznyj` (`lico` + `-n-`).
    Licznyc,
    /// `slovnyj` (`slovo` + `-n-`).
    Slovnyj,
    /// `slovarnyj` (`slovarj` + `-n-`).
    Slovarnyj,
    /// `zvukovyj` (`zvuk` + `-ov-`).
    Zvukovyj,
    /// `konjecznyj` (`konjec` + `-n-`).
    Konjecznyj,
    /// `vhodnyj` (`vhod` + `-n-`).
    Vhodnyj,
    /// `zapasnyj` (`zapas` + `-n-`).
    Zapasnyj,
    /// `uslovnyj` (`uslov` + `-n-`).
    Uslovnyj,
    /// `pravilnyj` (`pravilo` + `-n-`).
    Pravilnyj,
    /// `formnyj` (`forma` + `-n-`).
    Formnyj,
    /// `normnyj` (`norma` + `-n-`).
    Normnyj,
    /// `citacijnyj` (`citacija` + `-n-`).
    Citacijnyj,
    /// `kontekstnyj` (`kontekst` + `-n-`).
    Kontekstnyj,
    /// `morfemnyj` (`morfema` + `-n-`).
    Morfemnyj,
    /// `fonetiknyj` (`fonetika` + `-n-`).
    Fonetiknyj,
    /// `ortografinyj` (`ortografija` + `-n-`).
    Ortografinyj,
    /// `tipologiskij` (`tipologija` + `-sk-`).
    Tipologiskij,
    /// `sinodnyj` (`sinod` + `-n-`).
    Sinodnyj,
    /// `autonomnyj` (`autonom` + `-n-`).
    Autonomnyj,
    /// `paralelnyj` (`paralel` + `-n-`).
    Paralelnyj,
    /// `klasiknyj` (`klasik` + `-n-`).
    Klasiknyj,
    /// `dvumirnyj` (`dva` + `mir` + `-n-`).
    Dvumir,
    /// `dvumirnyj`.
    Dvumirnyj,
    /// `sprjazzenije` (`sprjaczj` + `-nije`).
    Sprjazzenije,
    /// `naklonitj` (`na-` + `klonitj`).
    Naklonitj,
    /// `naklonjenije` (`naklonitj` + `-nije`).
    Naklonjenije,
    /// `vyravnitj` (`vy-` + `ravnitj`).
    Vyravnitj,
    /// `vyravnjenije` (`vyravnitj` + `-nije`).
    Vyravnjenije,
    /// `jasnjenije` (`jasnitj` + `-nije`).
    Jasnjenije,
    /// `priczastije` (`pri-`? Ispoljzujem `czastnyj` ili `priczast` iz `pri` + `czastj`).
    Czastnyj,
    /// `zaglavnyj` (`za-`? Ispoljzujem `glavnyj`).
    Ord1,
    /// `vtoryj` (`ordinal(2)`).
    Ord2,
    /// `trjetij` (`ordinal(3)`).
    Ord3,
    /// `prjevoshodnyj` (prjevoshodnaja stjepjenj `vysok` ili `naj-` + `dobr`).
    Najdobryj,

    // --- Nazvanija jazykov ---
    /// `rusinskij`.
    Rusinskij,
    /// `russkij`.
    Russkij,
    /// `ukrajinskij`.
    Ukrajinskij,
    /// `bilorusskij`.
    Bilorusskij,
    /// `polskij`.
    Polskij,
    /// `bolgarskij`.
    Bolgarskij,
    /// `czehskij`.
    Czehskij,
    /// `horvatskij`.
    Horvatskij,
    /// `sjerbohorvatskij`.
    Sjerbohorvatskij,
    /// `angliskij`.
    Angliskij,
    /// `latinskij`.
    Latinskij,
    /// `grekskij`.
    Grekskij,
    /// `starogrekskij`.
    Starogrekskij,
    /// `starorusskij`.
    Starorusskij,
    /// `slovinskij`.
    Slovinskij,
    /// `praslovinskij`.
    Praslovinskij,
    /// `cjerkovjeslovinskij`.
    Cjerkovjeslovinskij,
    /// `starocjerkovjeslovinskij`.
    Starocjerkovjeslovinskij,
    /// `baltikoslovinskij`.
    Baltikoslovinskij,
    /// `prabaltikoslovinskij`.
    Prabaltikoslovinskij,
    /// `europskij`.
    Europskij,
    /// `indoeuropskij`.
    Indoeuropskij,
    /// `praindoeuropskij`.
    Praindoeuropskij,
}

/// Polnyj spisok vsjeh objavljenyh slovov intjerfjejsogo.
pub const LEMMAS: &[LemmaSpec] = &[
    // --- Njeizminjajemyje ---
    spec(
        LemmaId::V,
        LemmaPos::Invariable,
        Source::Psl("*vъ"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Na,
        LemmaPos::Invariable,
        Source::Psl("*na"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Po,
        LemmaPos::Invariable,
        Source::Psl("*po"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Iz,
        LemmaPos::Invariable,
        Source::Psl("*iz"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Ot,
        LemmaPos::Invariable,
        Source::Psl("*otъ"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::S,
        LemmaPos::Invariable,
        Source::Psl("*sъ"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::K,
        LemmaPos::Invariable,
        Source::Psl("*kъ"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Bjez,
        LemmaPos::Invariable,
        Source::Psl("*bez"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Dlja,
        LemmaPos::Invariable,
        Source::Psl("*dlja"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::O,
        LemmaPos::Invariable,
        Source::Psl("*o"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Pri,
        LemmaPos::Invariable,
        Source::Psl("*pri"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Do,
        LemmaPos::Invariable,
        Source::Psl("*do"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::I,
        LemmaPos::Invariable,
        Source::Psl("*i"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Ili,
        LemmaPos::Invariable,
        Source::Psl("*ili"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::A,
        LemmaPos::Invariable,
        Source::Psl("*a"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Nje,
        LemmaPos::Invariable,
        Source::Psl("*ne"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Ni,
        LemmaPos::Invariable,
        Source::Psl("*ni"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Da,
        LemmaPos::Invariable,
        Source::Psl("*da"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Nit,
        LemmaPos::Invariable,
        Source::Psl("*nětъ"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Li,
        LemmaPos::Invariable,
        Source::Psl("*li"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::By,
        LemmaPos::Invariable,
        Source::Psl("*by"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Tu,
        LemmaPos::Invariable,
        Source::Psl("*tu"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Sdi,
        LemmaPos::Invariable,
        Source::Psl("*sьdě"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Toljko,
        LemmaPos::Invariable,
        Source::Psl("*tolьko"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Vmisti,
        LemmaPos::Invariable,
        Source::Psl("*vъměstě"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Nizze,
        LemmaPos::Invariable,
        Source::Psl("*niže"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Tako,
        LemmaPos::Invariable,
        Source::Psl("*tako"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Vjesj,
        LemmaPos::Invariable,
        Source::Psl("*vьsь"),
        Mark::Inherit,
    ),
    // --- Slavjanskije suszczestvitjeljnyje ---
    spec(
        LemmaId::Slovo,
        LemmaPos::Noun,
        Source::Psl("*slovo"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Slovnik,
        LemmaPos::Noun,
        Source::Psl("*slovьnikъ"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Slovarj,
        LemmaPos::Noun,
        Source::Psl("*slovarь"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Golova,
        LemmaPos::Noun,
        Source::Psl("*golva"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Glava,
        LemmaPos::Noun,
        Source::PslOcs("*golva"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Strana,
        LemmaPos::Noun,
        Source::PslOcs("*storna"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Statjja,
        LemmaPos::Noun,
        Source::Psl("*statьja"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Zakon,
        LemmaPos::Noun,
        Source::Psl("*zakonъ"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Zvuk,
        LemmaPos::Noun,
        Source::Psl("*zъvukъ"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Pismo,
        LemmaPos::Noun,
        Source::Psl("*pisьmo"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Padjezz,
        LemmaPos::Noun,
        Source::Psl("*padežъ"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Czislo,
        LemmaPos::Noun,
        Source::Psl("*čislo"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Rod,
        LemmaPos::Noun,
        Source::Psl("*rodъ"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Lico,
        LemmaPos::Noun,
        Source::Psl("*lico"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Vid,
        LemmaPos::Noun,
        Source::Psl("*vidъ"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Vrjemja,
        LemmaPos::Noun,
        Source::PslOcs("*vermę"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Misto,
        LemmaPos::Noun,
        Source::Psl("*město"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Imja,
        LemmaPos::Noun,
        Source::Psl("*imę"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Imjenjje,
        LemmaPos::Noun,
        Source::Psl("*jьmenьje"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Glagol,
        LemmaPos::Noun,
        Source::PslOcs("*golgolъ"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Prjedlog,
        LemmaPos::Noun,
        Source::PslOcs("*perdъlogъ"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Juz,
        LemmaPos::Noun,
        Source::Psl("*juzъ"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Czastj,
        LemmaPos::Noun,
        Source::Psl("*čęstь"),
        Mark::Marked,
    ),
    spec(
        LemmaId::Riczj,
        LemmaPos::Noun,
        Source::Psl("*rěčь"),
        Mark::Marked,
    ),
    spec(
        LemmaId::Osnova,
        LemmaPos::Noun,
        Source::Psl("*osnova"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Pravilo,
        LemmaPos::Noun,
        Source::Psl("*pravidlo"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Oszibka,
        LemmaPos::Noun,
        Source::Psl("*ošibъka"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Sloj,
        LemmaPos::Noun,
        Source::Psl("*slojь"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Svoboda,
        LemmaPos::Noun,
        Source::Psl("*svoboda"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Naczalo,
        LemmaPos::Noun,
        Source::Psl("*načędlo"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Korjenj,
        LemmaPos::Noun,
        Source::Psl("*korenь"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Kniga,
        LemmaPos::Noun,
        Source::Psl("*kъniga"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Slog,
        LemmaPos::Noun,
        Source::Psl("*sъlogъ"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Znak,
        LemmaPos::Noun,
        Source::Psl("*znakъ"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Vis,
        LemmaPos::Noun,
        Source::Psl("*věsъ"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Klitj,
        LemmaPos::Noun,
        Source::Psl("*klětь"),
        Mark::Marked,
    ),
    spec(
        LemmaId::Pjerjehod,
        LemmaPos::Noun,
        Source::Psl("*perxodъ"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Pjerjevod,
        LemmaPos::Noun,
        Source::Psl("*pervodъ"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Svojstvo,
        LemmaPos::Noun,
        Source::Psl("*svojьstvo"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Polje,
        LemmaPos::Noun,
        Source::Psl("*pole"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Istok,
        LemmaPos::Noun,
        Source::Psl("*istokъ"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Obhvat,
        LemmaPos::Noun,
        Source::Psl("*obxvatъ"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Sbor,
        LemmaPos::Noun,
        Source::Psl("*sъborъ"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Gruz,
        LemmaPos::Noun,
        Source::Psl("*gruzъ"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Konjec,
        LemmaPos::Noun,
        Source::Psl("*konьcь"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Osob,
        LemmaPos::Noun,
        Source::Psl("*osobъ"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Djenj,
        LemmaPos::Noun,
        Source::Psl("*dьnь"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Jadro,
        LemmaPos::Noun,
        Source::Psl("*jędro"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Udar,
        LemmaPos::Noun,
        Source::Psl("*udarъ"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Opora,
        LemmaPos::Noun,
        Source::Psl("*opora"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Obraz,
        LemmaPos::Noun,
        Source::Psl("*obrazъ"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Potomok,
        LemmaPos::Noun,
        Source::Psl("*potomъkъ"),
        Mark::Animate,
    ),
    spec(
        LemmaId::Cjerkovj,
        LemmaPos::Noun,
        Source::Psl("*cьrkъvь"),
        Mark::Marked,
    ),
    spec(
        LemmaId::Svit,
        LemmaPos::Noun,
        Source::Psl("*světъ"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Lis,
        LemmaPos::Noun,
        Source::Psl("*lěsъ"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Drug,
        LemmaPos::Noun,
        Source::Psl("*drugъ"),
        Mark::Animate,
    ),
    spec(
        LemmaId::Noczj,
        LemmaPos::Noun,
        Source::Psl("*noťь"),
        Mark::Marked,
    ),
    spec(
        LemmaId::Svjetcza,
        LemmaPos::Noun,
        Source::Psl("*svěťa"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Muzzj,
        LemmaPos::Noun,
        Source::Psl("*mǫžь"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Zzena,
        LemmaPos::Noun,
        Source::Psl("*žena"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Srjeda,
        LemmaPos::Noun,
        Source::PslOcs("*serda"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Poisk,
        LemmaPos::Noun,
        Source::Psl("*poiskъ"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Razbor,
        LemmaPos::Noun,
        Source::Psl("*razborъ"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Vyvod,
        LemmaPos::Noun,
        Source::Psl("*vyvodъ"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Zapusk,
        LemmaPos::Noun,
        Source::Psl("*zapuskъ"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Porjadok,
        LemmaPos::Noun,
        Source::Psl("*porędъkъ"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Svod,
        LemmaPos::Noun,
        Source::Psl("*sъvodъ"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Vhod,
        LemmaPos::Noun,
        Source::Psl("*vъxodъ"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Pridil,
        LemmaPos::Noun,
        Source::Psl("*prědělъ"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Razdil,
        LemmaPos::Noun,
        Source::Psl("*razdělъ"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Cipj,
        LemmaPos::Noun,
        Source::Psl("*cěpь"),
        Mark::Marked,
    ),
    spec(
        LemmaId::Zapas,
        LemmaPos::Noun,
        Source::Psl("*zapasъ"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Priznak,
        LemmaPos::Noun,
        Source::Psl("*priznakъ"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Nariczije,
        LemmaPos::Noun,
        Source::Psl("*narěčije"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Jazyk,
        LemmaPos::Noun,
        Source::Psl("*językъ"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Suszczestvo,
        LemmaPos::Noun,
        Source::Psl("*sǫščestvo"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Jedinstvo,
        LemmaPos::Noun,
        Source::PslOcs("*jedinьstvo"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Dvoj,
        LemmaPos::Noun,
        Source::Psl("*dъvojь"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Mnog,
        LemmaPos::Noun,
        Source::Psl("*mъnogъ"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Orudjje,
        LemmaPos::Noun,
        Source::Psl("*orǫdьje"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Polotno,
        LemmaPos::Noun,
        Source::Psl("*poltьno"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Oblik,
        LemmaPos::Noun,
        Source::Psl("*oblikъ"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Spis,
        LemmaPos::Noun,
        Source::Psl("*sъpisъ"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Zapros,
        LemmaPos::Noun,
        Source::Psl("*zaprosъ"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Otvit,
        LemmaPos::Noun,
        Source::Psl("*otъvětъ"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Mira,
        LemmaPos::Noun,
        Source::Psl("*měra"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Uslov,
        LemmaPos::Noun,
        Source::Psl("*uslovъ"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Kolik,
        LemmaPos::Noun,
        Source::Psl("*kolikъ"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Vistj,
        LemmaPos::Noun,
        Source::Psl("*věstь"),
        Mark::Marked,
    ),
    spec(
        LemmaId::Rusin,
        LemmaPos::Noun,
        Source::Psl("*rusinъ"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Rusj,
        LemmaPos::Noun,
        Source::Psl("*rusь"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Ukrajina,
        LemmaPos::Noun,
        Source::Psl("*ukrajina"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Bolgar,
        LemmaPos::Noun,
        Source::Psl("*bъlgarъ"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Czeh,
        LemmaPos::Noun,
        Source::Psl("*čexъ"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Sjerb,
        LemmaPos::Noun,
        Source::Psl("*sьrbъ"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Horvat,
        LemmaPos::Noun,
        Source::Psl("*xъrvatъ"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Slovin,
        LemmaPos::Noun,
        Source::Psl("*slověnъ"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Glas,
        LemmaPos::Noun,
        Source::PslOcs("*golsъ"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Pjatj,
        LemmaPos::Noun,
        Source::Psl("*pętь"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Dva,
        LemmaPos::Noun,
        Source::Psl("*dъva"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Mir,
        LemmaPos::Noun,
        Source::Psl("*měrъ"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Rjad,
        LemmaPos::Noun,
        Source::Psl("*rędъ"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Mjezzda,
        LemmaPos::Noun,
        Source::Psl("*medja"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Mjet,
        LemmaPos::Noun,
        Source::Psl("*metъ"),
        Mark::Inherit,
    ),
    // --- Slavjanskije glagoly ---
    spec(
        LemmaId::Bytj,
        LemmaPos::Verb,
        Source::Psl("*byti"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Czitatj,
        LemmaPos::Verb,
        Source::Psl("*čitati"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Pisatj,
        LemmaPos::Verb,
        Source::Psl("*pьsati"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Znatj,
        LemmaPos::Verb,
        Source::Psl("*znati"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Vidjetj,
        LemmaPos::Verb,
        Source::Psl("*viděti"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Svidjetj,
        LemmaPos::Verb,
        Source::Psl("*svěděti"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Iskatj,
        LemmaPos::Verb,
        Source::Psl("*iskati"),
        Mark::Marked,
    ),
    spec(
        LemmaId::Naidti,
        LemmaPos::Verb,
        Source::Psl("*najьti"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Idti,
        LemmaPos::Verb,
        Source::Psl("*idti"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Proidti,
        LemmaPos::Verb,
        Source::Psl("*projьti"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Otkrytj,
        LemmaPos::Verb,
        Source::Psl("*otъkryti"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Vjesti,
        LemmaPos::Verb,
        Source::Psl("*vesti"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Vvjesti,
        LemmaPos::Verb,
        Source::Psl("*vъvesti"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Viritj,
        LemmaPos::Verb,
        Source::Psl("*věriti"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Strojitj,
        LemmaPos::Verb,
        Source::Psl("*strojiti"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Bratj,
        LemmaPos::Verb,
        Source::Psl("*bьrati"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Minitj,
        LemmaPos::Verb,
        Source::Psl("*měniti"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Pravitj,
        LemmaPos::Verb,
        Source::Psl("*praviti"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Naruszitj,
        LemmaPos::Verb,
        Source::Psl("*narušiti"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Dilitj,
        LemmaPos::Verb,
        Source::Psl("*děliti"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Opridilitj,
        LemmaPos::Verb,
        Source::Psl("*oprěděliti"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Trjebovatj,
        LemmaPos::Verb,
        Source::PslOcs("*terbovati"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Stojatj,
        LemmaPos::Verb,
        Source::Psl("*stojati"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Kazatj,
        LemmaPos::Verb,
        Source::Psl("*kazati"),
        Mark::Marked,
    ),
    spec(
        LemmaId::Mititj,
        LemmaPos::Verb,
        Source::Psl("*mětiti"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Pustitj,
        LemmaPos::Verb,
        Source::Psl("*pustiti"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Datj,
        LemmaPos::Verb,
        Source::Psl("*dati"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Davatj,
        LemmaPos::Verb,
        Source::Psl("*davati"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Zvatj,
        LemmaPos::Verb,
        Source::Psl("*zъvati"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Vinitj,
        LemmaPos::Verb,
        Source::Psl("*viniti"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Roditj,
        LemmaPos::Verb,
        Source::Psl("*roditi"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Tvoritj,
        LemmaPos::Verb,
        Source::Psl("*tvoriti"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Lagatj,
        LemmaPos::Verb,
        Source::Psl("*lagati"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Lozzitj,
        LemmaPos::Verb,
        Source::Psl("*ložiti"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Prjedlozzitj,
        LemmaPos::Verb,
        Source::PslOcs("*perdъložiti"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Klonitj,
        LemmaPos::Verb,
        Source::Psl("*kloniti"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Ravnitj,
        LemmaPos::Verb,
        Source::Psl("*ravьniti"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Gruzitj,
        LemmaPos::Verb,
        Source::Psl("*gruziti"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Ljezzatj,
        LemmaPos::Verb,
        Source::Psl("*ležati"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Djerzzatj,
        LemmaPos::Verb,
        Source::Psl("*dьržati"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Sdjerzzatj,
        LemmaPos::Verb,
        Source::Psl("*sъdьržati"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Znaczitj,
        LemmaPos::Verb,
        Source::Psl("*značiti"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Szipjetj,
        LemmaPos::Verb,
        Source::Psl("*šipěti"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Dokazatj,
        LemmaPos::Verb,
        Source::Psl("*dokazati"),
        Mark::Marked,
    ),
    spec(
        LemmaId::Pozzalovatj,
        LemmaPos::Verb,
        Source::Psl("*požalovati"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Privyszatj,
        LemmaPos::Verb,
        Source::Psl("*prěvyšati"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Svjerszitj,
        LemmaPos::Verb,
        Source::Psl("*sъvьršiti"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Ukazatj,
        LemmaPos::Verb,
        Source::Psl("*ukazati"),
        Mark::Marked,
    ),
    spec(
        LemmaId::Otricatj,
        LemmaPos::Verb,
        Source::Psl("*otъricati"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Sovpadatj,
        LemmaPos::Verb,
        Source::Psl("*sъvъpadati"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Vkljuczitj,
        LemmaPos::Verb,
        Source::Psl("*vъključiti"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Vykljuczitj,
        LemmaPos::Verb,
        Source::Psl("*vyključiti"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Otnositj,
        LemmaPos::Verb,
        Source::Psl("*otnositi"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Obratitj,
        LemmaPos::Verb,
        Source::Psl("*obratiti"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Vratitj,
        LemmaPos::Verb,
        Source::Psl("*vratiti"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Oduszitj,
        LemmaPos::Verb,
        Source::Psl("*odušiti"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Povjelitj,
        LemmaPos::Verb,
        Source::Psl("*poveliti"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Sprjaczj,
        LemmaPos::Verb,
        Source::Psl("*sъpręgti"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Vyrazitj,
        LemmaPos::Verb,
        Source::Psl("*vyraziti"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Pojatj,
        LemmaPos::Verb,
        Source::Psl("*pojęti"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Imjenitj,
        LemmaPos::Verb,
        Source::Psl("*jьmeniti"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Smotritj,
        LemmaPos::Verb,
        Source::Psl("*sъmotriti"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Jasnitj,
        LemmaPos::Verb,
        Source::Psl("*jasniti"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Pridskazatj,
        LemmaPos::Verb,
        Source::Psl("*prědsъkazati"),
        Mark::Marked,
    ),
    spec(
        LemmaId::Zajmatj,
        LemmaPos::Verb,
        Source::Psl("*zajьmati"),
        Mark::Inherit,
    ),
    // --- Slavjanskije prilagatjeljnyje ---
    spec(
        LemmaId::Dobr,
        LemmaPos::Adjective,
        Source::Psl("*dobrъ"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Nov,
        LemmaPos::Adjective,
        Source::Psl("*novъ"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Star,
        LemmaPos::Adjective,
        Source::Psl("*starъ"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Blizok,
        LemmaPos::Adjective,
        Source::Psl("*blizъkъ"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Zziv,
        LemmaPos::Adjective,
        Source::Psl("*živъ"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Cil,
        LemmaPos::Adjective,
        Source::Psl("*cělъ"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Poln,
        LemmaPos::Adjective,
        Source::Psl("*pъlnъ"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Kratok,
        LemmaPos::Adjective,
        Source::PslOcs("*kortъkъ"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Prost,
        LemmaPos::Adjective,
        Source::Psl("*prostъ"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Czast,
        LemmaPos::Adjective,
        Source::Psl("*čęstъ"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Bil,
        LemmaPos::Adjective,
        Source::Psl("*bělъ"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Nuzzen,
        LemmaPos::Adjective,
        Source::Psl("*nužьnъ"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Dolzzen,
        LemmaPos::Adjective,
        Source::Psl("*dъlžьnъ"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Toczen,
        LemmaPos::Adjective,
        Source::Psl("*točьnъ"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Mgnovjen,
        LemmaPos::Adjective,
        Source::Psl("*mьgnovenъ"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Svrimjen,
        LemmaPos::Adjective,
        Source::Psl("*sъvrěmenъ"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::In,
        LemmaPos::Adjective,
        Source::Psl("*inъ"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::DrugAdj,
        LemmaPos::Adjective,
        Source::Psl("*drugъ"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Tak,
        LemmaPos::Adjective,
        Source::Psl("*takъ"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Sluczajen,
        LemmaPos::Adjective,
        Source::Psl("*sъlučajьnъ"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Vozmozzen,
        LemmaPos::Adjective,
        Source::Psl("*vozmožьnъ"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Otlozzen,
        LemmaPos::Adjective,
        Source::Psl("*otъložьnъ"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Knizzen,
        LemmaPos::Adjective,
        Source::Psl("*kъnižьnъ"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Davjen,
        LemmaPos::Adjective,
        Source::Psl("*davьnъ"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Sobstvjen,
        LemmaPos::Adjective,
        Source::Psl("*sobstvьnъ"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Dvojen,
        LemmaPos::Adjective,
        Source::Psl("*dъvojьnъ"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Jedinczen,
        LemmaPos::Adjective,
        Source::PslOcs("*jedinьčьnъ"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Objeszczj,
        LemmaPos::Adjective,
        Source::Psl("*obьščъ"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Buduczj,
        LemmaPos::Adjective,
        Source::Psl("*bǫdǫťь"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Proszedsz,
        LemmaPos::Adjective,
        Source::Participle {
            verb: LemmaId::Proidti,
            kind: ParticipleKind::PastActive,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Gotov,
        LemmaPos::Adjective,
        Source::Psl("*gotovъ"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Virjen,
        LemmaPos::Adjective,
        Source::Psl("*věrьnъ"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Razliczen,
        LemmaPos::Adjective,
        Source::Psl("*različьnъ"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Jasjen,
        LemmaPos::Adjective,
        Source::Psl("*jasьnъ"),
        Mark::Inherit,
    ),
    // --- Zaimstvovanija ---
    spec(
        LemmaId::Grammatika,
        LemmaPos::Noun,
        Source::Greek {
            lemma: "γραμματικά",
            pos: "noun",
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Tipologija,
        LemmaPos::Noun,
        Source::Greek {
            lemma: "τυπολογία",
            pos: "noun",
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Biblija,
        LemmaPos::Noun,
        Source::Greek {
            lemma: "βιβλία",
            pos: "noun",
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Kolofon,
        LemmaPos::Noun,
        Source::Greek {
            lemma: "κολοφών",
            pos: "noun",
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Fonologija,
        LemmaPos::Noun,
        Source::Greek {
            lemma: "φωνολογία",
            pos: "noun",
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Sintaksis,
        LemmaPos::Noun,
        Source::Greek {
            lemma: "σύνταξις",
            pos: "noun",
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Ortografija,
        LemmaPos::Noun,
        Source::Greek {
            lemma: "ὀρθογραφία",
            pos: "noun",
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Entropija,
        LemmaPos::Noun,
        Source::Greek {
            lemma: "ἐντροπία",
            pos: "noun",
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Etimologija,
        LemmaPos::Noun,
        Source::Greek {
            lemma: "ἐτυμολογία",
            pos: "noun",
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Kategorija,
        LemmaPos::Noun,
        Source::Greek {
            lemma: "κατηγορία",
            pos: "noun",
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Dialektometrija,
        LemmaPos::Noun,
        Source::Greek {
            lemma: "διαλεκτομετρία",
            pos: "noun",
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Sinkretizm,
        LemmaPos::Noun,
        Source::Greek {
            lemma: "συγκρητισμός",
            pos: "noun",
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Sinonim,
        LemmaPos::Noun,
        Source::Greek {
            lemma: "συνώνυμος",
            pos: "noun",
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Grafik,
        LemmaPos::Noun,
        Source::Greek {
            lemma: "γραφικός",
            pos: "noun",
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Stih,
        LemmaPos::Noun,
        Source::Greek {
            lemma: "στίχος",
            pos: "noun",
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Isoglossa,
        LemmaPos::Noun,
        Source::Greek {
            lemma: "ἰσόγλωσσα",
            pos: "noun",
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Kriptografija,
        LemmaPos::Noun,
        Source::Greek {
            lemma: "κρυπτογραφία",
            pos: "noun",
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Fonetika,
        LemmaPos::Noun,
        Source::Greek {
            lemma: "φωνητικά",
            pos: "noun",
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Lemma,
        LemmaPos::Noun,
        Source::Greek {
            lemma: "λέμμα",
            pos: "noun",
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Shema,
        LemmaPos::Noun,
        Source::Greek {
            lemma: "σχῆμα",
            pos: "noun",
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Etimon,
        LemmaPos::Noun,
        Source::Greek {
            lemma: "ἔτυμον",
            pos: "noun",
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Sinod,
        LemmaPos::Noun,
        Source::Greek {
            lemma: "σύνοδος",
            pos: "noun",
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Apostrof,
        LemmaPos::Noun,
        Source::Greek {
            lemma: "ἀπόστροφος",
            pos: "noun",
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Paradigma,
        LemmaPos::Noun,
        Source::Latin {
            lemma: "paradigma",
            genitive: None,
            pos: "noun",
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Forma,
        LemmaPos::Noun,
        Source::Latin {
            lemma: "forma",
            genitive: None,
            pos: "noun",
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Klitika,
        LemmaPos::Noun,
        Source::Latin {
            lemma: "clitica",
            genitive: None,
            pos: "noun",
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Norma,
        LemmaPos::Noun,
        Source::Latin {
            lemma: "norma",
            genitive: None,
            pos: "noun",
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Tekst,
        LemmaPos::Noun,
        Source::Latin {
            lemma: "textus",
            genitive: None,
            pos: "noun",
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Kodeks,
        LemmaPos::Noun,
        Source::Latin {
            lemma: "codex",
            genitive: None,
            pos: "noun",
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Modul,
        LemmaPos::Noun,
        Source::Latin {
            lemma: "modulus",
            genitive: None,
            pos: "noun",
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Funkcija,
        LemmaPos::Noun,
        Source::Latin {
            lemma: "functio",
            genitive: None,
            pos: "noun",
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Navigacija,
        LemmaPos::Noun,
        Source::Latin {
            lemma: "navigatio",
            genitive: None,
            pos: "noun",
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Adaptacija,
        LemmaPos::Noun,
        Source::Latin {
            lemma: "adaptatio",
            genitive: None,
            pos: "noun",
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Kompilacija,
        LemmaPos::Noun,
        Source::Latin {
            lemma: "compilatio",
            genitive: None,
            pos: "noun",
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Operacija,
        LemmaPos::Noun,
        Source::Latin {
            lemma: "operatio",
            genitive: None,
            pos: "noun",
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Koleksifikacija,
        LemmaPos::Noun,
        Source::Latin {
            lemma: "colexificatio",
            genitive: None,
            pos: "noun",
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Klasifikacija,
        LemmaPos::Noun,
        Source::Latin {
            lemma: "classificatio",
            genitive: None,
            pos: "noun",
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Realisacija,
        LemmaPos::Noun,
        Source::Latin {
            lemma: "realisatio",
            genitive: None,
            pos: "noun",
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Kompeticija,
        LemmaPos::Noun,
        Source::Latin {
            lemma: "competitio",
            genitive: None,
            pos: "noun",
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Konkordacija,
        LemmaPos::Noun,
        Source::Latin {
            lemma: "concordatio",
            genitive: None,
            pos: "noun",
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Struktura,
        LemmaPos::Noun,
        Source::Latin {
            lemma: "structura",
            genitive: None,
            pos: "noun",
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Konstanta,
        LemmaPos::Noun,
        Source::Latin {
            lemma: "constanta",
            genitive: None,
            pos: "noun",
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Tip,
        LemmaPos::Noun,
        Source::Latin {
            lemma: "typus",
            genitive: None,
            pos: "noun",
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Afiks,
        LemmaPos::Noun,
        Source::Latin {
            lemma: "affixus",
            genitive: None,
            pos: "noun",
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Morfema,
        LemmaPos::Noun,
        Source::Latin {
            lemma: "morphema",
            genitive: None,
            pos: "noun",
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Grafema,
        LemmaPos::Noun,
        Source::Latin {
            lemma: "graphema",
            genitive: None,
            pos: "noun",
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Artikul,
        LemmaPos::Noun,
        Source::Latin {
            lemma: "articulus",
            genitive: None,
            pos: "noun",
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Metrika,
        LemmaPos::Noun,
        Source::Latin {
            lemma: "metrica",
            genitive: None,
            pos: "noun",
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Infinitiv,
        LemmaPos::Noun,
        Source::Latin {
            lemma: "infinitivus",
            genitive: None,
            pos: "noun",
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Kontekst,
        LemmaPos::Noun,
        Source::Latin {
            lemma: "contextus",
            genitive: None,
            pos: "noun",
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Kompilator,
        LemmaPos::Noun,
        Source::Latin {
            lemma: "compilator",
            genitive: None,
            pos: "noun",
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Fonotaktika,
        LemmaPos::Noun,
        Source::Latin {
            lemma: "phonotactica",
            genitive: None,
            pos: "noun",
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Dialekt,
        LemmaPos::Noun,
        Source::Latin {
            lemma: "dialectus",
            genitive: None,
            pos: "noun",
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Korpus,
        LemmaPos::Noun,
        Source::Latin {
            lemma: "corpus",
            genitive: Some("corporis"),
            pos: "noun",
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Klas,
        LemmaPos::Noun,
        Source::Latin {
            lemma: "classis",
            genitive: Some("classis"),
            pos: "noun",
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Tabula,
        LemmaPos::Noun,
        Source::Latin {
            lemma: "tabula",
            genitive: None,
            pos: "noun",
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Karta,
        LemmaPos::Noun,
        Source::Latin {
            lemma: "carta",
            genitive: None,
            pos: "noun",
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Nacija,
        LemmaPos::Noun,
        Source::Latin {
            lemma: "natio",
            genitive: None,
            pos: "noun",
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Automaton,
        LemmaPos::Noun,
        Source::Latin {
            lemma: "automaton",
            genitive: None,
            pos: "noun",
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Komentari,
        LemmaPos::Noun,
        Source::Latin {
            lemma: "commentarius",
            genitive: None,
            pos: "noun",
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Citacija,
        LemmaPos::Noun,
        Source::Latin {
            lemma: "citatio",
            genitive: None,
            pos: "noun",
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Autonom,
        LemmaPos::Adjective,
        Source::Latin {
            lemma: "autonomus",
            genitive: None,
            pos: "adj",
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Paralel,
        LemmaPos::Adjective,
        Source::Latin {
            lemma: "parallelus",
            genitive: None,
            pos: "adj",
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Klasik,
        LemmaPos::Adjective,
        Source::Latin {
            lemma: "classicus",
            genitive: None,
            pos: "adj",
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Latin,
        LemmaPos::Adjective,
        Source::Latin {
            lemma: "latinus",
            genitive: None,
            pos: "adj",
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Grek,
        LemmaPos::Adjective,
        Source::Latin {
            lemma: "graecus",
            genitive: None,
            pos: "adj",
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Anglia,
        LemmaPos::Noun,
        Source::Latin {
            lemma: "anglia",
            genitive: None,
            pos: "noun",
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Baltik,
        LemmaPos::Adjective,
        Source::Latin {
            lemma: "balticus",
            genitive: None,
            pos: "adj",
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Ind,
        LemmaPos::Noun,
        Source::Latin {
            lemma: "indus",
            genitive: None,
            pos: "noun",
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Europa,
        LemmaPos::Noun,
        Source::Latin {
            lemma: "europa",
            genitive: None,
            pos: "noun",
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Samskrit,
        LemmaPos::Noun,
        Source::Sanskrit {
            lemma: "saṃskṛta",
            pos: "noun",
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Hasz,
        LemmaPos::Noun,
        Source::Modern {
            spelling: "hash",
            pos: "noun",
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Bit,
        LemmaPos::Noun,
        Source::Modern {
            spelling: "bit",
            pos: "noun",
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Rank,
        LemmaPos::Noun,
        Source::Modern {
            spelling: "rank",
            pos: "noun",
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Viki,
        LemmaPos::Noun,
        Source::Modern {
            spelling: "wiki",
            pos: "noun",
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Mjenu,
        LemmaPos::Noun,
        Source::Modern {
            spelling: "menu",
            pos: "noun",
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Makro,
        LemmaPos::Noun,
        Source::Modern {
            spelling: "macro",
            pos: "noun",
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Filtjer,
        LemmaPos::Noun,
        Source::Modern {
            spelling: "filter",
            pos: "noun",
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Oktjet,
        LemmaPos::Noun,
        Source::Modern {
            spelling: "octet",
            pos: "noun",
        },
        Mark::Inherit,
    ),
    // --- Proizvodnyje slova ---
    spec(
        LemmaId::Sojuz,
        LemmaPos::Noun,
        Source::Affix {
            base: LemmaId::Juz,
            rule: "so-",
            target_pos: Pos::Noun,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Stranica,
        LemmaPos::Noun,
        Source::Affix {
            base: LemmaId::Strana,
            rule: "-ica",
            target_pos: Pos::Noun,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Glavnyj,
        LemmaPos::Adjective,
        Source::Affix {
            base: LemmaId::Glava,
            rule: "-n-",
            target_pos: Pos::Adjective,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Osobnyj,
        LemmaPos::Adjective,
        Source::Affix {
            base: LemmaId::Osob,
            rule: "-n-",
            target_pos: Pos::Adjective,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Svobodnyj,
        LemmaPos::Adjective,
        Source::Affix {
            base: LemmaId::Svoboda,
            rule: "-n-",
            target_pos: Pos::Adjective,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Slojnyj,
        LemmaPos::Adjective,
        Source::Affix {
            base: LemmaId::Sloj,
            rule: "-n-",
            target_pos: Pos::Adjective,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Pjatislojnyj,
        LemmaPos::Adjective,
        Source::Compound {
            left: LemmaId::Pjatj,
            right: LemmaId::Slojnyj,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Prilozzitj,
        LemmaPos::Verb,
        Source::Affix {
            base: LemmaId::Lozzitj,
            rule: "pri-",
            target_pos: Pos::Verb,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Prilozzenije,
        LemmaPos::Noun,
        Source::Affix {
            base: LemmaId::Prilozzitj,
            rule: "-nije",
            target_pos: Pos::Noun,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Prjedlozzenije,
        LemmaPos::Noun,
        Source::Affix {
            base: LemmaId::Prjedlozzitj,
            rule: "-nije",
            target_pos: Pos::Noun,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Sklonitj,
        LemmaPos::Verb,
        Source::Affix {
            base: LemmaId::Klonitj,
            rule: "s-",
            target_pos: Pos::Verb,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Sklonjenije,
        LemmaPos::Noun,
        Source::Affix {
            base: LemmaId::Sklonitj,
            rule: "-nije",
            target_pos: Pos::Noun,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Sravnitj,
        LemmaPos::Verb,
        Source::Affix {
            base: LemmaId::Ravnitj,
            rule: "s-",
            target_pos: Pos::Verb,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Sravnjenije,
        LemmaPos::Noun,
        Source::Affix {
            base: LemmaId::Sravnitj,
            rule: "-nije",
            target_pos: Pos::Noun,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Znanije,
        LemmaPos::Noun,
        Source::Affix {
            base: LemmaId::Znatj,
            rule: "-nije",
            target_pos: Pos::Noun,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Jazykoznanije,
        LemmaPos::Noun,
        Source::Compound {
            left: LemmaId::Jazyk,
            right: LemmaId::Znanije,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Izminitj,
        LemmaPos::Verb,
        Source::Affix {
            base: LemmaId::Minitj,
            rule: "iz-",
            target_pos: Pos::Verb,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Izminjenije,
        LemmaPos::Noun,
        Source::Affix {
            base: LemmaId::Izminitj,
            rule: "-nije",
            target_pos: Pos::Noun,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Slovoizminjenije,
        LemmaPos::Noun,
        Source::Compound {
            left: LemmaId::Slovo,
            right: LemmaId::Izminjenije,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Obrazovatj,
        LemmaPos::Verb,
        Source::Affix {
            base: LemmaId::Obraz,
            rule: "-ova-",
            target_pos: Pos::Verb,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Obrazovanije,
        LemmaPos::Noun,
        Source::Affix {
            base: LemmaId::Obrazovatj,
            rule: "-nije",
            target_pos: Pos::Noun,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Slovoobrazovanije,
        LemmaPos::Noun,
        Source::Compound {
            left: LemmaId::Slovo,
            right: LemmaId::Obrazovanije,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Izbratj,
        LemmaPos::Verb,
        Source::Affix {
            base: LemmaId::Bratj,
            rule: "iz-",
            target_pos: Pos::Verb,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Izbratyj,
        LemmaPos::Adjective,
        Source::Participle {
            verb: LemmaId::Izbratj,
            kind: ParticipleKind::PastPassive,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Zagruzitj,
        LemmaPos::Verb,
        Source::Affix {
            base: LemmaId::Gruzitj,
            rule: "za-",
            target_pos: Pos::Verb,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Zagruzjenije,
        LemmaPos::Noun,
        Source::Affix {
            base: LemmaId::Zagruzitj,
            rule: "-nije",
            target_pos: Pos::Noun,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Zagruzjenyj,
        LemmaPos::Adjective,
        Source::Participle {
            verb: LemmaId::Zagruzitj,
            kind: ParticipleKind::PastPassive,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Proviritj,
        LemmaPos::Verb,
        Source::Affix {
            base: LemmaId::Viritj,
            rule: "pro-",
            target_pos: Pos::Verb,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Provirjenyj,
        LemmaPos::Adjective,
        Source::Participle {
            verb: LemmaId::Proviritj,
            kind: ParticipleKind::PastPassive,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Provirjenije,
        LemmaPos::Noun,
        Source::Affix {
            base: LemmaId::Proviritj,
            rule: "-nije",
            target_pos: Pos::Noun,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Postrojitj,
        LemmaPos::Verb,
        Source::Affix {
            base: LemmaId::Strojitj,
            rule: "po-",
            target_pos: Pos::Verb,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Postrojenyj,
        LemmaPos::Adjective,
        Source::Participle {
            verb: LemmaId::Postrojitj,
            kind: ParticipleKind::PastPassive,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Razbratj,
        LemmaPos::Verb,
        Source::Affix {
            base: LemmaId::Bratj,
            rule: "raz-",
            target_pos: Pos::Verb,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Vyvjesti,
        LemmaPos::Verb,
        Source::Affix {
            base: LemmaId::Vjesti,
            rule: "vy-",
            target_pos: Pos::Verb,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Proczitatj,
        LemmaPos::Verb,
        Source::Affix {
            base: LemmaId::Czitatj,
            rule: "pro-",
            target_pos: Pos::Verb,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Proczitanyj,
        LemmaPos::Adjective,
        Source::Participle {
            verb: LemmaId::Proczitatj,
            kind: ParticipleKind::PastPassive,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Czitanije,
        LemmaPos::Noun,
        Source::Affix {
            base: LemmaId::Czitatj,
            rule: "-nije",
            target_pos: Pos::Noun,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Napisatj,
        LemmaPos::Verb,
        Source::Affix {
            base: LemmaId::Pisatj,
            rule: "na-",
            target_pos: Pos::Verb,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Napisanije,
        LemmaPos::Noun,
        Source::Affix {
            base: LemmaId::Napisatj,
            rule: "-nije",
            target_pos: Pos::Noun,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Razdilitj,
        LemmaPos::Verb,
        Source::Affix {
            base: LemmaId::Dilitj,
            rule: "raz-",
            target_pos: Pos::Verb,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Razdiljenije,
        LemmaPos::Noun,
        Source::Affix {
            base: LemmaId::Razdilitj,
            rule: "-nije",
            target_pos: Pos::Noun,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Opridiljenije,
        LemmaPos::Noun,
        Source::Affix {
            base: LemmaId::Opridilitj,
            rule: "-nije",
            target_pos: Pos::Noun,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Opridilitjelj,
        LemmaPos::Noun,
        Source::Affix {
            base: LemmaId::Opridilitj,
            rule: "-tjelj",
            target_pos: Pos::Noun,
        },
        Mark::Inanimate,
    ),
    spec(
        LemmaId::Naruszenije,
        LemmaPos::Noun,
        Source::Affix {
            base: LemmaId::Naruszitj,
            rule: "-nije",
            target_pos: Pos::Noun,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Naruszenyj,
        LemmaPos::Adjective,
        Source::Participle {
            verb: LemmaId::Naruszitj,
            kind: ParticipleKind::PastPassive,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Soglas,
        LemmaPos::Noun,
        Source::Affix {
            base: LemmaId::Glas,
            rule: "so-",
            target_pos: Pos::Noun,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Soglasovatj,
        LemmaPos::Verb,
        Source::Affix {
            base: LemmaId::Soglas,
            rule: "-ova-",
            target_pos: Pos::Verb,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Soglasovanije,
        LemmaPos::Noun,
        Source::Affix {
            base: LemmaId::Soglasovatj,
            rule: "-nije",
            target_pos: Pos::Noun,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Soglasovanyj,
        LemmaPos::Adjective,
        Source::Participle {
            verb: LemmaId::Soglasovatj,
            kind: ParticipleKind::PastPassive,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Upravitj,
        LemmaPos::Verb,
        Source::Affix {
            base: LemmaId::Pravitj,
            rule: "u-",
            target_pos: Pos::Verb,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Upravljenije,
        LemmaPos::Noun,
        Source::Affix {
            base: LemmaId::Upravitj,
            rule: "-nije",
            target_pos: Pos::Noun,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Podljezzatj,
        LemmaPos::Verb,
        Source::Affix {
            base: LemmaId::Ljezzatj,
            rule: "pod-",
            target_pos: Pos::Verb,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Podljezzaszczij,
        LemmaPos::Adjective,
        Source::Participle {
            verb: LemmaId::Podljezzatj,
            kind: ParticipleKind::PresentActive,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Szipjaszczij,
        LemmaPos::Adjective,
        Source::Participle {
            verb: LemmaId::Szipjetj,
            kind: ParticipleKind::PresentActive,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Naidjenyj,
        LemmaPos::Adjective,
        Source::Participle {
            verb: LemmaId::Naidti,
            kind: ParticipleKind::PastPassive,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Pokazatj,
        LemmaPos::Verb,
        Source::Affix {
            base: LemmaId::Kazatj,
            rule: "po-",
            target_pos: Pos::Verb,
        },
        Mark::Marked,
    ),
    spec(
        LemmaId::Pokazanyj,
        LemmaPos::Adjective,
        Source::Participle {
            verb: LemmaId::Pokazatj,
            kind: ParticipleKind::PastPassive,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Otmititj,
        LemmaPos::Verb,
        Source::Affix {
            base: LemmaId::Mititj,
            rule: "ot-",
            target_pos: Pos::Verb,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Otmitjenyj,
        LemmaPos::Adjective,
        Source::Participle {
            verb: LemmaId::Otmititj,
            kind: ParticipleKind::PastPassive,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Propustitj,
        LemmaPos::Verb,
        Source::Affix {
            base: LemmaId::Pustitj,
            rule: "pro-",
            target_pos: Pos::Verb,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Propustjenyj,
        LemmaPos::Adjective,
        Source::Participle {
            verb: LemmaId::Propustitj,
            kind: ParticipleKind::PastPassive,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Davanyj,
        LemmaPos::Adjective,
        Source::Participle {
            verb: LemmaId::Davatj,
            kind: ParticipleKind::PastPassive,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Datyj,
        LemmaPos::Adjective,
        Source::Participle {
            verb: LemmaId::Datj,
            kind: ParticipleKind::PastPassive,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Svjerszenyj,
        LemmaPos::Adjective,
        Source::Participle {
            verb: LemmaId::Svjerszitj,
            kind: ParticipleKind::PastPassive,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Oduszenyj,
        LemmaPos::Adjective,
        Source::Participle {
            verb: LemmaId::Oduszitj,
            kind: ParticipleKind::PastPassive,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Njeoduszenyj,
        LemmaPos::Adjective,
        Source::Affix {
            base: LemmaId::Oduszenyj,
            rule: "nje-",
            target_pos: Pos::Adjective,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Njeproszedszij,
        LemmaPos::Adjective,
        Source::Affix {
            base: LemmaId::Proszedsz,
            rule: "nje-",
            target_pos: Pos::Adjective,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Njevozmozzenyj,
        LemmaPos::Adjective,
        Source::Affix {
            base: LemmaId::Vozmozzen,
            rule: "nje-",
            target_pos: Pos::Adjective,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Vistnyj,
        LemmaPos::Adjective,
        Source::Affix {
            base: LemmaId::Vistj,
            rule: "-n-",
            target_pos: Pos::Adjective,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Njeizvistnyj,
        LemmaPos::Adjective,
        Source::Affix {
            base: LemmaId::Vistnyj,
            rule: "nje-",
            target_pos: Pos::Adjective,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Opridiljenyj,
        LemmaPos::Adjective,
        Source::Participle {
            verb: LemmaId::Opridilitj,
            kind: ParticipleKind::PastPassive,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Njeopridiljenyj,
        LemmaPos::Adjective,
        Source::Affix {
            base: LemmaId::Opridiljenyj,
            rule: "nje-",
            target_pos: Pos::Adjective,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Czastica,
        LemmaPos::Noun,
        Source::Affix {
            base: LemmaId::Czastj,
            rule: "-ica",
            target_pos: Pos::Noun,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Klitka,
        LemmaPos::Noun,
        Source::Affix {
            base: LemmaId::Klitj,
            rule: "-ka",
            target_pos: Pos::Noun,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Istocznik,
        LemmaPos::Noun,
        Source::Affix {
            base: LemmaId::Istok,
            rule: "-nik",
            target_pos: Pos::Noun,
        },
        Mark::Inanimate,
    ),
    spec(
        LemmaId::Sborka,
        LemmaPos::Noun,
        Source::Affix {
            base: LemmaId::Sbor,
            rule: "-ka",
            target_pos: Pos::Noun,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Svodka,
        LemmaPos::Noun,
        Source::Affix {
            base: LemmaId::Svod,
            rule: "-ka",
            target_pos: Pos::Noun,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Dvojnik,
        LemmaPos::Noun,
        Source::Psl("*dъvojьnikъ"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Dvojstvo,
        LemmaPos::Noun,
        Source::Psl("*dъvojьstvo"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Mnozzstvo,
        LemmaPos::Noun,
        Source::Affix {
            base: LemmaId::Mnog,
            rule: "-stvo",
            target_pos: Pos::Noun,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Jedinstvjennyj,
        LemmaPos::Adjective,
        Source::Affix {
            base: LemmaId::Jedinstvo,
            rule: "-jenn-",
            target_pos: Pos::Adjective,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Dvojstvjennyj,
        LemmaPos::Adjective,
        Source::Affix {
            base: LemmaId::Dvojstvo,
            rule: "-jenn-",
            target_pos: Pos::Adjective,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Mnozzstvjennyj,
        LemmaPos::Adjective,
        Source::Affix {
            base: LemmaId::Mnozzstvo,
            rule: "-jenn-",
            target_pos: Pos::Adjective,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Polnostj,
        LemmaPos::Noun,
        Source::Affix {
            base: LemmaId::Poln,
            rule: "-ostj",
            target_pos: Pos::Noun,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Tocznostj,
        LemmaPos::Noun,
        Source::Affix {
            base: LemmaId::Toczen,
            rule: "-ostj",
            target_pos: Pos::Noun,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Czastostj,
        LemmaPos::Noun,
        Source::Affix {
            base: LemmaId::Czast,
            rule: "-ostj",
            target_pos: Pos::Noun,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Sootvit,
        LemmaPos::Noun,
        Source::Affix {
            base: LemmaId::Otvit,
            rule: "so-",
            target_pos: Pos::Noun,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Sootvitstvo,
        LemmaPos::Noun,
        Source::Affix {
            base: LemmaId::Sootvit,
            rule: "-stvo",
            target_pos: Pos::Noun,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Koliczstvo,
        LemmaPos::Noun,
        Source::Affix {
            base: LemmaId::Kolik,
            rule: "-stvo",
            target_pos: Pos::Noun,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Koliczstvnyj,
        LemmaPos::Adjective,
        Source::Affix {
            base: LemmaId::Koliczstvo,
            rule: "-n-",
            target_pos: Pos::Adjective,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Porjadkovyj,
        LemmaPos::Adjective,
        Source::Affix {
            base: LemmaId::Porjadok,
            rule: "-ov-",
            target_pos: Pos::Adjective,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Rodstvo,
        LemmaPos::Noun,
        Source::Affix {
            base: LemmaId::Rod,
            rule: "-stvo",
            target_pos: Pos::Noun,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Rodstvjennyj,
        LemmaPos::Adjective,
        Source::Affix {
            base: LemmaId::Rodstvo,
            rule: "-jenn-",
            target_pos: Pos::Adjective,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Svidjetjelj,
        LemmaPos::Noun,
        Source::Affix {
            base: LemmaId::Svidjetj,
            rule: "-tjelj",
            target_pos: Pos::Noun,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Svidjetjelstvo,
        LemmaPos::Noun,
        Source::Affix {
            base: LemmaId::Svidjetj,
            rule: "-tjeljstvo",
            target_pos: Pos::Noun,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Dokazatjelstvo,
        LemmaPos::Noun,
        Source::Affix {
            base: LemmaId::Dokazatj,
            rule: "-tjeljstvo",
            target_pos: Pos::Noun,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Znaczenije,
        LemmaPos::Noun,
        Source::Affix {
            base: LemmaId::Znaczitj,
            rule: "-nije",
            target_pos: Pos::Noun,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Sdjerzzanije,
        LemmaPos::Noun,
        Source::Affix {
            base: LemmaId::Sdjerzzatj,
            rule: "-nije",
            target_pos: Pos::Noun,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Stojanije,
        LemmaPos::Noun,
        Source::Affix {
            base: LemmaId::Stojatj,
            rule: "-nije",
            target_pos: Pos::Noun,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Sostojanije,
        LemmaPos::Noun,
        Source::Affix {
            base: LemmaId::Stojanije,
            rule: "so-",
            target_pos: Pos::Noun,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Razstojatj,
        LemmaPos::Verb,
        Source::Affix {
            base: LemmaId::Stojatj,
            rule: "raz-",
            target_pos: Pos::Verb,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Razstojanije,
        LemmaPos::Noun,
        Source::Affix {
            base: LemmaId::Razstojatj,
            rule: "-nije",
            target_pos: Pos::Noun,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Sovpadanije,
        LemmaPos::Noun,
        Source::Affix {
            base: LemmaId::Sovpadatj,
            rule: "-nije",
            target_pos: Pos::Noun,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Otricanije,
        LemmaPos::Noun,
        Source::Affix {
            base: LemmaId::Otricatj,
            rule: "-nije",
            target_pos: Pos::Noun,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Vyrazzenije,
        LemmaPos::Noun,
        Source::Affix {
            base: LemmaId::Vyrazitj,
            rule: "-nije",
            target_pos: Pos::Noun,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Pojanije,
        LemmaPos::Noun,
        Source::Affix {
            base: LemmaId::Pojatj,
            rule: "-nije",
            target_pos: Pos::Noun,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Udaritj,
        LemmaPos::Verb,
        Source::Affix {
            base: LemmaId::Udar,
            rule: "-i-",
            target_pos: Pos::Verb,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Udarjenije,
        LemmaPos::Noun,
        Source::Affix {
            base: LemmaId::Udaritj,
            rule: "-nije",
            target_pos: Pos::Noun,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Udarnyj,
        LemmaPos::Adjective,
        Source::Affix {
            base: LemmaId::Udar,
            rule: "-n-",
            target_pos: Pos::Adjective,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Pridskazanije,
        LemmaPos::Noun,
        Source::Affix {
            base: LemmaId::Pridskazatj,
            rule: "-nije",
            target_pos: Pos::Noun,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Zajmanije,
        LemmaPos::Noun,
        Source::Affix {
            base: LemmaId::Zajmatj,
            rule: "-nije",
            target_pos: Pos::Noun,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Mistoimjenjje,
        LemmaPos::Noun,
        Source::Compound {
            left: LemmaId::Misto,
            right: LemmaId::Imjenjje,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Mjezzdomjet,
        LemmaPos::Noun,
        Source::Compound {
            left: LemmaId::Mjezzda,
            right: LemmaId::Mjet,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Czislitj,
        LemmaPos::Verb,
        Source::Affix {
            base: LemmaId::Czislo,
            rule: "-i-",
            target_pos: Pos::Verb,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Pjerjeczislitj,
        LemmaPos::Verb,
        Source::Affix {
            base: LemmaId::Czislitj,
            rule: "pjerje-",
            target_pos: Pos::Verb,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Pjerjeczisljenije,
        LemmaPos::Noun,
        Source::Affix {
            base: LemmaId::Pjerjeczislitj,
            rule: "-nije",
            target_pos: Pos::Noun,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Czislitjelj,
        LemmaPos::Noun,
        Source::Affix {
            base: LemmaId::Czislitj,
            rule: "-tjelj",
            target_pos: Pos::Noun,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Czislitjelnyj,
        LemmaPos::Adjective,
        Source::Affix {
            base: LemmaId::Czislitjelj,
            rule: "-n-",
            target_pos: Pos::Adjective,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Prilagatj,
        LemmaPos::Verb,
        Source::Affix {
            base: LemmaId::Lagatj,
            rule: "pri-",
            target_pos: Pos::Verb,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Prilagatjelj,
        LemmaPos::Noun,
        Source::Affix {
            base: LemmaId::Prilagatj,
            rule: "-tjelj",
            target_pos: Pos::Noun,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Prilagatjelnyj,
        LemmaPos::Adjective,
        Source::Affix {
            base: LemmaId::Prilagatjelj,
            rule: "-n-",
            target_pos: Pos::Adjective,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Suszczestvitj,
        LemmaPos::Verb,
        Source::Affix {
            base: LemmaId::Suszczestvo,
            rule: "-i-",
            target_pos: Pos::Verb,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Suszczestvitjelj,
        LemmaPos::Noun,
        Source::Affix {
            base: LemmaId::Suszczestvitj,
            rule: "-tjelj",
            target_pos: Pos::Noun,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Suszczestvitjelnyj,
        LemmaPos::Adjective,
        Source::Affix {
            base: LemmaId::Suszczestvitjelj,
            rule: "-n-",
            target_pos: Pos::Adjective,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Imjenitjelj,
        LemmaPos::Noun,
        Source::Affix {
            base: LemmaId::Imjenitj,
            rule: "-tjelj",
            target_pos: Pos::Noun,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Imjenitjelnyj,
        LemmaPos::Adjective,
        Source::Affix {
            base: LemmaId::Imjenitjelj,
            rule: "-n-",
            target_pos: Pos::Adjective,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Zvatjelj,
        LemmaPos::Noun,
        Source::Affix {
            base: LemmaId::Zvatj,
            rule: "-tjelj",
            target_pos: Pos::Noun,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Zvatjelnyj,
        LemmaPos::Adjective,
        Source::Affix {
            base: LemmaId::Zvatjelj,
            rule: "-n-",
            target_pos: Pos::Adjective,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Vinitjelj,
        LemmaPos::Noun,
        Source::Affix {
            base: LemmaId::Vinitj,
            rule: "-tjelj",
            target_pos: Pos::Noun,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Vinitjelnyj,
        LemmaPos::Adjective,
        Source::Affix {
            base: LemmaId::Vinitjelj,
            rule: "-n-",
            target_pos: Pos::Adjective,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Roditjelj,
        LemmaPos::Noun,
        Source::Affix {
            base: LemmaId::Roditj,
            rule: "-tjelj",
            target_pos: Pos::Noun,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Roditjelnyj,
        LemmaPos::Adjective,
        Source::Affix {
            base: LemmaId::Roditjelj,
            rule: "-n-",
            target_pos: Pos::Adjective,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Datjelj,
        LemmaPos::Noun,
        Source::Affix {
            base: LemmaId::Datj,
            rule: "-tjelj",
            target_pos: Pos::Noun,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Datjelnyj,
        LemmaPos::Adjective,
        Source::Affix {
            base: LemmaId::Datjelj,
            rule: "-n-",
            target_pos: Pos::Adjective,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Tvoritjelj,
        LemmaPos::Noun,
        Source::Affix {
            base: LemmaId::Tvoritj,
            rule: "-tjelj",
            target_pos: Pos::Noun,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Tvoritjelnyj,
        LemmaPos::Adjective,
        Source::Affix {
            base: LemmaId::Tvoritjelj,
            rule: "-n-",
            target_pos: Pos::Adjective,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Mistnyj,
        LemmaPos::Adjective,
        Source::Affix {
            base: LemmaId::Misto,
            rule: "-n-",
            target_pos: Pos::Adjective,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Povjelitjelj,
        LemmaPos::Noun,
        Source::Affix {
            base: LemmaId::Povjelitj,
            rule: "-tjelj",
            target_pos: Pos::Noun,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Povjelitjelnyj,
        LemmaPos::Adjective,
        Source::Affix {
            base: LemmaId::Povjelitjelj,
            rule: "-n-",
            target_pos: Pos::Adjective,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Ukazatjelj,
        LemmaPos::Noun,
        Source::Affix {
            base: LemmaId::Ukazatj,
            rule: "-tjelj",
            target_pos: Pos::Noun,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Ukazatjelnyj,
        LemmaPos::Adjective,
        Source::Affix {
            base: LemmaId::Ukazatjelj,
            rule: "-n-",
            target_pos: Pos::Adjective,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Sravnitjelj,
        LemmaPos::Noun,
        Source::Affix {
            base: LemmaId::Sravnitj,
            rule: "-tjelj",
            target_pos: Pos::Noun,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Sravnitjelnyj,
        LemmaPos::Adjective,
        Source::Affix {
            base: LemmaId::Sravnitjelj,
            rule: "-n-",
            target_pos: Pos::Adjective,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Otnositjelj,
        LemmaPos::Noun,
        Source::Affix {
            base: LemmaId::Otnositj,
            rule: "-tjelj",
            target_pos: Pos::Noun,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Otnositjelnyj,
        LemmaPos::Adjective,
        Source::Affix {
            base: LemmaId::Otnositjelj,
            rule: "-n-",
            target_pos: Pos::Adjective,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Vratnyj,
        LemmaPos::Adjective,
        Source::Participle {
            verb: LemmaId::Obratitj,
            kind: ParticipleKind::PastPassive,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Sovratnyj,
        LemmaPos::Adjective,
        Source::Participle {
            verb: LemmaId::Vratitj,
            kind: ParticipleKind::PastPassive,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Muzzskij,
        LemmaPos::Adjective,
        Source::Affix {
            base: LemmaId::Muzzj,
            rule: "-sk-",
            target_pos: Pos::Adjective,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Zzenskij,
        LemmaPos::Adjective,
        Source::Affix {
            base: LemmaId::Zzena,
            rule: "-sk-",
            target_pos: Pos::Adjective,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Srjednyj,
        LemmaPos::Adjective,
        Source::Affix {
            base: LemmaId::Srjeda,
            rule: "-n-",
            target_pos: Pos::Adjective,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Licznyc,
        LemmaPos::Adjective,
        Source::Affix {
            base: LemmaId::Lico,
            rule: "-n-",
            target_pos: Pos::Adjective,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Slovnyj,
        LemmaPos::Adjective,
        Source::Affix {
            base: LemmaId::Slovo,
            rule: "-n-",
            target_pos: Pos::Adjective,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Slovarnyj,
        LemmaPos::Adjective,
        Source::Affix {
            base: LemmaId::Slovarj,
            rule: "-n-",
            target_pos: Pos::Adjective,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Zvukovyj,
        LemmaPos::Adjective,
        Source::Affix {
            base: LemmaId::Zvuk,
            rule: "-ov-",
            target_pos: Pos::Adjective,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Konjecznyj,
        LemmaPos::Adjective,
        Source::Affix {
            base: LemmaId::Konjec,
            rule: "-n-",
            target_pos: Pos::Adjective,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Vhodnyj,
        LemmaPos::Adjective,
        Source::Affix {
            base: LemmaId::Vhod,
            rule: "-n-",
            target_pos: Pos::Adjective,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Zapasnyj,
        LemmaPos::Adjective,
        Source::Affix {
            base: LemmaId::Zapas,
            rule: "-n-",
            target_pos: Pos::Adjective,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Uslovnyj,
        LemmaPos::Adjective,
        Source::Affix {
            base: LemmaId::Uslov,
            rule: "-n-",
            target_pos: Pos::Adjective,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Pravilnyj,
        LemmaPos::Adjective,
        Source::Affix {
            base: LemmaId::Pravilo,
            rule: "-n-",
            target_pos: Pos::Adjective,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Formnyj,
        LemmaPos::Adjective,
        Source::Affix {
            base: LemmaId::Forma,
            rule: "-n-",
            target_pos: Pos::Adjective,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Normnyj,
        LemmaPos::Adjective,
        Source::Affix {
            base: LemmaId::Norma,
            rule: "-n-",
            target_pos: Pos::Adjective,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Citacijnyj,
        LemmaPos::Adjective,
        Source::Affix {
            base: LemmaId::Citacija,
            rule: "-n-",
            target_pos: Pos::Adjective,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Kontekstnyj,
        LemmaPos::Adjective,
        Source::Affix {
            base: LemmaId::Kontekst,
            rule: "-n-",
            target_pos: Pos::Adjective,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Morfemnyj,
        LemmaPos::Adjective,
        Source::Affix {
            base: LemmaId::Morfema,
            rule: "-n-",
            target_pos: Pos::Adjective,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Fonetiknyj,
        LemmaPos::Adjective,
        Source::Affix {
            base: LemmaId::Fonetika,
            rule: "-n-",
            target_pos: Pos::Adjective,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Ortografinyj,
        LemmaPos::Adjective,
        Source::Affix {
            base: LemmaId::Ortografija,
            rule: "-n-",
            target_pos: Pos::Adjective,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Tipologiskij,
        LemmaPos::Adjective,
        Source::Affix {
            base: LemmaId::Tipologija,
            rule: "-sk-",
            target_pos: Pos::Adjective,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Sinodnyj,
        LemmaPos::Adjective,
        Source::Affix {
            base: LemmaId::Sinod,
            rule: "-n-",
            target_pos: Pos::Adjective,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Autonomnyj,
        LemmaPos::Adjective,
        Source::Affix {
            base: LemmaId::Autonom,
            rule: "-n-",
            target_pos: Pos::Adjective,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Paralelnyj,
        LemmaPos::Adjective,
        Source::Affix {
            base: LemmaId::Paralel,
            rule: "-n-",
            target_pos: Pos::Adjective,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Klasiknyj,
        LemmaPos::Adjective,
        Source::Affix {
            base: LemmaId::Klasik,
            rule: "-n-",
            target_pos: Pos::Adjective,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Dvumir,
        LemmaPos::Noun,
        Source::Compound {
            left: LemmaId::Dva,
            right: LemmaId::Mir,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Dvumirnyj,
        LemmaPos::Adjective,
        Source::Affix {
            base: LemmaId::Dvumir,
            rule: "-n-",
            target_pos: Pos::Adjective,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Sprjazzenije,
        LemmaPos::Noun,
        Source::Psl("*sъpręženьje"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Naklonitj,
        LemmaPos::Verb,
        Source::Affix {
            base: LemmaId::Klonitj,
            rule: "na-",
            target_pos: Pos::Verb,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Naklonjenije,
        LemmaPos::Noun,
        Source::Affix {
            base: LemmaId::Naklonitj,
            rule: "-nije",
            target_pos: Pos::Noun,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Vyravnitj,
        LemmaPos::Verb,
        Source::Affix {
            base: LemmaId::Ravnitj,
            rule: "vy-",
            target_pos: Pos::Verb,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Vyravnjenije,
        LemmaPos::Noun,
        Source::Affix {
            base: LemmaId::Vyravnitj,
            rule: "-nije",
            target_pos: Pos::Noun,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Jasnjenije,
        LemmaPos::Noun,
        Source::Affix {
            base: LemmaId::Jasnitj,
            rule: "-nije",
            target_pos: Pos::Noun,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Czastnyj,
        LemmaPos::Noun,
        Source::Psl("*pričęstьje"),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Ord1,
        LemmaPos::Adjective,
        Source::Ordinal(1),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Ord2,
        LemmaPos::Adjective,
        Source::Ordinal(2),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Ord3,
        LemmaPos::Adjective,
        Source::Ordinal(3),
        Mark::Inherit,
    ),
    spec(
        LemmaId::Najdobryj,
        LemmaPos::Adjective,
        Source::Degree {
            base: LemmaId::Dobr,
            superlative: true,
        },
        Mark::Inherit,
    ),
    // --- Jazyki ---
    spec(
        LemmaId::Rusinskij,
        LemmaPos::Adjective,
        Source::Affix {
            base: LemmaId::Rusin,
            rule: "-sk-",
            target_pos: Pos::Adjective,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Russkij,
        LemmaPos::Adjective,
        Source::Affix {
            base: LemmaId::Rusj,
            rule: "-sk-",
            target_pos: Pos::Adjective,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Ukrajinskij,
        LemmaPos::Adjective,
        Source::Affix {
            base: LemmaId::Ukrajina,
            rule: "-sk-",
            target_pos: Pos::Adjective,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Bilorusskij,
        LemmaPos::Adjective,
        Source::Compound {
            left: LemmaId::Bil,
            right: LemmaId::Russkij,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Polskij,
        LemmaPos::Adjective,
        Source::Affix {
            base: LemmaId::Polje,
            rule: "-sk-",
            target_pos: Pos::Adjective,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Bolgarskij,
        LemmaPos::Adjective,
        Source::Affix {
            base: LemmaId::Bolgar,
            rule: "-sk-",
            target_pos: Pos::Adjective,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Czehskij,
        LemmaPos::Adjective,
        Source::Affix {
            base: LemmaId::Czeh,
            rule: "-sk-",
            target_pos: Pos::Adjective,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Horvatskij,
        LemmaPos::Adjective,
        Source::Affix {
            base: LemmaId::Horvat,
            rule: "-sk-",
            target_pos: Pos::Adjective,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Sjerbohorvatskij,
        LemmaPos::Adjective,
        Source::Compound {
            left: LemmaId::Sjerb,
            right: LemmaId::Horvatskij,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Angliskij,
        LemmaPos::Adjective,
        Source::Affix {
            base: LemmaId::Anglia,
            rule: "-sk-",
            target_pos: Pos::Adjective,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Latinskij,
        LemmaPos::Adjective,
        Source::Affix {
            base: LemmaId::Latin,
            rule: "-sk-",
            target_pos: Pos::Adjective,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Grekskij,
        LemmaPos::Adjective,
        Source::Affix {
            base: LemmaId::Grek,
            rule: "-sk-",
            target_pos: Pos::Adjective,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Starogrekskij,
        LemmaPos::Adjective,
        Source::Compound {
            left: LemmaId::Star,
            right: LemmaId::Grekskij,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Starorusskij,
        LemmaPos::Adjective,
        Source::Compound {
            left: LemmaId::Star,
            right: LemmaId::Russkij,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Slovinskij,
        LemmaPos::Adjective,
        Source::Affix {
            base: LemmaId::Slovin,
            rule: "-sk-",
            target_pos: Pos::Adjective,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Praslovinskij,
        LemmaPos::Adjective,
        Source::Affix {
            base: LemmaId::Slovinskij,
            rule: "pra-",
            target_pos: Pos::Adjective,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Cjerkovjeslovinskij,
        LemmaPos::Adjective,
        Source::Compound {
            left: LemmaId::Cjerkovj,
            right: LemmaId::Slovinskij,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Starocjerkovjeslovinskij,
        LemmaPos::Adjective,
        Source::Compound {
            left: LemmaId::Star,
            right: LemmaId::Cjerkovjeslovinskij,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Baltikoslovinskij,
        LemmaPos::Adjective,
        Source::Compound {
            left: LemmaId::Baltik,
            right: LemmaId::Slovinskij,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Prabaltikoslovinskij,
        LemmaPos::Adjective,
        Source::Affix {
            base: LemmaId::Baltikoslovinskij,
            rule: "pra-",
            target_pos: Pos::Adjective,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Europskij,
        LemmaPos::Adjective,
        Source::Affix {
            base: LemmaId::Europa,
            rule: "-sk-",
            target_pos: Pos::Adjective,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Indoeuropskij,
        LemmaPos::Adjective,
        Source::Compound {
            left: LemmaId::Ind,
            right: LemmaId::Europskij,
        },
        Mark::Inherit,
    ),
    spec(
        LemmaId::Praindoeuropskij,
        LemmaPos::Adjective,
        Source::Affix {
            base: LemmaId::Indoeuropskij,
            rule: "pra-",
            target_pos: Pos::Adjective,
        },
        Mark::Inherit,
    ),
];

/// Vspomogatjeljnaja funkcija dlja zapisi `LemmaSpec` v `LEMMAS`.
const fn spec(id: LemmaId, pos: LemmaPos, source: Source, mark: Mark) -> LemmaSpec {
    LemmaSpec {
        id,
        pos,
        source,
        mark,
    }
}

/// Nahodit specifikaciju slovogo po `LemmaId`.
pub fn find_spec(id: LemmaId) -> LemmaSpec {
    LEMMAS
        .iter()
        .copied()
        .find(|s| s.id == id)
        .unwrap_or_else(|| panic!("njeobjavlennoje slovo: {id:?}"))
}

/// Pjerjevodit `LemmaPos` v `slovnik_ling::Pos` dlja `generate_word_family`.
fn to_ling_pos(pos: LemmaPos) -> Pos {
    match pos {
        LemmaPos::Noun => Pos::Noun,
        LemmaPos::Adjective => Pos::Adjective,
        LemmaPos::Verb => Pos::Verb,
        LemmaPos::Invariable => Pos::Adverb,
    }
}

/// Ubirajet okonczanije polnogo prilagatjeljnogo (`-yj`/`-ij`), cztoby poluczitj
/// osnovu dlja `ruthenian_core::adjective`.
fn adj_stem(word: &str) -> String {
    let bare = word.trim_end_matches('\'').to_ascii_lowercase();
    if let Some(stem) = bare.strip_suffix("yj").or_else(|| bare.strip_suffix("ij"))
        && stem.chars().any(|c| "aeiouy".contains(c))
    {
        return stem.to_owned();
    }
    bare
}

/// Prilagajet znak citatnoj formy §2.1 k czistomu vyvodu istocznikogo.
fn apply_mark(raw: &str, pos: LemmaPos, mark: Mark) -> String {
    if pos == LemmaPos::Adjective {
        return adj_stem(raw);
    }
    let mut s = raw.to_owned();
    match mark {
        Mark::Inherit => s,
        Mark::Inanimate => {
            if let Some(first) = s.get_mut(..1) {
                first.make_ascii_lowercase();
            }
            s
        }
        Mark::Animate => {
            if let Some(first) = s.get_mut(..1) {
                first.make_ascii_uppercase();
            }
            s
        }
        Mark::Marked => {
            if !s.ends_with('\'') {
                s.push('\'');
            }
            s
        }
    }
}

/// Vyvodit odino slovo po jego pravilam i vozvraszczajet `ResolvedLemma`.
pub fn resolve_lemma(id: LemmaId) -> ResolvedLemma {
    let sp = find_spec(id);
    let (base_form, psl_trace) = match sp.source {
        Source::Psl(proto) => {
            let trace = derive_psl(proto);
            (trace.output.clone(), Some(trace))
        }
        Source::PslOcs(proto) => {
            let trace = derive_psl(proto);
            let doublet = generate_ocs_doublet(&trace.output);
            assert!(
                doublet.eligible,
                "knizznyj dubljet nje jest dostupjen dlja {proto} ({})",
                trace.output
            );
            (doublet.learned, Some(trace))
        }
        Source::Latin {
            lemma,
            genitive,
            pos,
        } => (adapt_latin(lemma, genitive, pos).ruthenian, None),
        Source::Greek { lemma, pos } => (adapt_greek(lemma, pos).ruthenian, None),
        Source::Sanskrit { lemma, pos } => (adapt_sanskrit(lemma, pos).ruthenian, None),
        Source::Modern { spelling, pos } => (adapt_modern_ipa("", spelling, pos).ruthenian, None),
        Source::Affix {
            base,
            rule,
            target_pos,
        } => {
            let parent = resolve_lemma(base);
            let parent_input = if parent.spec.pos == LemmaPos::Adjective {
                ruthenian_core::adjective(
                    &parent.citation,
                    ruthenian_core::Case::Nominative,
                    ruthenian_core::Number::Singular,
                    ruthenian_core::Gender::Masculine,
                    ruthenian_core::Animacy::Inanimate,
                )
            } else {
                parent.citation.clone()
            };
            let family = generate_word_family(&parent_input, to_ling_pos(parent.spec.pos));
            let derived = family
                .into_iter()
                .find(|d| d.rule == rule && d.pos == target_pos)
                .unwrap_or_else(|| {
                    panic!(
                        "affiks `{rule}` ({target_pos:?}) nje jest naidjen dlja {:?} (`{parent_input}`)",
                        base
                    )
                });
            (derived.word, None)
        }
        Source::Compound { left, right } => {
            let l = resolve_lemma(left);
            let r = resolve_lemma(right);
            let r_word = if r.spec.pos == LemmaPos::Adjective {
                ruthenian_core::adjective(
                    &r.citation,
                    ruthenian_core::Case::Nominative,
                    ruthenian_core::Number::Singular,
                    ruthenian_core::Gender::Masculine,
                    ruthenian_core::Animacy::Inanimate,
                )
            } else {
                r.citation
            };
            (compound(&l.citation, &r_word), None)
        }
        Source::Participle { verb, kind } => {
            let v = resolve_lemma(verb);
            let stem = match kind {
                ParticipleKind::PresentActive => present_active_participle(v.citation.as_str()),
                ParticipleKind::PastActive => past_active_participle(v.citation.as_str()),
                ParticipleKind::PresentPassive => present_passive_participle(v.citation.as_str()),
                ParticipleKind::PastPassive => past_passive_participle(v.citation.as_str()),
            };
            (stem, None)
        }
        Source::Ordinal(n) => (ordinal(n), None),
        Source::Degree {
            base,
            superlative: is_sup,
        } => {
            let b = resolve_lemma(base);
            let form = if is_sup {
                superlative(&b.citation)
            } else {
                comparative(&b.citation)
            };
            (form, None)
        }
    };
    let citation = apply_mark(&base_form, sp.pos, sp.mark);
    ResolvedLemma {
        spec: sp,
        base_form,
        citation,
        psl_trace,
    }
}

/// Vyvodit vsje objavljenyje slova po porjadoku v `LEMMAS`.
pub fn all_lemmas() -> Vec<ResolvedLemma> {
    LEMMAS.iter().map(|s| resolve_lemma(s.id)).collect()
}

/// Slovarj intjerfjejsogo kak [`ruthenian_ast::Lexicon`] dlja tipizirovannogo drjevogo rjeczi.
#[derive(Debug, Clone, Copy, Default)]
pub struct SlovnikLexicon;

impl ruthenian_ast::Lexicon for SlovnikLexicon {
    type Id = LemmaId;

    fn resolve(&self, id: Self::Id) -> ruthenian_ast::Lexeme {
        let resolved = resolve_lemma(id);
        let pos = match resolved.spec.pos {
            LemmaPos::Noun => Pos::Noun,
            LemmaPos::Adjective => Pos::Adjective,
            LemmaPos::Verb => Pos::Verb,
            LemmaPos::Invariable => Pos::Other,
        };
        let mut lex = match pos {
            Pos::Noun => ruthenian_ast::Lexeme::noun(resolved.citation),
            Pos::Adjective => ruthenian_ast::Lexeme::adj(resolved.citation),
            Pos::Verb => ruthenian_ast::Lexeme::verb(resolved.citation),
            _ => ruthenian_ast::Lexeme::invariable(resolved.citation),
        };
        if matches!(resolved.spec.source, Source::Psl(_))
            && slovnik_phonology::is_eligible_for_ocs_doublet(&lex.lemma)
        {
            let dbl = slovnik_phonology::generate_ocs_doublet(&lex.lemma);
            if dbl.learned != lex.lemma {
                lex = lex.with_ocs_doublet(dbl.learned);
            }
        }
        lex
    }
}
