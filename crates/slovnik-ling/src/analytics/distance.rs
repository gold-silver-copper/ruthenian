//! Ljeksiczeskije rasstojanija mjezzdu jazykami: rasstojanije pravki
//! (`Levenshtein`), matrica rasstojanijev, djerjevo, strojenoje sojedinjenijem
//! sosjedov (`neighbor joining`), i klassiczeskoje mnogomjernoje szkalirovanije
//! (`MDS`). Vsje jest djetjerminirovano: odin vhod vsjegda dajet odin otvjet.
use super::*;

/// Rasstojanije pravki s cjenoj odin za kazzduju pravku znakogo `Unicode`,
/// djeljenoje na dlinu dlinnjejszoj stroki.
pub fn normalized_levenshtein(a: &str, b: &str) -> f64 {
    let mut row: Vec<_> = (0..=b.chars().count()).collect();
    for (i, c) in a.chars().enumerate() {
        let mut diag = i;
        let mut left = i + 1;
        if let Some(first) = row.first_mut() {
            *first = left;
        }
        for (above, d) in row.iter_mut().skip(1).zip(b.chars()) {
            let next = (diag + usize::from(c != d)).min(left.min(*above) + 1);
            diag = *above;
            *above = next;
            left = next;
        }
    }
    ratio(
        row.last().copied().unwrap_or_default(),
        a.chars().count().max(row.len() - 1),
    )
}

/// Jazyk × spiski ponjatijev v odinom porjadoci; pustaja stroka znaczit, czto
/// slovogo nje jest. Vnje diagonali otsutstvujuszczeje slovo (i hvost
/// korotczejszogo spisokogo) stoit odinu jedinicu pravki.
pub fn distance_matrix(lists: &[Vec<String>]) -> Vec<Vec<f64>> {
    lists
        .iter()
        .enumerate()
        .map(|(i, a)| {
            lists
                .iter()
                .enumerate()
                .map(|(j, b)| {
                    if i == j {
                        return 0.;
                    }
                    let n = a.len().max(b.len());
                    if n == 0 {
                        return 1.;
                    }
                    let shared = a.iter().zip(b).map(|(x, y)| {
                        if x.is_empty() || y.is_empty() {
                            1.
                        } else {
                            normalized_levenshtein(x, y)
                        }
                    });
                    (shared.sum::<f64>() + a.len().abs_diff(b.len()) as f64) / n as f64
                })
                .collect()
        })
        .collect()
}

/// Provjerjajet matricu rasstojanijev: razmjer `n × n`, nolj na diagonali,
/// simmjetrija, konjecznyje njeotricatjeljnyje znaczenija.
fn valid(n: usize, d: &[Vec<f64>]) -> bool {
    d.len() == n
        && d.iter().enumerate().all(|(i, r)| {
            r.len() == n
                && r.iter().enumerate().all(|(j, &x)| {
                    (0.0..=1e100).contains(&x)
                        && (i != j || x == 0.)
                        && d.get(j).and_then(|s| s.get(i)) == Some(&x)
                })
        })
}

/// Vjetvj djerjevogo: ot roditjelja k potomoku.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct NjBranch {
    /// Nomjer uzjelogo-roditjeljego.
    pub parent: usize,
    /// Nomjer uzjelogo-potomokogo.
    pub child: usize,
    /// Dlina vjetvi; mozzet bytj otricatjeljna.
    pub length: f64,
}
/// Djerjevo, strojenoje sojedinjenijem sosjedov.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct NjTree {
    /// Nomjer listogo jest jego mjesto v sjem spisoci; vnutrjennyje uzjely
    /// sljedujut v porjadoci sojedinjenijego.
    pub names: Vec<String>,
    /// Vsje vjetvi djerjevogo.
    pub branches: Vec<NjBranch>,
    /// Djerjevo v zapisi `Newick`.
    pub newick: String,
}

/// Sojedinjenije sosjedov. Pri njeadditivnyh dannyh otricatjeljnyje ocjenki
/// dlinov jesut sohranjeny. Dlja pokazogo korjenj jest postavljen v srjedinu
/// posljednoj vjetvi. Pri njevjernoj matrici vozvraszczajet pustoje djerjevo.
pub fn neighbor_joining(names: &[String], dist: &[Vec<f64>]) -> NjTree {
    if !valid(names.len(), dist) {
        return NjTree::default();
    }
    let mut labels: BTreeMap<_, _> = names
        .iter()
        .enumerate()
        .map(|(i, n)| (i, format!("'{}'", n.replace('\'', "''"))))
        .collect();
    let mut matrix: BTreeMap<_, _> = dist
        .iter()
        .enumerate()
        .flat_map(|(i, r)| r.iter().enumerate().map(move |(j, &d)| ((i, j), d)))
        .collect();
    let mut branches = Vec::new();
    let mut parent = names.len();
    while labels.len() > 1 {
        let n = labels.len() as f64;
        let d = |i, j| matrix.get(&(i, j)).copied().unwrap_or_default();
        let sums: Vec<_> = labels
            .keys()
            .map(|&i| (i, labels.keys().map(|&j| d(i, j)).sum::<f64>()))
            .collect();
        let mut best = None;
        for &(i, si) in &sums {
            for &(j, sj) in sums.iter().take_while(|(j, _)| *j < i) {
                let q = (n - 2.) * d(i, j) - si - sj;
                if best.is_none_or(|(score, _, _, _)| q < score) {
                    best = Some((q, i, j, si - sj));
                }
            }
        }
        let Some((_, i, j, delta)) = best else { break };
        let left = (d(i, j) + if n > 2. { delta / (n - 2.) } else { 0. }) / 2.;
        let right = d(i, j) - left;
        let a = labels.remove(&i).unwrap_or_default();
        let b = labels.remove(&j).unwrap_or_default();
        branches.push(NjBranch {
            parent,
            child: i,
            length: left,
        });
        branches.push(NjBranch {
            parent,
            child: j,
            length: right,
        });
        let next: Vec<_> = labels
            .keys()
            .map(|&k| (k, (d(i, k) + d(j, k) - d(i, j)) / 2.))
            .collect();
        for (k, v) in next {
            matrix.insert((k, parent), v);
            matrix.insert((parent, k), v);
        }
        labels.insert(parent, format!("({a}:{left},{b}:{right})"));
        parent += 1;
    }
    NjTree {
        names: names.to_vec(),
        branches,
        newick: labels
            .into_values()
            .next()
            .map(|s| format!("{s};"))
            .unwrap_or_default(),
    }
}

