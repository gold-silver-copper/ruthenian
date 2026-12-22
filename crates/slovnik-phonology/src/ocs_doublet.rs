//! §2.6a Knizznyj dubljet: starocjerkovnoslavjanskij sloj rabotajet po pravilu.
//! Pravila jesut zapisany na jazyci pakjetogo `sound-law`.
//!
//! Russkij jazyk hranit unasljedovanyje i cjerkovnoslavjanskije formy rjadom:
//! `golova` / `glava`, `gorod` / `grad`, `gorozzanin` / `grazzdanin`,
//! `odin` / `jedinyj`. Cjerkovnoslavjanskaja forma znaczit tam vysokij,
//! otvljeczenyj ili tjehniczeskij registr. Rusinskij jazyk obobszczajet sje:
//! **ljubyj korjenj, kotoryj podhodit pod odino iz sootvjetstvijem §2.6, obrazujet
//! svoj knizznyj dubljet po pravilu.**
//!
//! Pravila obraszczajut sootvjetstvija §2.6:
//! - Obratnoje polnoglasije: `oro` → `ra`, `olo` → `la` (ili `lje` v korjenjah
//!   tipa `*TelT`, kak `moloko` → `mljeko`), `jerje` → `rje` (`golova` → `glava`,
//!   `gorod` → `grad`, `bjerjeg` → `brjeg`, `djerjevo` → `drjevo`,
//!   `vjerjemja` → `vrjemja`).
//! - Additivnyje refljeksy `*tj`/`*dj` → knizznyje vostocznoslavjanskije
//!   cjerkovnoslavjanskije `szcz`/`zzd` (sootvjetstvujuszczije juzzno-slavjanskim
//!   `szt`/`zzd` v tablicy §2.6: `svjetcza` → `svjeszcza`, `mjedzza` → `mjezzda`;
//!   `svjetcza` jest ustanovlenaja forma iz [`crate::psl::psl_overrides`]).
//! - Naczaljnoje vostocznoslavjanskoje `o-` (iz `*je-`) →
//!   starocjerkovnoslavjanskoje `je-` (`odin` → `jedinyj`, `oljenj` → `jeljenj`,
//!   `ozjero` → `jezjero`, `osjenj` → `jesjenj`).
//!
//! | rusinskoje slovo | knizznyj dubljet |
//! |---|---|
//! | `golova`, `gorod`, `moloko`, `bjerjeg`, `djerjevo` | `glava`, `grad`, `mljeko`, `brjeg`, `drjevo` |
//! | `svjetcza`, `gorozzanin` | `svjeszcza`, `grazzdanin` |
//! | `odin` | `jedinyj` |
//!
//! Iz pravila sljedujetje dva sljedstviji.
//!
//! - Pravilo dajet **oba** czljena pary dlja kazzdogo podhodjaszczogo korjenjego,
//!   i tam, gdje russkij jazyk znajet toljko odin. V russkom jazyci jest toljko
//!   knizznoje slovo `vrjemja`; v rusinskom jest i rodnoje `vjerjemja`. Sje jest
//!   uporjadoczenije czerjez dobavljenije, kak i sklonjenije njesklonjajemyh
//!   slovov (§12.3).
//! - Russkij jazyk jest rozvjel `storona` i `strana` v raznyje slova s raznymi
//!   znaczenijami. Rusinskij jazyk sczitajet jih odinjem slovom v dvu registru.
//!   Rozdjeljenije znaczenijego nje jest unasljedovano. Jesli jazyku nuzzno i to, i
//!   drugoje znaczenije, to kazzdoje poluczajet svoju slovarnuju zapisj po
//!   porjadku slojev §12.4, a nje po pravilu dubljetogo.
//!
//! Sloj jest **registr, a nje znaczenije**: rodnaja i knizznaja forma znaczitje
//! odino i to zze, i knizznaja forma jest pomjeczena.
//!
//! # Jeszcze nje v kodi
//!
//! - Obratnoje napravljenije. Pravilo dolzzno davatj oba czljena pary, no kod
//!   stroit toljko knizznuju formu iz rodnoj. Iz knizznoj formy `vrjemja` on
//!   rodnuju formu `vjerjemja` nje stroit.
//! - Proizvodnyje slova. Para `svjetcza` / `osvjeszczenije` trjebujet pristavku
//!   i suffiks; kod dajet toljko `svjeszcza`.
//! - Slijanije dvu russkoju slovu (`storona`, `strana`) v odino slovo s dvoma
//!   registroma. Sje jest djelo slovarjego, a nje sjego moduljego.

use std::sync::OnceLock;

use serde::{Deserialize, Serialize};
use sound_law::{Program, RuleSet, sound_laws};

use crate::psl::{DerivationStep, sanitize_ruthenian_ascii};

