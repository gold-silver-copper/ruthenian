//! Slovarj osnovnyh slovov intjerfjejsogo.
//!
//! Kazzdoje slovo jest objavljeno odin raz vmjestje s jego istocznikom:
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

/// Czastj rjeczi objavljenogo slovogo intjerfjejsogo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LemmaPos {
    /// Suszczestvitjeljnoje.
    Noun,
    /// Prilagatjeljnoje (osnova dlja `ruthenian_core::adjective`).
    Adjective,
    /// Glagol (infinitiv dlja `ruthenian_core::verb`).
    Verb,
    /// Njeizmjenjajemyje slova: prjedlog, sojuz, czastica, narjeczije.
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
        /// Priznak czasti rjeczi dlja `adapt_latin`.
        pos: &'static str,
    },
    /// Grjeczeskoje zaimstvovanije czerjez `slovnik_phonology::adapt_greek`.
    Greek {
        /// Grjeczeskaja citatnaja forma.
        lemma: &'static str,
        /// Priznak czasti rjeczi dlja `adapt_greek`.
        pos: &'static str,
    },
    /// Sanskritskoje zaimstvovanije czerjez `slovnik_phonology::adapt_sanskrit`.
    Sanskrit {
        /// Sanskritskaja citatnaja forma v zapisi `IAST`.
        lemma: &'static str,
        /// Priznak czasti rjeczi dlja `adapt_sanskrit`.
        pos: &'static str,
    },
    /// Novoje zaimstvovanije po napisaniju czerjez `adapt_modern_ipa("", spelling, pos)`.
    Modern {
        /// Napisanije istocznikogo.
        spelling: &'static str,
        /// Priznak czasti rjeczi.
        pos: &'static str,
    },
    /// Slovoobrazovanije czerjez `slovnik_ling::generate_word_family`.
    Affix {
        /// Ishodnoje objavlennoje slovo.
        base: LemmaId,
        /// Affiks v zapisi `DerivedWord::rule` (`po-`, `-nije`, `-n-`, `-sk-` i t. d.).
        rule: &'static str,
        /// Czastj rjeczi proizvodnogo slovogo.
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
    /// Czastj rjeczi.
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
    /// Sljed praslavjanskogo vyvodogo, jesli istocznik jest `Psl` ili `PslOcs`.
    pub psl_trace: Option<DerivationTrace>,
}

/// Kratkaja zapisj istocznikogo `Source::Psl`.
const fn psl(proto: &'static str) -> Source {
    Source::Psl(proto)
}
/// Kratkaja zapisj knizznogo dubljetogo `Source::PslOcs`.
const fn ocs(proto: &'static str) -> Source {
    Source::PslOcs(proto)
}
/// Kratkaja zapisj latinskogo zaimstvovanijego bjez kosvjennoj osnovy.
const fn lat(lemma: &'static str, pos: &'static str) -> Source {
    Source::Latin {
        lemma,
        genitive: None,
        pos,
    }
}
/// Kratkaja zapisj latinskogo zaimstvovanijego s roditjeljnym padjezzom.
const fn lat_g(lemma: &'static str, genitive: &'static str, pos: &'static str) -> Source {
    Source::Latin {
        lemma,
        genitive: Some(genitive),
        pos,
    }
}
/// Kratkaja zapisj grjeczeskogo zaimstvovanijego.
const fn grk(lemma: &'static str, pos: &'static str) -> Source {
    Source::Greek { lemma, pos }
}
/// Kratkaja zapisj sanskritskogo zaimstvovanijego.
const fn skt(lemma: &'static str, pos: &'static str) -> Source {
    Source::Sanskrit { lemma, pos }
}
/// Kratkaja zapisj novogo zaimstvovanijego.
const fn modn(spelling: &'static str, pos: &'static str) -> Source {
    Source::Modern { spelling, pos }
}
/// Kratkaja zapisj proizvodnogo slovogo po affiksu.
const fn aff(base: LemmaId, rule: &'static str, target_pos: Pos) -> Source {
    Source::Affix {
        base,
        rule,
        target_pos,
    }
}
/// Kratkaja zapisj slozznogo slovogo.
const fn cmp(left: LemmaId, right: LemmaId) -> Source {
    Source::Compound { left, right }
}
/// Kratkaja zapisj priczastijego ot glagologo.
const fn part(verb: LemmaId, kind: ParticipleKind) -> Source {
    Source::Participle { verb, kind }
}
/// Kratkaja zapisj stjepjeni sravnjenijego.
const fn deg(base: LemmaId, superlative: bool) -> Source {
    Source::Degree { base, superlative }
}

/// Objavljajet [`LemmaId`] i tablicu [`LEMMAS`] iz odinogo istocznikogo.
macro_rules! define_lemmas {
    ( $( $id:ident : $pos:ident = $src:expr $( => $mark:ident )?; )* ) => {
        /// Zakrytyj spisok vsjeh slovov intjerfjejsogo.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub enum LemmaId {
            $(
                #[doc = concat!("Slovo `", stringify!($id), "`.")]
                $id,
            )*
        }

        /// Polnyj spisok vsjeh objavljenyh slovov intjerfjejsogo.
        pub const LEMMAS: &[LemmaSpec] = &[
            $(
                LemmaSpec {
                    id: LemmaId::$id,
                    pos: LemmaPos::$pos,
                    source: $src,
                    mark: define_lemmas!(@mark $($mark)?),
                },
            )*
        ];
    };
    (@mark) => { Mark::Inherit };
    (@mark $mark:ident) => { Mark::$mark };
}

