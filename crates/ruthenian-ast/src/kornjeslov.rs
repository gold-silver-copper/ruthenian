//! Kornjeslov: zakrytoje jadro diagnosticzeskih korjenjev dlja ocjenki rusinskogo jazykogo.
//!
//! Ni odin rusinskij korjenj nje jest napisan ot ruki: kazzdyj vyvoditsja iz etimonogo
//! (`Psl`, `Latin`, `Greek`, `Sanskrit`, `Modern`) czerjez `slovnik_phonology`, a jego
//! slovoobrazovatjeljnoje drjevo i kliczevyje formy sklonjenijego strojatsja czerjez
//! `slovnik_ling::derive` i `ruthenian_core`.

use crate::{Pos, feature};
use ruthenian_core::{
    self as r, Animacy, Case, Gender, Number, Person, Sti, VerbLemma, fallback::is_unreadable,
};
use ruthenian_orthography::{Ruthenian, to_cyrillic};
use serde::{Deserialize, Serialize};
use slovnik_ling::{DeriveStep, derive_chain, generate_word_family};
use slovnik_phonology::{
    DerivationStep, adapt_greek, adapt_latin, adapt_modern_ipa, adapt_sanskrit, derive_psl,
    derive_psl_ablate, generate_ocs_doublet, sound_law_label,
};

/// Znak citatnoj formy §2.1 dlja praslavjanskogo korjenjego.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum RootMark {
    /// Bjez dopolnitjeljnogo znakogo.
    None,
    /// Oduszevljennostj: zaglavnaja pjervaja bukva (`Drug`).
    Animate,
    /// Konjecznyj znak citaty `'` (`sluga'`, `noczj'`, `kostj'`).
    Marked,
}

/// Istocznik vyvodogo odinogo korjenjego.
#[derive(Clone, Copy, Debug)]
enum RootOrigin {
    /// Praslavjanskij etimon §2.6.
    Psl {
        /// Praslavjanskaja rekonstrukcija.
        proto: &'static str,
        /// Znak citaty §2.1.
        mark: RootMark,
        /// Skrytyj soglasnyj dlja glagolov na `-sti`.
        hidden_stem: Option<char>,
    },
    /// Latinskoje knizznoje zaimstvovanije §12.3.
    Latin {
        /// Imjenitjeljnyj padjezz.
        lemma: &'static str,
        /// Roditjeljnyj padjezz, jesli nuzzen.
        genitive: Option<&'static str>,
        /// Podskazka czasti rjeczi dlja `adapt_latin`.
        pos_hint: &'static str,
    },
    /// Grjeczeskoje knizznoje zaimstvovanije §12.3.
    Greek {
        /// Grjeczeskaja forma.
        lemma: &'static str,
        /// Podskazka czasti rjeczi.
        pos_hint: &'static str,
    },
    /// Sanskritskij puristskij sloj §12.3.
    Sanskrit {
        /// Osnova v zapisi `IAST`.
        iast: &'static str,
        /// Podskazka czasti rjeczi.
        pos_hint: &'static str,
    },
    /// Novoje mjezzdunarodnoje zaimstvovanije §12.3.
    Modern {
        /// Kod jazykogo istocznikogo (`en`, `fr`, `de`, `it`).
        lang: &'static str,
        /// Napisanije istocznikogo.
        spelling: &'static str,
        /// Foneticzeskaja zapisj `IPA`.
        ipa: &'static str,
        /// Podskazka czasti rjeczi.
        pos_hint: &'static str,
    },
}

/// Opisuje odin diagnosticzeskij korjenj.
#[derive(Clone, Copy, Debug)]
struct RootSpec {
    /// Postojannyj kljucz korjenjego.
    id: &'static str,
    /// Osj ocjenki jazykogo (`yat`, `additive`, `pleophony`, ...).
    axis: &'static str,
    /// Czastj rjeczi.
    pos: Pos,
    /// Istocznik vyvodogo.
    origin: RootOrigin,
    /// Primjer mnogoszagovoj cjepoczki slovoobrazovanijego.
    chain: &'static [(&'static str, Pos)],
}

/// Opisuje odinu osj ocjenki jazykogo.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct KornjeslovAxis {
    /// Kljucz osi.
    pub id: String,
    /// Nazvanije osi po-rusinski.
    pub title_qru: String,
    /// Kratkoje pojasnjenije po-rusinski.
    pub desc_qru: String,
}

/// Sootvjetstvije v rodstvjennom ili ishodnom jazyci.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SisterForm {
    /// Kod jazykogo (`ru`, `uk`, `pl`, `cu`, `la`, `grc`, `sa`, `en`, ...).
    pub lang: String,
    /// Forma v tom jazyci.
    pub form: String,
}

/// Odin szag vyvodogo korjenjego s nazvanijem pravilogo.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RuleStep {
    /// Mashinnoje nazvanije pravilogo.
    pub rule: String,
    /// Rusinskoje nazvanije pravilogo.
    pub label_qru: String,
    /// Forma do pravilogo.
    pub before: String,
    /// Forma po pravili.
    pub after: String,
    /// Mozzno li otkljuczitj sje pravilo v protivofakticzeskom opyti.
    pub ablatable: bool,
}

/// Odina diagnosticzeskaja forma slovoizmjenjenijego.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct InflectionCell {
    /// Kratkaja mjetka jaczejki (`Rod.Jed`, `Otl.Jed`, `Mjest.Jed`, ...).
    pub label: String,
    /// Gotovaja rusinskaja forma.
    pub form: String,
}

