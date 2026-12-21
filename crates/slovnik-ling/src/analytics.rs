//! Djetjerminirovanaja statistika, kotoruju sczitajet sam klijent. Vsje
//! informacionnyje mjery jesut v bitah.
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// Rasstojanija mjezzdu jazykami, djerjevo i ploskaja karta.
mod distance;
#[cfg(test)]
mod tests;
pub use distance::*;
/// Tipologija: razmjery paradigmov i avtomaty klassov.
mod typology;
pub use typology::*;

/// Paradigma odinogo slovogo: citatnaja forma i formy po jaczejkam.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ParadigmTable {
    /// Citatnaja forma slovogo.
    pub lemma: String,
    /// Nazvanije jaczejki → forma; odino nabljudjenije na jaczejku.
    pub cells: BTreeMap<String, String>,
}

/// Otczet o zadaczi zapolnjenijego jaczejkov paradigmy (`PCFP`, `Paradigm Cell
/// Filling Problem`): skoljko odina jaczejka govorit o drugoj.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PcfpReport {
    /// Nazvanija jaczejkov, obszczih vsjem paradigmam.
    pub cells: Vec<String>,
    /// Czislo paradigmov.
    pub paradigms: usize,
    /// Czislo razlicznyh obrazjecov.
    pub distinct_patterns: usize,
    /// Entropija obrazjecov, v bitah.
    pub paradigm_entropy: f64,
    /// Entropija kazzdoj jaczejki, v porjadoci poljego `cells`.
    pub cell_entropy: Vec<f64>,
    /// Stroka `i`, stolbjec `j`: `H(j | i)`.
    pub conditional_entropy: Vec<Vec<f64>>,
    /// Srjednoje vnje diagonali znaczenije `1 − H(j | i)/H(j)`; postojannaja
    /// cjelj jest prjedskazujema.
    pub average_predictability: f64,
    /// Glavnyje formy, vybranyje zzadnym poiskom.
    pub principal_parts: Vec<String>,
    /// `None`, jesli ograniczenyj tocznyj poisk nje jest dokazal minimaljnosti.
    pub optimal_principal_parts: Option<Vec<String>>,
    /// Srjednaja dolja izbytocznyh jaczejkov; vsje czisla sczitajet vmjestje.
    pub syncretism: f64,
}

/// Sczitajet, skoljko raz jest dano kazzdoje znaczenije.
fn histogram<T: Ord>(xs: impl Iterator<Item = T>) -> BTreeMap<T, usize> {
    let mut counts = BTreeMap::new();
    for x in xs {
        *counts.entry(x).or_default() += 1;
    }
    counts
}
/// Entropija znaczenijev v spisoci, v bitah.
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
/// Dolja `a / b`; nolj, jesli `b` jest nolj.
fn ratio(a: usize, b: usize) -> f64 {
    if b == 0 { 0. } else { a as f64 / b as f64 }
}

/// Sravnivajet slovoizmjenjenije, a nje uznajet slova po jih osnovam. Ostavljajet
/// toljko jaczejki, kotoryje jesut u vsjeh paradigmov i nje jesut pusty, i
/// snimajet s kazzdoj stroki jeje najdlinnjejszoje obszczeje naczalo v znakah
/// `Unicode`. Potomu czeredovanije v osnovi jest czastj izmjerjajemoj formy.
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
/// Zzadnyj vybor glavnyh formov. Kazzdyj szag vybirajet jaczejku, pri kotoroj
/// czislo jeszcze njerazliczimyh parov razlicznyh obrazjecov jest najmaljejszoje.
/// Pary sczitajet vnutri blokov razbijenijego, potomu kvadraticznoje mnozzestvo
/// parov nje jest strojeno. Vozvraszczajet nomjery vybranyh jaczejkov.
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
/// Tocznyj poisk: nahodit najmaljejszoje mnozzestvo jaczejkov, kotoroje
/// razliczajet kazzduju paru obrazjecov. Vjetvit po najkorotczejszoj jeszcze
/// njepokrytoj raznici i probujet vsje jeje jaczejki. Vozvraszczajet `None`,
/// jesli czislo obrazjecov prjevyszajet 128, czislo jaczejkov prjevyszajet 64
/// ili zapas szagov jest isczerpan.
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
    /// Rjekursivnyj szag poiskogo. `chosen` jest maska vybranyh jaczejkov, `best`
    /// hranit najmaljejszij izvjestnyj nabor, `fuel` jest zapas szagov. `None`
    /// znaczit, czto zapas jest isczerpan.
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

