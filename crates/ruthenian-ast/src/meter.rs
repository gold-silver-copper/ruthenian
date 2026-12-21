//! Ritm i vybory porjadka slovov.
use crate::{Clause, RealizeConfig, RealizedText, ResolveLexeme, Slot, realize::Plan};
use serde::{Deserialize, Serialize};
/// Stopa stihogo.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Foot {
    /// Jamb.
    Iamb,
    /// Horjej.
    Trochee,
    /// Daktilj.
    Dactyl,
    /// Amfibrahij.
    Amphibrach,
    /// Anapjest.
    Anapest,
}
impl Foot {
    /// Udarnyje i njeudarnyje slogi.
    pub const fn pattern(self) -> &'static [bool] {
        match self {
            Self::Iamb => &[false, true],
            Self::Trochee => &[true, false],
            Self::Dactyl => &[true, false, false],
            Self::Amphibrach => &[false, true, false],
            Self::Anapest => &[false, false, true],
        }
    }
}
/// Razmjer i rifma.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MeterSpec {
    /// Stopa.
    pub foot: Foot,
    /// Czislo stop.
    pub feet: usize,
    /// Konjec stihogo latinicej.
    #[serde(default)]
    pub rhyme_tail: Option<String>,
}
/// Udarjenija po slogam; klitiki nje imjut svojego udarjenija.
pub fn scansion(text: &RealizedText) -> Vec<bool> {
    text.tokens
        .iter()
        .flat_map(|t| (0..t.syllables.len()).map(move |i| !t.is_clitic && i == t.stress_syllable))
        .collect()
}
/// Piszet znaki udarjenija.
pub fn scansion_marks(pattern: &[bool]) -> String {
    pattern.iter().map(|s| if *s { '/' } else { '˘' }).collect()
}
/// Czislo zamjen i lisznih ili njedostajuszczih slogov, pljus odin za otsutstvije rifmy.
pub fn meter_cost(text: &RealizedText, spec: &MeterSpec) -> usize {
    distance(&scansion(text), &text.latin, spec)
}

/// Sravnivajet gotovyj rjad slogov s razmjerom.
fn distance(actual: &[bool], latin: &str, spec: &MeterSpec) -> usize {
    let foot = spec.foot.pattern();
    let len = foot.len().saturating_mul(spec.feet);
    let diff = actual
        .iter()
        .zip(foot.iter().cycle().take(len))
        .filter(|(a, b)| a != b)
        .count();
    let rhyme = spec.rhyme_tail.as_ref().is_some_and(|tail| {
        !latin
            .to_ascii_lowercase()
            .ends_with(&tail.to_ascii_lowercase())
    });
    len.abs_diff(actual.len())
        .saturating_add(diff)
        .saturating_add(usize::from(rhyme))
}
/// Odina pjerjestanovka.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MeterCandidate {
    /// Porjadok grupp.
    pub order: Vec<Slot>,
    /// Cina otklonjenija.
    pub cost: usize,
    /// Zapisj udarjenijev.
    pub scansion: String,
    /// Gotovyj stih.
    pub realized: RealizedText,
}
/// Luczszyje porjadki po cini i zapisi.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MeteredResult {
    /// Luczszyj stih.
    pub best: MeterCandidate,
    /// Do szesti luczszyh stihov.
    pub candidates: Vec<MeterCandidate>,
    /// Czislo provirjennyh porjadkov.
    pub permutations_evaluated: usize,
}
/// Pjerjebirajet naczialjnyje czasti v slovarnom porjadoci.
fn permutations(rest: &[Slot], prefix: &mut Vec<Slot>, visit: &mut impl FnMut(&[Slot])) {
    if rest.is_empty() {
        visit(prefix);
        return;
    }
    for &s in rest {
        prefix.push(s);
        let next: Vec<_> = rest.iter().copied().filter(|x| *x != s).collect();
        permutations(&next, prefix, visit);
        prefix.pop();
    }
}
/// Mjenjajet mistami pjervyje szestj czastej, pri kazzdoj zamini snova stavit klitiki.
pub fn optimize_meter<L, R: ResolveLexeme<L>>(
    clause: &Clause<L>,
    lex: &R,
    cfg: &RealizeConfig,
    spec: &MeterSpec,
) -> MeteredResult {
    let plan = Plan::new(clause, lex, cfg);
    let slots = clause.slots();
    let (start, end) = slots.split_at(slots.len().min(6));
    let mut candidates = Vec::new();
    let mut permutations_evaluated = 0;
    let evaluate = |order: Vec<Slot>| {
        let realized = plan.realize(&order, cfg);
        let pattern = scansion(&realized);
        MeterCandidate {
            order,
            cost: distance(&pattern, &realized.latin, spec),
            scansion: scansion_marks(&pattern),
            realized,
        }
    };
    permutations(start, &mut vec![], &mut |prefix| {
        candidates.push(evaluate(prefix.iter().chain(end).copied().collect()));
        candidates
            .sort_by(|a, b| (a.cost, &a.realized.surface).cmp(&(b.cost, &b.realized.surface)));
        candidates.truncate(6);
        permutations_evaluated += 1;
    });
    let best = candidates
        .first()
        .cloned()
        .unwrap_or_else(|| evaluate(slots));
    MeteredResult {
        best,
        candidates,
        permutations_evaluated,
    }
}