/// Odino proizvodnoje slovo iz drjeva korjenjego.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DerivativeItem {
    /// Gotovoje proizvodnoje slovo.
    pub word: String,
    /// Czastj rjeczi.
    #[serde(with = "feature")]
    pub pos: Pos,
    /// Primjenjennoje pravilo (`-nik`, `pjerje-`, ...).
    pub rule: String,
    /// Stupjenj vyvodogo (`1`, `2`, `3`, ...).
    pub step: usize,
}

/// Polnaja kartoczka odinogo diagnosticzeskogo korjenjego.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct KornjeslovEntry {
    /// Postojannyj kljucz.
    pub id: String,
    /// Osj ocjenki.
    pub axis: String,
    /// Czastj rjeczi.
    #[serde(with = "feature")]
    pub pos: Pos,
    /// Kod jazykogo istocznikogo.
    pub source_lang: String,
    /// Zapisj etimonogo istocznikogo.
    pub source_etymon: String,
    /// Gotovaja rusinskaja citatnaja forma latinicej.
    pub ruthenian: String,
    /// Gotovaja rusinskaja forma kirillicej.
    pub cyrillic: String,
    /// Knizznyj dubljet §2.6a, jesli jest.
    pub ocs_doublet: Option<String>,
    /// Jest li dostupjen protivofakticzeskij opyt otkljuczenijego zakonov.
    pub ablatable: bool,
    /// Prjeczina iskljuczenijego, jesli korjenj jest v tablici `psl_overrides`.
    pub override_reason: Option<String>,
    /// Sootvjetstvija v drugih jazykah.
    pub sisters: Vec<SisterForm>,
    /// Poszagovyj sljed pravil.
    pub steps: Vec<RuleStep>,
    /// Kljuczevyje formy sklonjenijego ili sprjazzenijego.
    pub inflections: Vec<InflectionCell>,
    /// Proizvodnyje slova (§8.1–§8.5).
    pub derivatives: Vec<DerivativeItem>,
    /// Mnogoszagovaja cjepoczka slovoobrazovanijego.
    pub chain: Vec<DerivativeItem>,
}

/// Polnyj otvjet kataloga diagnosticzeskih korjenjev.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct KornjeslovShowcase {
    /// Vosmjer osi ocjenki jazykogo.
    pub axes: Vec<KornjeslovAxis>,
    /// Vsje diagnosticzeskije korjeni.
    pub entries: Vec<KornjeslovEntry>,
}

/// Rjezuljtat protivofakticzeskogo otkljuczenijego zvukovyh zakonov na odinom korjenji.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct KornjeslovAblation {
    /// Kljucz korjenjego.
    pub id: String,
    /// Otkljuczennyje zakony.
    pub skipped: Vec<String>,
    /// Ishodnaja rusinskaja forma.
    pub baseline: String,
    /// Novaja forma bjez vybranyh zakonov.
    pub ablated: String,
    /// Novaja forma kirillicej.
    pub cyrillic: String,
    /// Izmjenila li sja forma.
    pub changed: bool,
    /// Poszagovyj sljed novogo vyvodogo.
    pub steps: Vec<RuleStep>,
    /// Novyje formy slovoizmjenjenijego.
    pub inflections: Vec<InflectionCell>,
    /// Novoje drjevo proizvodnyh slovov.
    pub derivatives: Vec<DerivativeItem>,
}

/// Vosmjer osi ocjenki rusinskogo jazykogo.
const AXES: &[(&str, &str, &str)] = &[
    (
        "yat",
        "Jatj *e -> je v korjenjah, -i v okonczanijah (§2.6, §3.2)",
        "Korjennyj jatj *e -> je (ljes, svjet, vjera, rjeka, snjeg, cvjet, svjetcza) pri imjennyh okonczanijah na -i (domi, ruci)",
    ),
    (
        "additive",
        "Additivnyje *tj / *dj -> tcz / dzz i -kti / -gti (§2.6, §7.3)",
        "Sohranjenije t/d v korjenji, soczetanija szcz/zzdzz, -czj v imjenah i -kti/-gti v glagolah (pjekti, mogti)",
    ),
    (
        "pleophony",
        "Polnoglasije i knizznyje dubljety (§2.6a)",
        "Vostocznoslavjanskoje -oro-/-olo-/-jerje- rjadom so starocjerkovnoslavjanskim",
    ),
    (
        "nasal_jer",
        "Nosovyje, jery, plavnyje i *dl/*tl (§2.6)",
        "Zakon Gavlikogo, *o/*e -> u/ja, uproszczenije *dl/*tl i vtoraja palatalizacija",
    ),
    (
        "morphology",
        "Sklonjenije, otlozznyj, dvojstvjennoje i -sti (§3–§7)",
        "Kljuczevyje paradigmy: -ogo/-a/-i, ruci/nozi, znaki citaty i skrytyje osnovy",
    ),
    (
        "classical",
        "Latinskije i grjeczeskije zaimstvovanija (§12.3)",
        "Prjamoje zaimstvovanije s tvjerdym e i kosvjennoj osnovoj (-cija, -tet, -izm)",
    ),
    (
        "sanskrit",
        "Sanskritskij puristskij sloj (§12.3)",
        "Knizznoje slovoobrazovanije iz sanskrita (-stvo, -ostj', -o, -a)",
    ),
    (
        "modern",
        "Novyje mjezzdunarodnyje zaimstvovanija (§12.3)",
        "Sklonjajemyje glasnyje zaimstvovanija (mjetro), -cija, glagoly i prilagatjeljnyje",
    ),
];

/// Vspomogatjeljnyj konstruktor praslavjanskogo korjenjego.
const fn psl(
    id: &'static str,
    axis: &'static str,
    pos: Pos,
    proto: &'static str,
    mark: RootMark,
    hidden_stem: Option<char>,
    chain: &'static [(&'static str, Pos)],
) -> RootSpec {
    RootSpec {
        id,
        axis,
        pos,
        origin: RootOrigin::Psl {
            proto,
            mark,
            hidden_stem,
        },
        chain,
    }
}