/// Slovo i jego czastota v tjeksti.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Frequency {
    /// Slovo v malyh bukvah.
    pub word: String,
    /// Skoljko raz slovo jest v tjeksti.
    pub count: usize,
}
/// Toczka krivoj rostogo slovarjego: skoljko razlicznyh slovov jest po dannom
/// czisli slovoupotrjebljenijev.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct GrowthPoint {
    /// Czislo proczitanyh slovoupotrjebljenijev.
    pub tokens: usize,
    /// Czislo razlicznyh slovov v jih.
    pub types: usize,
}
/// Statistika korpusogo: czastoty, zakon `Zipf`, zakon `Heaps` i slova, kotoryje
/// jesut v tjeksti odin raz.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CorpusStats {
    /// Czislo slovoupotrjebljenijev.
    pub tokens: usize,
    /// Czislo razlicznyh slovov.
    pub types: usize,
    /// Slova po ubyvaniju czastoty.
    pub frequencies: Vec<Frequency>,
    /// Pokazatjelj zakonogo `Zipf`: naklon prjamoj `ln` czastoty po `ln` rangu,
    /// s obratnym znakom.
    pub zipf_alpha: f64,
    /// Kaczestvo podgonki `R²` dlja zakonogo `Zipf`.
    pub zipf_r2: f64,
    /// Krivaja rostogo slovarjego; czastj toczkov jest propuszczena dlja risunokogo.
    pub growth: Vec<GrowthPoint>,
    /// Mnozzitjelj `K` zakonogo `Heaps`: `V = K·N^β`.
    pub heaps_k: f64,
    /// Pokazatjelj `β` zakonogo `Heaps`.
    pub heaps_beta: f64,
    /// Kaczestvo podgonki `R²` dlja zakonogo `Heaps`.
    pub heaps_r2: f64,
    /// Otnoszenije czislogo razlicznyh slovov k czislu slovoupotrjebljenijev.
    pub ttr: f64,
    /// Czislo slovov, kotoryje jesut v tjeksti odin raz.
    pub hapax_count: usize,
    /// Dolja slovov, kotoryje jesut v tjeksti odin raz, v czisli razlicznyh slovov.
    pub hapax_ratio: f64,
}

/// Djelit tjekst na slova. Slovo jest rjad bukvov i apostrofov s hotja by
/// odinoj bukvoj.
fn words(text: &str) -> impl Iterator<Item = &str> {
    text.split(|c: char| !c.is_alphabetic() && !matches!(c, '\'' | '’' | 'ʼ'))
        .filter(|w| w.chars().any(char::is_alphabetic))
}

// Streaming centered moments of log y on log x. Degenerate fits have R²=0.
/// Potokovaja linjejnaja rjegrjessija `ln y` po `ln x`: hranit centraljnyje
/// momjenty. Vyrozzdjenaja podgonka dajet `R² = 0`.
#[derive(Default)]
struct Regression {
    /// Czislo toczkov.
    n: f64,
    /// Srjednoje znaczenije `ln x`.
    x: f64,
    /// Srjednoje znaczenije `ln y`.
    y: f64,
    /// Summa kvadratov otklonjenijev `ln x`.
    xx: f64,
    /// Summa proizvjedjenijev otklonjenijev `ln x` i `ln y`.
    xy: f64,
    /// Summa kvadratov otklonjenijev `ln y`.
    yy: f64,
}
impl Regression {
    /// Dobavljajet toczku `(x, y)`.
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
    /// Vozvraszczajet mnozzitjelj, naklon i `R²`.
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

/// Podgonka idjet po kazzdomu rangu i po kazzdomu naczalu tjekstogo; toljko v
/// vozvraszczajemom risunoci jest propuszczena czastj toczkov.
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

/// Kljuczevoje slovo v kontjeksti (`KWIC`): odino mjesto v tjeksti.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct KwicHit {
    /// Nomjer slovogo v tjeksti, ot nolja.
    pub token_index: usize,
    /// Slova sljeva, v ishodnom napisaniji.
    pub left: String,
    /// Samo slovo, kak jest v tjeksti.
    pub keyword: String,
    /// Slova sprava, v ishodnom napisaniji.
    pub right: String,
}

/// Sravnivajet cjelyje slova bjez razliczijego vjelikih i malyh bukvov; kontjekst
/// sohranjajet ishodnoje napisanije. `window` jest czislo slovov s kazzdoj
/// storony, `limit` jest najvjeliczejszoje czislo najdjenyh mjestov.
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
