//! Czitaljnja cjelyh tjekstov iz drjeva: samocitirujuszcajasja grammatika i glavy Biblijy.
use crate::*;
use serde::{Deserialize, Serialize};

/// Odino prjedlozzenije ili stih v czitaljni.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReaderVerse {
    /// Mjetka stihogo ili pravila (`1:1`, `§3.1`).
    pub ref_label: String,
    /// Drjevo prjedlozzenijego.
    pub clause: Clause<Lexeme>,
    /// Gotovyj tjekst v izbrannom stili i pisjmi.
    pub realized: RealizedText,
    /// Zapisj udarjenijev.
    pub scansion: String,
}

/// Pravilo grammatiki, kotoroje nahodit primjery v samom tjeksti.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct QuineRule {
    /// Kljucz pravilogo.
    pub id: String,
    /// Nazvanije pravilogo po-rusinski.
    pub title_qru: String,
    /// Zapros poiska primjerov.
    pub query: TokenQuery,
    /// Najdjennyje primjery iz samogo tjekstogo.
    pub witnesses: Vec<Witness>,
}

/// Cjeloje proizvidjenije v czitaljni.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReaderWork {
    /// Kljucz proizvidjenijego.
    pub id: String,
    /// Vid: `hramatyka` ili `biblija`.
    pub kind: String,
    /// Nazvanije po-rusinski.
    pub title_qru: String,
    /// Podzagolovok po-rusinski.
    pub subtitle_qru: String,
    /// Stihi ili abzacy.
    pub verses: Vec<ReaderVerse>,
    /// Samocitirujuszczijesja pravila (dlja grammatiki).
    pub rules: Vec<QuineRule>,
}

/// Suszczestvitjeljnoje.
fn n(s: &str) -> Np<Lexeme> {
    Np::noun(Lexeme::noun(s))
}

/// Prilagatjeljnoje.
fn adj(s: &str) -> Lexeme {
    Lexeme::adj(s)
}

/// Glagoljnoje prjedlozzenije.
fn verbal(subject: Option<Np<Lexeme>>, verb: Lexeme, tense: TenseMood) -> Clause<Lexeme> {
    let mut c = Clause::new(Predicate::Verbal {
        verb,
        tense,
        voice: Voice::Active,
        reflexive: false,
    });
    c.subject = subject;
    c
}

/// Prjedlozzenije so svjazkoj.
fn copular(
    subject: Option<Np<Lexeme>>,
    tense: TenseMood,
    comp: CopulaComp<Lexeme>,
) -> Clause<Lexeme> {
    let mut c = Clause::new(Predicate::Copular {
        tense,
        complement: comp,
    });
    c.subject = subject;
    c
}

/// Prjedlozznaja gruppa.
fn pp(prep: Prep, object: Np<Lexeme>) -> Pp<Lexeme> {
    Pp { prep, object }
}

/// Licznoje mjestoimjenije.
fn pron(p: Person, number: Number, gender: Gender) -> Np<Lexeme> {
    Np::new(Head::Pronoun {
        kind: PronKind::Personal(p),
        number,
        gender,
    })
}

/// Otvjet na odino proizvidjenije v zadanom stili i pisjmi.
fn build_work(
    id: &str,
    kind: &str,
    title_qru: &str,
    subtitle_qru: &str,
    raw_verses: Vec<(&str, Clause<Lexeme>)>,
    rule_specs: Vec<(&str, &str, TokenQuery)>,
    cfg: &RealizeConfig,
) -> ReaderWork {
    let verses: Vec<ReaderVerse> = raw_verses
        .into_iter()
        .map(|(ref_label, clause)| {
            let realized = realize_clause(&clause, &DirectLexicon, cfg);
            let sc = scansion_marks(&scansion(&realized));
            ReaderVerse {
                ref_label: ref_label.into(),
                clause,
                realized,
                scansion: sc,
            }
        })
        .collect();
    let texts: Vec<RealizedText> = verses.iter().map(|v| v.realized.clone()).collect();
    let rules: Vec<QuineRule> = rule_specs
        .into_iter()
        .map(|(rid, title, query)| {
            let witnesses = find_witnesses(&texts, &query);
            QuineRule {
                id: rid.into(),
                title_qru: title.into(),
                query,
                witnesses,
            }
        })
        .collect();
    ReaderWork {
        id: id.into(),
        kind: kind.into(),
        title_qru: title_qru.into(),
        subtitle_qru: subtitle_qru.into(),
        verses,
        rules,
    }
}