/// Polnyj spisok 60 diagnosticzeskih korjenjev.
const ROOTS: &[RootSpec] = &[
    // 1. Yat *ě -> i & exceptions (7)
    psl(
        "yat_lis",
        "yat",
        Pos::Noun,
        "*lěsъ",
        RootMark::None,
        None,
        &[("-n-", Pos::Adjective), ("-ostj", Pos::Noun)],
    ),
    psl(
        "yat_svit",
        "yat",
        Pos::Noun,
        "*světъ",
        RootMark::None,
        None,
        &[
            ("-i-", Pos::Verb),
            ("pro-", Pos::Verb),
            ("-nije", Pos::Noun),
        ],
    ),
    psl("yat_vira", "yat", Pos::Noun, "*věra", RootMark::None, None, &[]),
    psl(
        "yat_vidjetj",
        "yat",
        Pos::Verb,
        "*viděti",
        RootMark::None,
        None,
        &[("pjerje-", Pos::Verb), ("-nije", Pos::Noun)],
    ),
    psl(
        "yat_svjetcza",
        "yat",
        Pos::Noun,
        "*svěťa",
        RootMark::None,
        None,
        &[],
    ),
    psl("yat_rika", "yat", Pos::Noun, "*rěka", RootMark::None, None, &[]),
    psl("yat_snig", "yat", Pos::Noun, "*sněgъ", RootMark::None, None, &[]),
    // 2. Additive *tj/*dj -> tcz/dzz & clusters (6)
    psl(
        "add_mjedzza",
        "additive",
        Pos::Noun,
        "*medja",
        RootMark::None,
        None,
        &[],
    ),
    psl(
        "add_puszcza",
        "additive",
        Pos::Noun,
        "*pustja",
        RootMark::None,
        None,
        &[],
    ),
    psl(
        "add_dozzdzzj",
        "additive",
        Pos::Noun,
        "*dъzdjь",
        RootMark::None,
        None,
        &[],
    ),
    psl(
        "add_noczj",
        "additive",
        Pos::Noun,
        "*noťь",
        RootMark::Marked,
        None,
        &[("-n-", Pos::Adjective)],
    ),
    psl(
        "add_pjeczj",
        "additive",
        Pos::Verb,
        "*pekti",
        RootMark::None,
        None,
        &[],
    ),
    psl(
        "add_hotjetj",
        "additive",
        Pos::Verb,
        "*xotěti",
        RootMark::None,
        None,
        &[],
    ),
    // 3. Pleophony & OCS doublets (8)
    psl(
        "pleo_golova",
        "pleophony",
        Pos::Noun,
        "*golvà",
        RootMark::None,
        None,
        &[("-n-", Pos::Adjective)],
    ),
    psl(
        "pleo_gorod",
        "pleophony",
        Pos::Noun,
        "*gordъ",
        RootMark::None,
        None,
        &[("-sk-", Pos::Adjective), ("-ostj", Pos::Noun)],
    ),
    psl(
        "pleo_moloko",
        "pleophony",
        Pos::Noun,
        "*melkò",
        RootMark::None,
        None,
        &[],
    ),
    psl(
        "pleo_bjerjeg",
        "pleophony",
        Pos::Noun,
        "*bergъ",
        RootMark::None,
        None,
        &[],
    ),
    psl(
        "pleo_djerjevo",
        "pleophony",
        Pos::Noun,
        "*dervo",
        RootMark::None,
        None,
        &[],
    ),
    psl(
        "pleo_vorota",
        "pleophony",
        Pos::Noun,
        "*vorta",
        RootMark::None,
        None,
        &[],
    ),
    psl(
        "pleo_odin",
        "pleophony",
        Pos::Noun,
        "*edinъ",
        RootMark::None,
        None,
        &[],
    ),
    psl(
        "pleo_oljenj",
        "pleophony",
        Pos::Noun,
        "*elenь",
        RootMark::Animate,
        None,
        &[],
    ),
    // 4. Nasals, jers, liquids, simplifications (8)
    psl(
        "nj_ruka",
        "nasal_jer",
        Pos::Noun,
        "*rǫka",
        RootMark::None,
        None,
        &[("-n-", Pos::Adjective)],
    ),
    psl(
        "nj_pjatj",
        "nasal_jer",
        Pos::Noun,
        "*pętь",
        RootMark::Marked,
        None,
        &[],
    ),
    psl(
        "nj_mylo",
        "nasal_jer",
        Pos::Noun,
        "*mydlo",
        RootMark::None,
        None,
        &[],
    ),
    psl(
        "nj_son",
        "nasal_jer",
        Pos::Noun,
        "*sъnъ",
        RootMark::None,
        None,
        &[],
    ),
    psl(
        "nj_djenj",
        "nasal_jer",
        Pos::Noun,
        "*dьnь",
        RootMark::None,
        None,
        &[],
    ),
    psl(
        "nj_cvit",
        "nasal_jer",
        Pos::Noun,
        "*květъ",
        RootMark::None,
        None,
        &[],
    ),
    psl(
        "nj_gorlo",
        "nasal_jer",
        Pos::Noun,
        "*gъrdlo",
        RootMark::None,
        None,
        &[],
    ),
    psl(
        "nj_volk",
        "nasal_jer",
        Pos::Noun,
        "*vьlkъ",
        RootMark::Animate,
        None,
        &[],
    ),
    // 5. Morphological signature roots (10)
    psl(
        "morph_dom",
        "morphology",
        Pos::Noun,
        "*domъ",
        RootMark::None,
        None,
        &[("-n-", Pos::Adjective), ("nje-", Pos::Adjective)],
    ),
    psl(
        "morph_noga",
        "morphology",
        Pos::Noun,
        "*noga",
        RootMark::None,
        None,
        &[],
    ),
    psl(
        "morph_sluga",
        "morphology",
        Pos::Noun,
        "*sluga",
        RootMark::Marked,
        None,
        &[],
    ),
    psl(
        "morph_kostj",
        "morphology",
        Pos::Noun,
        "*kostь",
        RootMark::Marked,
        None,
        &[],
    ),
    psl(
        "morph_drug",
        "morphology",
        Pos::Noun,
        "*drugъ",
        RootMark::Animate,
        None,
        &[("-sk-", Pos::Adjective)],
    ),
    psl(
        "morph_pasti_d",
        "morphology",
        Pos::Verb,
        "*pasti",
        RootMark::None,
        Some('d'),
        &[("vy-", Pos::Verb)],
    ),
    psl(
        "morph_pasti_s",
        "morphology",
        Pos::Verb,
        "*pasti",
        RootMark::None,
        Some('s'),
        &[],
    ),
    psl(
        "morph_njesti",
        "morphology",
        Pos::Verb,
        "*nesti",
        RootMark::None,
        None,
        &[("pjerje-", Pos::Verb)],
    ),
    psl(
        "morph_moczj",
        "morphology",
        Pos::Verb,
        "*mogti",
        RootMark::None,
        None,
        &[],
    ),
    psl(
        "morph_bytj",
        "morphology",
        Pos::Verb,
        "*byti",
        RootMark::None,
        None,
        &[],
    ),
    // 6. Classical loans: Latin & Ancient Greek (10)
    RootSpec {
        id: "cls_natio",
        axis: "classical",
        pos: Pos::Noun,
        origin: RootOrigin::Latin {
            lemma: "natio",
            genitive: Some("nationis"),
            pos_hint: "noun",
        },
        chain: &[],
    },
    RootSpec {
        id: "cls_universitas",
        axis: "classical",
        pos: Pos::Noun,
        origin: RootOrigin::Latin {
            lemma: "universitas",
            genitive: Some("universitatis"),
            pos_hint: "noun",
        },
        chain: &[("-sk-", Pos::Adjective)],
    },
    RootSpec {
        id: "cls_museum",
        axis: "classical",
        pos: Pos::Noun,
        origin: RootOrigin::Latin {
            lemma: "museum",
            genitive: None,
            pos_hint: "noun",
        },
        chain: &[],
    },
    RootSpec {
        id: "cls_circus",
        axis: "classical",
        pos: Pos::Noun,
        origin: RootOrigin::Latin {
            lemma: "circus",
            genitive: None,
            pos_hint: "noun",
        },
        chain: &[],
    },
    RootSpec {
        id: "cls_doctor",
        axis: "classical",
        pos: Pos::Noun,
        origin: RootOrigin::Latin {
            lemma: "doctor",
            genitive: Some("doctoris"),
            pos_hint: "noun anim",
        },
        chain: &[("-sk-", Pos::Adjective)],
    },
    RootSpec {
        id: "cls_forma",
        axis: "classical",
        pos: Pos::Noun,
        origin: RootOrigin::Latin {
            lemma: "forma",
            genitive: None,
            pos_hint: "noun",
        },
        chain: &[],
    },
    RootSpec {
        id: "cls_philosophia",
        axis: "classical",
        pos: Pos::Noun,
        origin: RootOrigin::Greek {
            lemma: "φιλοσοφία",
            pos_hint: "noun",
        },
        chain: &[],
    },
    RootSpec {
        id: "cls_organismos",
        axis: "classical",
        pos: Pos::Noun,
        origin: RootOrigin::Greek {
            lemma: "ὀργανισμός",
            pos_hint: "noun",
        },
        chain: &[],
    },
    RootSpec {
        id: "cls_poietes",
        axis: "classical",
        pos: Pos::Noun,
        origin: RootOrigin::Greek {
            lemma: "ποιητής",
            pos_hint: "noun anim",
        },
        chain: &[],
    },
    RootSpec {
        id: "cls_demokratia",
        axis: "classical",
        pos: Pos::Noun,
        origin: RootOrigin::Greek {
            lemma: "δημοκρατία",
            pos_hint: "noun",
        },
        chain: &[],
    },
    // 7. Sanskrit purist layer (5)
    RootSpec {
        id: "sa_sunyata",
        axis: "sanskrit",
        pos: Pos::Noun,
        origin: RootOrigin::Sanskrit {
            iast: "śūnyatā",
            pos_hint: "noun",
        },
        chain: &[],
    },
    RootSpec {
        id: "sa_tattva",
        axis: "sanskrit",
        pos: Pos::Noun,
        origin: RootOrigin::Sanskrit {
            iast: "tattva",
            pos_hint: "noun",
        },
        chain: &[],
    },
    RootSpec {
        id: "sa_deva",
        axis: "sanskrit",
        pos: Pos::Noun,
        origin: RootOrigin::Sanskrit {
            iast: "deva",
            pos_hint: "noun masc",
        },
        chain: &[],
    },
    RootSpec {
        id: "sa_raja",
        axis: "sanskrit",
        pos: Pos::Noun,
        origin: RootOrigin::Sanskrit {
            iast: "rājā",
            pos_hint: "noun masc",
        },
        chain: &[],
    },
    RootSpec {
        id: "sa_dharma",
        axis: "sanskrit",
        pos: Pos::Noun,
        origin: RootOrigin::Sanskrit {
            iast: "dharma",
            pos_hint: "noun",
        },
        chain: &[],
    },
    // 8. Modern international loans (9)
    RootSpec {
        id: "mod_computer",
        axis: "modern",
        pos: Pos::Noun,
        origin: RootOrigin::Modern {
            lang: "en",
            spelling: "computer",
            ipa: "/kəmˈpjuːtər/",
            pos_hint: "noun",
        },
        chain: &[("-n-", Pos::Adjective)],
    },
    RootSpec {
        id: "mod_station",
        axis: "modern",
        pos: Pos::Noun,
        origin: RootOrigin::Modern {
            lang: "en",
            spelling: "station",
            ipa: "/ˈsteɪʃən/",
            pos_hint: "noun",
        },
        chain: &[],
    },
    RootSpec {
        id: "mod_metro",
        axis: "modern",
        pos: Pos::Noun,
        origin: RootOrigin::Modern {
            lang: "fr",
            spelling: "métro",
            ipa: "",
            pos_hint: "noun",
        },
        chain: &[],
    },
    RootSpec {
        id: "mod_marketing",
        axis: "modern",
        pos: Pos::Noun,
        origin: RootOrigin::Modern {
            lang: "en",
            spelling: "marketing",
            ipa: "/ˈmɑːrkɪtɪŋ/",
            pos_hint: "noun",
        },
        chain: &[],
    },
    RootSpec {
        id: "mod_pizza",
        axis: "modern",
        pos: Pos::Noun,
        origin: RootOrigin::Modern {
            lang: "it",
            spelling: "pizza",
            ipa: "",
            pos_hint: "noun",
        },
        chain: &[],
    },
    RootSpec {
        id: "mod_hacker",
        axis: "modern",
        pos: Pos::Noun,
        origin: RootOrigin::Modern {
            lang: "en",
            spelling: "hacker",
            ipa: "",
            pos_hint: "noun anim",
        },
        chain: &[],
    },
    RootSpec {
        id: "mod_simplify",
        axis: "modern",
        pos: Pos::Verb,
        origin: RootOrigin::Modern {
            lang: "en",
            spelling: "simplify",
            ipa: "",
            pos_hint: "verb",
        },
        chain: &[("-nije", Pos::Noun)],
    },
    RootSpec {
        id: "mod_logical",
        axis: "modern",
        pos: Pos::Adjective,
        origin: RootOrigin::Modern {
            lang: "en",
            spelling: "logical",
            ipa: "lɒdʒɪkəl",
            pos_hint: "adj",
        },
        chain: &[("-ostj", Pos::Noun)],
    },
    RootSpec {
        id: "mod_oxygenate",
        axis: "modern",
        pos: Pos::Verb,
        origin: RootOrigin::Modern {
            lang: "en",
            spelling: "oxygenate",
            ipa: "ɒksɪdʒəneɪt",
            pos_hint: "verb",
        },
        chain: &[],
    },
];

