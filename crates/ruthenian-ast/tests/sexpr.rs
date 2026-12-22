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
            "Kazzdoje slovo imjejet korjenj i putj.",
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
        // Okonczanije uzze pokazyvajet lico, i czasti djeljut odino podljezzaszczeje.
        (
            "(i (imjetj _ty (mn (mnjenije siljn))) (mjenjatj _ty oni))",
            "Imjejesz siljna mnjenija i mjenjajesz jih.",
        ),
        (
            "(no (kakov _ty (i hytr igriv)) (nje (vidjetj' _ty zakon)))",
            "Jesi hytr i igriv, no nje vidisz zakonogo.",
        ),
        (
            "(kakov brat (bolje dobr sjestra))",
            "Brat jest dobrjejszij sjestry.",
        ),
        (
            "(i (! (hranitj (slovo (izze (znatj _ty izze))))) (! (kakov (zz _ty) igriv)))",
            "Hrani slovo, jezze znajesz, i budj igriva.",
        ),
        (
            "(! (davatj (komu ja) (vyvod (izze (mogti/g _ja (inf (provjeritj izze)))))))",
            "Davaj mi vyvod, izze mogu provjeritj.",
        ),
        (
            "(zzitj smysl (v (a-nje drjevo spisok)))",
            "Smysl zzivjet v drjevi, a nje v spisoci.",
        ),
        (
            "(! (proidti (zz _ty) (kako sam) putj))",
            "Proidi sama putj.",
        ),
        (
            "(! (davatj (komu ja) prototip (^ (dlja (i zvuk obraz igra)))))",
            "Dlja zvukogo, obrazogo i igry davaj mi prototip.",
        ),
        (
            "(rjecz (! (otdjeljatj smysl (ot forma))) (! (_otdjeljatj mjehanizm (ot politika))))",
            "Otdjeljaj smysl ot formy, mjehanizm ot politiki.",
        ),
        (
            "(rjecz (! (kakov _ty igriv (^ (v slovo)))) (! (_kakov _ty strog (^ (v zakon)))))",
            "V slovi budj igriv, v zakoni strog.",
        ),
        // Cjela gruppa jest ili polna, ili kratka.
        (
            "(hranitj _vje (i (zakon kazzd nuzzn) (forma nov grammaticzesk (djelan provjeritj))))",
            "Hranivje kazzdyj nuzznyj zakon i novu grammaticzesku provjerjenu formu.",
        ),
        (
            "(jest zakon (bazis (kogo @Furje)))",
            "Zakon jest bazis Furjego.",
        ),
        (
            "(! (nje (hranitj (slovo (izze (nje (byl (provjeritj (zz _ty) izze))))))))",
            "Nje hrani slovogo, jegozze nje jesi provjerila.",
        ),
        (
            "(! (iskatj' (zakon odin) (v (drjevo odin))))",
            "Iszczi odin zakon v odinom drjevi.",
        ),
        // Tjema i fokus.
        (
            "(! (izvljekatj (mn pravilo) (^ (iz (mn slovo)))))",
            "Iz slovom izvljekaj pravila.",
        ),
        ("(czitatj ($ Brat) (^ knjiga))", "Knjigu czitajet brat."),
        (
            "(! (davatj (komu ja) (vyvod toczn)))",
            "Davaj mi toczn vyvod.",
        ),
        ("(! (nje (pouczatj ja)))", "Nje pouczaj mjenjego."),
        (
            "(nje (mogti/g _ja (inf (czitatj kniga))))",
            "Nje mogu czitatj knigi.",
        ),
        (
            "(! (iskatj' (zakon moj) (djelaja (czitatj (mn slovo)))))",
            "Iszczi moj zakon, czitaja slova.",
        ),
        (
            "(! (provjeritj (li (hranitj slovo smysl))))",
            "Provjeri, hranit li slovo smysl.",
        ),
        (
            "(jest zakon (a-nje pravilo spisok))",
            "Zakon jest pravilo, a nje spisok.",
        ),
        (
            "(! (vjesti (: (sczet (slovom 2)) (i znanije dolg))))",
            "Vjedi dva sczeta: znanije i dolg.",
        ),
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
        ("(vidjetj' ja (voda gluboka))", "gluboka"),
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
