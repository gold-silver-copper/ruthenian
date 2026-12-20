use super::*;

/// Unit edit costs over Unicode scalar values, divided by the longer length.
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

/// Language × aligned concept lists; empty strings are missing. Off-diagonal
/// pairs with no common observations are assigned maximal dissimilarity.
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
                    let mut sum = 0.;
                    let mut n = 0;
                    for (x, y) in a
                        .iter()
                        .zip(b)
                        .filter(|(x, y)| !x.is_empty() && !y.is_empty())
                    {
                        sum += normalized_levenshtein(x, y);
                        n += 1;
                    }
                    if n == 0 { 1. } else { sum / n as f64 }
                })
                .collect()
        })
        .collect()
}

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

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct NjBranch {
    pub parent: usize,
    pub child: usize,
    pub length: f64,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct NjTree {
    /// Leaf IDs are indices in names; internal nodes follow in join order.
    pub names: Vec<String>,
    pub branches: Vec<NjBranch>,
    pub newick: String,
}

/// Neighbor joining, retaining negative estimates for non-additive data. Root
/// the last edge at its midpoint for display. Invalid matrices return an empty tree.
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

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MdsPoint {
    pub name: String,
    pub x: f64,
    pub y: f64,
}
fn dot(x: &[f64], y: &[f64]) -> f64 {
    x.iter().zip(y).map(|(a, b)| a * b).sum()
}

// Gershgorin shift targets the largest algebraic (not absolute) eigenvalues.
// Project away the first axis on every iteration, including for tied roots.
fn axis(b: &[Vec<f64>], first: &[f64]) -> (Vec<f64>, f64) {
    let shift = b
        .iter()
        .map(|r| r.iter().map(|x| x.abs()).sum::<f64>())
        .fold(0., f64::max);
    let mut seed = 23u32;
    let mut v: Vec<_> = b
        .iter()
        .map(|_| {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            f64::from(seed) / f64::from(u32::MAX) - 0.5
        })
        .collect();
    for _ in 0..512 {
        let mut next: Vec<_> = b
            .iter()
            .zip(&v)
            .map(|(row, x)| dot(row, &v) + shift * x)
            .collect();
        let proj = dot(&next, first);
        for (x, y) in next.iter_mut().zip(first) {
            *x -= proj * y;
        }
        let norm = dot(&next, &next).sqrt();
        if norm <= shift * 1e-13 {
            return (vec![0.; b.len()], 0.);
        }
        for x in &mut next {
            *x /= norm;
        }
        let done = next.iter().zip(&v).all(|(x, y)| (x - y).abs() < 1e-12);
        v = next;
        if done {
            break;
        }
    }
    let lambda = b.iter().zip(&v).map(|(r, x)| x * dot(r, &v)).sum::<f64>();
    (
        v,
        if lambda > shift * 1e-12 {
            lambda.sqrt()
        } else {
            0.
        },
    )
}

/// Classical metric scaling: double-center squared distances, retain up to two
/// positive dimensions with deterministic power iteration.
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
    let (x, s) = axis(&b, &[]);
    let (y, t) = axis(&b, &x);
    names
        .iter()
        .zip(x)
        .zip(y)
        .map(|((name, u), v)| MdsPoint {
            name: name.clone(),
            x: s * u,
            y: t * v,
        })
        .collect()
}