/// Prilagajet znak citaty §2.1 k gotovoj formi.
fn apply_mark(mut word: String, mark: RootMark) -> String {
    match mark {
        RootMark::None => word,
        RootMark::Animate => {
            if let Some(c) = word.get_mut(..1) {
                c.make_ascii_uppercase();
            }
            word
        }
        RootMark::Marked => {
            if !word.ends_with('\'') {
                word.push('\'');
            }
            word
        }
    }
}

/// Pjerjevodit rusinskoje slovo v kirilicu czerjez `ruthenian_orthography`.
fn to_cyr(word: &str) -> String {
    Ruthenian::parse(word.trim_end_matches('\''))
        .map_or_else(|_| word.to_owned(), |w| to_cyrillic(&w).as_str().to_owned())
}

/// Pjerjevodit szagi praslavjanskogo vyvodogo v `RuleStep`.
fn psl_steps(steps: &[DerivationStep]) -> Vec<RuleStep> {
    steps
        .iter()
        .map(|s| RuleStep {
            rule: s.rule.clone(),
            label_qru: sound_law_label(&s.rule).to_owned(),
            before: s.before.clone(),
            after: s.after.clone(),
            ablatable: !s.rule.starts_with("render_") && !s.rule.starts_with("clean_"),
        })
        .collect()
}