/// Samocitirujuszcajasja glava grammatiki.
fn hramatyka_work(cfg: &RealizeConfig) -> ReaderWork {
    // §3.1 Ablative + euphony (`izo vsjeh padjezzov`)
    let mut v1 = verbal(
        Some(n("padjezz").with_adj(adj("otlozzn"))),
        Lexeme::verb("pokazyvatj"),
        TenseMood::Present,
    );
    v1.args = vec![
        (Role::DirectObject, Arg::Np(n("istocznik"))),
        (
            Role::Source,
            Arg::Pp(pp(
                Prep::Iz,
                n("padjezz")
                    .with_number(Number::Plural)
                    .with_det(Det::Every),
            )),
        ),
    ];

    // §6.1 Dual + Wackernagel 2P clitic `mi` + Ablative
    let mut v2 = verbal(
        Some(
            n("slovo")
                .with_numeral(NumSpec::Words(2))
                .with_pp(pp(Prep::Iz, n("prjedlozzenije").with_det(Det::This))),
        ),
        Lexeme::verb("pokazyvatj"),
        TenseMood::Present,
    );
    v2.args = vec![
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
            Arg::Np(n("czislo").with_adj(adj("dvojstvjenn"))),
        ),
    ];

    // §4 Definiteness (long `ta dobraja kniga` vs bare short `nova kniga`)
    let mut v3 = verbal(
        Some(n("kniga").with_det(Det::That).with_adj(adj("dobr"))),
        Lexeme::verb("hranitj"),
        TenseMood::Present,
    );
    v3.args = vec![(
        Role::DirectObject,
        Arg::Np(n("forma").with_adj(adj("poln"))),
    )];
    let mut v3_sub = verbal(
        Some(n("kniga").with_adj(adj("nov"))),
        Lexeme::verb("hranitj"),
        TenseMood::Present,
    );
    v3_sub.args = vec![(
        Role::DirectObject,
        Arg::Np(n("forma").with_adj(adj("kratk"))),
    )];
    v3 = v3.with_subordinate(v3_sub);

    // §5.5 Relative clause (`Czelovjek, izze czitajet knigu, znajet zakon`)
    let mut rel_body = verbal(None, Lexeme::verb("czitatj"), TenseMood::Present);
    rel_body.args = vec![(Role::DirectObject, Arg::Np(n("kniga")))];
    let mut v4 = verbal(
        Some(n("Czelovjek").with_relative(RelClause {
            pron: RelPron::Izze,
            role: Role::Subject,
            prep: None,
            clause: Box::new(rel_body),
        })),
        Lexeme::verb("znatj"),
        TenseMood::Present,
    );
    v4.args = vec![(Role::DirectObject, Arg::Np(n("zakon")))];

    // §7.12 Participle modifier + §7.8 Perfective synthetic future (`proczitajet`)
    let mut v5 = verbal(
        Some(n("Drug").with_participle(Lexeme::verb("czitatj"), ParticipleKind::PresentActive)),
        Lexeme::verb("proczitatj").with_aspect(Aspect::Perfective),
        TenseMood::Future,
    );
    v5.args = vec![(Role::DirectObject, Arg::Np(n("kniga").with_det(Det::This)))];

    // §2.6a OCS doublet + euphony (`k gorodu` -> Liturgical `ko gradu`)
    let mut v6 = verbal(Some(n("svjet")), Lexeme::verb("idti"), TenseMood::Present);
    v6.args = vec![(Role::Goal, Arg::Pp(pp(Prep::K, n("gorod"))))];

    build_work(
        "hramatyka_quine",
        "hramatyka",
        "Grammatika: samocitirujuszcajasja glava",
        "Pravila nahodjat primjery v samom tjeksti",
        vec![
            ("§3.1", v1),
            ("§6.1", v2),
            ("§4.1", v3),
            ("§5.5", v4),
            ("§7.12", v5),
            ("§2.6a", v6),
        ],
        vec![
            (
                "ablative",
                "Otlozznyj padjezz (§3.1)",
                TokenQuery {
                    case: Some(Case::Ablative),
                    ..Default::default()
                },
            ),
            (
                "dual",
                "Dvojstvjennoje czislo (§6.1)",
                TokenQuery {
                    number: Some(Number::Dual),
                    ..Default::default()
                },
            ),
            (
                "clitic",
                "Klitiki vtorogo mjestogo (§10.1a)",
                TokenQuery {
                    is_clitic: Some(true),
                    ..Default::default()
                },
            ),
            (
                "participle",
                "Priczastije pri imjeni (§7.12)",
                TokenQuery {
                    pos: Some(Pos::Verb),
                    case: Some(Case::Nominative),
                    ..Default::default()
                },
            ),
            (
                "relative",
                "Otnositjeljnoje mjestoimjenije (§5.5)",
                TokenQuery {
                    pos: Some(Pos::Pronoun),
                    role: Some(Role::Subject),
                    ..Default::default()
                },
            ),
            (
                "preposition",
                "Prjedlogi i blagozvuczije (§9.2)",
                TokenQuery {
                    pos: Some(Pos::Preposition),
                    ..Default::default()
                },
            ),
        ],
        cfg,
    )
}

