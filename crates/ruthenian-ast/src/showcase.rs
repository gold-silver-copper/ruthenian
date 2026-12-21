//! Obrazcy: Biblija, grammatika, roli i igra.
use crate::*;
use serde::{Deserialize, Serialize};
/// Odino drjevo v njeskoljkih vidah.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShowcaseItem {
    /// Kljucz obrazcogo.
    pub id: String,
    /// Rusinskoje nazvanije.
    pub title_qru: String,
    /// Drjevo prjedlozzenija.
    pub clause: Clause<Lexeme>,
    /// Prostoj stilj.
    pub plain: RealizedText,
    /// Knizznyj stilj kirillicej.
    pub liturgical: RealizedText,
    /// Luczszyj stih.
    pub metered: Option<MeterCandidate>,
    /// Primjery iz samogo prjedlozzenija.
    pub witnesses: Vec<Witness>,
}
/// Gruppa s suszczestvitjeljnym.
fn noun(s: &str) -> Np<Lexeme> {
    Np::noun(Lexeme::noun(s))
}
/// Mjesto pri glagoli.
fn location(s: &str) -> (Role, Arg<Lexeme>) {
    (
        Role::Location,
        Arg::Pp(Pp {
            prep: Prep::VIn,
            object: noun(s),
        }),
    )
}
/// Podljezzaszczeje i glagol.
fn verbal(subject: Np<Lexeme>, verb: &str, tense: TenseMood) -> Clause<Lexeme> {
    let mut c = Clause::new(Predicate::Verbal {
        verb: Lexeme::verb(verb),
        tense,
        voice: Voice::Active,
        reflexive: false,
    });
    c.subject = Some(subject);
    c
}
/// Jamb iz szesti stop.
fn meter() -> MeterSpec {
    MeterSpec {
        foot: Foot::Iamb,
        feet: 6,
        rhyme_tail: None,
    }
}
/// Strojit obrazy iz odinogo drjevogo.
fn item(id: &str, title: &str, clause: Clause<Lexeme>) -> ShowcaseItem {
    let cfg = RealizeConfig::default();
    let plain = realize_clause(&clause, &DirectLexicon, &cfg);
    let liturgical = realize_clause(
        &clause,
        &DirectLexicon,
        &RealizeConfig {
            register: Register::Liturgical,
            script: Script::Cyrillic,
            ..cfg
        },
    );
    let metered = Some(optimize_meter(&clause, &DirectLexicon, &cfg, &meter()).best);
    let witnesses = [
        TokenQuery {
            case: Some(Case::Ablative),
            ..Default::default()
        },
        TokenQuery {
            number: Some(Number::Dual),
            pos: Some(Pos::Noun),
            ..Default::default()
        },
        TokenQuery {
            is_clitic: Some(true),
            ..Default::default()
        },
    ]
    .iter()
    .flat_map(|q| find_witnesses(std::slice::from_ref(&plain), q))
    .collect();
    ShowcaseItem {
        id: id.into(),
        title_qru: title.into(),
        clause,
        plain,
        liturgical,
        metered,
        witnesses,
    }
}
/// Strojit czetyrje obrazca dlja cztenija i provjerki.
pub fn build_showcase() -> Vec<ShowcaseItem> {
    let mut genesis = verbal(noun("Bog"), "sotvoritj", TenseMood::Perfect);
    genesis.args = vec![
        location("naczalo"),
        (
            Role::DirectObject,
            Arg::Np(noun("njebo").and(noun("zjemlja"))),
        ),
    ];
    genesis.order = ClauseOrder::Explicit(vec![
        Slot::Arg(0),
        Slot::Predicate,
        Slot::Subject,
        Slot::Arg(1),
    ]);
    let mut grammar = verbal(
        noun("slovo").with_numeral(NumSpec::Words(2)).with_pp(Pp {
            prep: Prep::Iz,
            object: noun("prjedlozzenije").with_det(Det::This),
        }),
        "pokazyvatj",
        TenseMood::Present,
    );
    grammar.args = vec![
        (
            Role::IndirectObject,
            Arg::CliticPron {
                person: Person::First,
                number: Number::Singular,
                gender: Gender::Masculine,
            },
        ),
        (
            Role::DirectObject,
            Arg::Np(noun("czislo").with_adj(Lexeme::adj("dvojstvjenn"))),
        ),
    ];
    let mut roles = verbal(noun("Ivan"), "pisatj", TenseMood::Present);
    roles.args = vec![
        (Role::DirectObject, Arg::Np(noun("pisjmo"))),
        (Role::IndirectObject, Arg::Np(noun("Brat"))),
        (Role::Instrument, Arg::Np(noun("pjero"))),
        location("gorod"),
    ];
    let mut game = verbal(
        noun("Mag").with_adj(Lexeme::adj("star")),
        "udaritj",
        TenseMood::Perfect,
    );
    game.args = vec![
        (Role::DirectObject, Arg::Np(noun("Drakon"))),
        (
            Role::Instrument,
            Arg::Np(noun("mjecz").with_adj(Lexeme::adj("ognjenn"))),
        ),
        location("ljes"),
    ];
    vec![
        item("biblija_byt_1_1", "V naczali", genesis),
        item("hramatyka_quine", "Dvojstvjennoje czislo", grammar),
        item("grift_case_roles", "Padjezzi i roli", roles),
        item("pustynnik_roguelike", "Mag i drakon", game),
    ]
}
#[cfg(test)]
mod tests {
    use super::*;
    fn check(r: &RealizedText) {
        let report = slovnik_ling::check_sentence(&r.latin);
        assert!(report.issues.is_empty(), "{}: {:?}", r.latin, report.issues);
    }
    type Features<'a> = (&'a str, Option<Role>, Option<Case>, Option<Number>);
    fn roles(r: &RealizedText) -> Vec<Features<'_>> {
        let mut features: Vec<_> = r
            .tokens
            .iter()
            .map(|t| (t.ast_path.as_str(), t.role, t.case, t.number))
            .collect();
        features.sort();
        features
    }
    #[test]
    fn closed_loop() {
        for item in build_showcase() {
            check(&item.plain);
            check(&item.liturgical);
            let result = optimize_meter(
                &item.clause,
                &DirectLexicon,
                &RealizeConfig::default(),
                &meter(),
            );
            assert_eq!(
                result.permutations_evaluated,
                (1..=item.clause.slots().len().min(6)).product::<usize>()
            );
            assert!(result.best.cost <= meter_cost(&item.plain, &meter()));
            for m in result.candidates {
                check(&m.realized);
                assert_eq!(roles(&m.realized), roles(&item.plain));
                let mut c = item.clause.clone();
                c.order = ClauseOrder::Explicit(m.order);
                assert_eq!(
                    realize_clause(&c, &DirectLexicon, &RealizeConfig::default()),
                    m.realized
                );
            }
        }
    }
    #[test]
    fn self_reference() {
        let all = build_showcase();
        let q = all.iter().find(|s| s.id == "hramatyka_quine").unwrap();
        assert_eq!(
            q.witnesses
                .iter()
                .map(|w| w.ast_path.as_str())
                .collect::<Vec<_>>(),
            [
                "subject.pp_mods[0].object.det",
                "subject.pp_mods[0].object.head",
                "subject.head",
                "args[0]"
            ]
        );
        assert!(
            q.witnesses
                .iter()
                .any(|w| w.case == Some(Case::Ablative) && w.lemma == "prjedlozzenije")
        );
        assert!(
            q.witnesses
                .iter()
                .any(|w| w.number == Some(Number::Dual) && w.lemma == "slovo")
        );
        assert!(
            q.witnesses
                .iter()
                .any(|w| w.surface == "mi" && w.case == Some(Case::Dative))
        );
        assert!(q.witnesses.iter().all(|w| w.sentence == q.plain.surface));
    }
}
