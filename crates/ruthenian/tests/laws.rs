//! Zakony biblioteky, a nje spiski gotovyh slovov.
use ruthenian::{AFFIXES, Pos, Word, plain, read, roots, solve};

#[test]
fn a_word_reads_back_as_the_tree_that_spelled_it() {
    let mut lost = Vec::new();
    for root in roots().iter().step_by(97) {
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
    let mut bad = Vec::new();
    for root in roots().iter().step_by(5) {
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
            if form == UNREADABLE || form.is_empty() {
                bad.push(format!(
                    "{} + {} = {}",
                    root.form,
                    affix.shape,
                    word.lemma()
                ));
            }
        }
    }
    assert!(bad.is_empty(), "{}: {}", bad.len(), bad.join("; "));
}

#[test]
fn the_solver_fills_in_what_is_left_out() {
    let s = solve("(vjedsti I (cow young))");
    assert_eq!(s.text, "Vjedu molodu korovu.");
    assert!(s.clashes.is_empty() && s.unknown.is_empty());
    // Podljezzaszcze jest izvjestno, poetomu o jem vopros nje jest.
    assert!(s.open.iter().all(|a| a.node != "I"));
}

#[test]
fn a_mark_closes_the_question_it_answers() {
    let open = solve("(vjedsti I (cow young))");
    let shut = solve("(vjedsti I (cow young the one))");
    assert!(shut.open.len() < open.open.len());
    assert!(
        shut.open
            .iter()
            .all(|a| a.feature == ruthenian::solve::Feature::Word)
    );
}

#[test]
fn an_unknown_word_or_a_clash_still_gives_text() {
    let s = solve("(vjedsti I (cow blorp))");
    assert_eq!(s.unknown, ["blorp"]);
    assert_eq!(s.text, "Vjedu korovu.");
    let s = solve("(vjedsti I (cow many one))");
    assert_eq!(s.clashes.len(), 1);
    assert!(!s.text.is_empty());
    assert_eq!(solve("").text, "");
}

#[test]
fn a_verb_of_motion_turns_a_place_into_a_goal() {
    let goal = solve("(put I (book one) (on (table white)))").text;
    let place = solve("(read I (book one) (on (table white)))").text;
    assert!(goal.ends_with("na bjel stol."), "{goal}");
    assert!(place.ends_with("na bjeli stoli."), "{place}");
}

#[test]
fn a_clause_stands_inside_a_clause() {
    let s = solve("(know I (that (love he she)))");
    assert!(s.text.contains(", czto on "), "{}", s.text);
    // `ni-` v odinoj czasti nje otricajet drugoj.
    let s = solve("(know I (that (sleep nobody)))");
    assert!(
        !s.text.starts_with("Nje") && s.text.contains("nikto nje"),
        "{}",
        s.text
    );
}

#[test]
fn the_grid_has_no_two_words_for_one_cell() {
    let all = ruthenian::closed();
    for (at, word) in all.iter().enumerate() {
        for other in all.iter().skip(at + 1) {
            assert_ne!(word.english(), other.english());
        }
    }
}

#[test]
fn what_the_library_writes_it_can_read() {
    for tree in [
        "(see I (star small))",
        "(past give (man old) (to woman) (apple red))",
        "(not drink (goat black) rain)",
        "(know nobody truth)",
        "(sing (woman young) (when (sleep child)))",
        "(put we (book many new) (on table))",
        "(why love you she)",
        "(will read brother (book two))",
    ] {
        let text = solve(tree).text;
        let readings = ruthenian::parse(&text);
        assert!(!readings.is_empty(), "{tree}: {text}");
        // Kazzdoje cztjenije piszet tje zze slova.
        for reading in readings {
            let mut again: Vec<String> = solve(&reading.tree)
                .text
                .to_lowercase()
                .split(' ')
                .map(|w| w.trim_matches(['.', ',', '?']).to_owned())
                .collect();
            let mut given: Vec<String> = text
                .to_lowercase()
                .split(' ')
                .map(|w| w.trim_matches(['.', ',', '?']).to_owned())
                .collect();
            again.sort();
            given.sort();
            assert_eq!(again, given);
        }
    }
    assert!(ruthenian::parse("Zzzyx blorp.").is_empty());
    // Dolgo prjedlozzenije s mnogom podobnom okonczanijem.
    let long = "V odinoj notczi moloda lisica idjet czerjez bjelo polje k holodni rjeci.";
    assert!(!ruthenian::parse(long).is_empty());
}