/// Pjerjevodit szagi zaimstvovanijego v `RuleStep`.
fn loan_steps(steps: &[DerivationStep], summary: &str) -> Vec<RuleStep> {
    let mut out: Vec<RuleStep> = steps
        .iter()
        .map(|s| RuleStep {
            rule: s.rule.clone(),
            label_qru: format!("Zaimstvovanije ({})", s.rule),
            before: s.before.clone(),
            after: s.after.clone(),
            ablatable: false,
        })
        .collect();
    if out.is_empty() && !summary.is_empty() {
        out.push(RuleStep {
            rule: "loan_rule".into(),
            label_qru: "Zaimstvovanije (§12.3)".into(),
            before: String::new(),
            after: summary.into(),
            ablatable: false,
        });
    }
    out
}

/// Strojit kljuczevyje formy sklonjenijego ili sprjazzenijego dlja ocjenki korjenjego.
fn diagnostic_inflections(word: &str, pos: Pos, hidden: Option<char>) -> Vec<InflectionCell> {
    let mut out = Vec::new();
    let mut push = |label: &str, form: String| {
        if !form.is_empty() && !is_unreadable(&form) {
            out.push(InflectionCell {
                label: label.into(),
                form,
            });
        }
    };
    match pos {
        Pos::Noun => {
            push("Im.Jed", r::noun(word, Case::Nominative, Number::Singular));
            push("Rod.Jed", r::noun(word, Case::Genitive, Number::Singular));
            push("Otl.Jed", r::noun(word, Case::Ablative, Number::Singular));
            push("Mjest.Jed", r::noun(word, Case::Locative, Number::Singular));
            push("Im.Dv", r::noun(word, Case::Nominative, Number::Dual));
        }
        Pos::Verb => {
            let vl = match hidden.and_then(|c| Sti::try_from(c).ok()) {
                Some(stem) => VerbLemma::Sti(word, stem),
                None => VerbLemma::Citation(word),
            };
            let is_bytj = word == "bytj";
            push("Inf.", r::infinitive(vl));
            push(
                "1.Jed",
                if is_bytj {
                    r::bytj(Person::First, Number::Singular)
                } else {
                    r::verb(vl, Person::First, Number::Singular)
                },
            );
            push(
                "3.Jed",
                if is_bytj {
                    r::bytj(Person::Third, Number::Singular)
                } else {
                    r::verb(vl, Person::Third, Number::Singular)
                },
            );
            push("Pov.2", r::imperative(vl, Person::Second, Number::Singular));
            push(
                "Prosz.M",
                r::l_participle(vl, Gender::Masculine, Number::Singular),
            );
        }
        Pos::Adjective => {
            let bare = word.trim_end_matches('\'');
            let stem = bare
                .strip_suffix("yj")
                .or_else(|| bare.strip_suffix("ij"))
                .unwrap_or(bare);
            push(
                "Poln.M",
                r::adjective(
                    stem,
                    Case::Nominative,
                    Number::Singular,
                    Gender::Masculine,
                    Animacy::Inanimate,
                ),
            );
            push(
                "Krat.M",
                r::short_adjective(
                    stem,
                    Case::Nominative,
                    Number::Singular,
                    Gender::Masculine,
                    Animacy::Inanimate,
                ),
            );
            push("Sravn.", r::comparative(stem));
            push("Prjev.", r::superlative(stem));
        }
        _ => {}
    }
    out
}

