//! Slovoobrazovanije (§8). Modulj strojit produktivnyje slova. Takoje slovo nje
//! vsjegda jest zasvjedjetjeljstvovano. Smysl affiksogo opisyvajet djejstvije nad
//! osnovoj, a nje slovarnoje tolkovanije gotovogo slovogo.
//!
//! # Zaczem jest sjej modulj
//!
//! Porjadok slojev (§12.4) stavit svoje slovo pjerjed grjeko-latinskim
//! zaimstvovanijem. Sjej modulj dajet dlja togo orudije: zakryt i produktivn
//! nabor affiksov. S jim kazzdyj korjenj mogit datj nova slova.
//!
//! Kazzdyj suffiks jest unasljedovan, i kazzdyj jest praviljn. Na szvi djejstvujut
//! toljko palatalizacijy §2.4 i niczto drugoje nje djejstvujet.
//!
//! # Sostav
//!
//! - §8.1, suszczestvitjeljnyje ot glagolom: `DEVERBAL`.
//! - §8.2, suszczestvitjeljnyje ot suszczestvitjeljnym i prilagatjeljnym: `NOMINAL`.
//! - §8.3, prilagatjeljnyje: `ADJECTIVAL`.
//! - §8.4, glagoly: `VERBAL`.
//! - §8.5, pristavki: `VERB_PREFIXES` i `OTHER_PREFIXES`.
//! - §8.6, slovoslozzenije: [`compound`].
//! - Rjad proizvodnyh slovov ot korjenja: [`generate_word_family`].
//! - Vsje slova odinogo korjenja za njeskoljko szagov: [`derive_root`].
//! - Obratnyj putj, rozbor slovogo: [`segment_slavic_word`].
//!
//! # Jeszcze nje v kodi
//!
//! - **Vid po pristavci.** Glagoljnaja pristavka dajet glagolu sovjerszennyj vid
//!   (§7.2). [`DerivedWord`] nje imjejet poljego dlja vidogo.
//! - **`-je-` po `c`.** §8.6 trjebujet `-je-` po mjagkoj ili szipjaszczoj osnovi.
//!   Kod znajet toljko `cz`, `sz`, `zz`; po `c`, `s`, `z` on stavit `-o-`.
//!
//! Czeredovanije glasnyh korjenjego (`nositj` pri `njesti`, `tok` pri `tjekti`)
//! strojit `slovnik_phonology::grade` iz praslavjanskoj formy: zapis `je`
//! skryvajet, byl li tam `*e` ili `*ě`.
use crate::Pos::{self, *};
use ruthenian_core::spelling::{Palatal, join, mutate_present_stem, palatalize};
use ruthenian_core::{Gender, Sti, VerbLemma};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

/// Pravilo oduszevljennosti proizvodnogo suszczestvitjeljnogo (§2.1, §3.7).
#[derive(Clone, Copy, PartialEq, Eq)]
enum DerivedAnimacy {
    /// Vsjegda njeoduszevljennoje slovo (strocznaja pjervaja bukva).
    Inanimate,
    /// Vsjegda oduszevljennoje slovo: djejatjelj ili czelon (vjelikaja pjervaja bukva).
    Animate,
    /// Nasljedujet oduszevljennostj ishodnogo suszczestvitjeljnogo.
    Inherit,
}

/// Suffiks proizvodnogo suszczestvitjeljnogo: forma, pojasnjenije, rod,
/// sklonjenije (§3.2) i pravilo oduszevljennosti (§3.7).
struct NounSuffix {
    /// Sam suffiks bjez divisogo.
    suffix: &'static str,
    /// Anglijskoje pojasnjenije djejstvijego dlja polja `gloss`.
    gloss: &'static str,
    /// Rod proizvodnogo suszczestvitjeljnogo.
    gender: Gender,
    /// Sklonjenije po §3.2 (`1`, `2` ili `3`).
    declension: u8,
    /// Pravilo oduszevljennosti.
    animacy: DerivedAnimacy,
}