/// Rjezuljtat pravilogo knizznogo dubljetogo (§2.6a) dlja odinogo rusinskogo
/// slovogo.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DoubletResult {
    /// Ishodnoje rodnoje slovo, kak ono jest dano, bjez probjelov v naczali i v
    /// konci.
    pub native: String,
    /// Knizznyj dubljet. Jesli ni odino pravilo nje srabatyvajet, to sje jest
    /// ishodnoje slovo, zapisanoje malymi bukvami.
    pub learned: String,
    /// Istina, jesli slovo podhodit: hotja by odino pravilo jest srabotalo, i
    /// rjezuljtat otliczajet sja ot ishodna slova.
    pub eligible: bool,
    /// Nazvanija sootvjetstvijev §2.6, kotoryje jesut srabotali, bjez povtorov.
    /// Orfograficzeskaja czistka v sjej spisok nje popadajet.
    pub patterns: Vec<String>,
    /// Szagi vyvodogo po porjadoku: nazvanije pravilogo, forma pjerjed pravilom i
    /// forma po pravili.
    pub steps: Vec<DerivationStep>,
}

/// Pravila knizznogo dubljetogo (§2.6a) po porjadoku. Kazzdaja gruppa obraszczajet
/// odino sootvjetstvije §2.6: iz vostocznoslavjanskoj formy ona djelajet
/// starocjerkovnoslavjanskuju.
///
/// Klassy: `C` — soglasnyje bukvy; `HUSH_TAIL` — szipjaszczije soglasnyje
/// `cz`, `sz`, `zz`, `szcz`.
///
/// 1. **Korjenjy tipa `*TelT`** (`telt_*`). Vostocznoslavjanskije jazyki jesut
///    slili `*TelT` s `*TolT` v `-olo-`. Poetomu po formi `moloko` njeljzja
///    uznatj, czto starocjerkovnoslavjanskij jazyk dajet tu `-lje-`, a nje
///    `-la-`. Takije korjenjy jesut pjerjeczisljeny po odinomu: `molok-` →
///    `mljek-`, `polon-` → `pljen-`, `volok-` → `vljek-`, `szolom-` → `szlem-`.
///    Oni stojajut pjervymi, cztoby obszczeje pravilo `olo` → `la` jih nje
///    tronulo.
/// 2. **Obratnoje polnoglasije** (`pleophony_*`), toljko mjezzdu soglasnymi:
///    `oro` → `ra`, `olo` → `la`, `jerje` → `rje` (`golova` → `glava`, `gorod` →
///    `grad`, `bjerjeg` → `brjeg`). Po szipjaszczom soglasnom polnoglasije jest
///    zapisano kak `ere`, bjez `j` (§3.8, pravilo 2), i ono tozze dajet `rje`.
/// 3. **Refljeksy `*tj`, `*dj`** (`tcz_to_szcz`, `dzz_to_zzd`): additivnyje
///    rusinskije `tcz`, `dzz` → knizznyje cjerkovnoslavjanskije `szcz`, `zzd`
///    (vostocznoslavjanskaja adaptacija juzzno-slavjanskogo `szt`, `zzd`:
///    `svjetcza` → `svjeszcza`, `mjedzza` → `mjezzda`). Pravilo
///    `zzanin_to_zzdanin` dobavljajet proizvodnyje slova na `-zzanin` po korjenji
///    `gra-`: `gorozzanin` → `grazzdanin`. V takom slovi stojajet `zz`, a nje `dzz`,
///    poetomu obszczeje pravilo jego nje vidit.
/// 4. **Naczaljnoje `o-` iz `*je-`** (`init_*`) → `je-`. Po formi slovogo njeljzja
///    otliczitj `o-` iz `*je-` ot iskonna `o-` (`okno`, `ogonj`), poetomu korjenjy
///    jesut pjerjeczisljeny: `odin`, `oljen-`, `ozjer-`, `osjen-`, `osjet-`.
///    Cjeloje slovo `odin` dajet polnuju formu prilagatjeljnogo `jedinyj`;
///    v naczali dlinnogo slovogo `odin-` dajet `jedin-`.
/// 5. **Orfograficzeskaja czistka** (`clean_hush_jv`): `j` nje stojajet mjezzdu
///    szipjaszczim soglasnym i glasnym (§3.8, pravilo 2).
pub const OCS_DOUBLET_LAWS: RuleSet<'static> = sound_laws! {
    classes {
        C = [
            "p", "b", "t", "d", "k", "g", "f", "v", "s", "z", "c", "h",
            "m", "n", "l", "r", "j"
        ];
        HUSH_TAIL = ["cz", "sz", "zz", "szcz"];
    }
    rules {
        // 1. Known *TelT roots where East Slavic merged *TelT -> -olo- (OCS -lje-)
        telt_molok: "molok" => "mljek";
        telt_polon: "polon" => "pljen";
        telt_volok: "volok" => "vljek";
        telt_szolom: "szolom" => "szlem";

        // 2. East Slavic pleophony reversal -> South Slavic / OCS liquid metathesis
        pleophony_oro: "oro" => "ra" / "{C}" _ "{C}";
        pleophony_olo: "olo" => "la" / "{C}" _ "{C}";
        pleophony_jerje: "jerje" => "rje" / "{C}" _ "{C}";
        pleophony_hush_ere: "ere" => "rje" / "{HUSH_TAIL}" _ "{C}";

        // 3. *tj / *dj reflexes: additive tcz/dzz -> OCS szcz/zzd
        tcz_to_szcz: "tcz" => "szcz";
        dzz_to_zzd: "dzz" => "zzd";
        // Derived -zzanin after pleophony (gorozzanin -> grazzdanin)
        zzanin_to_zzdanin: "zzanin" => "zzdanin" / "gra" _ "";

        // 4. Initial East Slavic o- (from Proto-Slavic *je-) -> OCS je-
        init_odin_exact: "odin" => "jedinyj" / "^" _ "$";
        init_odin_stem: "odin" => "jedin" / "^" _ "";
        init_oljen: "oljen" => "jeljen" / "^" _ "";
        init_ozjer: "ozjer" => "jezjer" / "^" _ "";
        init_osjen: "osjen" => "jesjen" / "^" _ "";
        init_osjet: "osjet" => "jesjet" / "^" _ "";

        // 5. Orthographic cleanup: no `j` before vowel after hushing consonant
        clean_hush_jv: "j" => "" / "{[szcz|cz|sz|zz]}" _ "{[a|e|i|o|u|y]}";
    }
};