/// Bytije 1:1–5 iz drjeva.
fn genesis_work(cfg: &RealizeConfig) -> ReaderWork {
    let mut b1 = verbal(
        Some(n("Bog")),
        Lexeme::verb("sotvoritj"),
        TenseMood::Perfect,
    );
    b1.args = vec![
        (Role::Location, Arg::Pp(pp(Prep::VIn, n("naczalo")))),
        (Role::DirectObject, Arg::Np(n("njebo").and(n("zjemlja")))),
    ];
    b1.order = ClauseOrder::Explicit(vec![
        Slot::Arg(0),
        Slot::Predicate,
        Slot::Subject,
        Slot::Arg(1),
    ]);

    let b2_main = copular(
        Some(n("zjemlja")),
        TenseMood::Perfect,
        CopulaComp::Adj(AdjMod {
            lemma: adj("pust"),
            style: AdjStyle::Short,
        }),
    );
    let mut b2_sub = copular(
        Some(n("tma")),
        TenseMood::Perfect,
        CopulaComp::Pp(pp(Prep::Nad, n("voda"))),
    );
    b2_sub.order = ClauseOrder::Default;
    let b2 = b2_main.with_subordinate(b2_sub);

    let b3_sub = verbal(Some(n("svjet")), Lexeme::verb("bytj"), TenseMood::Future)
        .with_subordinator(SubConj::Da);
    let b3 = verbal(Some(n("Bog")), Lexeme::verb("govoritj"), TenseMood::Perfect)
        .with_subordinate(b3_sub);

    let b4_rel = copular(
        None,
        TenseMood::Present,
        CopulaComp::Adj(AdjMod {
            lemma: adj("dobr"),
            style: AdjStyle::Short,
        }),
    );
    let mut b4 = verbal(Some(n("Bog")), Lexeme::verb("vidjetj"), TenseMood::Perfect);
    b4.args = vec![(
        Role::DirectObject,
        Arg::Np(n("svjet").with_relative(RelClause {
            pron: RelPron::Izze,
            role: Role::Subject,
            prep: None,
            clause: Box::new(b4_rel),
        })),
    )];

    let mut b5 = verbal(
        Some(n("Bog")),
        Lexeme::verb("otdjelitj"),
        TenseMood::Perfect,
    );
    b5.args = vec![
        (Role::DirectObject, Arg::Np(n("svjet"))),
        (Role::Source, Arg::Pp(pp(Prep::Ot, n("tma")))),
    ];

    build_work(
        "biblija_byt_1",
        "biblija",
        "Bytije 1:1–5",
        "Sotvorjenije svjetogo iz drjeva AST",
        vec![
            ("1:1", b1),
            ("1:2", b2),
            ("1:3", b3),
            ("1:4", b4),
            ("1:5", b5),
        ],
        vec![],
        cfg,
    )
}