/// Suffiksy, izze strojat suszczestvitjeljnoje ot glagola (§8.1). Kazzdaja
/// zapisj hranit suffiks, anglijskoje pojasnjenije, rod, sklonjenije i
/// oduszevljennostj; iz jim kod vyvodit citatnuju formu po §2.1 i §3.2.
///
/// | Suffiks | Smysl | Rod, sklonjenije | Primjer |
/// |---|---|---|---|
/// | `-nije` | djejstvije, otglagoljnoje suszczestvitjeljnoje | srjednij, II | `czitatj` → `czitanije` (`reading`) |
/// | `-tjelj` | djejatjelj (oduszevljenno) | muzzskoj, II | `czitatj` → `Czitatjelj` (`reader`) |
/// | `-tjeljstvo` | zanjatije djejatjeljego | srjednij, II | → `czitatjeljstvo` |
/// | `-tjeljka` | djejatjelj zzenskogo rodogo (oduszevljenno) | zzenskij, I | → `Czitatjeljka` |
/// | `-ba` | djejstvije, konkrjetno | zzenskij, I | `boritj` → `borjba` (`struggle`) |
/// | `-ok` | odnokratnoje djejstvije | muzzskoj, II | `brositj` → `brosok` (`a throw`) |
/// | `-lo` | orudije | srjednij, II | `mytj` → `mylo` (`soap`) |
///
/// `-nije` sja strojit ot proszedszej osnovy i prinimajet jotaciju:
/// `poczitatj` → `poczitanije`, `vidjetj'` → `vidjenije`.
const DEVERBAL: &[NounSuffix] = &[
    NounSuffix {
        suffix: "nije",
        gloss: "action",
        gender: Gender::Neuter,
        declension: 2,
        animacy: DerivedAnimacy::Inanimate,
    },
    NounSuffix {
        suffix: "tjelj",
        gloss: "agent",
        gender: Gender::Masculine,
        declension: 2,
        animacy: DerivedAnimacy::Animate,
    },
    NounSuffix {
        suffix: "tjeljstvo",
        gloss: "activity of the agent",
        gender: Gender::Neuter,
        declension: 2,
        animacy: DerivedAnimacy::Inanimate,
    },
    NounSuffix {
        suffix: "tjeljka",
        gloss: "female agent",
        gender: Gender::Feminine,
        declension: 1,
        animacy: DerivedAnimacy::Animate,
    },
    NounSuffix {
        suffix: "ba",
        gloss: "concrete action",
        gender: Gender::Feminine,
        declension: 1,
        animacy: DerivedAnimacy::Inanimate,
    },
    NounSuffix {
        suffix: "ok",
        gloss: "single instance",
        gender: Gender::Masculine,
        declension: 2,
        animacy: DerivedAnimacy::Inanimate,
    },
    NounSuffix {
        suffix: "lo",
        gloss: "instrument",
        gender: Gender::Neuter,
        declension: 2,
        animacy: DerivedAnimacy::Inanimate,
    },
];
/// Suffiksy, izze strojat suszczestvitjeljnoje ot suszczestvitjeljnoga ili
/// prilagatjeljna (§8.2).
///
/// | Suffiks | Smysl | Rod, sklonjenije | Primjer |
/// |---|---|---|---|
/// | `-ostj` | otvljeczennoje kaczestvo | zzenskij, III | `dobr` → `dobrostj'` (`goodness`) |
/// | `-stvo` | otvljeczennoje ili sobiratjeljnoje | srjednij, II | `czelovjek` → `czelovjeczstvo` |
/// | `-nik` | djejatjelj; lico, zanjato czem-libo (oduszevljenno) | muzzskoj, II | `uk-` → `Ucznik` (`pupil`) |
/// | `-ica` | zzenskoje lico ili prjedmjet | zzenskij, I | `Car` → `Carica` |
/// | `-ka` | zzenskoje lico, umjenjszitjeljnoje | zzenskij, I | `ruka` → `ruczka` |
/// | `-jec` | czelon, djejatjelj (oduszevljenno) | muzzskoj, II | `bor` → `Borjec` (`fighter`) |
/// | `-iszcze` | uvjeliczitjeljnoje, mjesto | srjednij, II | `dom` → `domiszcze` |
/// | `-ok`, `-jek` | umjenjszitjeljnoje | muzzskoj, II | `dom` → `domok` |
/// | `-cze` | umjenjszitjeljnoje | srjednij, II | `okno` → `okncze` |
///
/// `-ostj` jest produktivnyj suffiks otvljeczennogo suszczestvitjeljnogo. On sja
/// prisojedinjajet k kratkoj formi prilagatjeljnogo i nosit znak citaty `'`
/// zzenskogo rodogo sklonjenijego III (§2.1, §3.2): `dobr` → `dobrostj'`, a nje
/// `*dobryjostj`.
///
/// V kodi anglijskoje pojasnjenije jest korotczejsze tablicy: `-stvo` imjejet toljko
/// `collective`, `-nik` toljko `person concerned with`, `-jec` toljko `member`.
const NOMINAL: &[NounSuffix] = &[
    NounSuffix {
        suffix: "ostj",
        gloss: "abstract quality",
        gender: Gender::Feminine,
        declension: 3,
        animacy: DerivedAnimacy::Inanimate,
    },
    NounSuffix {
        suffix: "stvo",
        gloss: "collective",
        gender: Gender::Neuter,
        declension: 2,
        animacy: DerivedAnimacy::Inanimate,
    },
    NounSuffix {
        suffix: "nik",
        gloss: "person concerned with",
        gender: Gender::Masculine,
        declension: 2,
        animacy: DerivedAnimacy::Animate,
    },
    NounSuffix {
        suffix: "ica",
        gloss: "female or thing",
        gender: Gender::Feminine,
        declension: 1,
        animacy: DerivedAnimacy::Inherit,
    },
    NounSuffix {
        suffix: "ka",
        gloss: "female or diminutive",
        gender: Gender::Feminine,
        declension: 1,
        animacy: DerivedAnimacy::Inherit,
    },
    NounSuffix {
        suffix: "jec",
        gloss: "member",
        gender: Gender::Masculine,
        declension: 2,
        animacy: DerivedAnimacy::Animate,
    },
    NounSuffix {
        suffix: "iszcze",
        gloss: "place or augmentative",
        gender: Gender::Neuter,
        declension: 2,
        animacy: DerivedAnimacy::Inanimate,
    },
    NounSuffix {
        suffix: "ok",
        gloss: "diminutive",
        gender: Gender::Masculine,
        declension: 2,
        animacy: DerivedAnimacy::Inherit,
    },
    NounSuffix {
        suffix: "jek",
        gloss: "diminutive",
        gender: Gender::Masculine,
        declension: 2,
        animacy: DerivedAnimacy::Inherit,
    },
    NounSuffix {
        suffix: "cze",
        gloss: "diminutive",
        gender: Gender::Neuter,
        declension: 2,
        animacy: DerivedAnimacy::Inanimate,
    },
];
/// Suffiksy, izze strojat prilagatjeljnoje (§8.3).
///
/// | Suffiks | Smysl | Primjer |
/// |---|---|---|
/// | `-n-` | obszczeje otnositjeljnoje | `dom` → `domnyj` |
/// | `-sk-` | otnositjeljnoje, ot mjesta ili naroda | `russ` → `russkij` |
/// | `-ov-`, `-in-` | pritjazzatjeljnoje, dlja konkrjetnogo licogo | `otjec` → `otjecov`, `zzena` → `zzenin` |
/// | `-liv-` | sklonn k czemu-libo | `czastj` → `czastlivyj` (`fortunate`) |
/// | `-at-` | imjejet czto-libo | `boroda` → `borodatyj` (`bearded`) |
/// | `-jenn-` | sdjelan iz czega-libo | `djerjevo` → `djerjevjennyj` |
///
/// Pritjazzatjeljnyje prilagatjeljnyje na `-ov` i `-in` imjejut toljko kratkuju
/// formu. Oni jesut obycznyj sposob skazatj `X's` o konkrjetnom lici, vmjesto
/// roditjeljnogo padjezzogo: `otjecov dom` (`father's house`).
const ADJECTIVAL: &[(&str, &str)] = &[
    ("n", "related to"),
    ("sk", "of a place or people"),
    ("ov", "belonging to"),
    ("in", "belonging to"),
    ("liv", "inclined to"),
    ("at", "provided with"),
    ("jenn", "made of"),
];
/// Suffiksy, izze strojat prilagatjeljnoje ot glagola (§8.3). Priczastija
/// strojit `ruthenian-core` (§7.12); tu ona jesut szagi k dalnjejszim slovam:
/// `pjeczenyj` → `pjeczenostj'`.
///
/// | Suffiks | Smysl | Primjer |
/// |---|---|---|
/// | `-tjeljn-` | sluzzit djejstviju | `czitatj` → `czitatjeljnyj` |
/// | `-liv-` | sklonn k djejstviju | `molczatj` → `molczalivyj` |
const DEVERBAL_ADJECTIVAL: &[(&str, &str)] = &[("tjeljn", "serving to"), ("liv", "inclined to")];
/// Suffiksy, izze strojat glagol (§8.4).
///
/// | Suffiks | Smysl | Primjer |
/// |---|---|---|
/// | `-ova-` | otimjennyj glagol: djelatj ili bytj czto-libo | `car` → `carovatj` |
/// | `-i-` | kauzativ, pjerjehodnyj glagol | `bjel` → `bjelitj` (`to whiten`) |
/// | `-nu-` | odnokratnoje djejstvije | `dvig-` → `dvignutj` |
/// | `-a-` | dlitjeljnoje djejstvije | `sjed-` → `sjedatj` |
/// | `-yva-` | vtoricznyj njesovjerszennyj vid (§7.2) | `napisatj` → `napisyvatj` |
const VERBAL: &[(&str, &str)] = &[
    ("ova", "do or be"),
    ("i", "cause"),
    ("nu", "once"),
    ("a", "durative"),
    ("yva", "secondary imperfective"),
];
/// Glagoljnyje pristavki (§8.5). Pristavka imjejet smysl i takzze dajet glagolu
/// sovjerszennyj vid (§7.2). `po-` jest ograniczitjeljnaja pristavka («njekotoroje
/// vrjemja»), a nje pustaja pristavka sovjerszennogo vidogo (§7.2).
///
/// | | | | |
/// |---|---|---|---|
/// | `po-` ograniczitjeljnaja pristavka (njekotoroje vrjemja, §7.2) | `na-` na czto-libo, koliczestvo | `za-` za czto-libo, naczalo | `pri-` prihod |
/// | `pjerje-` czerjez, snova | `vy-` naruzzu | `do-` do konjeca, zavjerszenije | `ot-` proczj |
/// | `pod-` pod | `nad-` nad | `roz-` vrozj | `s-` vmjestje, vniz |
/// | `u-` proczj, zavjerszenije | `v-` vnutrj | `iz-` iz | `pro-` skvozj |
///
/// V kodi anglijskoje pojasnjenije jest korotczejsze: `do-` imjejet toljko
/// `completion`, a `po-` imjejet `for a while` (§7.2).
const VERB_PREFIXES: &[(&str, &str)] = &[
    ("po", "for a while"),
    ("na", "onto, a quantity"),
    ("za", "behind, beginning"),
    ("pri", "arrival"),
    ("pjerje", "across, again"),
    ("vy", "out"),
    ("do", "completion"),
    ("ot", "away"),
    ("pod", "under"),
    ("nad", "over"),
    ("roz", "apart"),
    ("s", "together, down"),
    ("u", "away, completion"),
    ("v", "into"),
    ("iz", "out of"),
    ("pro", "through"),
];
/// Pristavki suszczestvitjeljnyh i prilagatjeljnyh (§8.5): `nje-` (otricanije,
/// `njedobryj`), `bjez-` (bjez czego-libo, `bjezdomnyj`), `so-` (vmjestje,
/// `sobjesjednik`), `pra-` (prjedok, `pradjed`), `naj-` (prjevoshodnaja
/// stjepjenj).
const OTHER_PREFIXES: &[(&str, &str)] = &[
    ("nje", "negation"),
    ("bjez", "without"),
    ("so", "together"),
    ("pra", "ancestral"),
    ("naj", "superlative"),
];

