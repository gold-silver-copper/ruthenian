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
/// Rozmjer i rifma.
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

/// Sravnivajet gotovyj rjad slogov s rozmjerom.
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
    /// Cjena otklonjenija.
    pub cost: usize,
    /// Zapisj udarjenijev.
    pub scansion: String,
    /// Gotovyj stih.
    pub realized: RealizedText,
}
/// Luczszyje porjadki po cjeni i zapisi.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MeteredResult {
    /// Luczszyj stih.
    pub best: MeterCandidate,
    /// Do szesti luczszyh stihov.
    pub candidates: Vec<MeterCandidate>,
    /// Czislo provjerjennyh porjadkov.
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
/// Mjenjajet mjestami pjervyje szestj czastej, pri kazzdoj zamjeni snova stavit klitiki.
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
/// Porjadok rifmovanijego strofy.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum RhymeScheme {
    /// Bjez rifmy.
    #[default]
    None,
    /// Parnyje rifmy (`AABB`).
    Couplet,
    /// Pjerjekrjestnyje rifmy (`ABAB`).
    Alternate,
    /// Ohvatnyje rifmy (`ABBA`).
    Enclosed,
}
/// Czislo znakov rifmy po umolczaniju.
const fn default_rhyme_len() -> usize {
    2
}
/// Rozmjer i rifmovanije strofy.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StanzaSpec {
    /// Stopa.
    pub foot: Foot,
    /// Czislo stop v kazzdoj stroci.
    pub feet: usize,
    /// Porjadok rifmovanijego.
    #[serde(default)]
    pub rhyme: RhymeScheme,
    /// Czislo posljednih znakov dlja rifmy.
    #[serde(default = "default_rhyme_len")]
    pub rhyme_len: usize,
}
/// Luczszyje stroki strofy s rifmoj.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StanzaResult {
    /// Izbrannyje stroki.
    pub lines: Vec<MeterCandidate>,
    /// Obszczaja cjena otklonjenijego.
    pub total_cost: usize,
    /// Czislo sovpavszih par rifmy.
    pub matched_rhyme_pairs: usize,
    /// Obszczeje czislo par rifmy.
    pub total_rhyme_pairs: usize,
    /// Gotovaja strofa.
    pub text: RealizedText,
}
/// Posljedneje slovo stroki malymi bukvami bjez znakov prjepinanijego.
fn final_word(latin: &str) -> String {
    latin
        .split_whitespace()
        .last()
        .unwrap_or("")
        .trim_matches(|c: char| !c.is_ascii_alphabetic() && c != '\'')
        .to_ascii_lowercase()
}
/// Proverjajet rifmu dvuh strok po posljednim `len` znakam raznyh slovov.
fn lines_rhyme(a: &str, b: &str, len: usize) -> bool {
    if len == 0 {
        return true;
    }
    let wa = final_word(a);
    let wb = final_word(b);
    if wa.len() < len || wb.len() < len || wa == wb {
        return false;
    }
    wa.get(wa.len() - len..) == wb.get(wb.len() - len..)
}
/// Pary strok, kotoryje dolzzny rifmovatjsja po dannomu porjadoku.
fn rhyme_pairs(len: usize, scheme: RhymeScheme) -> Vec<(usize, usize)> {
    let mut pairs = vec![];
    match scheme {
        RhymeScheme::None => {}
        RhymeScheme::Couplet => {
            let mut i = 0;
            while i + 1 < len {
                pairs.push((i, i + 1));
                i += 2;
            }
        }
        RhymeScheme::Alternate => {
            let mut i = 0;
            while i + 3 < len {
                pairs.push((i, i + 2));
                pairs.push((i + 1, i + 3));
                i += 4;
            }
        }
        RhymeScheme::Enclosed => {
            let mut i = 0;
            while i + 3 < len {
                pairs.push((i, i + 3));
                pairs.push((i + 1, i + 2));
                i += 4;
            }
        }
    }
    pairs
}
/// Sobirajet do `limit` luczszyh pjerjestanovok odinoj stroki.
fn line_pool<L, R: ResolveLexeme<L>>(
    clause: &Clause<L>,
    lex: &R,
    cfg: &RealizeConfig,
    spec: &MeterSpec,
    limit: usize,
) -> Vec<MeterCandidate> {
    let plan = Plan::new(clause, lex, cfg);
    let slots = clause.slots();
    let (start, end) = slots.split_at(slots.len().min(6));
    let mut candidates = Vec::new();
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
        candidates.truncate(limit);
    });
    if candidates.is_empty() {
        candidates.push(evaluate(slots));
    }
    candidates
}
/// Podbor porjadka slovov dlja cjeloj strofy s uczetom rozmjera i rifmy.
pub fn optimize_stanza<L, R: ResolveLexeme<L>>(
    clauses: &[Clause<L>],
    lex: &R,
    cfg: &RealizeConfig,
    spec: &StanzaSpec,
) -> StanzaResult {
    let line_spec = MeterSpec {
        foot: spec.foot,
        feet: spec.feet,
        rhyme_tail: None,
    };
    let pools: Vec<Vec<MeterCandidate>> = clauses
        .iter()
        .map(|c| line_pool(c, lex, cfg, &line_spec, 16))
        .collect();
    let mut chosen: Vec<Option<MeterCandidate>> = vec![None; clauses.len()];
    let pairs = rhyme_pairs(clauses.len(), spec.rhyme);
    let mut matched_rhyme_pairs = 0usize;
    let rhyme_penalty = 3usize;

    for &(ia, ib) in &pairs {
        if let (Some(pa), Some(pb)) = (pools.get(ia), pools.get(ib)) {
            let mut best_pair: Option<(usize, bool, &MeterCandidate, &MeterCandidate)> = None;
            for ca in pa {
                for cb in pb {
                    let rh = lines_rhyme(&ca.realized.latin, &cb.realized.latin, spec.rhyme_len);
                    let score = ca.cost.saturating_add(cb.cost).saturating_add(if rh {
                        0
                    } else {
                        rhyme_penalty
                    });
                    let better = match best_pair {
                        None => true,
                        Some((bs, _, ba, bb)) => {
                            (score, &ca.realized.surface, &cb.realized.surface)
                                < (bs, &ba.realized.surface, &bb.realized.surface)
                        }
                    };
                    if better {
                        best_pair = Some((score, rh, ca, cb));
                    }
                }
            }
            if let Some((_, rh, ca, cb)) = best_pair {
                if rh {
                    matched_rhyme_pairs += 1;
                }
                if let Some(slot) = chosen.get_mut(ia) {
                    *slot = Some(ca.clone());
                }
                if let Some(slot) = chosen.get_mut(ib) {
                    *slot = Some(cb.clone());
                }
            }
        }
    }

    let mut lines = Vec::with_capacity(clauses.len());
    for (i, slot) in chosen.into_iter().enumerate() {
        if let Some(c) = slot {
            lines.push(c);
        } else if let Some(first) = pools.get(i).and_then(|p| p.first()) {
            lines.push(first.clone());
        }
    }

    let total_rhyme_pairs = pairs.len();
    let total_cost = lines.iter().map(|l| l.cost).sum::<usize>().saturating_add(
        total_rhyme_pairs
            .saturating_sub(matched_rhyme_pairs)
            .saturating_mul(rhyme_penalty),
    );
    let mut text = RealizedText::default();
    for (i, line) in lines.iter().enumerate() {
        text.append(line.realized.clone(), "\n", &format!("lines[{i}]."));
    }
    StanzaResult {
        lines,
        total_cost,
        matched_rhyme_pairs,
        total_rhyme_pairs,
        text,
    }
}