define_lemmas! {
    V: Invariable = psl("*vъ");
    Na: Invariable = psl("*na");
    Po: Invariable = psl("*po");
    Iz: Invariable = psl("*iz");
    Ot: Invariable = psl("*otъ");
    S: Invariable = psl("*sъ");
    K: Invariable = psl("*kъ");
    Bjez: Invariable = psl("*bez");
    Dlja: Invariable = psl("*dlja");
    O: Invariable = psl("*o");
    Pri: Invariable = psl("*pri");
    Do: Invariable = psl("*do");
    I: Invariable = psl("*i");
    Ili: Invariable = psl("*ili");
    A: Invariable = psl("*a");
    Nje: Invariable = psl("*ne");
    Ni: Invariable = psl("*ni");
    Da: Invariable = psl("*da");
    Nit: Invariable = psl("*nětъ");
    Li: Invariable = psl("*li");
    By: Invariable = psl("*by");
    Tu: Invariable = psl("*tu");
    Sdi: Invariable = psl("*sьdě");
    Toljko: Invariable = psl("*tolьko");
    Vmisti: Invariable = psl("*vъměstě");
    Nizze: Invariable = psl("*niže");
    Tako: Invariable = psl("*tako");
    Vjesj: Invariable = psl("*vьsь");
    Slovo: Noun = psl("*slovo");
    Slovnik: Noun = psl("*slovьnikъ");
    Slovarj: Noun = psl("*slovarь");
    Golova: Noun = psl("*golva");
    Glava: Noun = ocs("*golva");
    Strana: Noun = ocs("*storna");
    Statjja: Noun = psl("*statьja");
    Zakon: Noun = psl("*zakonъ");
    Zvuk: Noun = psl("*zъvukъ");
    Pismo: Noun = psl("*pisьmo");
    Padjezz: Noun = psl("*padežъ");
    Czislo: Noun = psl("*čislo");
    Rod: Noun = psl("*rodъ");
    Lico: Noun = psl("*lico");
    Vid: Noun = psl("*vidъ");
    Vrjemja: Noun = ocs("*vermę");
    Misto: Noun = psl("*město");
    Imja: Noun = psl("*imę");
    Imjenjje: Noun = psl("*jьmenьje");
    Glagol: Noun = ocs("*golgolъ");
    Prjedlog: Noun = ocs("*perdъlogъ");
    Juz: Noun = psl("*juzъ");
    Czastj: Noun = psl("*čęstь") => Marked;
    Riczj: Noun = psl("*rěčь") => Marked;
    Osnova: Noun = psl("*osnova");
    Pravilo: Noun = psl("*pravidlo");
    Oszibka: Noun = psl("*ošibъka");
    Sloj: Noun = psl("*slojь");
    Svoboda: Noun = psl("*svoboda");
    Naczalo: Noun = psl("*načędlo");
    Korjenj: Noun = psl("*korenь");
    Kornjeslov: Noun = psl("*korьneslovъ");
    Djerjevo: Noun = psl("*dervo");
    Opyt: Noun = psl("*opytъ");
    Zamitka: Noun = psl("*zamětъka");
    Kniga: Noun = psl("*kъniga");
    Slog: Noun = psl("*sъlogъ");
    Znak: Noun = psl("*znakъ");
    Vis: Noun = psl("*věsъ");
    Klitj: Noun = psl("*klětь") => Marked;
    Pjerjehod: Noun = psl("*perxodъ");
    Pjerjevod: Noun = psl("*pervodъ");
    Svojstvo: Noun = psl("*svojьstvo");
    Polje: Noun = psl("*pole");
    Istok: Noun = psl("*istokъ");
    Obhvat: Noun = psl("*obxvatъ");
    Sbor: Noun = psl("*sъborъ");
    Gruz: Noun = psl("*gruzъ");
    Konjec: Noun = psl("*konьcь");
    Osob: Noun = psl("*osobъ");
    Djenj: Noun = psl("*dьnь");
    Jadro: Noun = psl("*jędro");
    Udar: Noun = psl("*udarъ");
    Opora: Noun = psl("*opora");
    Obraz: Noun = psl("*obrazъ");
    Potomok: Noun = psl("*potomъkъ") => Animate;
    Cjerkovj: Noun = psl("*cьrkъvь") => Marked;
    Svit: Noun = psl("*světъ");
    Lis: Noun = psl("*lěsъ");
    Drug: Noun = psl("*drugъ") => Animate;
    Noczj: Noun = psl("*noťь") => Marked;
    Svjetcza: Noun = psl("*svěťa");
    Muzzj: Noun = psl("*mǫžь");
    Zzena: Noun = psl("*žena");
    Srjeda: Noun = ocs("*serda");
    Poisk: Noun = psl("*poiskъ");
    Rozbor: Noun = psl("*orzborъ");
    Vyvod: Noun = psl("*vyvodъ");
    Zapusk: Noun = psl("*zapuskъ");
    Porjadok: Noun = psl("*porędъkъ");
    Svod: Noun = psl("*sъvodъ");
    Vhod: Noun = psl("*vъxodъ");
    Pridil: Noun = psl("*prědělъ");
    Rozdil: Noun = psl("*orzdělъ");
    Cipj: Noun = psl("*cěpь") => Marked;
    Zapas: Noun = psl("*zapasъ");
    Priznak: Noun = psl("*priznakъ");
    Nariczije: Noun = psl("*narěčije");
    Jazyk: Noun = psl("*językъ");
    Suszczestvo: Noun = psl("*sǫščestvo");
    Jedinstvo: Noun = ocs("*jedinьstvo");
    Dvoj: Noun = psl("*dъvojь");
    Mnog: Noun = psl("*mъnogъ");
    Orudjje: Noun = psl("*orǫdьje");
    Polotno: Noun = psl("*poltьno");
    Oblik: Noun = psl("*oblikъ");
    Spis: Noun = psl("*sъpisъ");
    Zapros: Noun = psl("*zaprosъ");
    Otvit: Noun = psl("*otъvětъ");
    Mira: Noun = psl("*měra");
    Uslov: Noun = psl("*uslovъ");
    Kolik: Noun = psl("*kolikъ");
    Vistj: Noun = psl("*věstь") => Marked;
    Rusin: Noun = psl("*rusinъ");
    Rusj: Noun = psl("*rusь");
    Ukrajina: Noun = psl("*ukrajina");
    Bolgar: Noun = psl("*bъlgarъ");
    Czeh: Noun = psl("*čexъ");
    Sjerb: Noun = psl("*sьrbъ");
    Horvat: Noun = psl("*xъrvatъ");
    Slovin: Noun = psl("*slověnъ");
    Glas: Noun = ocs("*golsъ");
    Pjatj: Noun = psl("*pętь");
    Dva: Noun = psl("*dъva");
    Mir: Noun = psl("*měrъ");
    Rjad: Noun = psl("*rędъ");
    Mjezzda: Noun = psl("*medja");
    Mjet: Noun = psl("*metъ");
    Bytj: Verb = psl("*byti");
    Czitatj: Verb = psl("*čitati");
    Pisatj: Verb = psl("*pisati") => Marked;
    Znatj: Verb = psl("*znati");
    Vidjetj: Verb = psl("*viděti");
    Svidjetj: Verb = psl("*svěděti");
    Iskatj: Verb = psl("*iskati") => Marked;
    Naidti: Verb = psl("*najьti");
    Idti: Verb = psl("*idti");
    Proidti: Verb = psl("*projьti");
    Otkrytj: Verb = psl("*otъkryti");
    Skrytj: Verb = psl("*sъkryti");
    Ostavitj: Verb = psl("*ostaviti");
    Podumatj: Verb = psl("*podumati");
    Oczistitj: Verb = psl("*očistiti");
    Vjesti: Verb = psl("*vesti");
    Vvjesti: Verb = psl("*vъvesti");
    Viritj: Verb = psl("*věriti");
    Strojitj: Verb = psl("*strojiti");
    Bratj: Verb = psl("*bьrati");
    Minitj: Verb = psl("*měniti");
    Pravitj: Verb = psl("*praviti");
    Naruszitj: Verb = psl("*narušiti");
    Dilitj: Verb = psl("*děliti");
    Opridilitj: Verb = psl("*oprěděliti");
    Trjebovatj: Verb = ocs("*terbovati");
    Stojatj: Verb = psl("*stojati");
    Kazatj: Verb = psl("*kazati") => Marked;
    Mititj: Verb = psl("*mětiti");
    Pustitj: Verb = psl("*pustiti");
    Datj: Verb = psl("*dati");
    Davatj: Verb = psl("*davati");
    Zvatj: Verb = psl("*zъvati");
    Vinitj: Verb = psl("*viniti");
    Roditj: Verb = psl("*roditi");
    Tvoritj: Verb = psl("*tvoriti");
    Lagatj: Verb = psl("*lagati");
    Lozzitj: Verb = psl("*ložiti");
    Prjedlozzitj: Verb = ocs("*perdъložiti");
    Klonitj: Verb = psl("*kloniti");
    Ravnitj: Verb = psl("*ravьniti");
    Gruzitj: Verb = psl("*gruziti");
    Ljezzatj: Verb = psl("*ležati");
    Djerzzatj: Verb = psl("*dьržati");
    Sdjerzzatj: Verb = psl("*sъdьržati");
    Znaczitj: Verb = psl("*značiti");
    Szipjetj: Verb = psl("*šipěti");
    Dokazatj: Verb = psl("*dokazati") => Marked;
    Pozzalovatj: Verb = psl("*požalovati");
    Privyszatj: Verb = psl("*prěvyšati");
    Svjerszitj: Verb = psl("*sъvьršiti");
    Ukazatj: Verb = psl("*ukazati") => Marked;
    Otricatj: Verb = psl("*otъricati");
    Sovpadatj: Verb = psl("*sъvъpadati");
    Vkljuczitj: Verb = psl("*vъključiti");
    Vykljuczitj: Verb = psl("*vyključiti");
    Otnositj: Verb = psl("*otnositi");
    Obratitj: Verb = psl("*obratiti");
    Vratitj: Verb = psl("*vratiti");
    Oduszitj: Verb = psl("*odušiti");
    Povjelitj: Verb = psl("*poveliti");
    Sprjaczj: Verb = psl("*sъpręgti");
    Vyrazitj: Verb = psl("*vyraziti");
    Pojatj: Verb = psl("*pojęti");
    Imjenitj: Verb = psl("*jьmeniti");
    Smotritj: Verb = psl("*sъmotriti");
    Jasnitj: Verb = psl("*jasniti");
    Pridskazatj: Verb = psl("*prědsъkazati") => Marked;
    Zajmatj: Verb = psl("*zajьmati");
    Nasljedovatj: Verb = psl("*naslědovati");
    Nasljedovanyj: Adjective = part(LemmaId::Nasljedovatj, ParticipleKind::PastPassive);
    Zajmanyj: Adjective = part(LemmaId::Zajmatj, ParticipleKind::PastPassive);
    Dobr: Adjective = psl("*dobrъ");
    Nov: Adjective = psl("*novъ");
    Star: Adjective = psl("*starъ");
    Blizok: Adjective = psl("*blizъkъ");
    Zziv: Adjective = psl("*živъ");
    Cil: Adjective = psl("*cělъ");
    Poln: Adjective = psl("*pъlnъ");
    Kratok: Adjective = ocs("*kortъkъ");
    Prost: Adjective = psl("*prostъ");
    Czast: Adjective = psl("*čęstъ");
    Bil: Adjective = psl("*bělъ");
    Nuzzen: Adjective = psl("*nužьnъ");
    Dolzzen: Adjective = psl("*dъlžьnъ");
    Toczen: Adjective = psl("*točьnъ");
    Mgnovjen: Adjective = psl("*mьgnovenъ");
    Svrimjen: Adjective = psl("*sъvrěmenъ");
    In: Adjective = psl("*inъ");
    DrugAdj: Adjective = psl("*drugъ");
    Tak: Adjective = psl("*takъ");
    Sluczajen: Adjective = psl("*sъlučajьnъ");
    Vozmozzen: Adjective = psl("*vozmožьnъ");
    Otlozzen: Adjective = psl("*otъložьnъ");
    Knizzen: Adjective = psl("*kъnižьnъ");
    Davjen: Adjective = psl("*davьnъ");
    Sobstvjen: Adjective = psl("*sobstvьnъ");
    Dvojen: Adjective = psl("*dъvojьnъ");
    Jedinczen: Adjective = ocs("*jedinьčьnъ");
    Objeszczj: Adjective = psl("*obьščъ");
    Buduczj: Adjective = psl("*bǫdǫťь");
    Proszedsz: Adjective = part(LemmaId::Proidti, ParticipleKind::PastActive);
    Gotov: Adjective = psl("*gotovъ");
    Virjen: Adjective = psl("*věrьnъ");
    Rozliczen: Adjective = psl("*orzličьnъ");
    Jasjen: Adjective = psl("*jasьnъ");
    Grammatika: Noun = grk("γραμματικά", "noun");
    Tipologija: Noun = grk("τυπολογία", "noun");
    Biblija: Noun = grk("βιβλία", "noun");
    Kolofon: Noun = grk("κολοφών", "noun");
    Fonologija: Noun = grk("φωνολογία", "noun");
    Sintaksis: Noun = grk("σύνταξις", "noun");
    Ortografija: Noun = grk("ὀρθογραφία", "noun");
    Entropija: Noun = grk("ἐντροπία", "noun");
    Etimologija: Noun = grk("ἐτυμολογία", "noun");
    Kategorija: Noun = grk("κατηγορία", "noun");
    Dialektometrija: Noun = grk("διαλεκτομετρία", "noun");
    Sinkretizm: Noun = grk("συγκρητισμός", "noun");
    Sinonim: Noun = grk("συνώνυμος", "noun");
    Grafik: Noun = grk("γραφικός", "noun");
    Stih: Noun = grk("στίχος", "noun");
    Isoglossa: Noun = grk("ἰσόγλωσσα", "noun");
    Kriptografija: Noun = grk("κρυπτογραφία", "noun");
    Fonetika: Noun = grk("φωνητικά", "noun");
    Lemma: Noun = grk("λέμμα", "noun");
    Shema: Noun = grk("σχῆμα", "noun");
    Etimon: Noun = grk("ἔτυμον", "noun");
    Sinod: Noun = grk("σύνοδος", "noun");
    Apostrof: Noun = grk("ἀπόστροφος", "noun");
    Paradigma: Noun = lat("paradigma", "noun");
    Forma: Noun = lat("forma", "noun");
    Klitika: Noun = lat("clitica", "noun");
    Norma: Noun = lat("norma", "noun");
    Tekst: Noun = lat("textus", "noun");
    Kodeks: Noun = lat("codex", "noun");
    Modul: Noun = lat("modulus", "noun");
    Funkcija: Noun = lat("functio", "noun");
    Navigacija: Noun = lat("navigatio", "noun");
    Adaptacija: Noun = lat("adaptatio", "noun");
    Kompilacija: Noun = lat("compilatio", "noun");
    Operacija: Noun = lat("operatio", "noun");
    Koleksifikacija: Noun = lat("colexificatio", "noun");
    Klasifikacija: Noun = lat("classificatio", "noun");
    Realisacija: Noun = lat("realisatio", "noun");
    Kompeticija: Noun = lat("competitio", "noun");
    Konkordacija: Noun = lat("concordatio", "noun");
    Struktura: Noun = lat("structura", "noun");
    Konstanta: Noun = lat("constanta", "noun");
    Tip: Noun = lat("typus", "noun");
    Afiks: Noun = lat("affixus", "noun");
    Morfema: Noun = lat("morphema", "noun");
    Grafema: Noun = lat("graphema", "noun");
    Artikul: Noun = lat("articulus", "noun");
    Metrika: Noun = lat("metrica", "noun");
    Infinitiv: Noun = lat("infinitivus", "noun");
    Kontekst: Noun = lat("contextus", "noun");
    Kompilator: Noun = lat("compilator", "noun");
    Fonotaktika: Noun = lat("phonotactica", "noun");
    Dialekt: Noun = lat("dialectus", "noun");
    Korpus: Noun = lat_g("corpus", "corporis", "noun");
    Klas: Noun = lat_g("classis", "classis", "noun");
    Tabula: Noun = lat("tabula", "noun");
    Karta: Noun = lat("carta", "noun");
    Nacija: Noun = lat("natio", "noun");
    Automaton: Noun = lat("automaton", "noun");
    Komentari: Noun = lat("commentarius", "noun");
    Citacija: Noun = lat("citatio", "noun");
    Autonom: Adjective = lat("autonomus", "adj");
    Paralel: Adjective = lat("parallelus", "adj");
    Klasik: Adjective = lat("classicus", "adj");
    Latin: Adjective = lat("latinus", "adj");
    Grek: Adjective = lat("graecus", "adj");
    Anglia: Noun = lat("anglia", "noun");
    Baltik: Adjective = lat("balticus", "adj");
    Makjedon: Noun = grk("Μακεδών", "noun");
    Slovak: Adjective = lat("slovacus", "adj");
    Ind: Noun = lat("indus", "noun");
    Europa: Noun = lat("europa", "noun");
    Samskrit: Noun = skt("saṃskṛta", "noun");
    Hasz: Noun = modn("hash", "noun");
    Bit: Noun = modn("bit", "noun");
    Rank: Noun = modn("rank", "noun");
    Viki: Noun = modn("wiki", "noun");
    Mjenu: Noun = modn("menu", "noun");
    Makro: Noun = modn("macro", "noun");
    Filtjer: Noun = modn("filter", "noun");
    Oktjet: Noun = modn("octet", "noun");
    Sojuz: Noun = aff(LemmaId::Juz, "so-", Pos::Noun);
    Stranica: Noun = aff(LemmaId::Strana, "-ica", Pos::Noun);
    Glavnyj: Adjective = aff(LemmaId::Glava, "-n-", Pos::Adjective);
    Osobnyj: Adjective = aff(LemmaId::Osob, "-n-", Pos::Adjective);
    Svobodnyj: Adjective = aff(LemmaId::Svoboda, "-n-", Pos::Adjective);
    Slojnyj: Adjective = aff(LemmaId::Sloj, "-n-", Pos::Adjective);
    Pjatislojnyj: Adjective = cmp(LemmaId::Pjatj, LemmaId::Slojnyj);
    Prilozzitj: Verb = aff(LemmaId::Lozzitj, "pri-", Pos::Verb);
    Prilozzenije: Noun = aff(LemmaId::Prilozzitj, "-nije", Pos::Noun);
    Prjedlozzenije: Noun = aff(LemmaId::Prjedlozzitj, "-nije", Pos::Noun);
    Sklonitj: Verb = aff(LemmaId::Klonitj, "s-", Pos::Verb);
    Sklonjenije: Noun = aff(LemmaId::Sklonitj, "-nije", Pos::Noun);
    Sravnitj: Verb = aff(LemmaId::Ravnitj, "s-", Pos::Verb);
    Sravnjenije: Noun = aff(LemmaId::Sravnitj, "-nije", Pos::Noun);
    Znanije: Noun = aff(LemmaId::Znatj, "-nije", Pos::Noun);
    Jazykoznanije: Noun = cmp(LemmaId::Jazyk, LemmaId::Znanije);
    Izminitj: Verb = aff(LemmaId::Minitj, "iz-", Pos::Verb);
    Izminjenije: Noun = aff(LemmaId::Izminitj, "-nije", Pos::Noun);
    Slovoizminjenije: Noun = cmp(LemmaId::Slovo, LemmaId::Izminjenije);
    Obrazovatj: Verb = aff(LemmaId::Obraz, "-ova-", Pos::Verb);
    Obrazovanije: Noun = aff(LemmaId::Obrazovatj, "-nije", Pos::Noun);
    Slovoobrazovanije: Noun = cmp(LemmaId::Slovo, LemmaId::Obrazovanije);
    Izbratj: Verb = aff(LemmaId::Bratj, "iz-", Pos::Verb);
    Izbratyj: Adjective = part(LemmaId::Izbratj, ParticipleKind::PastPassive);
    Zagruzitj: Verb = aff(LemmaId::Gruzitj, "za-", Pos::Verb);
    Vygruzitj: Verb = aff(LemmaId::Gruzitj, "vy-", Pos::Verb);
    Zagruzjenije: Noun = aff(LemmaId::Zagruzitj, "-nije", Pos::Noun);
    Zagruzjenyj: Adjective = part(LemmaId::Zagruzitj, ParticipleKind::PastPassive);
    Proviritj: Verb = aff(LemmaId::Viritj, "pro-", Pos::Verb);
    Provirjenyj: Adjective = part(LemmaId::Proviritj, ParticipleKind::PastPassive);
    Provirjenije: Noun = aff(LemmaId::Proviritj, "-nije", Pos::Noun);
    Postrojitj: Verb = aff(LemmaId::Strojitj, "po-", Pos::Verb);
    Postrojenyj: Adjective = part(LemmaId::Postrojitj, ParticipleKind::PastPassive);
    Rozbratj: Verb = aff(LemmaId::Bratj, "roz-", Pos::Verb);
    Vyvjesti: Verb = aff(LemmaId::Vjesti, "vy-", Pos::Verb);
    Proczitatj: Verb = aff(LemmaId::Czitatj, "pro-", Pos::Verb);
    Proczitanyj: Adjective = part(LemmaId::Proczitatj, ParticipleKind::PastPassive);
    Czitanije: Noun = aff(LemmaId::Czitatj, "-nije", Pos::Noun);
    Napisatj: Verb = aff(LemmaId::Pisatj, "na-", Pos::Verb);
    Napisanije: Noun = aff(LemmaId::Napisatj, "-nije", Pos::Noun);
    Rozdilitj: Verb = aff(LemmaId::Dilitj, "roz-", Pos::Verb);
    Rozdiljenije: Noun = aff(LemmaId::Rozdilitj, "-nije", Pos::Noun);
    Opridiljenije: Noun = aff(LemmaId::Opridilitj, "-nije", Pos::Noun);
    Opridilitjelj: Noun = aff(LemmaId::Opridilitj, "-tjelj", Pos::Noun) => Inanimate;
    Naruszenije: Noun = aff(LemmaId::Naruszitj, "-nije", Pos::Noun);
    Naruszenyj: Adjective = part(LemmaId::Naruszitj, ParticipleKind::PastPassive);
    Soglas: Noun = aff(LemmaId::Glas, "so-", Pos::Noun);
    Soglasovatj: Verb = aff(LemmaId::Soglas, "-ova-", Pos::Verb);
    Soglasovanije: Noun = aff(LemmaId::Soglasovatj, "-nije", Pos::Noun);
    Soglasovanyj: Adjective = part(LemmaId::Soglasovatj, ParticipleKind::PastPassive);
    Upravitj: Verb = aff(LemmaId::Pravitj, "u-", Pos::Verb);
    Upravljenije: Noun = aff(LemmaId::Upravitj, "-nije", Pos::Noun);
    Podljezzatj: Verb = aff(LemmaId::Ljezzatj, "pod-", Pos::Verb);
    Podljezzaszczij: Adjective = part(LemmaId::Podljezzatj, ParticipleKind::PresentActive);
    Szipjaszczij: Adjective = part(LemmaId::Szipjetj, ParticipleKind::PresentActive);
    Naidjenyj: Adjective = part(LemmaId::Naidti, ParticipleKind::PastPassive);
    Pokazatj: Verb = aff(LemmaId::Kazatj, "po-", Pos::Verb) => Marked;
    Pokazanyj: Adjective = part(LemmaId::Pokazatj, ParticipleKind::PastPassive);
    Otmititj: Verb = aff(LemmaId::Mititj, "ot-", Pos::Verb);
    Otmitjenyj: Adjective = part(LemmaId::Otmititj, ParticipleKind::PastPassive);
    Propustitj: Verb = aff(LemmaId::Pustitj, "pro-", Pos::Verb);
    Propustjenyj: Adjective = part(LemmaId::Propustitj, ParticipleKind::PastPassive);
    Davanyj: Adjective = part(LemmaId::Davatj, ParticipleKind::PastPassive);
    Datyj: Adjective = part(LemmaId::Datj, ParticipleKind::PastPassive);
    Svjerszenyj: Adjective = part(LemmaId::Svjerszitj, ParticipleKind::PastPassive);
    Oduszenyj: Adjective = part(LemmaId::Oduszitj, ParticipleKind::PastPassive);
    Njeoduszenyj: Adjective = aff(LemmaId::Oduszenyj, "nje-", Pos::Adjective);
    Njeproszedszij: Adjective = aff(LemmaId::Proszedsz, "nje-", Pos::Adjective);
    Njevozmozzenyj: Adjective = aff(LemmaId::Vozmozzen, "nje-", Pos::Adjective);
    Vistnyj: Adjective = aff(LemmaId::Vistj, "-n-", Pos::Adjective);
    Njeizvistnyj: Adjective = aff(LemmaId::Vistnyj, "nje-", Pos::Adjective);
    Opridiljenyj: Adjective = part(LemmaId::Opridilitj, ParticipleKind::PastPassive);
    Njeopridiljenyj: Adjective = aff(LemmaId::Opridiljenyj, "nje-", Pos::Adjective);
    Czastica: Noun = aff(LemmaId::Czastj, "-ica", Pos::Noun);
    Klitka: Noun = aff(LemmaId::Klitj, "-ka", Pos::Noun);
    Istocznik: Noun = aff(LemmaId::Istok, "-nik", Pos::Noun) => Inanimate;
    Sborka: Noun = aff(LemmaId::Sbor, "-ka", Pos::Noun);
    Svodka: Noun = aff(LemmaId::Svod, "-ka", Pos::Noun);
    Dvojnik: Noun = psl("*dъvojьnikъ");
    Dvojstvo: Noun = psl("*dъvojьstvo");
    Mnozzstvo: Noun = aff(LemmaId::Mnog, "-stvo", Pos::Noun);
    Jedinstvjennyj: Adjective = aff(LemmaId::Jedinstvo, "-jenn-", Pos::Adjective);
    Dvojstvjennyj: Adjective = aff(LemmaId::Dvojstvo, "-jenn-", Pos::Adjective);
    Mnozzstvjennyj: Adjective = aff(LemmaId::Mnozzstvo, "-jenn-", Pos::Adjective);
    Polnostj: Noun = aff(LemmaId::Poln, "-ostj", Pos::Noun);
    Tocznostj: Noun = aff(LemmaId::Toczen, "-ostj", Pos::Noun);
    Czastostj: Noun = aff(LemmaId::Czast, "-ostj", Pos::Noun);
    Sootvit: Noun = aff(LemmaId::Otvit, "so-", Pos::Noun);
    Sootvitstvo: Noun = aff(LemmaId::Sootvit, "-stvo", Pos::Noun);
    Koliczstvo: Noun = aff(LemmaId::Kolik, "-stvo", Pos::Noun);
    Koliczstvnyj: Adjective = aff(LemmaId::Koliczstvo, "-n-", Pos::Adjective);
    Porjadkovyj: Adjective = aff(LemmaId::Porjadok, "-ov-", Pos::Adjective);
    Rodstvo: Noun = aff(LemmaId::Rod, "-stvo", Pos::Noun);
    Rodstvjennyj: Adjective = aff(LemmaId::Rodstvo, "-jenn-", Pos::Adjective);
    Svidjetjelj: Noun = aff(LemmaId::Svidjetj, "-tjelj", Pos::Noun);
    Svidjetjelstvo: Noun = aff(LemmaId::Svidjetj, "-tjeljstvo", Pos::Noun);
    Dokazatjelstvo: Noun = aff(LemmaId::Dokazatj, "-tjeljstvo", Pos::Noun);
    Znaczenije: Noun = aff(LemmaId::Znaczitj, "-nije", Pos::Noun);
    Sdjerzzanije: Noun = aff(LemmaId::Sdjerzzatj, "-nije", Pos::Noun);
    Stojanije: Noun = aff(LemmaId::Stojatj, "-nije", Pos::Noun);
    Sostojanije: Noun = aff(LemmaId::Stojanije, "so-", Pos::Noun);
    Rozstojatj: Verb = aff(LemmaId::Stojatj, "roz-", Pos::Verb);
    Rozstojanije: Noun = aff(LemmaId::Rozstojatj, "-nije", Pos::Noun);
    Sovpadanije: Noun = aff(LemmaId::Sovpadatj, "-nije", Pos::Noun);
    Otricanije: Noun = aff(LemmaId::Otricatj, "-nije", Pos::Noun);
    Vyrazzenije: Noun = aff(LemmaId::Vyrazitj, "-nije", Pos::Noun);
    Pojanije: Noun = aff(LemmaId::Pojatj, "-nije", Pos::Noun);
    Udaritj: Verb = aff(LemmaId::Udar, "-i-", Pos::Verb);
    Udarjenije: Noun = aff(LemmaId::Udaritj, "-nije", Pos::Noun);
    Udarnyj: Adjective = aff(LemmaId::Udar, "-n-", Pos::Adjective);
    Pridskazanije: Noun = aff(LemmaId::Pridskazatj, "-nije", Pos::Noun);
    Zajmanije: Noun = aff(LemmaId::Zajmatj, "-nije", Pos::Noun);
    Mistoimjenjje: Noun = cmp(LemmaId::Misto, LemmaId::Imjenjje);
    Mjezzdomjet: Noun = cmp(LemmaId::Mjezzda, LemmaId::Mjet);
    Czislitj: Verb = aff(LemmaId::Czislo, "-i-", Pos::Verb);
    Pjerjeczislitj: Verb = aff(LemmaId::Czislitj, "pjerje-", Pos::Verb);
    Pjerjeczisljenije: Noun = aff(LemmaId::Pjerjeczislitj, "-nije", Pos::Noun);
    Czislitjelj: Noun = aff(LemmaId::Czislitj, "-tjelj", Pos::Noun);
    Czislitjelnyj: Adjective = aff(LemmaId::Czislitjelj, "-n-", Pos::Adjective);
    Prilagatj: Verb = aff(LemmaId::Lagatj, "pri-", Pos::Verb);
    Prilagatjelj: Noun = aff(LemmaId::Prilagatj, "-tjelj", Pos::Noun);
    Prilagatjelnyj: Adjective = aff(LemmaId::Prilagatjelj, "-n-", Pos::Adjective);
    Suszczestvitj: Verb = aff(LemmaId::Suszczestvo, "-i-", Pos::Verb);
    Suszczestvitjelj: Noun = aff(LemmaId::Suszczestvitj, "-tjelj", Pos::Noun);
    Suszczestvitjelnyj: Adjective = aff(LemmaId::Suszczestvitjelj, "-n-", Pos::Adjective);
    Imjenitjelj: Noun = aff(LemmaId::Imjenitj, "-tjelj", Pos::Noun);
    Imjenitjelnyj: Adjective = aff(LemmaId::Imjenitjelj, "-n-", Pos::Adjective);
    Zvatjelj: Noun = aff(LemmaId::Zvatj, "-tjelj", Pos::Noun);
    Zvatjelnyj: Adjective = aff(LemmaId::Zvatjelj, "-n-", Pos::Adjective);
    Vinitjelj: Noun = aff(LemmaId::Vinitj, "-tjelj", Pos::Noun);
    Vinitjelnyj: Adjective = aff(LemmaId::Vinitjelj, "-n-", Pos::Adjective);
    Roditjelj: Noun = aff(LemmaId::Roditj, "-tjelj", Pos::Noun);
    Roditjelnyj: Adjective = aff(LemmaId::Roditjelj, "-n-", Pos::Adjective);
    Datjelj: Noun = aff(LemmaId::Datj, "-tjelj", Pos::Noun);
    Datjelnyj: Adjective = aff(LemmaId::Datjelj, "-n-", Pos::Adjective);
    Tvoritjelj: Noun = aff(LemmaId::Tvoritj, "-tjelj", Pos::Noun);
    Tvoritjelnyj: Adjective = aff(LemmaId::Tvoritjelj, "-n-", Pos::Adjective);
    Mistnyj: Adjective = aff(LemmaId::Misto, "-n-", Pos::Adjective);
    Povjelitjelj: Noun = aff(LemmaId::Povjelitj, "-tjelj", Pos::Noun);
    Povjelitjelnyj: Adjective = aff(LemmaId::Povjelitjelj, "-n-", Pos::Adjective);
    Ukazatjelj: Noun = aff(LemmaId::Ukazatj, "-tjelj", Pos::Noun);
    Ukazatjelnyj: Adjective = aff(LemmaId::Ukazatjelj, "-n-", Pos::Adjective);
    Sravnitjelj: Noun = aff(LemmaId::Sravnitj, "-tjelj", Pos::Noun);
    Sravnitjelnyj: Adjective = aff(LemmaId::Sravnitjelj, "-n-", Pos::Adjective);
    Otnositjelj: Noun = aff(LemmaId::Otnositj, "-tjelj", Pos::Noun);
    Otnositjelnyj: Adjective = aff(LemmaId::Otnositjelj, "-n-", Pos::Adjective);
    Vratnyj: Adjective = part(LemmaId::Obratitj, ParticipleKind::PastPassive);
    Sovratnyj: Adjective = part(LemmaId::Vratitj, ParticipleKind::PastPassive);
    Muzzskij: Adjective = aff(LemmaId::Muzzj, "-sk-", Pos::Adjective);
    Zzenskij: Adjective = aff(LemmaId::Zzena, "-sk-", Pos::Adjective);
    Srjednyj: Adjective = aff(LemmaId::Srjeda, "-n-", Pos::Adjective);
    Licznyc: Adjective = aff(LemmaId::Lico, "-n-", Pos::Adjective);
    Slovnyj: Adjective = aff(LemmaId::Slovo, "-n-", Pos::Adjective);
    Korjennyj: Adjective = aff(LemmaId::Korjenj, "-n-", Pos::Adjective);
    Slovarnyj: Adjective = aff(LemmaId::Slovarj, "-n-", Pos::Adjective);
    Zvukovyj: Adjective = aff(LemmaId::Zvuk, "-ov-", Pos::Adjective);
    Konjecznyj: Adjective = aff(LemmaId::Konjec, "-n-", Pos::Adjective);
    Vhodnyj: Adjective = aff(LemmaId::Vhod, "-n-", Pos::Adjective);
    Zapasnyj: Adjective = aff(LemmaId::Zapas, "-n-", Pos::Adjective);
    Uslovnyj: Adjective = aff(LemmaId::Uslov, "-n-", Pos::Adjective);
    Pravilnyj: Adjective = aff(LemmaId::Pravilo, "-n-", Pos::Adjective);
    Formnyj: Adjective = aff(LemmaId::Forma, "-n-", Pos::Adjective);
    Normnyj: Adjective = aff(LemmaId::Norma, "-n-", Pos::Adjective);
    Citacijnyj: Adjective = aff(LemmaId::Citacija, "-n-", Pos::Adjective);
    Kontekstnyj: Adjective = aff(LemmaId::Kontekst, "-n-", Pos::Adjective);
    Morfemnyj: Adjective = aff(LemmaId::Morfema, "-n-", Pos::Adjective);
    Fonetiknyj: Adjective = aff(LemmaId::Fonetika, "-n-", Pos::Adjective);
    Ortografinyj: Adjective = aff(LemmaId::Ortografija, "-n-", Pos::Adjective);
    Tipologiskij: Adjective = aff(LemmaId::Tipologija, "-sk-", Pos::Adjective);
    Sinodnyj: Adjective = aff(LemmaId::Sinod, "-n-", Pos::Adjective);
    Autonomnyj: Adjective = aff(LemmaId::Autonom, "-n-", Pos::Adjective);
    Paralelnyj: Adjective = aff(LemmaId::Paralel, "-n-", Pos::Adjective);
    Klasiknyj: Adjective = aff(LemmaId::Klasik, "-n-", Pos::Adjective);
    Dvumir: Noun = cmp(LemmaId::Dva, LemmaId::Mir);
    Dvumirnyj: Adjective = aff(LemmaId::Dvumir, "-n-", Pos::Adjective);
    Sprjazzenije: Noun = psl("*sъpręženьje");
    Naklonitj: Verb = aff(LemmaId::Klonitj, "na-", Pos::Verb);
    Naklonjenije: Noun = aff(LemmaId::Naklonitj, "-nije", Pos::Noun);
    Vyravnitj: Verb = aff(LemmaId::Ravnitj, "vy-", Pos::Verb);
    Vyravnjenije: Noun = aff(LemmaId::Vyravnitj, "-nije", Pos::Noun);
    Jasnjenije: Noun = aff(LemmaId::Jasnitj, "-nije", Pos::Noun);
    Czastnyj: Noun = psl("*pričęstьje");
    Ord1: Adjective = Source::Ordinal(1);
    Ord2: Adjective = Source::Ordinal(2);
    Ord3: Adjective = Source::Ordinal(3);
    Najdobryj: Adjective = deg(LemmaId::Dobr, true);
    Rusinskij: Adjective = aff(LemmaId::Rusin, "-sk-", Pos::Adjective);
    Russkij: Adjective = aff(LemmaId::Rusj, "-sk-", Pos::Adjective);
    Ukrajinskij: Adjective = aff(LemmaId::Ukrajina, "-sk-", Pos::Adjective);
    Bilorusskij: Adjective = cmp(LemmaId::Bil, LemmaId::Russkij);
    Polskij: Adjective = aff(LemmaId::Polje, "-sk-", Pos::Adjective);
    Bolgarskij: Adjective = aff(LemmaId::Bolgar, "-sk-", Pos::Adjective);
    Makjedonskij: Adjective = aff(LemmaId::Makjedon, "-sk-", Pos::Adjective);
    Slovakskij: Adjective = aff(LemmaId::Slovak, "-sk-", Pos::Adjective);
    Czehskij: Adjective = aff(LemmaId::Czeh, "-sk-", Pos::Adjective);
    Horvatskij: Adjective = aff(LemmaId::Horvat, "-sk-", Pos::Adjective);
    Sjerbohorvatskij: Adjective = cmp(LemmaId::Sjerb, LemmaId::Horvatskij);
    Angliskij: Adjective = aff(LemmaId::Anglia, "-sk-", Pos::Adjective);
    Latinskij: Adjective = aff(LemmaId::Latin, "-sk-", Pos::Adjective);
    Grekskij: Adjective = aff(LemmaId::Grek, "-sk-", Pos::Adjective);
    Starogrekskij: Adjective = cmp(LemmaId::Star, LemmaId::Grekskij);
    Starorusskij: Adjective = cmp(LemmaId::Star, LemmaId::Russkij);
    Starorusinskij: Adjective = cmp(LemmaId::Star, LemmaId::Rusinskij);
    Slovinskij: Adjective = aff(LemmaId::Slovin, "-sk-", Pos::Adjective);
    Praslovinskij: Adjective = aff(LemmaId::Slovinskij, "pra-", Pos::Adjective);
    Cjerkovjeslovinskij: Adjective = cmp(LemmaId::Cjerkovj, LemmaId::Slovinskij);
    Starocjerkovjeslovinskij: Adjective = cmp(LemmaId::Star, LemmaId::Cjerkovjeslovinskij);
    Baltikoslovinskij: Adjective = cmp(LemmaId::Baltik, LemmaId::Slovinskij);
    Prabaltikoslovinskij: Adjective = aff(LemmaId::Baltikoslovinskij, "pra-", Pos::Adjective);
    Europskij: Adjective = aff(LemmaId::Europa, "-sk-", Pos::Adjective);
    Indoeuropskij: Adjective = cmp(LemmaId::Ind, LemmaId::Europskij);
    Praindoeuropskij: Adjective = aff(LemmaId::Indoeuropskij, "pra-", Pos::Adjective);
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