/// Odino proizvodnoje slovo i putj k jemu.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DerivedWord {
    /// Gotovoje slovo v citatnoj formi.
    pub word: String,
    /// Czastj rjeczi novogo slovogo.
    pub pos: Pos,
    /// Pojasnjenije: anglijskij smysl affiksogo i ishodnoje slovo.
    pub gloss: String,
    /// Affiks s divisom: `po-`, `-nije`, `-ov-`.
    pub rule: String,
    /// Czislo szagov ot ishodnoga slova. Tu ono vsjegda jest `1`.
    pub step: usize,
    /// Ishodnoje slovo, toczno jako na vhodi.
    pub source: String,
    /// Zvukovyje izmjenjenija na szvi po porjadoku. Prostoje sklejivanije nje dajet niczego.
    #[serde(default)]
    pub changes: Vec<SeamChange>,
}
/// Odino izmjenjenije na szvi: `pjek` → `pjecz` pjerjed `-jenije`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SeamChange {
    /// Nazvanije pravila.
    pub rule: String,
    /// Forma pjerjed pravilom.
    pub before: String,
    /// Forma po pravili.
    pub after: String,
}

/// Pribavljajet izmjenjenije, jesli pravilo jest izmjenilo formu.
fn note(changes: &mut Vec<SeamChange>, rule: &str, before: &str, after: &str) {
    if before != after {
        changes.push(SeamChange {
            rule: rule.into(),
            before: before.into(),
            after: after.into(),
        });
    }
}
/// Rozbor slovogo na tri czasti: pristavka, korjenj, suffiks.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Segmentation {
    /// Pristavka ili pustaja stroka.
    pub prefix: String,
    /// Korjenj iz spiska izvjestnyh korjenjev.
    pub root: String,
    /// Ostatok po korjenji: suffiks i okonczanije.
    pub suffix: String,
}

/// Otbrasyvajet pjervoje podhodjaszczeje okonczanije iz spiska. Jesli ni odino
/// nje podhodit, vozvraszczajet slovo bjez izmjenjenijego.
fn strip<'a>(w: &'a str, endings: &[&str]) -> &'a str {
    endings.iter().find_map(|e| w.strip_suffix(e)).unwrap_or(w)
}

/// Korjenj glagola bjez tjematiczeskogo glasnogo. Jedinyj glasnyj korjenjego nje jest
/// tjema: `kovatj` imjejet `kov-`, a `statj` imjejet `sta-`.
fn theme_root<'a>(stem: &'a str, themes: &[&str]) -> &'a str {
    themes
        .iter()
        .filter_map(|theme| stem.strip_suffix(theme))
        .find(|root| root.contains(['a', 'e', 'i', 'o', 'u', 'y']))
        .unwrap_or(stem)
}

/// Osnova citatnoj formy po czasti rjeczi. Suszczestvitjeljnoje tjerjajet `ja`,
/// `je`, `a`, `o`, `e` (po szipjaszczom) ili `j`. Prilagatjeljnoje tjerjajet `yj` ili `ij`. Osnovu
/// glagola dajet [`verb_source`]. Osnova sja nje mjenjajet v paradigmi (§2.5), potomu niczto
/// drugoje nje jest nudzzno.
fn stem(w: &str, pos: Pos) -> &str {
    match pos {
        Noun => strip(w, &["ja", "je", "a", "o", "e", "j"]),
        Adjective => strip(w, &["yj", "ij"]),
        _ => w,
    }
}

/// Stavit glagoljnuju pristavku (§8.5). Pjerjed `idti` pristavka na soglasnyj
/// prinimajet svoju polnuju formu, jako v pravili `go_prefix` zvukovyh zakonov:
/// `otoidti`, `soidti`, `voidti`. Tak i `s-` pjerjed `s` ili `z` s drugim soglasnym:
/// `sostojatj`, `soznatj`, no `ssaditj`. Mjezzdu soglasnym pristavki i `j` korjenjego stojit
/// znak: `s'jesti` jest `s-` i `jesti`, a `sjesti` jest inyj glagol.
///
/// ```
/// use slovnik_ling::attach_prefix;
/// assert_eq!(attach_prefix("s", "jesti"), "s'jesti");
/// assert_eq!(attach_prefix("do", "pjekti"), "dopjekti");
/// assert_eq!(attach_prefix("ot", "idti"), "otoidti");
/// assert_eq!(attach_prefix("pri", "idti"), "priidti");
/// assert_eq!(attach_prefix("s", "stojatj"), "sostojatj");
/// assert_eq!(attach_prefix("s", "saditj"), "ssaditj");
/// assert_eq!(attach_prefix("s", "szitj"), "sszitj");
/// ```
pub fn attach_prefix(prefix: &str, verb: &str) -> String {
    let full = verb.starts_with("idti")
        && !prefix.is_empty()
        && !prefix.ends_with(['a', 'e', 'i', 'o', 'u', 'y']);
    let cluster = prefix == "s"
        && verb
            .strip_prefix(['s', 'z'])
            .is_some_and(|rest| !rest.starts_with(['a', 'e', 'i', 'o', 'u', 'y', 'j', 'z']));
    let hard = !prefix.is_empty() && !prefix.ends_with(['a', 'e', 'i', 'o', 'u', 'y', '-', '\'']);
    let seam = match verb.to_lowercase().starts_with('j') && hard {
        true => "'",
        false if full || cluster => "o",
        false => "",
    };
    format!("{prefix}{seam}{verb}")
}

/// Glagol jako ishodnoje slovo: citatnaja forma i infinitivnaja osnova.
struct VerbSource<'a> {
    /// Citatnaja forma, izze czitajet `ruthenian-core`.
    citation: VerbLemma<'a>,
    /// Infinitivnaja osnova s nastojaszczim posljednim soglasnym.
    stem: String,
}

/// Infinitiv ot gologo korjenja na soglasnyj (§7.3): `pjek-` → `pjekti`,
/// `njes-` → `njesti`, `vjed-` → `vjesti`, `id-` → `idti`.
fn primary_infinitive(root: &str) -> String {
    match root.strip_suffix(['d', 't']) {
        Some(base) if root != "id" => format!("{base}sti"),
        _ => format!("{root}ti"),
    }
}

/// Soglasnyj, kotoryj skryvajet `-sti` pervicznogo infinitivogo.
fn root_lemma<'a>(root: &str, citation: &'a str) -> VerbLemma<'a> {
    match root.chars().last() {
        Some('d') if root != "id" => VerbLemma::Sti(citation, Sti::D),
        Some('t') => VerbLemma::Sti(citation, Sti::T),
        _ => VerbLemma::Citation(citation),
    }
}

