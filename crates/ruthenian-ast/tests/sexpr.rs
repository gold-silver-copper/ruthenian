//! Zapis v S-expressions dajet praviljnyje formy, a oszibka nazyvajet svoje mjesto.
use ruthenian_ast::sexpr::{parse, sentence};
use ruthenian_ast::{DirectLexicon, RealizeConfig, realize_sentence};

fn write(source: &str) -> Result<String, String> {
    let nodes = parse(source)?;
    let [node] = nodes.as_slice() else {
        return Err(format!("{} uzlov", nodes.len()));
    };
    let tree = sentence(node)?;
    Ok(realize_sentence(&tree, &DirectLexicon, &RealizeConfig::default()).latin)
}

#[test]
fn a_tree_becomes_a_sentence() {
    for (source, text) in [
        ("(hranitj drjevo smysl)", "Drjevo hranit smysl."),
        ("(! (hranitj (mn korjenj)))", "Hrani korjenjy."),
        (
            "(! (nje (hranitj (kopija (kogo slovo)))))",
            "Nje hrani kopijy slovogo.",
        ),
        (
            "(imjetj (slovo kazzd) (i korjenj putj))",
            "Kazzdoje slovo imit korjenj i putj.",
        ),
        (
            "(jest jazyk (sistema (kogo (mn zakon))))",
            "Jazyk jest sistema zakonov.",
        ),
        (
            "(jesli (davatj zakon slovo) (! (hranitj zakon)))",
            "Jesli zakon davajet slovo, hrani zakon.",
        ),
        (
            "(rjecz (hranitj drjevo smysl) (davatj grammatika (mn forma)))",
            "Drjevo hranit smysl, grammatika davajet formy.",
        ),
        (
            "(byl (czitatj (zz ja) (dv slovo)))",
            "Ja jesm czitala slovi.",
        ),
        ("(? (davatj zakon forma))", "Zakon davajet formu?"),
    ] {
        assert_eq!(write(source).as_deref(), Ok(text), "{source}");
    }
}

#[test]
fn a_wrong_tree_names_its_mistake() {
    for (source, place) in [
        ("(hranitj drjevo", "stroka 1"),
        ("\n\n)", "stroka 3"),
        ("(hranitj \"smysl)", "kavyczki"),
        ("(hranitj)", "podljezzaszczego"),
        ("(hranitj zakon (mn a b))", "`mn`"),
        ("(hranitj zakon (slovo (novszij nov)))", "novszij"),
        ("(vidjetj ja (voda gluboka))", "gluboka"),
        ("(kakov dom novyj)", "novyj"),
        ("(davatj zakon (slovo (izze (davatj zakon forma))))", "izze"),
        ("smysl", "smysl"),
        ("()", "()"),
    ] {
        match write(source) {
            Err(e) => assert!(e.contains(place), "{source}: {e}"),
            Ok(text) => panic!("{source} -> {text}"),
        }
    }
}

#[test]
fn printing_and_reading_are_inverse() {
    let source = r#"(nje (davatj zakon (slovo star "`\"x\"`" (izze (hranitj drjevo izze)))))"#;
    let nodes = parse(source).unwrap_or_default();
    assert_eq!(nodes.len(), 1);
    assert_eq!(parse(&nodes[0].to_string()), Ok(nodes));
}