/// Vybirajet do 12 najboleje pokazatjeljnyh proizvodnyh slovov korjenjego.
fn diagnostic_derivatives(word: &str, pos: Pos) -> Vec<DerivativeItem> {
    let all = generate_word_family(word, pos);
    let mut picked = Vec::new();
    let quotas: &[(Pos, usize)] = &[(Pos::Noun, 5), (Pos::Adjective, 4), (Pos::Verb, 3)];
    for &(target, limit) in quotas {
        let mut count = 0usize;
        for d in &all {
            if d.pos == target && count < limit {
                picked.push(DerivativeItem {
                    word: d.word.clone(),
                    pos: d.pos,
                    rule: d.rule.clone(),
                    step: d.step,
                });
                count += 1;
            }
        }
    }
    picked
}

/// Prjamyje potomki praslavjanskih korjenjev, izvljeczennyje iz angliskogo
/// slovarja `Wiktionary` (`ProtoSlavic.jsonl`): starorusinskij (`zle-ort`),
/// russkij (`ru`), ukrainskij (`uk`), bjelorusskij (`be`), poljskij (`pl`) i
/// starocjerkovnoslavjanskij (`cu`).
const WIKTIONARY_PSL_COGNATES: &[(&str, &[(&str, &str)])] = &[
    ("*lěsъ", &[("zle-ort", "лѣсъ"), ("ru", "лес"), ("uk", "ліс"), ("be", "лес"), ("pl", "las"), ("cu", "лѣсъ")]),
    ("*světъ", &[("zle-ort", "свѣтъ"), ("ru", "свет"), ("uk", "світ"), ("be", "свет"), ("pl", "świat"), ("cu", "свѣтъ")]),
    ("*věra", &[("zle-ort", "вѣра"), ("ru", "вера"), ("uk", "віра"), ("be", "вера"), ("pl", "wiara"), ("cu", "вѣра")]),
    ("*viděti", &[("zle-ort", "видѣти"), ("ru", "видеть"), ("uk", "видіти"), ("be", "відзець"), ("pl", "widzieć"), ("cu", "видѣти")]),
    ("*svěťa", &[("zle-ort", "свѣча"), ("ru", "свеча"), ("uk", "свіча"), ("be", "свяча"), ("pl", "świeca"), ("cu", "свѣща")]),
    ("*rěka", &[("ru", "река"), ("uk", "ріка"), ("be", "рака"), ("pl", "rzeka"), ("cu", "рѣка")]),
    ("*sněgъ", &[("zle-ort", "снѣгъ"), ("ru", "снег"), ("uk", "сніг"), ("be", "снег"), ("pl", "śnieg"), ("cu", "снѣгъ")]),
    ("*medja", &[("ru", "межа"), ("uk", "межа"), ("be", "мяжа"), ("pl", "miedza"), ("cu", "межда")]),
    ("*pustja", &[("zle-ort", "пуща"), ("ru", "пуща"), ("uk", "пуща"), ("be", "пушча"), ("pl", "puszcza")]),
    ("*dъzdjь", &[("zle-ort", "дожджъ"), ("ru", "дождь"), ("uk", "дощ"), ("be", "дождж"), ("pl", "deszcz"), ("cu", "дъждь")]),
    ("*noťь", &[("zle-ort", "ночъ"), ("ru", "ночь"), ("uk", "ніч"), ("be", "ноч"), ("pl", "noc"), ("cu", "нощь")]),
    ("*pekti", &[("zle-ort", "печи"), ("ru", "печь"), ("uk", "пекти"), ("be", "пячы"), ("pl", "piec"), ("cu", "пещи")]),
    ("*xotěti", &[("zle-ort", "хотѣти"), ("ru", "хотеть"), ("uk", "хотіти"), ("be", "хацець"), ("pl", "chcieć"), ("cu", "хотѣти")]),
    ("*golvà", &[("zle-ort", "голова"), ("ru", "голова"), ("uk", "голова"), ("be", "галава"), ("pl", "głowa"), ("cu", "глава")]),
    ("*gordъ", &[("zle-ort", "градъ"), ("ru", "город"), ("uk", "город"), ("be", "горад"), ("pl", "gród"), ("cu", "градъ")]),
    ("*melkò", &[("zle-ort", "молоко"), ("ru", "молоко"), ("uk", "молоко"), ("be", "малако"), ("pl", "mleko"), ("cu", "млѣко")]),
    ("*bergъ", &[("zle-ort", "берегъ"), ("ru", "берег"), ("uk", "беріг"), ("be", "бераг"), ("pl", "brzeg"), ("cu", "брѣгъ")]),
    ("*dervo", &[("ru", "дерево"), ("uk", "дерево"), ("be", "дзерава"), ("pl", "drzewo"), ("cu", "дрѣво")]),
    ("*vorta", &[("zle-ort", "ворота"), ("ru", "ворота"), ("uk", "ворота"), ("be", "вароты"), ("pl", "wrota"), ("cu", "врата")]),
    ("*edinъ", &[("zle-ort", "одинъ"), ("ru", "один"), ("uk", "один"), ("be", "адзін"), ("pl", "jeden"), ("cu", "единъ")]),
    ("*elenь", &[("zle-ort", "олень"), ("ru", "олень"), ("uk", "олень"), ("be", "алень"), ("pl", "jeleń"), ("cu", "ѥлень")]),
    ("*rǫka", &[("zle-ort", "рука"), ("ru", "рука"), ("uk", "рука"), ("be", "рука"), ("pl", "ręka"), ("cu", "рѫка")]),
    ("*pętь", &[("zle-ort", "пѧть"), ("ru", "пять"), ("uk", "п'ять"), ("be", "пяць"), ("pl", "pięć"), ("cu", "пѧть")]),
    ("*mydlo", &[("zle-ort", "мыло"), ("ru", "мыло"), ("uk", "мило"), ("be", "мыла"), ("pl", "mydło"), ("cu", "мꙑло")]),
    ("*sъnъ", &[("zle-ort", "сонъ"), ("ru", "сон"), ("uk", "сон"), ("be", "сон"), ("pl", "sen"), ("cu", "сънъ")]),
    ("*dьnь", &[("zle-ort", "день"), ("ru", "день"), ("uk", "день"), ("be", "дзень"), ("pl", "dzień"), ("cu", "дьнь")]),
    ("*květъ", &[("zle-ort", "цвѣтъ"), ("ru", "цвет"), ("uk", "цвіт"), ("be", "цвет"), ("pl", "kwiat"), ("cu", "цвѣтъ")]),
    ("*gъrdlo", &[("ru", "горло"), ("uk", "горло"), ("be", "горла"), ("pl", "gardło"), ("cu", "гръло")]),
    ("*vьlkъ", &[("zle-ort", "вовкъ"), ("ru", "волк"), ("uk", "вовк"), ("be", "воўк"), ("pl", "wilk"), ("cu", "влькъ")]),
    ("*domъ", &[("zle-ort", "домъ"), ("ru", "дом"), ("uk", "дім"), ("be", "дом"), ("pl", "dom"), ("cu", "домъ")]),
    ("*noga", &[("ru", "нога"), ("uk", "нога"), ("be", "нага"), ("pl", "noga"), ("cu", "нога")]),
    ("*sluga", &[("zle-ort", "слуга"), ("ru", "слуга"), ("uk", "слуга"), ("be", "слуга"), ("pl", "sługa"), ("cu", "слоуга")]),
    ("*kostь", &[("zle-ort", "кость"), ("ru", "кость"), ("uk", "кість"), ("be", "косць"), ("pl", "kość"), ("cu", "кость")]),
    ("*drugъ", &[("zle-ort", "другъ"), ("ru", "друг"), ("uk", "друг"), ("be", "друг"), ("pl", "drug"), ("cu", "дроугъ")]),
    ("*pasti", &[("ru", "пасти"), ("uk", "пасти"), ("be", "пасці"), ("pl", "paść"), ("cu", "пасти")]),
    ("*nesti", &[("zle-ort", "нести"), ("ru", "нести"), ("uk", "нести"), ("be", "несці"), ("pl", "nieść"), ("cu", "нести")]),
    ("*mogti", &[("ru", "мочь"), ("uk", "могти"), ("be", "магчы"), ("pl", "móc"), ("cu", "мощи")]),
    ("*byti", &[("zle-ort", "быти"), ("ru", "быть"), ("uk", "бути"), ("be", "быць"), ("pl", "być"), ("cu", "бꙑти")]),
];

