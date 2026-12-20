//! §2.6a Productive OCS Learned Doublet Generator implemented with `sound-law`.
//!
//! Any eligible East Slavic Ruthenian root may form its OCS-shaped learned
//! register doublet by rule:
//! - Pleophony reversal: `oro` → `ra`, `olo` → `la` (or `lje` for `*TelT` roots
//!   like `moloko` → `mljeko`), `jerje` → `rje` (`golova` → `glava`, `gorod` →
//!   `grad`, `bjerjeg` → `brjeg`, `djerjevo` → `drjevo`, `vjerjemja` → `vrjemja`)
//! - Additive `*tj`/`*dj` → OCS `szcz`/`zzd` (`svjetcza` → `svjeszcza`,
//!   `mjedzza` → `mjezzda`)
//! - Initial East Slavic `o-` (from `*je-`) → OCS `je-` (`odin` → `jedinyj`,
//!   `oljenj` → `jeljenj`, `ozjero` → `jezjero`, `osjenj` → `jesjenj`).

use std::sync::OnceLock;

use serde::{Deserialize, Serialize};
use sound_law::{Program, RuleSet, sound_laws};

use crate::psl::{DerivationStep, sanitize_ruthenian_ascii};

/// Result of applying the §2.6a OCS learned-doublet generator to a Ruthenian word.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DoubletResult {
    pub native: String,
    pub learned: String,
    pub eligible: bool,
    pub patterns: Vec<String>,
    pub steps: Vec<DerivationStep>,
}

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

static OCS_DOUBLET_PROGRAM: OnceLock<Program<'static>> = OnceLock::new();

/// Return the compiled §2.6a OCS learned-doublet `sound-law` program.
pub fn ocs_doublet_program() -> &'static Program<'static> {
    OCS_DOUBLET_PROGRAM.get_or_init(|| match OCS_DOUBLET_LAWS.compile() {
        Ok(p) => p,
        Err(_) => Program::from_rules(&[]),
    })
}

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

/// Check whether a Ruthenian word is eligible for §2.6a OCS learned doublet formation.
pub fn is_eligible_for_ocs_doublet(qru: &str) -> bool {
    generate_ocs_doublet(qru).eligible
}

/// Generate the §2.6a OCS-shaped learned doublet of a Ruthenian word with full trace.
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