/// Psalom 22 (23) iz drjeva.
fn psalm22_work(cfg: &RealizeConfig) -> ReaderWork {
    let p1 = copular(
        Some(n("Gospodj")),
        TenseMood::Present,
        CopulaComp::Np(n("Pastyrj").with_det(Det::Possessive {
            person: Person::First,
            poss_number: Number::Singular,
            poss_gender: Gender::Masculine,
        })),
    );

    let mut p2 = verbal(
        Some(pron(Person::Third, Number::Singular, Gender::Masculine)),
        Lexeme::verb("voditj"),
        TenseMood::Present,
    );
    p2.args = vec![
        (
            Role::DirectObject,
            Arg::CliticPron {
                person: Person::First,
                number: Number::Singular,
                gender: Gender::Masculine,
            },
        ),
        (
            Role::Goal,
            Arg::Pp(pp(
                Prep::K,
                n("voda").with_number(Number::Plural).with_adj(adj("tih")),
            )),
        ),
    ];

    let mut p3 = verbal(
        Some(pron(Person::Third, Number::Singular, Gender::Masculine)),
        Lexeme::verb("hranitj"),
        TenseMood::Present,
    );
    p3.args = vec![(
        Role::DirectObject,
        Arg::Np(n("dusza").with_det(Det::Possessive {
            person: Person::First,
            poss_number: Number::Singular,
            poss_gender: Gender::Masculine,
        })),
    )];

    // `Ja sja nje straszu zlogo, ibo ty jesi so mnoj` (negative genitive + reflexive + ibo + euphony `so mnoj`)
    let mut p4 = Clause::new(Predicate::Verbal {
        verb: Lexeme::verb("straszitj"),
        tense: TenseMood::Present,
        voice: Voice::Active,
        reflexive: true,
    });
    p4.subject = Some(pron(Person::First, Number::Singular, Gender::Masculine));
    p4.polarity = Polarity::Negative;
    p4.args = vec![(Role::DirectObject, Arg::Np(n("zlo")))];
    let p4_sub = copular(
        Some(pron(Person::Second, Number::Singular, Gender::Masculine)),
        TenseMood::Present,
        CopulaComp::Pp(pp(
            Prep::SWith,
            pron(Person::First, Number::Singular, Gender::Masculine),
        )),
    )
    .with_subordinator(SubConj::Ibo);
    p4 = p4.with_subordinate(p4_sub);

    build_work(
        "biblija_ps_22",
        "biblija",
        "Psalom 22:1–4",
        "Blagozvuczije (`so mnoj`), klitiki i otricanije",
        vec![("22:1", p1), ("22:2", p2), ("22:3", p3), ("22:4", p4)],
        vec![],
        cfg,
    )
}

/// Ioann 1:1–4 iz drjeva.
fn john1_work(cfg: &RealizeConfig) -> ReaderWork {
    let mut j1 = copular(
        Some(n("slovo")),
        TenseMood::Perfect,
        CopulaComp::Pp(pp(Prep::VIn, n("naczalo"))),
    );
    j1.order = ClauseOrder::Explicit(vec![Slot::Predicate, Slot::Subject]);
    let j1_sub = copular(
        Some(n("slovo")),
        TenseMood::Perfect,
        CopulaComp::Pp(pp(Prep::U, n("Bog"))),
    );
    j1 = j1.with_subordinate(j1_sub);

    let j2 = copular(
        Some(n("slovo").with_det(Det::This)),
        TenseMood::Perfect,
        CopulaComp::Np(n("Bog")),
    );

    let mut j3 = verbal(
        Some(n("Bog")),
        Lexeme::verb("sotvoritj"),
        TenseMood::Perfect,
    );
    j3.args = vec![
        (Role::DirectObject, Arg::Np(n("svjet"))),
        (Role::Instrument, Arg::Pp(pp(Prep::Czerjez, n("slovo")))),
    ];

    // `Svjet svjetit vo tmi` (euphony `v -> vo tmi`)
    let mut j4 = verbal(Some(n("svjet")), Lexeme::verb("svjetitj"), TenseMood::Present);
    j4.args = vec![(Role::Location, Arg::Pp(pp(Prep::VIn, n("tma"))))];

    build_work(
        "biblija_in_1",
        "biblija",
        "Ioann 1:1–4",
        "Slovo, knizznyj prjedlog (`czrjez`) i `vo tmi`",
        vec![("1:1", j1), ("1:2", j2), ("1:3", j3), ("1:4", j4)],
        vec![],
        cfg,
    )
}

/// Strojit vsje proizvidjenija czitaljni v dannom stili i pisjmi.
pub fn build_reader_works(cfg: &RealizeConfig) -> Vec<ReaderWork> {
    vec![
        hramatyka_work(cfg),
        genesis_work(cfg),
        psalm22_work(cfg),
        john1_work(cfg),
    ]
}
