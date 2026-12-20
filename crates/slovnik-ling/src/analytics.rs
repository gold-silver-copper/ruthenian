//! Deterministic, client-side statistics. All information measures are in bits.
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

mod distance;
#[cfg(test)]
mod tests;
pub use distance::*;
mod typology;
pub use typology::*;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ParadigmTable {
    pub lemma: String,
    /// Cell name → surface form, one observation per cell.
    pub cells: BTreeMap<String, String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PcfpReport {
    pub cells: Vec<String>,
    pub paradigms: usize,
    pub distinct_patterns: usize,
    pub paradigm_entropy: f64,
    pub cell_entropy: Vec<f64>,
    /// Row i, column j: H(j | i).
    pub conditional_entropy: Vec<Vec<f64>>,
    /// Mean off-diagonal 1 − H(j | i)/H(j); constant targets are predictable.
    pub average_predictability: f64,
    pub principal_parts: Vec<String>,
    /// None when the bounded exact search could not certify minimality.
    pub optimal_principal_parts: Option<Vec<String>>,
    /// Mean fraction of redundant slots, pooling across numbers.
    pub syncretism: f64,
}

fn histogram<T: Ord>(xs: impl Iterator<Item = T>) -> BTreeMap<T, usize> {
    let mut counts = BTreeMap::new();
    for x in xs {
        *counts.entry(x).or_default() += 1;
    }
    counts
}
fn entropy<T: Ord>(xs: impl Iterator<Item = T>) -> f64 {
    let counts = histogram(xs);
    let n = counts.values().sum::<usize>() as f64;
    counts
        .values()
        .map(|&c| {
            let p = c as f64 / n;
            -p * p.log2()
        })
        .fold(0., |sum, x| sum + x)
}
fn ratio(a: usize, b: usize) -> f64 {
    if b == 0 { 0. } else { a as f64 / b as f64 }
}

/// Compare inflection rather than identifying lexemes by their stems. Restrict to
/// the shared nonempty grid and strip each row's longest common Unicode prefix.
/// A stem alternation therefore remains part of the measured realization.
pub fn compute_pcfp(paradigms: &[ParadigmTable]) -> PcfpReport {
    let cells: Vec<_> = paradigms
        .first()
        .into_iter()
        .flat_map(|p| p.cells.keys())
        .filter(|k| {
            paradigms
                .iter()
                .all(|p| p.cells.get(*k).is_some_and(|s| !s.is_empty()))
        })
        .cloned()
        .collect();
    let mut redundant = 0;
    let rows: Vec<Vec<&str>> = paradigms
        .iter()
        .map(|p| {
            let forms: Vec<_> = cells
                .iter()
                .filter_map(|k| p.cells.get(k).map(String::as_str))
                .collect();
            redundant += forms.len() - forms.iter().collect::<BTreeSet<_>>().len();
            let mut prefix = forms.first().copied().unwrap_or_default();
            for form in &forms {
                while !form.starts_with(prefix) {
                    prefix = prefix
                        .char_indices()
                        .next_back()
                        .and_then(|(i, _)| prefix.get(..i))
                        .unwrap_or_default();
                }
            }
            forms
                .into_iter()
                .map(|s| s.strip_prefix(prefix).unwrap_or(s))
                .collect()
        })
        .collect();
    let columns: Vec<Vec<_>> = (0..cells.len())
        .map(|i| rows.iter().filter_map(|r| r.get(i)).collect())
        .collect();
    let cell_entropy: Vec<_> = columns.iter().map(|c| entropy(c.iter())).collect();
    let mut predictable = 0.;
    let mut pairs = 0;
    let conditional_entropy = columns
        .iter()
        .zip(&cell_entropy)
        .enumerate()
        .map(|(i, (ci, hi))| {
            columns
                .iter()
                .zip(&cell_entropy)
                .enumerate()
                .map(|(j, (cj, &hj))| {
                    if i == j {
                        return 0.;
                    }
                    let h = (entropy(ci.iter().zip(cj)) - hi).clamp(0., hj.max(0.));
                    predictable += if hj > 0. { 1. - h / hj } else { 1. };
                    pairs += 1;
                    h
                })
                .collect()
        })
        .collect();
    let patterns: Vec<_> = rows.iter().collect::<BTreeSet<_>>().into_iter().collect();
    let greedy = greedy_parts(&patterns, cells.len());
    let names = |ids: Vec<usize>| {
        ids.into_iter()
            .filter_map(|i| cells.get(i).cloned())
            .collect()
    };
    let optimal_principal_parts = optimal_parts(&patterns, &greedy).map(names);
    PcfpReport {
        principal_parts: names(greedy),
        optimal_principal_parts,
        paradigms: rows.len(),
        distinct_patterns: patterns.len(),
        paradigm_entropy: entropy(rows.iter()),
        average_predictability: match cells.len() {
            0 => 0.,
            1 => 1.,
            _ => predictable / (pairs as f64),
        },
        syncretism: ratio(redundant, cells.len().saturating_mul(rows.len())),
        cells,
        cell_entropy,
        conditional_entropy,
    }
}

// Greedily separate the most still-indistinguishable pairs of distinct patterns.
// Counting pairs inside partition blocks avoids constructing the quadratic universe.
fn greedy_parts(rows: &[&Vec<&str>], n: usize) -> Vec<usize> {
    let mut parts = Vec::new();
    let mut groups = vec![0; rows.len()];
    while rows.len() > 1 {
        let partition = |i: usize| groups.iter().zip(rows).map(move |(g, r)| (*g, r.get(i)));
        let Some(best) = (0..n).filter(|i| !parts.contains(i)).min_by_key(|&i| {
            histogram(partition(i))
                .into_values()
                .map(|c| (c as u128) * (c as u128))
                .sum::<u128>()
        }) else {
            break;
        };
        parts.push(best);
        let mut labels = BTreeMap::new();
        groups = partition(best)
            .map(|key| {
                let next = labels.len();
                *labels.entry(key).or_insert(next)
            })
            .collect();
        if labels.len() == rows.len() {
            break;
        }
    }
    parts
}

// Exact minimum hitting set: every pair of patterns must differ on a selected
// cell. Branch on the shortest unhit difference, trying all its cells.
fn optimal_parts(rows: &[&Vec<&str>], greedy: &[usize]) -> Option<Vec<usize>> {
    if greedy.len() <= 1 {
        return Some(greedy.to_vec());
    }
    if rows.len() > 128 || rows.first()?.len() > 64 {
        return None;
    }
    let mut masks = BTreeSet::new();
    for (i, a) in rows.iter().enumerate() {
        for b in rows.iter().take(i) {
            let mask = a
                .iter()
                .zip(b.iter())
                .enumerate()
                .fold(0u64, |m, (k, (x, y))| m | (u64::from(x != y) << k));
            masks.insert(mask);
        }
    }
    let mut masks: Vec<_> = masks.into_iter().collect();
    masks.sort_by_key(|m| m.count_ones());
    fn improve(masks: &[u64], chosen: u64, best: &mut Vec<usize>, fuel: &mut usize) -> Option<()> {
        if chosen.count_ones() as usize >= best.len() {
            return Some(());
        }
        *fuel = fuel.checked_sub(masks.len())?;
        let Some(mut remaining) = masks.iter().copied().find(|m| m & chosen == 0) else {
            *best = (0..64).filter(|i| chosen & (1 << i) != 0).collect();
            return Some(());
        };
        while remaining != 0 {
            improve(
                masks,
                chosen | (remaining & remaining.wrapping_neg()),
                best,
                fuel,
            )?;
            remaining &= remaining - 1;
        }
        Some(())
    }
    let mut best = greedy.to_vec();
    let mut fuel = 5_000_000;
    improve(&masks, 0, &mut best, &mut fuel)?;
    Some(best)
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Frequency {
    pub word: String,
    pub count: usize,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct GrowthPoint {
    pub tokens: usize,
    pub types: usize,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CorpusStats {
    pub tokens: usize,
    pub types: usize,
    pub frequencies: Vec<Frequency>,
    pub zipf_alpha: f64,
    pub zipf_r2: f64,
    pub growth: Vec<GrowthPoint>,
    pub heaps_k: f64,
    pub heaps_beta: f64,
    pub heaps_r2: f64,
    pub ttr: f64,
    pub hapax_count: usize,
    /// Hapax legomena as a proportion of types.
    pub hapax_ratio: f64,
}

fn words(text: &str) -> impl Iterator<Item = &str> {
    text.split(|c: char| !c.is_alphabetic() && !matches!(c, '\'' | '’' | 'ʼ'))
        .filter(|w| w.chars().any(char::is_alphabetic))
}

// Streaming centered moments of log y on log x. Degenerate fits have R²=0.
#[derive(Default)]
struct Regression {
    n: f64,
    x: f64,
    y: f64,
    xx: f64,
    xy: f64,
    yy: f64,
}
impl Regression {
    fn push(&mut self, x: usize, y: usize) {
        let (x, y) = ((x as f64).ln(), (y as f64).ln());
        self.n += 1.;
        let (dx, dy) = (x - self.x, y - self.y);
        self.x += dx / self.n;
        self.y += dy / self.n;
        self.xx += dx * (x - self.x);
        self.xy += dx * (y - self.y);
        self.yy += dy * (y - self.y);
    }
    fn fit(self) -> (f64, f64, f64) {
        let slope = if self.xx > 0. { self.xy / self.xx } else { 0. };
        let r2 = if self.yy > 0. {
            (slope * self.xy / self.yy).clamp(0., 1.)
        } else {
            0.
        };
        (
            if self.n == 0. {
                0.
            } else {
                (self.y - slope * self.x).exp()
            },
            slope,
            r2,
        )
    }
}

/// Fit every rank and every token prefix; only the returned plot is downsampled.
pub fn analyze_corpus(text: &str) -> CorpusStats {
    let mut counts = BTreeMap::<String, usize>::new();
    let mut growth = Vec::new();
    let mut heaps = Regression::default();
    let mut tokens = 0;
    for word in words(text) {
        tokens += 1;
        *counts.entry(word.to_lowercase()).or_default() += 1;
        heaps.push(tokens, counts.len());
        if tokens % (tokens / 128).max(1) == 0 {
            growth.push(GrowthPoint {
                tokens,
                types: counts.len(),
            });
        }
    }
    let types = counts.len();
    if tokens != 0 && growth.last().is_none_or(|p| p.tokens != tokens) {
        growth.push(GrowthPoint { tokens, types });
    }
    let mut frequencies: Vec<_> = counts
        .into_iter()
        .map(|(word, count)| Frequency { word, count })
        .collect();
    frequencies.sort_by_key(|f| std::cmp::Reverse(f.count));
    let mut zipf = Regression::default();
    for (i, f) in frequencies.iter().enumerate() {
        zipf.push(i + 1, f.count);
    }
    let (_, slope, zipf_r2) = zipf.fit();
    let (heaps_k, heaps_beta, heaps_r2) = heaps.fit();
    let hapax_count = frequencies.iter().filter(|f| f.count == 1).count();
    CorpusStats {
        tokens,
        types,
        frequencies,
        growth,
        zipf_alpha: 0. - slope,
        zipf_r2,
        heaps_k,
        heaps_beta,
        heaps_r2,
        ttr: ratio(types, tokens),
        hapax_count,
        hapax_ratio: ratio(hapax_count, types),
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct KwicHit {
    pub token_index: usize,
    pub left: String,
    pub keyword: String,
    pub right: String,
}

/// Whole-token, case-insensitive match; context retains the original spelling.
pub fn kwic_concordance(text: &str, query: &str, window: usize, limit: usize) -> Vec<KwicHit> {
    let tokens: Vec<_> = words(text).collect();
    let query = query.trim().to_lowercase();
    tokens
        .iter()
        .enumerate()
        .filter(|(_, w)| w.to_lowercase() == query)
        .take(limit)
        .map(|(i, w)| KwicHit {
            token_index: i,
            left: tokens
                .get(i.saturating_sub(window)..i)
                .unwrap_or_default()
                .join(" "),
            keyword: w.to_string(),
            right: tokens
                .get(i + 1..)
                .unwrap_or_default()
                .iter()
                .take(window)
                .copied()
                .collect::<Vec<_>>()
                .join(" "),
        })
        .collect()
}