/// Skompilirovanaja programma pravilov [`OCS_DOUBLET_LAWS`]. Ona sja
/// kompilirujet odin raz, pri pjervom zaprosi.
static OCS_DOUBLET_PROGRAM: OnceLock<Program<'static>> = OnceLock::new();

/// Vozvraszczajet skompilirovanuju programmu `sound-law` dlja pravilov knizznogo
/// dubljetogo (§2.6a). Jesli nabor pravilov sja nje kompilirujet, funkcija
/// vozvraszczajet pustuju programmu, cztoby kod nikogda nje padal.
pub fn ocs_doublet_program() -> &'static Program<'static> {
    OCS_DOUBLET_PROGRAM.get_or_init(|| match OCS_DOUBLET_LAWS.compile() {
        Ok(p) => p,
        Err(_) => Program::from_rules(&[]),
    })
}

/// Nazvanije sootvjetstvijego §2.6, k kotoromu sja otnosit pravilo `rule_name`.
/// Sji nazvanija jesut dannyje, kotoryje vidit poljzovatjelj v spisoci
/// [`DoubletResult::patterns`]. Orfograficzeskaja czistka poluczajet nazvanije
/// `orthography` i v tot spisok nje popadajet.
fn pattern_label(rule_name: &str) -> &'static str {
    if rule_name.starts_with("telt_") || rule_name.starts_with("pleophony_") {
        "pleophony->metathesis"
    } else if rule_name == "tcz_to_szcz" {
        "tcz->szcz (*tj)"
    } else if rule_name == "dzz_to_zzd" || rule_name == "zzanin_to_zzdanin" {
        "dzz->zzd (*dj)"
    } else if rule_name.starts_with("init_") {
        "initial o->je (*je-)"
    } else {
        "orthography"
    }
}

/// Provjerjajet, obrazujet li rusinskoje slovo knizznyj dubljet po §2.6a.
pub fn is_eligible_for_ocs_doublet(qru: &str) -> bool {
    generate_ocs_doublet(qru).eligible
}

/// Stroit knizznyj dubljet rusinskogo slovogo po §2.6a i vozvraszczajet polnyj
/// sljed vyvodogo.
///
/// Slovo sja privodit k malym bukvam. Pravila sja primjenjajut po odinomu, v
/// porjadku [`OCS_DOUBLET_LAWS`], i kazzdoje srabotavszeje pravilo dajet odin
/// szag sljedogo. Slovo podhodit, jesli hotja by odino pravilo jest srabotalo i
/// rjezuljtat otliczajet sja ot ishodna slova.
pub fn generate_ocs_doublet(qru: &str) -> DoubletResult {
    let trimmed = qru.trim();
    let lower = trimmed.to_ascii_lowercase();
    let program = ocs_doublet_program();

    let mut current = lower.clone();
    let mut steps = Vec::new();
    let mut patterns = Vec::new();

    for rule in program.rules() {
        let single = Program::from_rules(std::slice::from_ref(rule));
        let after = single.apply(&current);
        if after != current {
            let label = pattern_label(rule.name.as_ref());
            if label != "orthography" && !patterns.iter().any(|p| p == label) {
                patterns.push(label.to_owned());
            }
            steps.push(DerivationStep {
                rule: rule.name.to_string(),
                before: current,
                after: after.clone(),
            });
            current = after;
        }
    }

    let learned = sanitize_ruthenian_ascii(&current);
    let eligible = !steps.is_empty() && learned != lower;

    DoubletResult {
        native: trimmed.to_owned(),
        learned,
        eligible,
        patterns,
        steps,
    }
}
