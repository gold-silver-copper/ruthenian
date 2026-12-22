//! Grammaticzeskije kategorijy, i toljko oni.
//!
//! **Pjatj tipov, i kazzdyj jest izmjerjenije paradigmy** (`DIRECTION.md`,
//! `The grammar types`). Kazzdyj tip jest poln, i kazzdomu otviczajet svoj
//! numjerovanyj rozdjel grammatiki (`§`).
//!
//! Kategorija, kotoroj jazyk nje imjejet, tu sja nje javljajet. Nje javljajet sja
//! i kategorija, kotoruju jazyk *imjejet*, jesli `API` nikogda po jej nje
//! indeksirujet: `Mood`, `Voice`, `Aspect`, `Degree`, `AdjectiveForm`,
//! `ParticipleKind` i `PronounStyle` jesut nastojaszczije kategorijy, no ni
//! odna nje jest tip — oni jesut stali funkcijami, vyvodami ili niczem.
//! *Slovo* tozze nikogda nje jest tip.

/// Osmj padjezzov (§3.1).
///
/// **Otlozznyj** padjezz jest vosstanovljenoje praindojevropjejskoje `*-ōd`.
/// On imjejet svoju formu toljko v jedinstvjennom czisli muzzskogo i srjednogo
/// rodogo. V drugih mjestah on sovpadajet s roditjeljnym padjezzom (zzenskij
/// rod, jedinstvjennoje czislo) ili s datjeljnym (dvojstvjennoje i
/// mnozzestvjennoje czislo).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Case {
    /// Imjenitjeljnyj padjezz: podljezzaszczeje; citatnaja forma.
    Nominative,
    /// Zvatjeljnyj padjezz: obraszczenije k komu.
    Vocative,
    /// Vinitjeljnyj padjezz: prjamoje dopolnjenije.
    Accusative,
    /// Roditjeljnyj padjezz: prinadljezznostj, otnoszenije.
    Genitive,
    /// Otlozznyj padjezz: istocznik, proishozzdjenije, dvizzenije *ot* czega,
    /// priczina, sravnjenije.
    Ablative,
    /// Datjeljnyj padjezz: kosvjennoje dopolnjenije, poluczatjelj.
    Dative,
    /// Tvoritjeljnyj padjezz: srjedstvo, soprovozzdjenije, skazujemoje.
    Instrumental,
    /// Mjestnyj padjezz: mjesto, tjema (`o` czem). Nikogda bjez prjedlogogo.
    Locative,
}

/// Tri czisla (§3.1). **Dvojstvjennoje** czislo jest vosstanovljeno; ono imjejet
/// tri rozlicznyje formy: `nom=voc=acc`, `gen=loc`, `dat=ins=abl`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Number {
    /// Jedinstvjennoje czislo: odin prjedmjet.
    Singular,
    /// Dvojstvjennoje czislo: rovno dva prjedmjeta. Ono jest objazatjeljno pri
    /// czislitjeljnom `dva`.
    Dual,
    /// Mnozzestvjennoje czislo: tri prjedmjety i boljeje.
    Plural,
}

/// Tri rody.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Gender {
    /// Muzzskoj rod.
    Masculine,
    /// Zzenskij rod.
    Feminine,
    /// Srjednij rod.
    Neuter,
}

/// Oduszevljennostj (§3.7). Oduszevljennoje suszczestvitjeljnoje prinimajet v
/// vinitjeljnom padjezzi kosvjennuju formu: **otlozznuju** v jedinstvjennom
/// czisli, **roditjeljnuju** v mnozzestvjennom.
///
/// Svoju oduszevljennostj suszczestvitjeljnoje nosit v citatnoj formi —
/// boljszaja pjervaja bukva (§2.1). Potomu to jest paramjetr toljko tam, kdje
/// slovo sja soglasujet s glavnym suszczestvitjeljnym.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Animacy {
    /// Oduszevljennyj: zzivoje suszczestvo.
    Animate,
    /// Njeoduszevljennyj: vjeszczj.
    Inanimate,
}

/// Tri lica.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Person {
    /// Pjervoje lico: tot, kto govorit.
    First,
    /// Vtoroje lico: tot, komu govorjat.
    Second,
    /// Trjetjeje lico: tot ili to, o kom ili o czem govorjat.
    Third,
}

impl Case {
    /// Kazzdyj padjezz, v porjadoci §3.1.
    pub const ALL: [Case; 8] = [
        Case::Nominative,
        Case::Vocative,
        Case::Accusative,
        Case::Genitive,
        Case::Ablative,
        Case::Dative,
        Case::Instrumental,
        Case::Locative,
    ];
}

impl Number {
    /// Kazzdoje czislo, v porjadoci §3.1.
    pub const ALL: [Number; 3] = [Number::Singular, Number::Dual, Number::Plural];
}

impl Gender {
    /// Kazzdyj rod.
    pub const ALL: [Gender; 3] = [Gender::Masculine, Gender::Feminine, Gender::Neuter];
}

impl Animacy {
    /// Oba znaczeniji.
    pub const ALL: [Animacy; 2] = [Animacy::Animate, Animacy::Inanimate];
}

impl Person {
    /// Kazzdoje lico.
    pub const ALL: [Person; 3] = [Person::First, Person::Second, Person::Third];
}