/// Zasvjedjetjeljstvovanyje formy rodstvjennyh jazykov iz [`WIKTIONARY_PSL_COGNATES`].
/// Projekcij tu nje jest: kazzdyj praslavjanskij korjenj imit svoju stroku v tablici.
fn psl_sisters(proto: &str) -> Vec<SisterForm> {
    WIKTIONARY_PSL_COGNATES
        .iter()
        .filter(|(p, _)| *p == proto)
        .flat_map(|(_, rows)| *rows)
        .map(|&(lang, form)| SisterForm {
            lang: lang.into(),
            form: form.into(),
        })
        .collect()
}

/// Strojit odinu kartoczku korjenjego iz `RootSpec`.
fn build_entry(spec: &RootSpec) -> KornjeslovEntry {
    let (source_lang, source_etymon, ruthenian, ocs_doublet, ablatable, override_reason, sisters, steps, hidden) =
        match spec.origin {
            RootOrigin::Psl {
                proto,
                mark,
                hidden_stem,
            } => {
                let trace = derive_psl(proto);
                let word = apply_mark(trace.output.clone(), mark);
                let dbl = generate_ocs_doublet(&trace.output);
                let ocs = dbl.eligible.then(|| apply_mark(dbl.learned, mark));
                let sisters = psl_sisters(proto);
                let steps = psl_steps(&trace.steps);
                let ety = match hidden_stem {
                    Some(c) => format!("{proto} ({c}-osnova)"),
                    None => proto.into(),
                };
                (
                    "sla-pro".into(),
                    ety,
                    word,
                    ocs,
                    true,
                    trace.override_reason,
                    sisters,
                    steps,
                    hidden_stem,
                )
            }
            RootOrigin::Latin {
                lemma,
                genitive,
                pos_hint,
            } => {
                let a = adapt_latin(lemma, genitive, pos_hint);
                let ety = match genitive {
                    Some(g) => format!("{lemma} ({g})"),
                    None => lemma.into(),
                };
                let steps = loan_steps(&a.steps, &a.rule_applied);
                let sisters = vec![SisterForm {
                    lang: "la".into(),
                    form: ety.clone(),
                }];
                (
                    "la".into(),
                    ety,
                    a.ruthenian,
                    None,
                    false,
                    None,
                    sisters,
                    steps,
                    None,
                )
            }
            RootOrigin::Greek { lemma, pos_hint } => {
                let a = adapt_greek(lemma, pos_hint);
                let steps = loan_steps(&a.steps, &a.rule_applied);
                let sisters = vec![SisterForm {
                    lang: "grc".into(),
                    form: lemma.into(),
                }];
                (
                    "grc".into(),
                    lemma.into(),
                    a.ruthenian,
                    None,
                    false,
                    None,
                    sisters,
                    steps,
                    None,
                )
            }
            RootOrigin::Sanskrit { iast, pos_hint } => {
                let a = adapt_sanskrit(iast, pos_hint);
                let steps = loan_steps(&a.steps, &a.rule_applied);
                let sisters = vec![SisterForm {
                    lang: "sa".into(),
                    form: iast.into(),
                }];
                (
                    "sa".into(),
                    iast.into(),
                    a.ruthenian,
                    None,
                    false,
                    None,
                    sisters,
                    steps,
                    None,
                )
            }
            RootOrigin::Modern {
                lang,
                spelling,
                ipa,
                pos_hint,
            } => {
                let a = adapt_modern_ipa(ipa, spelling, pos_hint);
                let ety = if ipa.is_empty() {
                    spelling.into()
                } else {
                    format!("{spelling} {ipa}")
                };
                let steps = loan_steps(&a.steps, &a.rule_applied);
                let sisters = vec![SisterForm {
                    lang: lang.into(),
                    form: ety.clone(),
                }];
                (
                    lang.into(),
                    ety,
                    a.ruthenian,
                    None,
                    false,
                    None,
                    sisters,
                    steps,
                    None,
                )
            }
        };

    let cyrillic = to_cyr(&ruthenian);
    let inflections = diagnostic_inflections(&ruthenian, spec.pos, hidden);
    let derivatives = diagnostic_derivatives(&ruthenian, spec.pos);
    let chain_steps: Vec<DeriveStep> = spec
        .chain
        .iter()
        .map(|&(rule, target_pos)| DeriveStep {
            rule: rule.into(),
            target_pos,
        })
        .collect();
    let chain = if chain_steps.is_empty() {
        Vec::new()
    } else {
        derive_chain(&ruthenian, spec.pos, &chain_steps)
            .into_iter()
            .map(|d| DerivativeItem {
                word: d.word,
                pos: d.pos,
                rule: d.rule,
                step: d.step,
            })
            .collect()
    };

    KornjeslovEntry {
        id: spec.id.into(),
        axis: spec.axis.into(),
        pos: spec.pos,
        source_lang,
        source_etymon,
        ruthenian,
        cyrillic,
        ocs_doublet,
        ablatable,
        override_reason,
        sisters,
        steps,
        inflections,
        derivatives,
        chain,
    }
}