/// Czitajet glagol czerjez `ruthenian-core`. Osnova na soglasnyj jest tam
/// praviljna i togda, kogda infinitiv jeje skryvajet.
fn verb_source(citation: VerbLemma<'_>) -> Option<VerbSource<'_>> {
    let stem = ruthenian_core::infinitive_stem(citation);
    (stem != "?").then_some(VerbSource { citation, stem })
}

/// Slovoslozzenije (§8.6). Dva korjenja sja sojedinjajetje sojedinitjeljnym
/// glasnym: `-o-` po tvjerdoj osnovi, `-je-` po mjagkoj ili szipjaszczoj.
///
/// `vod-o-provod` (`water-conduit`), `pol-je-vodstvo` (`field-husbandry`),
/// `czern-o-zjem` (`black-earth`).
///
/// Slovoslozzenije jest sovsjem produktivno. Ono jest pjervoje sjerjedstvo dlja
/// novyh tjerminov, pjerjed grjeko-latinskim zaimstvovanijem (§12.4).
/// `zjemljeopisanije` (`geography`) jest dostupno tam, gdje by inako bylo
/// zaimstvovano `gjeografija`. Oba slovi jestje praviljni; vybor jest djelo
/// stiljego.
///
/// Funkcija prinimajet citatnyje formy ili korjenjy. Golyj mjagkij korjenj nado
/// pisatj s `j` na konjeci. Pustaja czastj dajet druguju czastj bjez
/// izmjenjenijego.
///
/// Kod sczitajet osnovu mjagkoj, jesli sja pjervaja czastj konczajet na `j`,
/// `je`, `ja`, ili jesli sja osnova konczajet na `cz`, `sz`, `zz`. Po
/// szipjaszczoj sja `j` nje piszet (§3.8), potomu vyhodit `nozzedjel`.
pub fn compound(left: &str, right: &str) -> String {
    if left.is_empty() {
        return right.into();
    }
    if right.is_empty() {
        return left.into();
    }
    let left = left.trim_end_matches(['\'', '-']).to_lowercase();
    let left = stem(&left, Adjective);
    let s = stem(left, Noun);
    let soft = ["j", "je", "ja"].iter().any(|e| left.ends_with(e))
        || ["cz", "sz", "zz"].iter().any(|e| s.ends_with(e));
    format!("{}{right}", join(s, if soft { "je" } else { "o" }))
}

/// Prisojedinjajet odin suffiks k osnovi i dajet citatnuju formu.
///
/// Ot glagola:
///
/// - osnova snaczala tjerjajet tjematiczeskij glasnyj: `ova`, `je`, `i` ili `a`;
/// - `-ba` stavit `j` pjerjed soboj: `boritj` → `borjba`;
/// - korjenj na glasnyj poluczajet `j` pjerjed `-ok`, `-ova-`, `-i-`, `-a-`, a
///   vmjesto `-yva-` prinimajet `-va-`: `mytj` → `myvatj`, `statj` → `stavatj`.
///   Tak dva glasnaja nje stojajetje rjadom;
/// - glagol na `-nutj` tjerjajet `nu` (`dvignutj` → `dvigivatj`), a pjerjed
///   `-nije` on imjejet `t` svojego priczastijego: `dvignutije`;
/// - `-nije` ot mnogoslozznoga glagola na `-itj` prinimajet jotaciju nastojaszczej
///   osnovy (§7.11) i `je`: `rjeszitj` → `rjeszenije`;
/// - pri ostaljnyh suffiksah ostajet proszedszaja osnova: `czita-nije`,
///   `czita-tjelj`, `my-lo`.
///
/// Pridajet proizvodnomu suszczestvitjeljnomu znaki citatnoj formy (§2.1, §3.2,
/// §3.7): vjelikuju pjervuju bukvu pri oduszevljennosti i znak `'` pri zzenskom
/// rodi sklonjenijego III na `-j` (`dobrostj'`) ili pri muzzskom rodi
/// sklonjenijego I na `-a`.
fn cite_noun(mut word: String, gender: Gender, declension: u8, animate: bool) -> String {
    if animate && let Some(first) = word.get_mut(..1) {
        first.make_ascii_uppercase();
    }
    if (gender == Gender::Feminine && declension == 3 && word.ends_with('j'))
        || (gender == Gender::Masculine && declension == 1 && word.ends_with('a'))
    {
        word.push('\'');
    }
    word
}

/// Ot glagola s osnovoj na soglasnyj (`pjekti`, `vjesti`, `idti`):
///
/// - pjerjed pjerjednym glasnym korjenj prinimajet pjervuju palatalizaciju
///   (§2.4): `pjekti` → `pjeczenije`, `mogti` → `mozzenije`;
/// - `-tjelj` i jego proizvodnyje prinimajut `-i-`, jako `Spasitjelj` ot
///   `spasti`: `pjekti` → `Pjeczitjelj`;
/// - `-lo` tjerjajet `d` i `t` pjerjed soboj (§2.6), jako priczastije na `-l`:
///   `vjesti` → `vjelo`.
///
/// Ot suszczestvitjeljna ili prilagatjeljna:
///
/// - `ss` na konjeci osnovy tjerjajet odino `s` pjerjed `-sk-` i `-stvo`: `russ` →
///   `russkij`, `russtvo`;
/// - `-stvo`, `-nik`, `-ka`, `-ica`, `-jec`, `-iszcze`, `-jek`, `-jenn-`, `-i-`
///   vyzyvajut pjervuju palatalizaciju (§2.4): `ruka` → `ruczka`, `uk-` →
///   `Ucznik`, `czelovjek` → `czelovjeczstvo`;
/// - osnovy jesut njeizmjenny (§2.5, §3.9): bjeglogo glasnogo i usiczenijego
///   osnovy na szvi nje jest, potomu `otjec` + `-ov` dajet `otjecov`, `okno` +
///   `-cze` dajet `okncze`, a `dvig-` + `-nu-` dajet `dvignutj` (bjez osobyh
///   sluczajev `otcov`, `okoncze`, `dvinutj`).
///
/// Prilagatjeljnoje poluczajet `-yj` czerjez [`join`], kromje pritjazzatjeljnyh
/// `-ov` i `-in`: oni imjejut toljko kratkuju formu. Pravilo 1 §3.8 zamjenjajet `y`
/// na `i` po zadnjejazycznom ili szipjaszczom soglasnom (`russ` + `-sk-` →
/// `russkij`). Glagol poluczajet `-tj`.
fn suffix_word(s: &str, source: Pos, target: Pos, suffix: &str) -> (String, Vec<SeamChange>) {
    let mut changes = Vec::new();
    let mut palatal = |w: &str| {
        let soft = palatalize(w, Palatal::First);
        note(&mut changes, "first_palatalization", w, &soft);
        soft
    };
    let base = if source == Verb && !s.ends_with(['a', 'e', 'i', 'o', 'u', 'y']) {
        match suffix {
            "nije" => join(&palatal(s), "je"),
            "ba" => join(&palatal(s), "j"),
            "i" => palatal(s),
            "lo" => {
                let bare = strip(s, &["d", "t"]).to_owned();
                note(&mut changes, "stop_loss", s, &bare);
                bare
            }
            _ if suffix.starts_with("tjelj") => join(&palatal(s), "i"),
            _ => s.to_owned(),
        }
    } else if source == Verb {
        let root = theme_root(s, &["nu", "ova", "je", "i", "a"]);
        // A root that ends in its own vowel keeps it before a suffix.
        let vocalic = root.ends_with(['a', 'e', 'i', 'o', 'u', 'y']);
        let mut dropped = |root: &str| {
            note(&mut changes, "theme_loss", s, root);
        };
        match suffix {
            "nije" if s.ends_with("nu") => return (format!("{s}tije"), changes),
            "ba" => {
                dropped(root);
                format!("{root}j")
            }
            "ok" | "ova" | "i" | "a" if vocalic => {
                dropped(root);
                format!("{root}j")
            }
            "yva" if vocalic => {
                dropped(root);
                return (format!("{root}vatj"), changes);
            }
            "ok" | "yva" | "ova" | "i" | "nu" | "a" => {
                dropped(root);
                root.to_owned()
            }
            "nije"
                if s.ends_with('i') && s.chars().filter(|&c| "aeiouy".contains(c)).count() > 1 =>
            {
                let bare = strip(s, &["i"]);
                dropped(bare);
                let soft = mutate_present_stem(bare);
                note(&mut changes, "iotation", bare, &soft);
                join(&soft, "je")
            }
            _ => s.to_owned(),
        }
    } else {
        match (s, suffix) {
            (_, "sk" | "stvo") if s.ends_with("ss") => {
                let bare = strip(s, &["s"]).to_owned();
                note(&mut changes, "double_s", s, &bare);
                bare
            }
            (_, "stvo" | "nik" | "ka" | "ica" | "jec" | "iszcze" | "jek" | "jenn" | "i") => {
                palatal(s)
            }
            _ => s.to_owned(),
        }
    };
    let soft = ruthenian_orthography::before_jer(&base, suffix);
    note(&mut changes, "front_jer", &base, &soft);
    let mut seam = |stem: &str, ending: &str| {
        let word = join(stem, ending);
        note(&mut changes, "spelling", &format!("{stem}{ending}"), &word);
        word
    };
    let formed = seam(&soft, suffix);
    let word = match target {
        Adjective if !matches!(suffix, "ov" | "in") => seam(&formed, "yj"),
        Verb => seam(&formed, "tj"),
        _ => formed,
    };
    (word, changes)
}

/// Strojit rjad proizvodnyh slovov ot korjenja ili citatnoj formy.
///
/// `root` s `-` na konjeci jest golyj korjenj. Inako funkcija otbrasyvajet
/// okonczanije po czasti rjeczi. Ona prinimajet toljko suszczestvitjeljnoje,
/// prilagatjeljnoje i glagol; dlja drugih czastjev rjeczi vozvraszczajet pustyj
/// spisok.
///
/// Snaczala idjet rjad pristavkov (§8.5). Glagol poluczajet glagoljnyje
/// pristavki. Suszczestvitjeljnoje i prilagatjeljnoje poluczajetje `nje-`,
/// `bjez-`, `so-`, `pra-`. `naj-` idjet toljko k prilagatjeljnomu i dajet
/// prjevoshodnuju stjepjenj czerjez `ruthenian_core::superlative`.
///
/// Potom funkcija dobavljajet suffiksy: suszczestvitjeljnyje (§8.1 ot glagola,
/// §8.2 ot ostaljnym), prilagatjeljnyje (§8.3, no nje ot glagola) i glagoljnyje
/// (§8.4).
///
/// Kazzdoje slovo imjejet `step` 1. Funkcija nje provjerjajet, jest li slovo
/// zasvjedjetjeljstvovano.
pub fn generate_word_family(root: &str, pos: Pos) -> Vec<DerivedWord> {
    let source_animate = pos == Noun && root.chars().next().is_some_and(char::is_uppercase);
    let bare = root.trim_end_matches(['\'', '-']).to_lowercase();
    let mut out = Vec::new();
    // A verb is built on the stem ruthenian-core reads, never on its spelling.
    let golyj = root.ends_with('-');
    let primary = primary_infinitive(&bare);
    let cited = root.to_lowercase();
    let source = match pos {
        Verb if golyj => verb_source(root_lemma(&bare, &primary)),
        Verb => verb_source(VerbLemma::Citation(&cited)),
        _ => None,
    };
    let s = match &source {
        Some(v) => v.stem.as_str(),
        None if pos == Verb => return out,
        None if golyj => bare.as_str(),
        None => stem(&bare, pos),
    };
    if s.is_empty() || !matches!(pos, Noun | Adjective | Verb) {
        return out;
    }
    let mut emit = |word: String, target, rule: String, meaning: &str, changes| {
        out.push(DerivedWord {
            word,
            pos: target,
            rule,
            gloss: format!("{meaning}: {root}"),
            step: 1,
            source: root.into(),
            changes,
        })
    };
    let prefixes = if pos == Verb {
        VERB_PREFIXES
    } else {
        OTHER_PREFIXES
    };
    for &(p, m) in prefixes {
        if p == "naj" && pos != Adjective {
            continue;
        }
        let mut word = if p == "naj" {
            match ruthenian_core::superlative(s) {
                bad if bad == "?" => bad,
                stem => join(&stem, "yj"),
            }
        } else {
            match &source {
                Some(_) if golyj => attach_prefix(p, &primary),
                Some(_) => attach_prefix(p, &cited),
                None => format!("{p}{}", cited.trim_end_matches('-')),
            }
        };
        if source_animate && let Some(first) = word.get_mut(..1) {
            first.make_ascii_uppercase();
        }
        if word != "?" {
            let mut changes = Vec::new();
            let plain = format!(
                "{p}{}",
                if golyj && source.is_some() {
                    &primary
                } else {
                    &cited
                }
            );
            if source.is_some() {
                note(&mut changes, "go_prefix", &plain, &word);
            }
            emit(word, pos, format!("{p}-"), m, changes);
        }
    }
    let noun_affixes = if pos == Verb { DEVERBAL } else { NOMINAL };
    for n in noun_affixes {
        let animate = match n.animacy {
            DerivedAnimacy::Inanimate => false,
            DerivedAnimacy::Animate => true,
            DerivedAnimacy::Inherit => source_animate,
        };
        let (formed, changes) = suffix_word(s, pos, Noun, n.suffix);
        let word = cite_noun(formed, n.gender, n.declension, animate);
        emit(word, Noun, format!("-{}", n.suffix), n.gloss, changes);
    }
    if let Some(v) = &source {
        for (participle, rule, meaning) in [
            (
                ruthenian_core::present_active_participle(v.citation),
                "-szcz-",
                "doing",
            ),
            (
                ruthenian_core::past_passive_participle(v.citation),
                "-n-",
                "done",
            ),
        ] {
            // Short verbs take `-t-` in the passive: `statyj`, not `*stanyj`.
            let rule = if rule == "-n-" && participle.ends_with('t') {
                "-t-"
            } else {
                rule
            };
            if participle != "?" {
                emit(
                    join(&participle, "yj"),
                    Adjective,
                    rule.into(),
                    meaning,
                    Vec::new(),
                );
            }
        }
    }
    let adjectival = if pos == Verb {
        DEVERBAL_ADJECTIVAL
    } else {
        ADJECTIVAL
    };
    for (target, affixes) in [(Adjective, adjectival), (Verb, VERBAL)] {
        for &(a, m) in affixes {
            let (word, changes) = suffix_word(s, pos, target, a);
            emit(word, target, format!("-{a}-"), m, changes);
        }
    }
    out
}

/// Golyj korjenj ot korjenja s divisom (`pjek-`) ili ot citatnoj formy: `pjekti` →
/// `pjek`, `czitatj` → `czit`, `golova` → `golov`, `zjemlja` → `zjemlj`.
fn bare_root(word: &str) -> String {
    let lower = word.to_lowercase();
    let bare = lower.trim_end_matches(['\'', '-']);
    if word.ends_with('-') {
        return bare.to_owned();
    }
    if let Some(v) = verb_source(VerbLemma::Citation(&lower)) {
        return theme_root(&v.stem, &["ova", "nu", "je", "i", "a"]).to_owned();
    }
    let root = strip(bare, &["yj", "ij", "ja", "je", "a", "o", "e"]);
    let soft = ["lja", "nja", "rja", "lje", "nje", "rje"]
        .iter()
        .any(|e| bare.ends_with(e));
    if soft {
        format!("{root}j")
    } else {
        root.to_owned()
    }
}

/// Najboljszeje czislo szagov, kotoroje strojit [`derive_root`].
pub const MAX_ROOT_STEPS: usize = 3;

/// Strojit **vsje** suszczestvitjeljnyje, glagoly i prilagatjeljnyje, kotoryje
/// grammatika dopuskajet ot odinogo gologo korjenja (ili ot korjenja citatnoj
/// formy), za `steps` szagov (ot 1 do
/// [`MAX_ROOT_STEPS`]).
///
/// Mnogije iz jih nikto nikogda nje jest skazal: funkcija govorit, czto slovo
/// jest **vozmozzno**, a nje czto ono jest zasvjedjetjeljstvovano. Zasvjedjetjeljstvo
/// jest djelo slovarja.
///
/// Pjervyj szag idjet ot samogo korjenja: jego imjennyje suffiksy i pervicznyj
/// glagol (`pjek-` → `pjekti`). Potom kazzdoje novoje slovo dajet svoj rjad
/// [`generate_word_family`]. Slovo imjejet najkorotczejszij putj, i `source`
/// pokazyvajet prjedyduszczeje slovo.
///
/// Odin affiks nje stojit na puti dvazzdy, i slovo poluczajet najboleje odinu
/// pristavku: bjez togo `popopopjekti` by bylo slovo. Szov nje dopuskajet dvuh
/// glasnyh rjadom, novogo udvojenija i pjati soglasnyh podrjad. Pervicznyj glagol
/// na `-ti` imjejet toljko korjenj na `k`, `g`, `s`, `z`, `t`, `d`, `p`, `b`; korjenj
/// na glasnyj dajet `-tj` (`my-` → `mytj`) i `j` pjerjed imjennymi suffiksami.
///
/// ```
/// use slovnik_ling::derive_root;
/// let family = derive_root("pjek-", 2);
/// for word in ["pjekti", "dopjekti", "pjeczenije", "Pjeczitjelj", "pjeklo", "Pjecznik"] {
///     assert!(family.iter().any(|d| d.word == word), "{word}");
/// }
/// ```
pub fn derive_root(root: &str, steps: usize) -> Vec<DerivedWord> {
    let bare = bare_root(root);
    if bare.is_empty() {
        return Vec::new();
    }
    let start = format!("{bare}-");
    let vocalic = bare.ends_with(['a', 'e', 'i', 'o', 'u', 'y']);
    let nominal = if vocalic {
        format!("{bare}j-")
    } else {
        start.clone()
    };
    let primary = if vocalic {
        Some(format!("{bare}tj"))
    } else if bare.ends_with(['k', 'g', 's', 't', 'd', 'p', 'b'])
        || (bare.ends_with('z') && !["cz", "sz", "zz"].iter().any(|h| bare.ends_with(h)))
    {
        Some(primary_infinitive(&bare))
    } else {
        None
    }
    .filter(|p| verb_source(root_lemma(&bare, p)).is_some());

    let mut seen = BTreeSet::new();
    let mut out: Vec<DerivedWord> = Vec::new();
    // Each word of the current step, with the affixes already on its path.
    let mut layer: Vec<(String, Pos, Vec<String>)> = Vec::new();
    let primary = primary.map(|word| DerivedWord {
        word,
        pos: Verb,
        gloss: format!("basic action: {start}"),
        rule: "-ti".into(),
        step: 1,
        source: start.clone(),
        changes: Vec::new(),
    });
    let nouns = generate_word_family(&nominal, Noun)
        .into_iter()
        .filter(|d| !is_prefix(&d.rule) && legal_seam(&bare, &d.word));
    for mut d in primary.into_iter().chain(nouns) {
        d.source.clone_from(&start);
        if seen.insert((d.word.clone(), d.pos)) {
            layer.push((d.word.clone(), d.pos, vec![d.rule.clone()]));
            out.push(d);
        }
    }
    for step in 2..=steps.min(MAX_ROOT_STEPS) {
        let mut next = Vec::new();
        for (word, pos, path) in &layer {
            // The primary verb keeps the root's own consonant (`bljud-`, `bljusti`).
            let source = if !vocalic && path.last().is_some_and(|r| r == "-ti") {
                &start
            } else {
                word
            };
            for mut d in legal_children(source, word, *pos, path) {
                if !seen.insert((d.word.clone(), d.pos)) {
                    continue;
                }
                d.step = step;
                d.source.clone_from(word);
                let mut path = path.clone();
                path.push(d.rule.clone());
                next.push((d.word.clone(), d.pos, path));
                out.push(d);
            }
        }
        layer = next;
    }
    out
}

/// Istina, jesli pravilo jest pristavka (`po-`), a nje suffiks (`-nije`).
fn is_prefix(rule: &str) -> bool {
    !rule.starts_with('-')
}

/// Djeti odinogo slovogo bjez povtornyh affiksov puti i bjez zaprjeszczenyh szvov.
fn legal_children(source: &str, word: &str, pos: Pos, path: &[String]) -> Vec<DerivedWord> {
    let mut children = generate_word_family(source, pos);
    children.retain(|d| {
        d.word != word
            && !path.contains(&d.rule)
            && !(is_prefix(&d.rule) && path.iter().any(|r| is_prefix(r)))
            && (is_prefix(&d.rule) || legal_seam(word, &d.word))
    });
    children
}

/// Strojit odin sljedujuszczij szag djerjeva: djeti slovogo `word`, k kotoromu
/// jest uzze doszel putj affiksov `path`. Zakony tje zze, czto v [`derive_root`].
///
/// ```
/// use slovnik_ling::{Pos, derive_children};
/// let children = derive_children("pjekti", Pos::Verb, &["-ti".into()]);
/// let baking = children.iter().find(|d| d.word == "pjeczenije").unwrap();
/// assert_eq!(baking.changes[0].rule, "first_palatalization");
/// let deeper = derive_children("dopjekti", Pos::Verb, &["-ti".into(), "do-".into()]);
/// assert!(deeper.iter().all(|d| d.rule.starts_with('-')));
/// // Slovo nje jest svoje ditja: `stojatj` + `-a-` jest opjatj `stojatj`.
/// assert!(derive_children("stojatj", Pos::Verb, &[]).iter().all(|d| d.word != "stojatj"));
/// ```
pub fn derive_children(word: &str, pos: Pos, path: &[String]) -> Vec<DerivedWord> {
    let mut seen = BTreeSet::new();
    let mut children = legal_children(word, word, pos, path);
    children.retain(|d| seen.insert((d.word.clone(), d.pos)));
    children
}

/// Dopuskajet li zvuczanije nov szov suffiksa: szov nje pribavljajet dvuh glasnyh
/// rjadom ili udvojenogo soglasnogo i nje strojit pjati soglasnyh podrjad.
fn legal_seam(source: &str, word: &str) -> bool {
    let letters = |w: &str| -> Vec<char> {
        w.to_lowercase()
            .replace("cz", "C")
            .replace("sz", "S")
            .replace("zz", "Z")
            .chars()
            .filter(|c| c.is_ascii_alphabetic())
            .collect()
    };
    let vowel = |c: char| "aeiouy".contains(c);
    let clashes = |w: &[char]| {
        w.windows(2)
            .filter(|p| matches!(p, [a, b] if a == b || (vowel(*a) && vowel(*b))))
            .count()
    };
    let (source, word) = (letters(source), letters(word));
    clashes(&word) <= clashes(&source)
        && word
            .split(|&c| vowel(c) || c == 'j')
            .all(|run| run.len() <= 4)
}

/// Odin szag cjepoczki slovoobrazovanijego: nazvanije pravila i cjeljevaja czastj rjeczi.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeriveStep {
    /// Nazvanije pravila, jako v [`DerivedWord::rule`].
    pub rule: String,
    /// Cjeljevaja czastj rjeczi.
    pub target_pos: Pos,
}

