//! Slova i prjedlozzenija iz biblioteky `ruthenian`.
use ruthenian::{Notation, Pos, Root, Word, notation, parse, read_from, roots, today, write_out};
use serde_json::{Value, json};

fn pos_code(pos: Pos) -> &'static str {
    match pos {
        Pos::Noun => "noun",
        Pos::Verb => "verb",
        Pos::Adjective => "adj",
        Pos::Adverb => "adv",
    }
}

fn root_json(root: &Root) -> Value {
    json!({
        "form": root.form, "pos": pos_code(root.pos), "gloss": root.gloss,
        "etymon": root.etymon, "tier": root.tier
    })
}

/// Slova so zapisanym smyslom: korjenjy i slova s inym smyslom sjegodnja.
pub fn stored() -> Value {
    let own = |common: bool| {
        let some = roots().iter().filter(move |r| r.is_common() == common);
        some.map(|r| json!([r.form, pos_code(r.pos), r.glosses().collect::<Vec<_>>()]))
    };
    let built = today().iter().map(|t| json!([t.0, pos_code(t.1), [t.2]]));
    // Rjedky korjenjy stojat poslje obycznyh slovov, jako v zapisi.
    own(true).chain(built).chain(own(false)).collect()
}

fn reading(word: &Word, attested: bool) -> Value {
    let (lemma, pos) = (word.lemma(), word.class().pos);
    let bare = lemma.trim_end_matches('\'');
    let now = today()
        .iter()
        .find(|t| t.1 == pos && t.0.trim_end_matches('\'') == bare)
        .map(|t| t.2);
    let affixes: Vec<String> = word
        .affixes()
        .iter()
        .filter(|a| !a.shape.is_empty())
        .map(|a| match a.prefix {
            true => format!("{}-", a.shape),
            false => format!("-{}", a.shape),
        })
        .collect();
    let stored = match word {
        Word::Root(root) => Some(root.glosses().collect::<Vec<_>>().join(", ")),
        _ => now.map(str::to_owned),
    };
    json!({
        "lemma": lemma, "pos": pos_code(pos), "meaning": stored,
        "literal": word.mean().english(), "root": root_json(word.root()),
        "affixes": affixes, "attested": attested
    })
}

/// Cztjenija slovogo. Postrojeno slovo jest dano toljko, jesli etimologija znajet jego korjenj;
/// zapisano slovo jest dano vsjegda, i `attested` govorit, soglasna li jest etimologija.
pub fn word(text: &str, etymons: &[String]) -> Value {
    let etymons: Vec<&str> = etymons.iter().map(|e| e.trim_start_matches('*')).collect();
    let known = |root: &Root| etymons.contains(&root.etymon.trim_start_matches('*'));
    let mut words: Vec<(Word, bool)> = read_from(text, &etymons)
        .into_iter()
        .map(|word| (word, true))
        .collect();
    let same = |form: &str| form == text;
    for root in roots().iter().filter(|r| same(r.form) && !known(r)) {
        words.push((Word::Root(root), false));
    }
    let readings: Vec<Value> = words.iter().map(|(w, known)| reading(w, *known)).collect();
    let family: Vec<Value> = roots().iter().filter(|r| known(r)).map(root_json).collect();
    json!({"readings": readings, "roots": family})
}

/// Piszet drjevo. Zapis jest tot, jezze znajet boleje slovov; pri rovnom rusinskij.
pub fn write(source: &str) -> Value {
    let unknown = |own| notation::read(source, own).unknown.len();
    let own = match unknown(Notation::Ruthenian) <= unknown(Notation::English) {
        true => Notation::Ruthenian,
        false => Notation::English,
    };
    let solved = write_out(source, own);
    let tree = ruthenian::write(&notation::read(source, own).clause);
    let why: Vec<Value> = solved
        .why
        .iter()
        .map(|r| json!({"node": r.node, "left": r.left, "because": r.because}))
        .collect();
    let open: Vec<Value> = solved
        .open
        .iter()
        .map(|a| json!({"node": a.node, "taken": a.taken, "others": a.others}))
        .collect();
    let clashes: Vec<Value> = solved
        .clashes
        .iter()
        .map(|c| json!({"node": c.node, "refused": c.refused}))
        .collect();
    json!({
        "text": solved.text, "tree": tree, "literal": solved.literal, "why": why,
        "open": open, "clashes": clashes, "unknown": solved.unknown
    })
}

/// Vsje dokazany cztjenija tekstogo.
pub fn read(text: &str) -> Value {
    parse(text)
        .iter()
        .map(|r| json!({"tree": ruthenian::write(&r.tree), "english": r.english}))
        .collect()
}