/// Strojit polnyj diagnosticzeskij kornjeslov (60 korjenjev po vosmi osjam).
pub fn build_kornjeslov_showcase() -> KornjeslovShowcase {
    let axes = AXES
        .iter()
        .map(|&(id, title, desc)| KornjeslovAxis {
            id: id.into(),
            title_qru: title.into(),
            desc_qru: desc.into(),
        })
        .collect();
    let entries = ROOTS.iter().map(build_entry).collect();
    KornjeslovShowcase { axes, entries }
}

/// Vypolnjajet protivofakticzeskij vyvod praslavjanskogo korjenjego bjez vybranyh zakonov
/// i perescitavajet jego paradigmu i drjevo proizvodnyh slovov.
pub fn ablate_kornjeslov_root(id: &str, skip_laws: &[String]) -> Option<KornjeslovAblation> {
    let spec = ROOTS.iter().find(|r| r.id == id)?;
    let RootOrigin::Psl {
        proto,
        mark,
        hidden_stem,
    } = spec.origin
    else {
        return None;
    };
    let base_trace = derive_psl(proto);
    let baseline = apply_mark(base_trace.output, mark);
    let trace = derive_psl_ablate(proto, skip_laws);
    let ablated = apply_mark(trace.output, mark);
    let cyrillic = to_cyr(&ablated);
    let changed = ablated != baseline;
    let steps = psl_steps(&trace.steps);
    let inflections = diagnostic_inflections(&ablated, spec.pos, hidden_stem);
    let derivatives = diagnostic_derivatives(&ablated, spec.pos);
    Some(KornjeslovAblation {
        id: id.into(),
        skipped: skip_laws.to_vec(),
        baseline,
        ablated,
        cyrillic,
        changed,
        steps,
        inflections,
        derivatives,
    })
}
