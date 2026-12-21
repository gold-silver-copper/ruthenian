//! Ot roli k padjezzu, ot glavna slovogo k soglasovaniju.
use crate::*;
use ruthenian_core as r;
use ruthenian_orthography::{Ruthenian, to_cyrillic};
use serde::{Deserialize, Serialize};

/// Vybor stila i pisjmjen.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct RealizeConfig {
    /// Stilj rjeczi.
    pub register: Register,
    /// Pisjmo.
    pub script: Script,
    /// Naczinatj s vjelikoj bukvy.
    pub capitalize: bool,
}
impl Default for RealizeConfig {
    fn default() -> Self {
        Self {
            register: Register::Plain,
            script: Script::Latin,
            capitalize: true,
        }
    }
}
/// Slovo s priznakami i putjem do drjevogo.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RealizedToken {
    /// Forma slova latinicej.
    pub surface: String,
    /// Citatnaja forma.
    pub lemma: String,
    /// Czastj rjeczi.
    #[serde(with = "feature")]
    pub pos: Pos,
    /// Padjezz.
    #[serde(with = "feature::optional")]
    pub case: Option<Case>,
    /// Czislo.
    #[serde(with = "feature::optional")]
    pub number: Option<Number>,
    /// Rod.
    #[serde(with = "feature::optional")]
    pub gender: Option<Gender>,
    /// Lico.
    #[serde(with = "feature::optional")]
    pub person: Option<Person>,
    /// Rolj gruppy.
    pub role: Option<Role>,
    /// Putj v drjevi.
    pub ast_path: String,
    /// Slogi malymi bukvami.
    pub syllables: Vec<String>,
    /// Nomjer udarnogo slogogo ot nolja.
    pub stress_syllable: usize,
    /// Jest li slovo klitika.
    pub is_clitic: bool,
}
/// Gotovyj tjekst v obojih pisjmjenah.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RealizedText {
    /// Slova v porjadoci rjeczi.
    pub tokens: Vec<RealizedToken>,
    /// Izbrannaja zapisj.
    pub surface: String,
    /// Latinica.
    pub latin: String,
    /// Kirillica.
    pub cyrillic: String,
}
/// Pjervaja bukva stanovitsja vjelikoj.
fn capitalize(s: &mut str) {
    if let Some(c) = s.get_mut(..1) {
        c.make_ascii_uppercase();
    }
}
impl RealizedText {
    /// Sojedinjajet gruppy s otdjeljitjeljem.
    fn append(&mut self, mut other: Self, sep: &str, prefix: &str) {
        if !self.latin.is_empty() {
            self.latin.push_str(sep);
            self.cyrillic.push_str(sep);
            self.surface.push_str(sep);
        }
        self.latin += &other.latin;
        self.cyrillic += &other.cyrillic;
        self.surface += &other.surface;
        for t in &mut other.tokens {
            t.ast_path.insert_str(0, prefix);
        }
        self.tokens.append(&mut other.tokens);
    }
    /// Piszet slova v obojih pisjmjenah.
    fn project(mut tokens: Vec<RealizedToken>, cfg: &RealizeConfig) -> Self {
        if let Some(t) = tokens.first_mut().filter(|_| cfg.capitalize) {
            capitalize(&mut t.surface)
        }
        let latin = tokens
            .iter()
            .map(|t| t.surface.as_str())
            .collect::<Vec<_>>()
            .join(" ");
        let cyrillic = tokens
            .iter()
            .map(|t| {
                Ruthenian::parse(&t.surface).map_or_else(
                    |_| t.surface.clone(),
                    |w| to_cyrillic(&w).as_str().to_owned(),
                )
            })
            .collect::<Vec<_>>()
            .join(" ");
        let surface = match cfg.script {
            Script::Latin => latin.clone(),
            Script::Cyrillic => cyrillic.clone(),
        };
        Self {
            tokens,
            latin,
            cyrillic,
            surface,
        }
    }
}
/// Priznaki soglasovanija.
#[derive(Clone, Copy)]
struct Agreement {
    /// Lico.
    p: Person,
    /// Czislo.
    n: Number,
    /// Rod.
    g: Gender,
    /// Oduszevljenostj.
    a: Animacy,
}
impl Default for Agreement {
    fn default() -> Self {
        Self {
            p: Person::Third,
            n: Number::Singular,
            g: Gender::Masculine,
            a: Animacy::Inanimate,
        }
    }
}
impl Agreement {
    /// Obszczeje soglasovanije soczinjennyh grupp.
    fn combine(self, rhs: Self) -> Self {
        Self {
            p: self.p.min(rhs.p),
            g: self.g.min(rhs.g),
            a: self.a.min(rhs.a),
            n: if self.n == Number::Singular && rhs.n == Number::Singular {
                Number::Dual
            } else {
                Number::Plural
            },
        }
    }
    /// Sklonjajet prilagatjeljnoje.
    fn adj(self, s: &str, style: AdjStyle, c: Case) -> String {
        let Self { n, g, a, .. } = self;
        match style {
            AdjStyle::Auto | AdjStyle::Short => r::short_adjective(s, c, n, g, a),
            AdjStyle::Long => r::adjective(s, c, n, g, a),
            AdjStyle::Comparative => r::adjective(&r::comparative(s), c, n, g, a),
            AdjStyle::Superlative => r::adjective(&r::superlative(s), c, n, g, a),
        }
    }
    /// Sklonjajet oprjedjelitjelj.
    fn det(self, d: Det, c: Case) -> String {
        let Self { n, g, a, .. } = self;
        match d {
            Det::This => r::this(c, n, g, a),
            Det::That => r::that(c, n, g, a),
            Det::Every => r::pronominal("vsj", c, n, g, a),
            Det::Which => r::which(c, n, g, a),
            Det::WhatKind => r::what_kind(c, n, g, a),
            Det::Whose => r::whose(c, n, g, a),
            Det::Possessive {
                person,
                poss_number,
                poss_gender,
            } => r::possessive(person, poss_number, poss_gender, c, n, g, a),
            Det::ReflexivePossessive => r::reflexive_possessive(c, n, g, a),
        }
    }
    /// Sklonjajet mistoimjenije.
    fn pron(self, k: PronKind, c: Case) -> String {
        let Self { n, g, a, .. } = self;
        match k {
            PronKind::Personal(p) => r::pronoun(p, n, g, c),
            PronKind::This => r::this(c, n, g, a),
            PronKind::That => r::that(c, n, g, a),
            PronKind::Who => r::who(c),
            PronKind::What => r::what(c),
            PronKind::Relative => r::relative(c, n, g),
        }
    }
}
impl RealizedToken {
    /// Strojit slovo s udarjenijem.
    fn new(
        surface: impl Into<String>,
        lemma: &str,
        pos: Pos,
        path: &str,
        role: Option<Role>,
    ) -> Self {
        let surface = surface.into();
        let syllables = slovnik_phonology::syllabify(&surface.to_ascii_lowercase());
        Self {
            surface,
            lemma: lemma.into(),
            pos,
            case: None,
            number: None,
            gender: None,
            person: None,
            role,
            ast_path: path.into(),
            stress_syllable: syllables.len().saturating_sub(2),
            syllables,
            is_clitic: false,
        }
    }
    /// Pripisyvajet priznaki imjeni.
    fn nominal(mut self, f: Agreement, c: Case) -> Self {
        self.case = Some(c);
        self.gender = Some(f.g);
        self.number = Some(f.n);
        self
    }
    /// Pripisyvajet lico i czislo.
    fn personal(mut self, f: Agreement) -> Self {
        self.person = Some(f.p);
        self.number = Some(f.n);
        self
    }
    /// Otmiczajet klitiku.
    fn clitic(mut self) -> Self {
        self.is_clitic = true;
        self
    }
}
/// Slovarj i stilj rjeczi.
struct Render<'a, R> {
    /// Slovarj.
    lex: &'a R,
    /// Stilj.
    register: Register,
}
impl<R> Render<'_, R> {
    /// Vybirajet dubljet do sklonjenija ili sprjazzenija.
    fn word<L>(&self, id: &L) -> Lexeme
    where
        R: ResolveLexeme<L>,
    {
        let mut w = self.lex.resolve_lexeme(id);
        if self.register == Register::Liturgical
            && matches!(w.pos, Pos::Noun | Pos::Adjective | Pos::Verb)
        {
            if let Some(learned) = w.ocs_doublet.take() {
                w.lemma = learned;
            } else {
                let d = slovnik_phonology::generate_ocs_doublet(&w.lemma);
                if d.eligible {
                    let mut s = d.learned;
                    if w.lemma.starts_with(|c: char| c.is_ascii_uppercase()) {
                        capitalize(&mut s)
                    }
                    w.lemma = s;
                }
            }
        }
        w
    }
    /// Postavljajet padjezz po prjedlogu.
    fn pp<L>(&self, pp: &Pp<L>, path: &str, role: Option<Role>, out: &mut Vec<RealizedToken>)
    where
        R: ResolveLexeme<L>,
    {
        let s = pp.prep.word();
        out.push(RealizedToken::new(
            s,
            s,
            Pos::Preposition,
            &format!("{path}.prep"),
            role,
        ));
        self.np(
            &pp.object,
            pp.prep.case(),
            &format!("{path}.object"),
            role,
            out,
        );
    }
    /// Poluczajet padjezz svjerhu, vozvraszczajet priznaki snizu.
    fn np<L>(
        &self,
        np: &Np<L>,
        case: Case,
        path: &str,
        role: Option<Role>,
        out: &mut Vec<RealizedToken>,
    ) -> Agreement
    where
        R: ResolveLexeme<L>,
    {
        let mut f = Agreement {
            n: np.number,
            ..Agreement::default()
        };
        let head = match &np.head {
            Head::Noun(id) => {
                let w = self.word(id);
                let r = r::Noun::new(&w.lemma).reading();
                f.g = r.gender;
                f.a = r.animacy;
                Head::Noun(w.lemma)
            }
            Head::Pronoun {
                kind,
                gender,
                number,
            } => {
                f.g = *gender;
                f.n = *number;
                if let PronKind::Personal(p) = kind {
                    f.p = *p;
                    f.a = Animacy::Animate;
                }
                Head::Pronoun {
                    kind: *kind,
                    gender: *gender,
                    number: *number,
                }
            }
            Head::SubstAdj {
                lemma,
                gender,
                animacy,
            } => {
                f.g = *gender;
                f.a = *animacy;
                Head::SubstAdj {
                    lemma: self.word(lemma).lemma,
                    gender: *gender,
                    animacy: *animacy,
                }
            }
        };
        let mut c = case;
        if let Some(NumSpec::Words(v) | NumSpec::Digits(v)) = np.numeral {
            let (gov, n) = numeral_governs(v);
            if matches!(case, Case::Nominative | Case::Accusative | Case::Vocative) {
                c = gov;
                f.n = n;
            } else {
                f.n = if n == Number::Dual { n } else { Number::Plural };
            }
        }
        if let Some(d) = np.det {
            out.push(
                RealizedToken::new(
                    f.det(d, c),
                    &Agreement::default().det(d, Case::Nominative),
                    Pos::Pronoun,
                    &format!("{path}.det"),
                    role,
                )
                .nominal(f, c),
            );
        }
        if let Some(spec) = np.numeral {
            let (v, s) = match spec {
                NumSpec::Digits(v) => (v, v.to_string()),
                NumSpec::Words(v) => (v, r::numeral(v, case, f.g, f.a)),
            };
            for word in s.split_whitespace() {
                out.push(
                    RealizedToken::new(
                        word,
                        &v.to_string(),
                        Pos::Numeral,
                        &format!("{path}.numeral"),
                        role,
                    )
                    .nominal(f, case),
                );
            }
        }
        for (i, m) in np.adjs.iter().enumerate() {
            let w = self.word(&m.lemma);
            let style = if m.style == AdjStyle::Auto && np.det.is_some() {
                AdjStyle::Long
            } else {
                m.style
            };
            out.push(
                RealizedToken::new(
                    f.adj(&w.lemma, style, c),
                    &w.lemma,
                    Pos::Adjective,
                    &format!("{path}.adjs[{i}]"),
                    role,
                )
                .nominal(f, c),
            );
        }
        let hp = format!("{path}.head");
        let t = match head {
            Head::Noun(s) => RealizedToken::new(r::noun(&s, c, f.n), &s, Pos::Noun, &hp, role),
            Head::Pronoun { kind, .. } => RealizedToken::new(
                f.pron(kind, c),
                &f.pron(kind, Case::Nominative),
                Pos::Pronoun,
                &hp,
                role,
            )
            .personal(f),
            Head::SubstAdj { lemma, .. } => RealizedToken::new(
                f.adj(&lemma, AdjStyle::Long, c),
                &lemma,
                Pos::Adjective,
                &hp,
                role,
            ),
        };
        out.push(t.nominal(f, c));
        if let Some(g) = &np.genitive_mod {
            self.np(
                g,
                Case::Genitive,
                &format!("{path}.genitive_mod"),
                role,
                out,
            );
        }
        for (i, pp) in np.pp_mods.iter().enumerate() {
            self.pp(pp, &format!("{path}.pp_mods[{i}]"), role, out);
        }
        for (i, (conj, other)) in np.coord.iter().enumerate() {
            let p = format!("{path}.coord[{i}]");
            let s = conj.word();
            out.push(RealizedToken::new(
                s,
                s,
                Pos::Conjunction,
                &format!("{p}.0"),
                role,
            ));
            f = f.combine(self.np(other, case, &format!("{p}.1"), role, out));
        }
        f
    }
    /// Strojit skazujemoje i sobirajet klitiki.
    fn predicate<L>(&self, clause: &Clause<L>, f: Agreement, plan: &mut Plan) -> ValencyFrame
    where
        R: ResolveLexeme<L>,
    {
        let (w, tense, passive, reflexive) = match &clause.predicate {
            Predicate::Verbal {
                verb,
                tense,
                voice,
                reflexive,
            } => (
                self.word(verb),
                *tense,
                *voice == Voice::Passive,
                *reflexive,
            ),
            Predicate::Copular { tense, .. } => (Lexeme::verb("bytj"), *tense, false, false),
        };
        let Agreement { p, n, g, .. } = f;
        if clause.interrogative {
            plan.cluster.push(
                RealizedToken::new("li", "li", Pos::Particle, "interrogative", None).clitic(),
            );
        }
        if tense == TenseMood::Conditional {
            plan.cluster.push(
                RealizedToken::new("by", "by", Pos::Particle, "predicate.tense", None).clitic(),
            );
        }
        if reflexive {
            plan.cluster.push(
                RealizedToken::new(
                    r::clitic_reflexive(Case::Accusative),
                    "sjebja",
                    Pos::Pronoun,
                    "predicate.reflexive",
                    None,
                )
                .nominal(f, Case::Accusative)
                .clitic(),
            );
        }
        if matches!(tense, TenseMood::Perfect | TenseMood::Pluperfect) {
            plan.cluster.push(
                RealizedToken::new(r::bytj(p, n), "bytj", Pos::Verb, "predicate.tense", None)
                    .personal(f)
                    .clitic(),
            );
        }
        let out = &mut plan.predicate;
        if clause.polarity == Polarity::Negative {
            out.push(RealizedToken::new(
                "nje",
                "nje",
                Pos::Particle,
                "polarity",
                None,
            ));
        }
        let main = match w.hidden_stem.and_then(|c| r::Sti::try_from(c).ok()) {
            Some(stem) => r::VerbLemma::Sti(&w.lemma, stem),
            None => r::VerbLemma::Citation(&w.lemma),
        };
        let (verb, lemma) = if passive {
            (r::VerbLemma::Citation("bytj"), "bytj")
        } else {
            (main, w.lemma.as_str())
        };
        let copula = lemma == "bytj";
        let analytic =
            tense == TenseMood::Future && (copula || w.aspect != Some(Aspect::Perfective));
        if analytic {
            out.push(
                RealizedToken::new(
                    r::future_auxiliary(p, n),
                    "bytj",
                    Pos::Verb,
                    "predicate.tense",
                    None,
                )
                .personal(f),
            );
        }
        if tense == TenseMood::Pluperfect {
            let mut aux = RealizedToken::new(
                r::l_participle("bytj", g, n),
                "bytj",
                Pos::Verb,
                "predicate.tense",
                None,
            )
            .personal(f);
            aux.gender = Some(g);
            out.push(aux);
        }
        if !analytic || !copula {
            let form = match tense {
                TenseMood::Infinitive => r::infinitive(verb),
                TenseMood::Present if copula => r::bytj(p, n),
                TenseMood::Future if analytic => r::infinitive(verb),
                TenseMood::Present | TenseMood::Future => r::verb(verb, p, n),
                TenseMood::Perfect | TenseMood::Pluperfect | TenseMood::Conditional => {
                    r::l_participle(verb, g, n)
                }
                TenseMood::Imperative => r::imperative(verb, p, n),
            };
            let mut token = RealizedToken::new(form, lemma, Pos::Verb, "predicate.verb", None);
            if !analytic && tense != TenseMood::Infinitive {
                token = token.personal(f);
            }
            if matches!(
                tense,
                TenseMood::Perfect | TenseMood::Pluperfect | TenseMood::Conditional
            ) {
                token.gender = Some(g);
            }
            out.push(token);
        }
        if passive {
            let stem = r::past_passive_participle(main);
            out.push(
                RealizedToken::new(
                    f.adj(&stem, AdjStyle::Short, Case::Nominative),
                    &w.lemma,
                    Pos::Verb,
                    "predicate.verb",
                    None,
                )
                .nominal(f, Case::Nominative),
            );
        }
        if let Predicate::Copular { complement, .. } = &clause.predicate {
            let path = "predicate.complement";
            match complement {
                CopulaComp::Adj(m) => {
                    let a = self.word(&m.lemma);
                    out.push(
                        RealizedToken::new(
                            f.adj(&a.lemma, m.style, Case::Nominative),
                            &a.lemma,
                            Pos::Adjective,
                            path,
                            None,
                        )
                        .nominal(f, Case::Nominative),
                    );
                }
                CopulaComp::Np(np) => {
                    self.np(np, Case::Nominative, path, None, out);
                }
                CopulaComp::Pp(pp) => self.pp(pp, path, None, out),
            }
        }
        w.valency
    }
}
/// Soglasovannyje czasti do vybora porjadka.
#[derive(Default)]
pub(crate) struct Plan {
    /// Podljezzaszczeje.
    subject: Vec<RealizedToken>,
    /// Skazujemoje.
    predicate: Vec<RealizedToken>,
    /// Dopolnjenija.
    args: Vec<Vec<RealizedToken>>,
    /// Klitiki bjez obpory.
    cluster: Vec<RealizedToken>,
    /// Obraszczenije.
    vocative: Vec<RealizedToken>,
}
impl Plan {
    /// Sklonjajet slova odin raz dlja vsih porjadkov.
    pub(crate) fn new<L, R: ResolveLexeme<L>>(c: &Clause<L>, lex: &R, cfg: &RealizeConfig) -> Self {
        let render = Render {
            lex,
            register: cfg.register,
        };
        let mut plan = Self::default();
        if let Some(np) = &c.vocative {
            render.np(
                np,
                Case::Vocative,
                "vocative",
                Some(Role::Vocative),
                &mut plan.vocative,
            );
        }
        let f = c
            .subject
            .as_ref()
            .map(|np| {
                render.np(
                    np,
                    Case::Nominative,
                    "subject",
                    Some(Role::Subject),
                    &mut plan.subject,
                )
            })
            .unwrap_or_default();
        let frame = render.predicate(c, f, &mut plan);
        for (i, (role, arg)) in c.args.iter().enumerate() {
            let path = format!("args[{i}]");
            let mut case = frame.case_for(*role);
            if *role == Role::DirectObject
                && case == Case::Accusative
                && c.polarity == Polarity::Negative
            {
                case = Case::Genitive;
            }
            let role = Some(*role);
            let mut out = vec![];
            match arg {
                Arg::Np(np) => {
                    render.np(np, case, &path, role, &mut out);
                }
                Arg::Pp(pp) => render.pp(pp, &path, role, &mut out),
                Arg::Adverb(id) => {
                    let s = render.word(id).lemma;
                    out.push(RealizedToken::new(&s, &s, Pos::Adverb, &path, role));
                }
                Arg::CliticPron {
                    person,
                    number,
                    gender,
                } => {
                    let f = Agreement {
                        p: *person,
                        n: *number,
                        g: *gender,
                        a: Animacy::Animate,
                    };
                    let form = r::clitic_pronoun(f.p, f.n, f.g, case);
                    let lemma = r::pronoun(f.p, f.n, f.g, Case::Nominative);
                    plan.cluster.push(
                        RealizedToken::new(form, &lemma, Pos::Pronoun, &path, role)
                            .personal(f)
                            .nominal(f, case)
                            .clitic(),
                    );
                }
            }
            plan.args.push(out);
        }
        plan
    }
    /// Stavit gruppu klitikov po obpori s sohranjenijem putjej slovov.
    pub(crate) fn realize(&self, order: &[Slot], cfg: &RealizeConfig) -> RealizedText {
        let mut tokens = vec![];
        for slot in order {
            let group = match slot {
                Slot::Subject => &self.subject,
                Slot::Predicate => &self.predicate,
                Slot::Arg(i) => match self.args.get(*i) {
                    Some(a) => a,
                    None => continue,
                },
            };
            tokens.extend_from_slice(group);
        }
        if !self.cluster.is_empty() {
            let words: Vec<_> = tokens.iter().map(|t| t.surface.as_str()).collect();
            let clitics: Vec<_> = self.cluster.iter().map(|t| t.surface.as_str()).collect();
            let placement = slovnik_ling::place_clitics(&words, &clitics);
            let mut cluster = self.cluster.clone();
            cluster.sort_by_key(|t| {
                placement
                    .cluster
                    .iter()
                    .position(|s| s.eq_ignore_ascii_case(&t.surface))
            });
            tokens.splice(placement.position..placement.position, cluster);
        }
        if self.vocative.is_empty() {
            RealizedText::project(tokens, cfg)
        } else {
            let mut text = RealizedText::project(self.vocative.clone(), cfg);
            text.append(
                RealizedText::project(
                    tokens,
                    &RealizeConfig {
                        capitalize: false,
                        ..*cfg
                    },
                ),
                ", ",
                "",
            );
            text
        }
    }
}
/// Strojit imjennuju gruppu v dannom padjezzi.
pub fn realize_np<L, R: ResolveLexeme<L>>(
    np: &Np<L>,
    case: Case,
    lex: &R,
    cfg: &RealizeConfig,
) -> RealizedText {
    let mut out = vec![];
    Render {
        lex,
        register: cfg.register,
    }
    .np(np, case, "np", None, &mut out);
    RealizedText::project(out, cfg)
}
/// Strojit prostoje prjedlozzenije bjez konjecznogo znakogo.
pub fn realize_clause<L, R: ResolveLexeme<L>>(
    clause: &Clause<L>,
    lex: &R,
    cfg: &RealizeConfig,
) -> RealizedText {
    let mut order = clause.slots();
    match &clause.order {
        ClauseOrder::Default => {}
        ClauseOrder::Topicalized(r) => {
            if *r != Role::Subject {
                order.sort_by_key(|s|!matches!(s,Slot::Arg(i) if clause.args.get(*i).is_some_and(|(role,_)|role==r)));
            }
        }
        ClauseOrder::Explicit(slots) => {
            let mut normalized = Vec::new();
            for s in slots.iter().chain(&order) {
                if order.contains(s) && !normalized.contains(s) {
                    normalized.push(*s);
                }
            }
            order = normalized;
        }
    }
    Plan::new(clause, lex, cfg).realize(&order, cfg)
}
/// Sojedinjajet czasti zapjatoj i stavit konjecznyj znak.
pub fn realize_sentence<L, R: ResolveLexeme<L>>(
    s: &Sentence<L>,
    lex: &R,
    cfg: &RealizeConfig,
) -> RealizedText {
    let mut text = RealizedText::default();
    for (i, c) in s.clauses.iter().enumerate() {
        text.append(
            realize_clause(
                c,
                lex,
                &RealizeConfig {
                    capitalize: cfg.capitalize && i == 0,
                    ..*cfg
                },
            ),
            ", ",
            &format!("clauses[{i}]."),
        );
    }
    let mark = match s.punctuation {
        Punctuation::Period => '.',
        Punctuation::Question => '?',
        Punctuation::Exclamation => '!',
    };
    text.latin.push(mark);
    text.cyrillic.push(mark);
    text.surface.push(mark);
    text
}
/// Sojedinjajet prjedlozzenija v tjekst.
pub fn realize_document<L, R: ResolveLexeme<L>>(
    d: &Document<L>,
    lex: &R,
    cfg: &RealizeConfig,
) -> RealizedText {
    let mut text = RealizedText::default();
    for (i, s) in d.sentences.iter().enumerate() {
        text.append(
            realize_sentence(s, lex, cfg),
            " ",
            &format!("sentences[{i}]."),
        );
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;
    fn cfg() -> RealizeConfig {
        RealizeConfig {
            capitalize: false,
            ..Default::default()
        }
    }
    fn noun(s: &str) -> Np<Lexeme> {
        Np::noun(Lexeme::noun(s))
    }
    fn clause(s: &str, tense: TenseMood) -> Clause<Lexeme> {
        let mut c = Clause::new(Predicate::Verbal {
            verb: Lexeme::verb(s),
            tense,
            voice: Voice::Active,
            reflexive: false,
        });
        c.subject = Some(Np::new(Head::Pronoun {
            kind: PronKind::Personal(Person::Third),
            number: Number::Singular,
            gender: Gender::Masculine,
        }));
        c
    }
    fn text(c: &Clause<Lexeme>) -> String {
        realize_clause(c, &DirectLexicon, &cfg()).latin
    }
    fn mi() -> (Role, Arg<Lexeme>) {
        (
            Role::IndirectObject,
            Arg::CliticPron {
                person: Person::First,
                number: Number::Singular,
                gender: Gender::Masculine,
            },
        )
    }
    #[test]
    fn definiteness() {
        let n = noun("kniga").with_adj(Lexeme::adj("dobr"));
        let form = |n: &Np<Lexeme>| realize_np(n, Case::Nominative, &DirectLexicon, &cfg()).latin;
        assert_eq!(form(&n), "dobra kniga");
        assert_eq!(form(&n.with_det(Det::That)), "ta dobraja kniga");
    }
    #[test]
    fn dual_and_coordination() {
        let mut c = clause("bytj", TenseMood::Present);
        c.subject = Some(noun("dom").with_numeral(NumSpec::Words(2)));
        assert_eq!(text(&c), "dva doma jestje");
        c.subject = Some(noun("dom").and(noun("gorod")));
        assert_eq!(text(&c), "dom i gorod jestje");
        c.subject = Some(noun("dom").and(noun("gorod")).and(noun("kniga")));
        assert!(text(&c).ends_with("jesut"));
    }
    #[test]
    fn cases() {
        let mut c = clause("czitatj", TenseMood::Present);
        c.args.push((Role::DirectObject, Arg::Np(noun("kniga"))));
        c.polarity = Polarity::Negative;
        assert_eq!(
            text(&c),
            format!(
                "on nje czitajet {}",
                r::noun("kniga", Case::Genitive, Number::Singular)
            )
        );
        c.args = [Prep::Iz, Prep::U]
            .map(|prep| {
                (
                    Role::Source,
                    Arg::Pp(Pp {
                        prep,
                        object: noun("dom"),
                    }),
                )
            })
            .into();
        assert!(text(&c).ends_with("iz doma u domogo"));
    }
    #[test]
    fn clitics() {
        let mut c = clause("czitatj", TenseMood::Present);
        c.args = vec![mi(), (Role::DirectObject, Arg::Np(noun("kniga")))];
        assert_eq!(text(&c), "on mi czitajet knigu");
        let mut c = clause("datj", TenseMood::Conditional);
        c.args.push(mi());
        if let Predicate::Verbal { reflexive, .. } = &mut c.predicate {
            *reflexive = true;
        }
        assert_eq!(text(&c), "on by mi sja dal");
        assert_eq!(
            text(&clause("czitatj", TenseMood::Perfect)),
            "on jest czital"
        );
    }
    #[test]
    fn learned_and_script() {
        for (s, t) in [("golova", "glava"), ("gorod", "grad")] {
            let r = realize_np(
                &noun(s),
                Case::Nominative,
                &DirectLexicon,
                &RealizeConfig {
                    register: Register::Liturgical,
                    script: Script::Cyrillic,
                    ..cfg()
                },
            );
            assert_eq!(r.latin, t);
            assert_eq!(r.surface, r.cyrillic);
            assert_eq!(
                ruthenian_orthography::to_latin(
                    &ruthenian_orthography::Cyrillic::parse(&r.cyrillic).unwrap()
                )
                .as_str(),
                t
            );
        }
    }
    #[test]
    fn minimal_json() {
        let n: Np<Lexeme> =
            serde_json::from_str(r#"{"head":{"Noun":{"lemma":"golova","pos":"Noun"}}}"#).unwrap();
        assert_eq!(n, noun("golova"));
        let mut c = clause("czitatj", TenseMood::Conditional);
        c.args.push(mi());
        let json = serde_json::to_string(&c).unwrap();
        assert_eq!(serde_json::from_str::<Clause<Lexeme>>(&json).unwrap(), c);
    }
    #[test]
    fn keyed_lexicon() {
        struct Dictionary;
        impl Lexicon for Dictionary {
            type Id = u8;
            fn resolve(&self, _: u8) -> Lexeme {
                Lexeme::noun("dom")
            }
        }
        assert_eq!(
            realize_np(&Np::noun(0u8), Case::Ablative, &Dictionary, &cfg()).latin,
            "doma"
        );
    }
}
