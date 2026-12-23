//! Zakony biblioteky, a nje spiski gotovyh slovov.
use ruthenian::{AFFIXES, Notation, Pos, Solved, Word, plain, read, roots, write, write_out};

/// Anglijskij zapis: tak primjery sut korotczejsze.
fn solve(source: &str) -> Solved {
    write_out(source, Notation::English)
}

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
    let s = solve("(vjedsti I (cow 3 one))");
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
            let mut again: Vec<String> = ruthenian::solve(&reading.tree)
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

#[test]
fn a_numeral_from_five_up_governs_the_genitive() {
    let form = |n: u32| solve(&format!("(see I (table {n}))")).text;
    let (three, seven) = (form(3), form(7));
    assert!(three.ends_with("stoly."), "{three}");
    assert!(seven.ends_with("stolov."), "{seven}");
    // V inom padjezzi czislitjeljnoje sja soglasujet.
    assert!(solve("(sing I (to (son 7)))").text.ends_with("synom."));
}

#[test]
fn a_relative_takes_gender_from_its_noun_and_case_from_its_clause() {
    let subject = solve("(love I (woman (which sing)))").text;
    let object = solve("(love I (book (read brother which)))").text;
    assert!(subject.contains(", jazze pjejet"), "{subject}");
    assert!(object.contains(", juzze "), "{object}");
    // V srjedini sja zakryvajet zapjatojej.
    let inside = solve("(read (woman (which sing)) book)").text;
    assert!(inside.contains("pjejet, czitajet"), "{inside}");
}

#[test]
fn two_stems_make_one_word() {
    use ruthenian::Word;
    for text in ["vodoprovod", "miroslav", "zjemljekop"] {
        let words = read(text);
        assert!(words.iter().any(|w| !matches!(w, Word::Root(_))), "{text}");
        for word in words {
            assert_eq!(plain(&word.lemma(), word.class().pos), text);
        }
    }
    assert!(read("vodozzyk").is_empty());
}

#[test]
fn a_verb_that_takes_no_object_gets_none() {
    // `jeje svjet idjet`: svjet nje jest objekt glagola `idti`.
    for reading in ruthenian::parse("Jeje svjet idjet k tjebje.") {
        assert!(
            !reading.english.starts_with("he or she"),
            "{}",
            reading.english
        );
    }
}

#[test]
fn two_notations_write_one_tree() {
    for (own, english) in [
        ("(vidjetj ja (zvjezda mal))", "(see I (star small))"),
        (
            "(byl datj on (komu baba) (jabloko rud))",
            "(past give he (to woman) (apple red))",
        ),
        ("(nje spatj ona)", "(not sleep she)"),
        (
            "(ljubitj ja (baba (pjetj izze)))",
            "(love I (woman (which sing)))",
        ),
        ("(vidjetj ja (Volk 7))", "(see I (wolf 7))"),
        (
            "(kladsti my (kniga mn moj) (na> stol))",
            "(put we (book many my) (onto table))",
        ),
        ("(poczemu nje vidjetj ty)", "(why not see you)"),
        (
            "(vjedjetj ja (czto (spatj nikto)))",
            "(know I (that (sleep nobody)))",
        ),
    ] {
        let (a, b) = (
            ruthenian::notation::read(own, Notation::Ruthenian),
            ruthenian::notation::read(english, Notation::English),
        );
        assert_eq!(a.clause, b.clause, "{own}");
        assert!(
            a.unknown.is_empty() && a.choices.is_empty(),
            "{own}: {:?}",
            a.unknown
        );
        // Zapis i cztjenije sut obratny.
        let again = ruthenian::notation::read(&write(&a.clause), Notation::Ruthenian);
        assert_eq!(again.clause, a.clause, "{}", write(&a.clause));
    }
}

#[test]
fn a_ruthenian_word_is_one_word() {
    // `vjedjetj` i `znatj` jesut dva slova, a anglijskoje `know` jest odino.
    assert!(
        write_out("(znatj ja istina)", Notation::Ruthenian)
            .open
            .iter()
            .all(|a| a.feature != ruthenian::solve::Feature::Word)
    );
}

fn verb(form: &str) -> Word {
    read(form)
        .into_iter()
        .find(|w| w.class().pos == Pos::Verb)
        .unwrap()
}

#[test]
fn the_last_step_decides_the_aspect() {
    use ruthenian::Aspect::{Finished, Ongoing};
    for (form, aspect) in [
        ("pisatj'", Ongoing),
        ("podpisatj'", Finished),
        ("podpisyvatj", Ongoing),
        ("datj", Finished),
        ("davatj", Ongoing),
        ("prihoditj", Ongoing),
        ("proczitatj", Finished),
        ("skakatj'", Ongoing),
    ] {
        assert_eq!(verb(form).aspect(), Some(aspect), "{form}");
    }
    assert!(
        roots()
            .iter()
            .filter(|r| r.pos != Pos::Verb)
            .all(|r| Word::Root(r).aspect().is_none())
    );
}

#[test]
fn a_pair_has_one_verb_of_each_aspect() {
    for (ongoing, finished) in [
        ("pisatj'", "napisatj'"),
        ("djelatj", "sdjelatj"),
        ("prihoditj", "priidti"),
        ("ubivatj", "ubitj"),
        ("umiratj", "umjerjetj'"),
        ("davatj", "datj"),
        ("skakatj'", "skoczitj"),
    ] {
        assert_eq!(verb(ongoing).partner().unwrap().lemma(), finished);
        assert_eq!(verb(finished).partner().unwrap().lemma(), ongoing);
    }
    // Raznyje korjenjy: jih paru znajet toljko tablica.
    assert_eq!(verb("vzjatj'").partner().unwrap().lemma(), "bratj'");
}

#[test]
fn aspect_and_time_fit_each_other() {
    let own = |source: &str| write_out(source, Notation::Ruthenian);
    // Gotovo djejstvije nje jest nynje, i zakon govorit, poczemu glagol jest inyj.
    let now = own("(napisatj' ja pismo)");
    assert_eq!(now.text, "Piszu pismo.");
    assert!(now.why.iter().any(|r| r.because.contains("ongoing")));
    assert_eq!(own("(budu napisatj' ja pismo)").text, "Napiszu pismo.");
    assert_eq!(own("(budu pisatj' ja pismo)").text, "Budu pisatj pismo.");
    // Rusinskij glagol govorit svoj vid sam; anglijskij trjebujet voprosogo.
    let asks = |s: &Solved| {
        s.open
            .iter()
            .filter(|a| a.feature == ruthenian::solve::Feature::Aspect)
            .count()
    };
    assert_eq!(asks(&own("(byl pisatj' ja pismo)")), 0);
    assert_eq!(asks(&solve("(past write I pismo)")), 1);
    assert_eq!(asks(&solve("(write I pismo)")), 0);
}

#[test]
fn the_reader_hears_the_aspect() {
    let english = |text: &str| {
        ruthenian::parse(text)
            .into_iter()
            .map(|r| r.english)
            .next()
            .unwrap()
    };
    assert_eq!(english("Napiszu pismo."), "I will write a letter");
    assert_eq!(english("Budu pisatj pismo."), "I will be writing a letter");
}