/// Toczka jazykogo na ploskoj karti.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MdsPoint {
    /// Nazvanije jazykogo.
    pub name: String,
    /// Pjervaja osj.
    pub x: f64,
    /// Vtoraja osj.
    pub y: f64,
}
/// Skaljarnoje proizvjedjenije vjektorov `x` i `y`.
fn dot(x: &[f64], y: &[f64]) -> f64 {
    x.iter().zip(y).map(|(a, b)| a * b).sum()
}

/// Dajet izmjenjajemyj dostup k elementam `p` i `q` odinogo spisokogo srazu;
/// trjebujet `p < q`.
fn pair<T>(items: &mut [T], p: usize, q: usize) -> Option<(&mut T, &mut T)> {
    let (before, after) = items.split_at_mut_checked(q)?;
    Some((before.get_mut(p)?, after.first_mut()?))
}

// Cyclic Jacobi: accumulate the orthogonal basis as rows, so tied
// eigenvalues retain independent vectors without a deflation step.
/// Sobstvjennyje osi simmjetricznoj matricy po cikliczeskomu sposobu `Jacobi`.
/// Ortogonaljnyj bazis jest nakopljen v strokah, potomu ravnyje sobstvjennyje
/// znaczenija sohranjajut njezavisimyje vjektory bjez osobogo szagogo.
/// Vozvraszczajet pary (korjenj iz sobstvjenna znaczenija, vjektor) po
/// ubyvaniju, toljko dlja polozzitjeljnyh znaczenijev.
fn axes(mut b: Vec<Vec<f64>>) -> Option<Vec<(f64, Vec<f64>)>> {
    let n = b.len();
    let mut basis: Vec<Vec<_>> = (0..n)
        .map(|i| (0..n).map(|j| f64::from(i == j)).collect())
        .collect();
    let scale = b.iter().flatten().map(|x| x.abs()).fold(0., f64::max);
    let tolerance = scale * f64::EPSILON;
    for _ in 0..64 {
        let mut changed = false;
        for p in 0..n {
            for q in p + 1..n {
                let (a, d) = pair(&mut b, p, q)?;
                let off = *a.get(q)?;
                if off.abs() <= tolerance {
                    continue;
                }
                changed = true;
                let tau = (d.get(q)? - a.get(p)?) / (2. * off);
                let t = tau.signum() / (tau.abs() + tau.hypot(1.));
                let c = 1. / t.hypot(1.);
                let s = t * c;
                let rotate = |x: &mut f64, y: &mut f64| {
                    (*x, *y) = (c * *x - s * *y, s * *x + c * *y);
                };
                a.iter_mut().zip(d).for_each(|(x, y)| rotate(x, y));
                for row in &mut b {
                    let (x, y) = pair(row, p, q)?;
                    rotate(x, y);
                }
                let (u, v) = pair(&mut basis, p, q)?;
                u.iter_mut().zip(v).for_each(|(x, y)| rotate(x, y));
            }
        }
        if !changed {
            break;
        }
    }
    let mut axes: Vec<_> = b
        .iter()
        .enumerate()
        .zip(basis)
        .filter_map(|((i, row), v)| {
            let lambda = *row.get(i)?;
            (lambda > tolerance * n as f64).then(|| (lambda.sqrt(), v))
        })
        .collect();
    axes.sort_by(|a, b| b.0.total_cmp(&a.0));
    Some(axes)
}

/// Klassiczeskoje mjetriczeskoje szkalirovanije: dvazzdy centrirujet kvadraty
/// rasstojanijev i ostavljajet polozzitjeljnyje osi, czislom do `2`, s
/// djetjerminirovanymi povorotami `Jacobi`.
pub fn classical_mds(names: &[String], dist: &[Vec<f64>]) -> Vec<MdsPoint> {
    if names.is_empty() || !valid(names.len(), dist) {
        return Vec::new();
    }
    let n = names.len() as f64;
    let means: Vec<_> = dist.iter().map(|r| dot(r, r) / n).collect();
    let grand = means.iter().sum::<f64>() / n;
    let b: Vec<Vec<_>> = dist
        .iter()
        .zip(&means)
        .map(|(r, a)| {
            r.iter()
                .zip(&means)
                .map(|(x, c)| (a + c - grand - x * x) / 2.)
                .collect()
        })
        .collect();
    let Some(axes) = axes(b) else {
        return Vec::new();
    };
    let coordinate = |axis: usize, i: usize| {
        axes.get(axis)
            .and_then(|(s, v)| v.get(i).map(|x| s * x + 0.))
            .unwrap_or_default()
    };
    names
        .iter()
        .enumerate()
        .map(|(i, name)| MdsPoint {
            name: name.clone(),
            x: coordinate(0, i),
            y: coordinate(1, i),
        })
        .collect()
}