/// Primjenjajet rjad szagov slovoobrazovanijego po porjadoku (`korjenj → glagol →
/// suszczestvitjeljnoje → prilagatjeljnoje`), vozvraszczaja kazzduju stupjenj.
///
/// Jesli kakyj-libo szag nje jest dostupjen dlja tjecuszcej czasti rjeczi,
/// cjepoczka sja ostanavlivajet na posljednej vozmozznoj stupjeni.
pub fn derive_chain(root: &str, pos: Pos, steps: &[DeriveStep]) -> Vec<DerivedWord> {
    let mut cur_word = root.to_owned();
    let mut cur_pos = pos;
    let mut out = Vec::with_capacity(steps.len());
    for (idx, step) in steps.iter().enumerate() {
        let Some(mut hit) = generate_word_family(&cur_word, cur_pos)
            .into_iter()
            .find(|d| d.rule == step.rule && d.pos == step.target_pos)
        else {
            break;
        };
        hit.step = idx + 1;
        cur_word = hit.word.clone();
        cur_pos = hit.pos;
        out.push(hit);
    }
    out
}

/// `cz`, `sz` i `zz` jesut odna bukva: `szidlo` nje jest `s-` i `zidlo`.
fn cuts_letter(before: &str, after: &str) -> bool {
    before.ends_with(['c', 's', 'z']) && after.starts_with('z') && !after.starts_with("zz")
}

