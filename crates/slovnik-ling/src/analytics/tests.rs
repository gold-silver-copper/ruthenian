use super::*;

#[test]
fn entropy_counts_patterns_not_stems() {
    let table = |lemma: &str, a: &str, b: &str| ParadigmTable {
        lemma: lemma.into(),
        cells: BTreeMap::from([
            ("base".into(), lemma.into()),
            ("x".into(), format!("{lemma}{a}")),
            ("y".into(), format!("{lemma}{b}")),
        ]),
    };
    let one = compute_pcfp(&[table("a", "u", "i"), table("b", "u", "i")]);
    assert_eq!(one.paradigm_entropy, 0.);
    assert!(one.principal_parts.is_empty());
    let two_bits = compute_pcfp(&[
        table("a", "u", "i"),
        table("b", "o", "i"),
        table("c", "u", "e"),
        table("d", "o", "e"),
    ]);
    assert_eq!(two_bits.paradigm_entropy, 2.);
    assert_eq!(two_bits.conditional_entropy[1][2], 1.);
    assert_eq!(two_bits.optimal_principal_parts.unwrap().len(), 2);
}

#[test]
fn fits_recover_power_laws() {
    let stats = analyze_corpus("a a a a a a b b b c c");
    assert!((stats.zipf_alpha - 1.).abs() < 1e-10 && stats.zipf_r2 > 0.999999);
    let unique = analyze_corpus("one two three four");
    assert!((unique.heaps_beta - 1.).abs() < 1e-10 && unique.heaps_r2 > 0.999999);
    assert_eq!(
        kwic_concordance("ты я Ты", "ты", usize::MAX, 1)[0].right,
        "я Ты"
    );
}

#[test]
fn additive_ultrametric_recovers_all_leaf_distances() {
    let names = ["a", "b", "c", "d"].map(String::from);
    let d = vec![
        vec![0., 2., 6., 6.],
        vec![2., 0., 6., 6.],
        vec![6., 6., 0., 4.],
        vec![6., 6., 4., 0.],
    ];
    let tree = neighbor_joining(&names, &d);
    for (i, row) in d.iter().enumerate() {
        let mut todo = vec![(i, None, 0.)];
        let mut leaves = 0;
        while let Some((node, prev, total)) = todo.pop() {
            if let Some(expected) = row.get(node) {
                assert!((total - expected).abs() < 1e-10);
                leaves += 1;
            }
            for e in &tree.branches {
                for (a, b) in [(e.child, e.parent), (e.parent, e.child)] {
                    if node == a && Some(b) != prev {
                        todo.push((b, Some(a), total + e.length));
                    }
                }
            }
        }
        assert_eq!(leaves, names.len());
    }
}

#[test]
fn scaling_preserves_planar_distances() {
    let names = ["a", "b", "c"].map(String::from);
    let d = vec![vec![0., 3., 4.], vec![3., 0., 5.], vec![4., 5., 0.]];
    let points = classical_mds(&names, &d);
    assert_eq!(points.len(), names.len());
    for (a, row) in points.iter().zip(&d) {
        for (b, expected) in points.iter().zip(row) {
            assert!(((a.x - b.x).hypot(a.y - b.y) - expected).abs() < 1e-8);
        }
    }
}

#[test]
fn paradigm_sizes_and_classifier_inventory() {
    let table = typology_profile();
    for row in &table.ruthenian_nouns {
        assert_eq!(row.section_11_total, row.by_number.iter().sum::<usize>());
        assert!(row.distinct_forms <= row.section_11_total);
        assert!((0.0..=1.0).contains(&row.syncretism));
    }
    let json = serde_json::to_string(&table).unwrap();
    let read: TypologyTable = serde_json::from_str(&json).unwrap();
    assert_eq!(table.languages.len(), read.languages.len());
    let fst = analyze_morph_complexity();
    assert_eq!(fst.ruthenian_nouns.classes, 3);
    assert_eq!(fst.ruthenian_verbs.classes, 6);
}

#[test]
fn repeated_eigenvalues_preserve_both_axes() {
    let d = 2_f64.sqrt();
    for distances in [
        vec![vec![0., 1., 1.], vec![1., 0., 1.], vec![1., 1., 0.]],
        vec![
            vec![0., 1., d, 1.],
            vec![1., 0., 1., d],
            vec![d, 1., 0., 1.],
            vec![1., d, 1., 0.],
        ],
    ] {
        let names = vec![String::new(); distances.len()];
        let points = classical_mds(&names, &distances);
        assert_eq!(points.len(), names.len());
        for (p, row) in points.iter().zip(distances) {
            for (q, distance) in points.iter().zip(row) {
                assert!(((p.x - q.x).hypot(p.y - q.y) - distance).abs() < 1e-14);
            }
        }
    }
}

#[test]
fn missing_concepts_cost_one_each() {
    let d = distance_matrix(&[vec!["dom".into()], vec!["dom".into(), "sad".into()], vec![]]);
    assert_eq!(d[0][1], 0.5);
    assert_eq!(d[1][0], 0.5);
    assert_eq!(d[0][2], 1.);
    assert_eq!(d[2][2], 0.);
}

#[test]
fn zero_statistics_have_positive_sign() {
    assert!(compute_pcfp(&[]).paradigm_entropy.is_sign_positive());
    assert!(analyze_corpus("a b").zipf_alpha.is_sign_positive());
    let points = classical_mds(&["a".into(), "b".into()], &[vec![0., 1.], vec![1., 0.]]);
    assert!(points.iter().all(|p| p.y == 0. && p.y.is_sign_positive()));
}
