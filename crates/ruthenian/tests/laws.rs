//! Zakony biblioteky, a nje spiski gotovyh slovov.
use ruthenian::{AFFIXES, Pos, Word, plain, read, roots, solve};

#[test]
fn a_word_reads_back_as_the_tree_that_spelled_it() {
    let mut lost = Vec::new();
    for root in roots().iter().step_by(3) {
        let one = AFFIXES.iter().filter(|a| Word::Root(root).takes(a));
        for affix in one {
            let word = Word::Root(root).with(affix);
            let terms = read(&word.lemma());
            for term in &terms {
                let pos = term.class().pos;
                assert_eq!(plain(&term.lemma(), pos), plain(&word.lemma(), pos));
            }
            // Drugoje drjevo s tjem zze pisjmom jest dopustimo: to jest dvuznacznostj.
            if terms.is_empty() {
                lost.push(format!(
                    "{} + {} = {}",
                    root.form,
                    affix.shape,
                    word.lemma()
                ));
            }
        }
    }
    assert!(lost.is_empty(), "{} lost: {}", lost.len(), lost.join("; "));
}

#[test]
fn every_built_word_inflects() {
    use ruthenian_core::{Case, Number, Person, fallback::UNREADABLE};
    for root in roots() {
        for affix in AFFIXES.iter().filter(|a| Word::Root(root).takes(a)) {
            let word = Word::Root(root).with(affix);
            let form = match word.class().pos {
                Pos::Noun => ruthenian_core::noun(&word.spell(), Case::Genitive, Number::Plural),
                Pos::Verb => {
                    let spelled = word.spell();
                    let bare = spelled.strip_suffix("sja").unwrap_or(&spelled).to_owned();
                    ruthenian_core::verb(&bare, Person::Third, Number::Plural)
                }
                _ => word.lemma(),
            };
            assert!(
                form != UNREADABLE && !form.is_empty(),
                "{} + {}",
                root.form,
                affix.shape
            );
        }
    }
}

#[test]
fn the_solver_fills_in_what_is_left_out() {
    let s = solve("(lead I (cow young))");
    assert_eq!(s.text, "Vjedu molodu korovu.");
    assert!(s.clashes.is_empty() && s.unknown.is_empty());
    // Podljezzaszcze jest izvjestno, poetomu o jem vopros nje jest.
    assert!(s.open.iter().all(|a| a.node != "I"));
}

#[test]
fn a_mark_closes_the_question_it_answers() {
    let open = solve("(lead I (cow young))");
    let shut = solve("(lead I (cow young the one))");
    assert!(shut.open.len() < open.open.len());
    assert!(shut.open.is_empty(), "{:?}", shut.open);
}

#[test]
fn an_unknown_word_or_a_clash_still_gives_text() {
    let s = solve("(lead I (cow purple))");
    assert_eq!(s.unknown, ["purple"]);
    assert_eq!(s.text, "Vjedu korovu.");
    let s = solve("(lead I (cow many one))");
    assert_eq!(s.clashes.len(), 1);
    assert!(!s.text.is_empty());
    assert_eq!(solve("").text, "");
}