/// Rozdjeljajet slovo na pristavku, korjenj i suffiks po spisku izvjestnyh korjenjev.
///
/// Funkcija vybirajet najdlinnjejszuju pristavku, izze dajet rozbor. Potom ona
/// vybirajet najkorotczejszij korjenj, to jest najdlinnjejszij suffiks.
///
/// Ona takzze probujet korjenj, skryt pjervoj palatalizacijej (`cz` ot `k` ili
/// `c`, `zz` ot `g`, `sz` ot `h`).
///
/// Osnova na `lj` pjerjed suffiksom s bylym `ь` mozzet imjetj korjenj na `l`: `kriljnyj` jest
/// `kril` + `nyj`.
///
/// Ostatok po korjenji jest dopustim, jesli on jest:
///
/// - pustaja stroka;
/// - okonczanije citatnoj formy: `yj`, `ij`, `tj`, `a`, `o`, `je`, `ja`, `j`;
/// - `jejszij` ili `ejszij`, to jest stjepjenj sravnjenija;
/// - suffiks iz tablicam §8.1–§8.4, odin ili s `yj`, `ij`, `tj`;
/// - otglagoljnyj suffiks po tjematiczeskom glasnom `a`, `i`, `je`, `ova`, `nu`.
///
/// Vozvraszczajet `None`, jesli ni odin rozbor nje podhodit.
pub fn segment_slavic_word(word: &str, known_roots: &BTreeSet<String>) -> Option<Segmentation> {
    let w = word.trim_end_matches('\'').to_lowercase();
    let mut prefixes: Vec<_> = VERB_PREFIXES
        .iter()
        .chain(OTHER_PREFIXES)
        .map(|p| p.0)
        .filter(|p| w.starts_with(p))
        .collect();
    prefixes.sort_by_key(|p| std::cmp::Reverse(p.len()));
    prefixes.push("");
    for p in prefixes {
        let rest = w.strip_prefix(p)?;
        if cuts_letter(p, rest) {
            continue;
        }
        for (cut, _) in rest
            .char_indices()
            .skip(1)
            .chain(std::iter::once((rest.len(), ' ')))
        {
            let Some((base, suffix)) = rest.split_at_checked(cut) else {
                continue;
            };
            if base.is_empty() || cuts_letter(base, suffix) {
                continue;
            }
            let mut roots = BTreeSet::from([base.to_owned()]);
            for (to, from) in [("cz", "k"), ("cz", "c"), ("zz", "g"), ("sz", "h")] {
                if let Some(b) = base.strip_suffix(to) {
                    roots.insert(format!("{b}{from}"));
                }
            }
            // `kriljnyj` is `kril` + `nyj`, `jadjernyj` is `jadr` + `nyj`: undo what the fallen
            // jer of the suffix did to the stem.
            let hard = base.strip_suffix('j').unwrap_or(base);
            let closed = hard.chars().last().into_iter().flat_map(|sonorant| {
                let head = hard.strip_suffix(sonorant).unwrap_or(hard);
                ["je", "e", "o"]
                    .into_iter()
                    .filter_map(move |vowel| head.strip_suffix(vowel))
                    .flat_map(move |head| {
                        [format!("{head}{sonorant}"), format!("{head}{sonorant}j")]
                    })
            });
            for bare in closed.chain([hard.to_owned()]) {
                if ruthenian_orthography::before_jer(&bare, suffix) == base {
                    roots.insert(bare);
                }
            }
            for root in roots {
                if !known_roots.contains(&root) {
                    continue;
                }
                let noun_match = NOMINAL.iter().chain(DEVERBAL).any(|n| suffix == n.suffix);
                let other_match = ADJECTIVAL
                    .iter()
                    .chain(VERBAL)
                    .any(|(a, _)| strip(suffix, &["yj", "ij", "tj"]) == *a || suffix == *a);
                let valid = matches!(
                    suffix,
                    "" | "jejszij" | "ejszij" | "yj" | "ij" | "tj" | "a" | "o" | "je" | "ja" | "j"
                ) || noun_match
                    || other_match;
                let deverbal = ["a", "i", "je", "ova", "nu"].iter().any(|theme| {
                    suffix
                        .strip_prefix(theme)
                        .is_some_and(|rest| DEVERBAL.iter().any(|n| rest == n.suffix))
                });
                if valid || deverbal {
                    return Some(Segmentation {
                        prefix: p.into(),
                        root,
                        suffix: suffix.into(),
                    });
                }
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_digraph_is_one_letter() {
        let roots = BTreeSet::from(["zid".to_owned(), "zzid".to_owned()]);
        assert!(segment_slavic_word("szidlo", &roots).is_none());
        assert!(segment_slavic_word("rozzzidlo", &roots).is_none_or(|s| s.prefix == "roz"));
    }

    #[test]
    fn formations() {
        for (root, pos, word) in [
            ("czitatj", Verb, "czitanije"),
            ("czitatj", Verb, "Czitatjelj"),
            ("czitatj", Verb, "Czitatjeljka"),
            ("czitatj", Verb, "czitatjeljstvo"),
            ("vidjetj'", Verb, "vidjenije"),
            ("boritj", Verb, "borjba"),
            ("brositj", Verb, "brosok"),
            ("mytj", Verb, "mylo"),
            ("dobryj", Adjective, "dobrostj'"),
            ("czelovjek", Noun, "czelovjeczstvo"),
            ("uk-", Noun, "Ucznik"),
            ("car", Noun, "carica"),
            ("Car", Noun, "Carica"),
            ("Djed", Noun, "Pradjed"),
            ("ruka", Noun, "ruczka"),
            ("bor", Noun, "Borjec"),
            ("dom", Noun, "domiszcze"),
            ("okno", Noun, "okncze"),
            ("dom", Noun, "domnyj"),
            ("russ", Noun, "russkij"),
            ("otjec", Noun, "otjecov"),
            ("zzena", Noun, "zzenin"),
            ("czastj", Noun, "czastlivyj"),
            ("boroda", Noun, "borodatyj"),
            ("djerjevo", Noun, "djerjevjennyj"),
            ("car", Noun, "carovatj"),
            ("bjel", Adjective, "bjelitj"),
            ("dvig-", Noun, "dvignutj"),
            ("sjed-", Noun, "sjedatj"),
            ("napisatj", Verb, "napisyvatj"),
        ] {
            assert!(
                generate_word_family(root, pos)
                    .iter()
                    .any(|x| x.word == word),
                "{root} -> {word}"
            );
        }
        // Derived nouns carry the citation marks required by ruthenian-core.
        assert_eq!(
            ruthenian_core::noun(
                "dobrostj'",
                ruthenian_core::Case::Genitive,
                ruthenian_core::Number::Singular
            ),
            "dobrosti"
        );
        assert_eq!(
            ruthenian_core::noun(
                "Czitatjelj",
                ruthenian_core::Case::Accusative,
                ruthenian_core::Number::Singular
            ),
            "czitatjelja"
        );
        // §3.8 rule 1 and invariant stems (§2.5/§3.9): old irregular outputs are gone.
        assert!(
            !generate_word_family("russ", Noun)
                .iter()
                .any(|x| x.word == "russkyj")
        );
        assert!(
            !generate_word_family("otjec", Noun)
                .iter()
                .any(|x| x.word == "otcov")
        );
        assert!(
            !generate_word_family("okno", Noun)
                .iter()
                .any(|x| x.word == "okoncze")
        );
        assert!(
            !generate_word_family("dvig-", Noun)
                .iter()
                .any(|x| x.word == "dvinutj")
        );
        // §7.2: po- is delimitative ("for a while"), not an empty perfectivizer.
        let po = generate_word_family("czitatj", Verb)
            .into_iter()
            .find(|x| x.rule == "po-")
            .expect("po- prefix");
        assert!(po.gloss.starts_with("for a while:"), "{}", po.gloss);
    }
    #[test]
    fn consonant_stem_verbs_build_on_the_stem_not_the_infinitive() {
        for (verb, words) in [
            (
                "pjekti",
                [
                    "pjeczenije",
                    "Pjeczitjelj",
                    "pjeklo",
                    "pjeczenyj",
                    "dopjekti",
                ],
            ),
            (
                "mogti",
                ["mozzenije", "Mozzitjelj", "moglo", "moguszczij", "pomogti"],
            ),
            (
                "vjesti",
                [
                    "vjedjenije",
                    "Vjeditjelj",
                    "vjelo",
                    "vjeduszczij",
                    "privjesti",
                ],
            ),
            (
                "idti",
                ["idjenije", "Iditjelj", "ilo", "iduszczij", "otoidti"],
            ),
        ] {
            let family = generate_word_family(verb, Verb);
            for word in words {
                assert!(family.iter().any(|x| x.word == word), "{verb} -> {word}");
            }
        }
        assert!(generate_word_family("dom", Verb).is_empty());
    }
    #[test]
    fn one_root_derives_every_part_of_speech_and_only_legal_words() {
        for root in ["pjek-", "id-", "bljud-", "dom-", "duh-", "my-", "zjemlj-"] {
            let words = derive_root(root, 2);
            for pos in [Noun, Verb, Adjective] {
                assert!(words.iter().any(|d| d.pos == pos), "{root} {pos:?}");
            }
            let mut known = BTreeSet::from([root.to_owned()]);
            for d in &words {
                assert!(
                    known.contains(&d.source),
                    "{} has no source {}",
                    d.word,
                    d.source
                );
                known.insert(d.word.clone());
                assert!(
                    ruthenian_orthography::Ruthenian::parse(&d.word).is_ok(),
                    "{}",
                    d.word
                );
                if d.pos == Verb {
                    assert!(
                        ruthenian_core::infinitive_stem(d.word.as_str()) != "?",
                        "{}",
                        d.word
                    );
                    assert!(!d.word.ends_with("czj"), "{}", d.word);
                }
            }
        }
        let has = |root, word| derive_root(root, 3).iter().any(|d| d.word == word);
        assert!(has("my-", "mytj") && !has("dom-", "domti"));
        assert!(!has("pjek-", "pjeknuovatj") && !has("dom-", "domjennnik"));
        assert!(derive_root("-", 2).is_empty());
        for (word, root) in [
            ("pjekti", "pjek"),
            ("idti", "id"),
            ("czitatj", "czit"),
            ("mytj", "my"),
            ("golova", "golov"),
            ("zjemlja", "zjemlj"),
            ("dom", "dom"),
            ("dobryj", "dobr"),
        ] {
            assert_eq!(bare_root(word), root);
        }
    }
    #[test]
    fn compounds() {
        for (l, r, w) in [
            ("voda", "provod", "vodoprovod"),
            ("polje", "vodstvo", "poljevodstvo"),
            ("czern", "zjem", "czernozjem"),
        ] {
            assert_eq!(compound(l, r), w);
        }
    }
    #[test]
    fn segments_undo_the_front_jer() {
        let roots = BTreeSet::from(["kril".to_owned(), "poln".to_owned()]);
        let root = |w: &str| segment_slavic_word(w, &roots).map(|s| s.root);
        assert_eq!(root("kriljnyj").as_deref(), Some("kril"));
        assert_eq!(root("polnyj").as_deref(), Some("poln"));
        assert_eq!(root("kriljka"), None);
    }

    #[test]
    fn segments() {
        let roots = BTreeSet::from(["uk".into(), "dom".into(), "domn".into()]);
        assert_eq!(segment_slavic_word("ucznik", &roots).unwrap().root, "uk");
        assert_eq!(
            segment_slavic_word("bjezdomnyj", &roots).unwrap().suffix,
            "nyj"
        );
    }

    #[test]
    fn compound_linker() {
        for (left, right, stem) in [
            ("nozz", "djel", "nozz"),
            ("dusz", "spasjenije", "dusz"),
            ("notczj'", "ljeg", "notcz"),
            ("vracz", "djel", "vracz"),
            ("borszcz", "var", "borszcz"),
            ("myszj'", "lov", "mysz"),
        ] {
            assert_eq!(compound(left, right), format!("{stem}e{right}"));
            assert_eq!(compound(left, ""), left);
            assert_eq!(compound("", right), right);
        }
    }
    #[test]
    fn affix_boundaries() {
        for (root, pos, rule, expected) in [
            ("russ", Noun, "-stvo", "russtvo"),
            ("mytj", Verb, "-yva-", "myvatj"),
            ("czitatj", Verb, "-ok", "czitok"),
            ("czitatj", Verb, "-ba", "czitjba"),
        ] {
            assert!(
                generate_word_family(root, pos)
                    .iter()
                    .any(|f| f.rule == rule && f.word == expected),
                "{root}{rule}"
            );
        }
        for root in ["mytj", "czitatj"] {
            for derived in generate_word_family(root, Verb) {
                assert!(
                    !derived
                        .word
                        .as_bytes()
                        .windows(2)
                        .any(|pair| pair.iter().all(|b| b"aeiouy".contains(b))),
                    "{}",
                    derived.word
                );
            }
        }
        let s = segment_slavic_word("najdobrjejszij", &BTreeSet::from(["dobr".into()])).unwrap();
        assert_eq!(
            (s.prefix.as_str(), s.root.as_str(), s.suffix.as_str()),
            ("naj", "dobr", "jejszij")
        );
    }

    #[test]
    fn the_only_vowel_of_a_root_is_not_its_theme() {
        let children = |word: &str| -> Vec<String> {
            derive_children(word, Pos::Verb, &["-ti".into()])
                .into_iter()
                .map(|d| d.word)
                .collect()
        };
        for (word, made, wrong) in [
            (
                "statj",
                ["stavatj", "stanutj"],
                ["stok", "stitj", "stovatj"],
            ),
            (
                "pjetj",
                ["pjevatj", "pjenutj"],
                ["pyvatj", "pitj", "povatj"],
            ),
            ("datj", ["davatj", "danutj"], ["dyvatj", "ditj", "dok"]),
        ] {
            let words = children(word);
            for w in made {
                assert!(words.iter().any(|x| x == w), "{word}: {w} in {words:?}");
            }
            for w in wrong {
                assert!(!words.iter().any(|x| x == w), "{word}: {w}");
            }
        }
        assert_eq!(bare_root("kovatj"), "kov");
        assert_eq!(bare_root("statj"), "sta");
    }
}
