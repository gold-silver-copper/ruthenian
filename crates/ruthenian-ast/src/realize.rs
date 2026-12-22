//! Ot roli k padjezzu, ot glavnoga slovogo k soglasovaniju.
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
    /// Na konjeci stoit pridatocznaja czastj: po jej nuzzna jest zapjataja.
    #[serde(skip)]
    open_clause: bool,
}
/// Pjervaja bukva stanovitsja vjelikoj.
fn capitalize(s: &mut str) {
    if let Some(c) = s.get_mut(..1) {
        c.make_ascii_uppercase();
    }
}
/// Slovo s zapjatoj na granici pridatocznogo prjedlozzenijego.
#[derive(Clone)]
struct Emitted {
    /// Slovo s priznakami.
    token: RealizedToken,
    /// Zapjataja pjerjed slovom.
    comma_before: bool,
    /// Zapjataja po slovi.
    comma_after: bool,
    /// Dvojetoczije pjerjed slovom.
    colon_before: bool,
}
impl From<RealizedToken> for Emitted {
    fn from(token: RealizedToken) -> Self {
        Self {
            token,
            comma_before: false,
            comma_after: false,
            colon_before: false,
        }
    }
}
/// Jest li bukva soglasnaja v rusinskoj zapisi `ASCII`.
fn is_consonant_byte(b: u8) -> bool {
    b.is_ascii_alphabetic() && !matches!(b, b'a' | b'e' | b'i' | b'o' | b'u' | b'y')
}
/// Blagozvucznaja forma prjedlogogo pjerjed sljedujuszczim slovom (`ob`, `vo`, `so`, `ko`, `izo`, `oto`, `podo`, `nado`)
/// i knizznyje formy `czrjez`, `prjed`.
pub fn euphonic_preposition(
    prep: &'static str,
    next_word: &str,
    register: Register,
) -> &'static str {
    let low = next_word.to_ascii_lowercase();
    let bytes = low.as_bytes();
    let c0 = bytes.first().copied();
    let c1 = bytes.get(1).copied();
    let c2 = bytes.get(2).copied();
    let starts_cluster = |a: u8, b: u8| {
        // `j` jest mjagkostj, a nje soglasnyj: `v fjenotip`.
        matches!(c0, Some(x) if x == a || x == b)
            && c1.is_some_and(|b| b != b'j' && is_consonant_byte(b))
    };
    let heavy_prefix = |list: &[&str]| list.iter().any(|p| low.starts_with(p));
    match prep {
        "v" if starts_cluster(b'v', b'f')
            || heavy_prefix(&["tm", "mn", "sn", "dn", "zl", "lb", "rt"]) =>
        {
            "vo"
        }
        "s" if starts_cluster(b's', b'z')
            || ((low.starts_with("sz") || low.starts_with("zz"))
                && c2.is_some_and(is_consonant_byte))
            || heavy_prefix(&["mn", "vs", "dn", "lv", "ld", "czt"]) =>
        {
            "so"
        }
        // Praslavjanskoje `*ob` jest sohranilo svoj soglasnyj pjerjed glasnym.
        "o" if c0.is_some_and(|b| b.is_ascii_alphabetic() && !is_consonant_byte(b)) => "ob",
        "k" if starts_cluster(b'k', b'g') || heavy_prefix(&["mn", "vs", "sn", "dn", "zl"]) => "ko",
        "iz" if heavy_prefix(&["vs", "mn", "sn", "dn", "zl", "ld", "rt"]) => "izo",
        "ot" if heavy_prefix(&["vs", "mn", "sn", "dn", "zl"]) => "oto",
        "pod" if heavy_prefix(&["mn", "vs", "sn", "dn", "ld"]) => "podo",
        "nad" if heavy_prefix(&["mn", "vs", "sn", "dn", "ld"]) => "nado",
        "czerjez" if register == Register::Liturgical => "czrjez",
        "pjerjed" if register == Register::Liturgical => "prjed",
        _ => prep,
    }
}
impl RealizedText {
    /// Sojedinjajet gruppy s otdjeljitjeljem.
    pub(crate) fn append(&mut self, mut other: Self, sep: &str, prefix: &str) {
        let sep = if self.open_clause && sep == " " {
            ", "
        } else {
            sep
        };
        self.open_clause = other.open_clause;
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
    /// Piszet slova v obojih pisjmjenah s zapjatymi na granicah pridatocznyh.
    fn project_emitted(mut items: Vec<Emitted>, cfg: &RealizeConfig) -> Self {
        if let Some(first) = items
            .first_mut()
            .filter(|e| cfg.capitalize && e.token.pos != Pos::Other)
        {
            capitalize(&mut first.token.surface)
        }
        let mut latin = String::new();
        let mut cyrillic = String::new();
        let mut prev_comma_after = false;
        for (i, item) in items.iter().enumerate() {
            if i > 0 {
                let sep = if item.colon_before {
                    ": "
                } else if prev_comma_after || item.comma_before {
                    ", "
                } else {
                    " "
                };
                latin.push_str(sep);
                cyrillic.push_str(sep);
            }
            latin.push_str(&item.token.surface);
            match Ruthenian::parse(&item.token.surface) {
                Ok(w) if item.token.pos != Pos::Other => {
                    cyrillic.push_str(to_cyrillic(&w).as_str());
                }
                _ => cyrillic.push_str(&item.token.surface),
            }
            prev_comma_after = item.comma_after;
        }
        let surface = match cfg.script {
            Script::Latin => latin.clone(),
            Script::Cyrillic => cyrillic.clone(),
        };
        let tokens = items.into_iter().map(|e| e.token).collect();
        Self {
            tokens,
            latin,
            cyrillic,
            surface,
            open_clause: prev_comma_after,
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
    /// Soglasovanije po svjazi s drugoj gruppoj. `verb_first` znaczit, czto glagol stoit
    /// pjerjed podljezzaszczim i blizzajszaja jest pjervaja gruppa.
    fn link(self, conj: Conj, rhs: Self, verb_first: bool) -> Self {
        match conj {
            Conj::I | Conj::Zapjataja => self.combine(rhs),
            Conj::Ili | Conj::A | Conj::No if !verb_first => rhs,
            Conj::Ili
            | Conj::A
            | Conj::No
            | Conj::Jako
            | Conj::Prilozzenije
            | Conj::ANje
            | Conj::Dvojetoczije => self,
        }
    }
    /// Sklonjajet prilagatjeljnoje.
    fn adj(self, s: &str, style: AdjStyle, c: Case) -> String {
        let Self { n, g, a, .. } = self;
        // `odin` sja sklonjajet mjestoimjenno (§6.4), bjez polnoj i kratkoj formy.
        if s == "odin" && n == Number::Singular {
            return r::numeral(1, c, g, a);
        }
        match style {
            AdjStyle::Auto | AdjStyle::Short => r::short_adjective(s, c, n, g, a),
            AdjStyle::Long => r::adjective(s, c, n, g, a),
            AdjStyle::Comparative => r::adjective(&r::comparative(s), c, n, g, a),
            AdjStyle::Superlative => r::adjective(&r::superlative(s), c, n, g, a),
        }
    }
    /// Sklonjajet oprjedjelitjelj.
    /// Pritjazzatjeljnoje jest kratko, poka gruppa nje jest otmjeczena jako izvjestnaja (§5.3).
    fn det(self, d: Det, c: Case, definite: bool) -> String {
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
            } => {
                let form = if definite {
                    r::possessive
                } else {
                    r::short_possessive
                };
                form(person, poss_number, poss_gender, c, n, g, a)
            }
            Det::ReflexivePossessive if definite => r::reflexive_possessive(c, n, g, a),
            Det::ReflexivePossessive => r::short_reflexive_possessive(c, n, g, a),
        }
    }
    /// Sklonjajet mjestoimjenije.
    fn pron(self, k: PronKind, c: Case) -> String {
        let Self { n, g, a, .. } = self;
        match k {
            PronKind::Personal(p) => r::pronoun(p, n, g, c),
            PronKind::This => r::this(c, n, g, a),
            PronKind::That => r::that(c, n, g, a),
            PronKind::Who => r::who(c),
            PronKind::What => r::what(c),
            PronKind::Relative => r::relative(c, n, g, a),
            PronKind::Reflexive => r::reflexive(c),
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
    /// Otmjeczajet klitiku.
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
    /// Glagol stoit pjerjed podljezzaszczim.
    verb_first: bool,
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
    /// Postavljajet padjezz po prjedlogu i vybirajet blagozvucznuju formu prjedlogogo.
    fn pp<L>(&self, pp: &Pp<L>, path: &str, role: Option<Role>, out: &mut Vec<Emitted>)
    where
        R: ResolveLexeme<L>,
    {
        let mut obj = vec![];
        self.np(
            &pp.object,
            pp.prep.case(),
            &format!("{path}.object"),
            role,
            &mut obj,
        );
        let base = pp.prep.word();
        // Protivopostavljenije povtorjajet prjedlog: `v mysli, a nje v privjeti`.
        for (i, (conj, _)) in pp.object.coord.iter().enumerate() {
            let at = format!("{path}.object.coord[{i}].0");
            if *conj == Conj::ANje
                && let Some(at) = obj.iter().position(|t| t.token.ast_path == at)
                && let Some(next) = obj.get(at + 1)
            {
                let surf = euphonic_preposition(base, &next.token.surface, self.register);
                let again =
                    RealizedToken::new(surf, base, Pos::Preposition, &format!("{path}.prep"), role);
                obj.insert(at + 1, again.into());
            }
        }
        let surf = obj.first().map_or(base, |t| {
            euphonic_preposition(base, &t.token.surface, self.register)
        });
        out.push(
            RealizedToken::new(surf, base, Pos::Preposition, &format!("{path}.prep"), role).into(),
        );
        out.extend(obj);
    }
    /// Strojit otnositjeljnoje pridatocznoje prjedlozzenije s soglasovanijem po rodu i czislu.
    fn rel_clause<L>(
        &self,
        rc: &RelClause<L>,
        antecedent: Agreement,
        path: &str,
        out: &mut Vec<Emitted>,
    ) where
        R: ResolveLexeme<L>,
    {
        let frame = match &rc.clause.predicate {
            Predicate::Verbal { verb, .. } => self.word(verb).valency,
            Predicate::Copular { .. } => ValencyFrame::default(),
        };
        let mut rel_case = rc.prep.map_or_else(|| frame.case_for(rc.role), Prep::case);
        if rc.prep.is_none()
            && rc.role == Role::DirectObject
            && rel_case == Case::Accusative
            && rc.clause.polarity == Polarity::Negative
        {
            rel_case = Case::Genitive;
        }
        let (pron_surf, pron_lemma) = match rc.pron {
            RelPron::Izze => (
                r::relative(rel_case, antecedent.n, antecedent.g, antecedent.a),
                "izze",
            ),
            RelPron::Kotoryj => (
                r::which(rel_case, antecedent.n, antecedent.g, antecedent.a),
                "kotoryj",
            ),
        };
        let mut lead = vec![];
        if let Some(prep) = rc.prep {
            let base = prep.word();
            let surf = euphonic_preposition(base, &pron_surf, self.register);
            lead.push(Emitted::from(RealizedToken::new(
                surf,
                base,
                Pos::Preposition,
                "prep",
                Some(rc.role),
            )));
        }
        lead.push(Emitted::from(
            RealizedToken::new(pron_surf, pron_lemma, Pos::Pronoun, "pron", Some(rc.role))
                .nominal(antecedent, rel_case),
        ));
        let subj_override =
            (rc.role == Role::Subject && rc.clause.subject.is_none()).then_some(Agreement {
                p: Person::Third,
                ..antecedent
            });
        let cfg = RealizeConfig {
            register: self.register,
            script: Script::Latin,
            capitalize: false,
        };
        let plan = Plan::build(
            &rc.clause,
            self.lex,
            &cfg,
            subj_override,
            lead,
            false,
            false,
        );
        let mut embedded = plan.realize_emitted(&rc.clause.ordered_slots());
        let prefix = format!("{path}.rel_clause.");
        for e in &mut embedded {
            e.token.ast_path.insert_str(0, &prefix);
        }
        if let Some(first) = embedded.first_mut() {
            first.comma_before = true;
        }
        if let Some(last) = embedded.last_mut() {
            last.comma_after = true;
        }
        out.extend(embedded);
    }
    /// Poluczajet padjezz svjerhu, vozvraszczajet priznaki snizu.
    fn np<L>(
        &self,
        np: &Np<L>,
        case: Case,
        path: &str,
        role: Option<Role>,
        out: &mut Vec<Emitted>,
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
            Head::Literal(s) => Head::Literal(s.clone()),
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
                    f.det(d, c, np.definite),
                    &Agreement::default().det(d, Case::Nominative, false),
                    Pos::Pronoun,
                    &format!("{path}.det"),
                    role,
                )
                .nominal(f, c)
                .into(),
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
                    .nominal(f, case)
                    .into(),
                );
            }
        }
        // Cjela gruppa sja soglasujet v oprjedjeljennosti (§10.2): odina polna forma trjebuje drugih.
        // Porjadkovoje czislitjeljnoje vybirajet odinu izvjestnuju vjeszczj, kak prjevoshodnaja stjepjenj.
        let long = np.definite
            || np.det.is_some()
            || np
                .adjs
                .iter()
                .any(|m| m.style == AdjStyle::Auto && r::is_ordinal(&self.word(&m.lemma).lemma))
            || np
                .adjs
                .iter()
                .any(|m| !matches!(m.style, AdjStyle::Auto | AdjStyle::Short));
        for (i, m) in np.adjs.iter().enumerate() {
            let w = self.word(&m.lemma);
            let style = if m.style == AdjStyle::Auto && long {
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
                .nominal(f, c)
                .into(),
            );
            self.than(m, &format!("{path}.adjs[{i}]"), out);
        }
        for (i, pm) in np.participles.iter().enumerate() {
            let w = self.word(&pm.verb);
            let vl = match w.hidden_stem.and_then(|ch| r::Sti::try_from(ch).ok()) {
                Some(stem) => r::VerbLemma::Sti(&w.lemma, stem),
                None => r::VerbLemma::Citation(&w.lemma),
            };
            let stem = match pm.kind {
                ParticipleKind::PresentActive => r::present_active_participle(vl),
                ParticipleKind::PastActive => r::past_active_participle(vl),
                ParticipleKind::PresentPassive => r::present_passive_participle(vl),
                ParticipleKind::PastPassive => r::past_passive_participle(vl),
            };
            let style = if pm.style == AdjStyle::Auto && long {
                AdjStyle::Long
            } else {
                pm.style
            };
            out.push(
                RealizedToken::new(
                    f.adj(&stem, style, c),
                    &w.lemma,
                    Pos::Verb,
                    &format!("{path}.participles[{i}]"),
                    role,
                )
                .nominal(f, c)
                .into(),
            );
        }
        let hp = format!("{path}.head");
        let t = match head {
            Head::Noun(s) => {
                let mut form = r::noun(&s, c, f.n);
                if matches!(&np.head, Head::Noun(id) if self.word(id).name) {
                    capitalize(&mut form);
                }
                RealizedToken::new(form, &s, Pos::Noun, &hp, role)
            }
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
            Head::Literal(s) => RealizedToken::new(s.as_str(), &s, Pos::Other, &hp, role),
        };
        out.push(t.nominal(f, c).into());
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
        if let Some(rc) = &np.rel_clause {
            self.rel_clause(rc, f, path, out);
        }
        for (i, (conj, other)) in np.coord.iter().enumerate() {
            let p = format!("{path}.coord[{i}]");
            let s = conj.word();
            let start = out.len();
            if !s.is_empty() {
                out.push(
                    RealizedToken::new(s, s, Pos::Conjunction, &format!("{p}.0"), role).into(),
                );
            }
            // Zapjataja bjerjet smysl sljedujuszczego sojuzogo.
            let meaning = np
                .coord
                .iter()
                .skip(i)
                .map(|(next, _)| *next)
                .find(|next| *next != Conj::Zapjataja)
                .filter(|next| *conj != Conj::Zapjataja || next.alternative())
                .unwrap_or(Conj::I);
            let other = self.np(other, case, &format!("{p}.1"), role, out);
            f = f.link(meaning, other, self.verb_first);
            if let Some(first) = out.get_mut(start) {
                first.comma_before |= matches!(conj, Conj::Zapjataja | Conj::ANje);
                first.colon_before |= *conj == Conj::Dvojetoczije;
            }
        }
        f
    }
    /// Prilagatjeljnoje v skazujemom, soglasovano s podljezzaszczim.
    fn predicate_adjective<L>(
        &self,
        m: &AdjMod<L>,
        f: Agreement,
        path: &str,
        out: &mut Vec<Emitted>,
    ) where
        R: ResolveLexeme<L>,
    {
        let a = self.word(&m.lemma);
        out.push(
            RealizedToken::new(
                f.adj(&a.lemma, m.style, Case::Nominative),
                &a.lemma,
                Pos::Adjective,
                path,
                None,
            )
            .nominal(f, Case::Nominative)
            .into(),
        );
        self.than(m, path, out);
    }
    /// Prjedmjet sravnjenijego stoit po prilagatjeljnom v otlozznom padjezzi.
    fn than<L>(&self, m: &AdjMod<L>, path: &str, out: &mut Vec<Emitted>)
    where
        R: ResolveLexeme<L>,
    {
        if let Some(np) = &m.than {
            self.np(np, Case::Ablative, &format!("{path}.than"), None, out);
        }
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
        let negative = clause.polarity == Polarity::Negative;
        let auxiliary = matches!(tense, TenseMood::Perfect | TenseMood::Pluperfect).then(|| {
            RealizedToken::new(r::bytj(p, n), "bytj", Pos::Verb, "predicate.tense", None)
                .personal(f)
        });
        let out = &mut plan.predicate;
        if negative {
            out.push(RealizedToken::new("nje", "nje", Pos::Particle, "polarity", None).into());
        }
        // `nje` stoit prjamo pjerjed licznym glagolom (§9.5): `nje jesm czital`.
        match auxiliary {
            Some(token) if negative => out.push(token.into()),
            Some(token) => plan.cluster.push(token.clitic()),
            None => {}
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
                .personal(f)
                .into(),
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
            out.push(aux.into());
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
                TenseMood::Gerund => r::present_gerund(verb),
                TenseMood::PastGerund => r::past_gerund(verb),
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
            out.push(token.into());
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
                .nominal(f, Case::Nominative)
                .into(),
            );
        }
        if clause.silent_verb {
            out.clear();
        }
        if let Predicate::Copular { complement, .. } = &clause.predicate {
            let path = "predicate.complement";
            match complement {
                CopulaComp::Adj(m) => self.predicate_adjective(m, f, path, out),
                CopulaComp::Adjs(list) => {
                    for (i, (conj, m)) in list.iter().enumerate() {
                        let path = format!("{path}[{i}]");
                        let start = out.len();
                        let s = conj.word();
                        if i > 0 && !s.is_empty() {
                            out.push(
                                RealizedToken::new(s, s, Pos::Conjunction, &path, None).into(),
                            );
                        }
                        self.predicate_adjective(m, f, &path, out);
                        if let Some(first) = out.get_mut(start).filter(|_| i > 0) {
                            first.comma_before = !matches!(conj, Conj::I | Conj::Ili);
                        }
                    }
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
    /// Sojuz s prjezznjeju czastju: bjez udarjenija on nje jest opora klitikov.
    link: Option<Emitted>,
    /// Naczaljnyje slova (podczinitjeljnyj sojuz ili otnositjeljnoje mjestoimjenije).
    lead: Vec<Emitted>,
    /// Podljezzaszczeje.
    subject: Vec<Emitted>,
    /// Skazujemoje.
    predicate: Vec<Emitted>,
    /// Dopolnjenija.
    args: Vec<Vec<Emitted>>,
    /// Klitiki bjez obpory.
    cluster: Vec<RealizedToken>,
    /// Obraszczenije.
    vocative: Vec<Emitted>,
    /// Pridatocznyje prjedlozzenija.
    subordinate: Vec<RealizedText>,
    /// Ta zze rjecz, kogda glagol stoit pjerjed podljezzaszczim, jesli to mjenjajet
    /// soglasovanije: `ljezzajet dom ili knigi`, no `dom ili knigi ljezzajut`.
    verb_first: Option<Box<Self>>,
}
impl Plan {
    /// Sklonjajet slova odin raz dlja vsjeh porjadkov.
    pub(crate) fn new<L, R: ResolveLexeme<L>>(c: &Clause<L>, lex: &R, cfg: &RealizeConfig) -> Self {
        Self::under(c, lex, cfg, false)
    }
    /// To samoje, kogda glavnyj glagol jest pod otricanijem: ono dostigajet dopolnjenije
    /// infinitivogo, `nje mozzesz czitatj knigi`.
    fn under<L, R: ResolveLexeme<L>>(
        c: &Clause<L>,
        lex: &R,
        cfg: &RealizeConfig,
        negated: bool,
    ) -> Self {
        let mut plan = Self::build(c, lex, cfg, None, vec![], false, negated);
        if c.subject
            .as_ref()
            .is_some_and(|np| np.coord.iter().any(|(conj, _)| conj.alternative()))
        {
            plan.verb_first = Some(Box::new(Self::build(
                c,
                lex,
                cfg,
                None,
                vec![],
                true,
                negated,
            )));
        }
        plan
    }
    /// Sklonjajet slova s vozmozznoj zamjenoj podljezzaszczego i naczaljnyh slovov.
    fn build<L, R: ResolveLexeme<L>>(
        c: &Clause<L>,
        lex: &R,
        cfg: &RealizeConfig,
        subj_override: Option<Agreement>,
        mut lead: Vec<Emitted>,
        verb_first: bool,
        negated: bool,
    ) -> Self {
        let negated = c.polarity == Polarity::Negative || negated;
        let render = Render {
            lex,
            register: cfg.register,
            verb_first,
        };
        if let Some(sub) = c.subordinator {
            let s = sub.word();
            lead.push(RealizedToken::new(s, s, Pos::Conjunction, "subordinator", None).into());
        }
        let mut plan = Self {
            lead,
            link: c
                .link
                .map(Conj::word)
                .filter(|s| !s.is_empty())
                .map(|s| RealizedToken::new(s, s, Pos::Conjunction, "link", None).into()),
            ..Self::default()
        };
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
            .or(subj_override)
            .unwrap_or_else(|| Agreement {
                // Povjelitjeljnoje bjez podljezzaszczego obraszcza sja k `ty`.
                p: match &c.predicate {
                    Predicate::Verbal {
                        tense: TenseMood::Imperative,
                        ..
                    }
                    | Predicate::Copular {
                        tense: TenseMood::Imperative,
                        ..
                    } => Person::Second,
                    _ => Person::Third,
                },
                ..Agreement::default()
            });
        let frame = render.predicate(c, f, &mut plan);
        for (i, (role, arg)) in c.args.iter().enumerate() {
            let path = format!("args[{i}]");
            let mut case = frame.case_for(*role);
            if *role == Role::DirectObject && case == Case::Accusative && negated {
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
                    out.push(RealizedToken::new(&s, &s, Pos::Adverb, &path, role).into());
                }
                Arg::Depictive(m) => render.predicate_adjective(m, f, &path, &mut out),
                Arg::Clause(inner) => {
                    let infinitive = inner.subordinator.is_none()
                        && matches!(
                            &inner.predicate,
                            Predicate::Verbal {
                                tense: TenseMood::Infinitive,
                                ..
                            }
                        );
                    let mut embedded = Self::under(inner.as_ref(), lex, cfg, negated && infinitive);
                    let gerund = matches!(
                        &inner.predicate,
                        Predicate::Verbal {
                            tense: TenseMood::Gerund | TenseMood::PastGerund,
                            ..
                        }
                    );
                    let subordinate = inner.subordinator.is_some() || gerund;
                    if !subordinate {
                        for clitic in embedded.cluster.drain(..) {
                            // Dva `sja` sja slivajut v odino: `boju sja uczitj`.
                            if !plan.cluster.iter().any(|t| t.surface == clitic.surface) {
                                plan.cluster.push(clitic);
                            }
                        }
                    }
                    out = embedded.realize_emitted(&inner.ordered_slots());
                    for e in &mut out {
                        e.token.ast_path.insert_str(0, &format!("{path}."));
                    }
                    if subordinate {
                        if let Some(first) = out.first_mut() {
                            first.comma_before = true;
                        }
                        if let Some(last) = out.last_mut() {
                            last.comma_after = true;
                        }
                    }
                    plan.vocative.append(&mut embedded.vocative);
                    plan.subordinate.append(&mut embedded.subordinate);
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
                    let token = RealizedToken::new(form, &lemma, Pos::Pronoun, &path, role)
                        .personal(f)
                        .nominal(f, case);
                    // Slabaja forma jest toljko v dvu padjezzu; polnaja stoit na svojem mjesti.
                    if matches!(case, Case::Accusative | Case::Dative) {
                        plan.cluster.push(token.clitic());
                    } else {
                        out.push(token.into());
                    }
                }
            }
            plan.args.push(out);
        }
        let sub_cfg = RealizeConfig {
            capitalize: false,
            ..*cfg
        };
        for sub in &c.subordinate {
            plan.subordinate.push(realize_clause(sub, lex, &sub_cfg));
        }
        plan
    }
    /// Slova odinoj czasti.
    fn group(&self, slot: &Slot) -> &[Emitted] {
        match slot {
            Slot::Subject => &self.subject,
            Slot::Predicate => &self.predicate,
            Slot::Arg(i) => self.args.get(*i).map_or(&[], Vec::as_slice),
        }
    }
    /// Sobirajet slova s klitikami na vtorom mjesti.
    fn realize_emitted(&self, order: &[Slot]) -> Vec<Emitted> {
        let place = |slot| order.iter().position(|s| *s == slot);
        if let Some(plan) = self
            .verb_first
            .as_ref()
            .filter(|_| place(Slot::Predicate) < place(Slot::Subject))
        {
            return plan.realize_emitted(order);
        }
        let mut tokens = self.lead.clone();
        for slot in order {
            tokens.extend_from_slice(self.group(slot));
        }
        if !self.cluster.is_empty() {
            let words: Vec<_> = tokens.iter().map(|t| t.token.surface.as_str()).collect();
            let clitics: Vec<_> = self.cluster.iter().map(|t| t.surface.as_str()).collect();
            // Drjevo uzze znajet svoji slova: `pij` jest glagol, a nje prilagatjeljnoje.
            let mut lexicon = slovnik_ling::Lexicon::new();
            for t in &tokens {
                lexicon
                    .entry(t.token.lemma.clone())
                    .or_default()
                    .push(t.token.pos);
            }
            let placement = slovnik_ling::place_clitics(&words, &lexicon, &clitics);
            let mut cluster = self.cluster.clone();
            cluster.sort_by_key(|t| {
                placement
                    .cluster
                    .iter()
                    .position(|s| s.eq_ignore_ascii_case(&t.surface))
            });
            let mut pos = placement.position.min(tokens.len());
            // Opora jest cjela pjervaja czastj: klitika jeje nje dvojit. Jesli v jej jest pauza,
            // klitika stoit pri glagoli: `Po pauzi, sboji ili zamjeni czitaj go`.
            let lead = self.lead.len();
            let first = order.first().map_or(&[][..], |s| self.group(s));
            let end = lead + first.len();
            if order.first() != Some(&Slot::Predicate) && (lead + 1..=end).contains(&pos) {
                pos = end;
                let verb: usize = lead
                    + order
                        .iter()
                        .take_while(|s| **s != Slot::Predicate)
                        .map(|s| self.group(s).len())
                        .sum::<usize>();
                if first.iter().skip(1).any(|t| t.comma_before)
                    && let Some(rest) = words.get(verb..).filter(|rest| !rest.is_empty())
                {
                    pos = verb + slovnik_ling::place_clitics(rest, &lexicon, &clitics).position;
                }
            }
            tokens.splice(pos..pos, cluster.into_iter().map(Emitted::from));
        }
        tokens.splice(0..0, self.link.clone());
        tokens
    }
    /// Stavit gruppu klitikov po obpori s sohranjenijem putjej slovov.
    pub(crate) fn realize(&self, order: &[Slot], cfg: &RealizeConfig) -> RealizedText {
        let tokens = self.realize_emitted(order);
        let mut text = if self.vocative.is_empty() {
            RealizedText::project_emitted(tokens, cfg)
        } else {
            let mut t = RealizedText::project_emitted(self.vocative.clone(), cfg);
            t.append(
                RealizedText::project_emitted(
                    tokens,
                    &RealizeConfig {
                        capitalize: false,
                        ..*cfg
                    },
                ),
                ", ",
                "",
            );
            t
        };
        for (i, sub) in self.subordinate.iter().enumerate() {
            text.append(sub.clone(), ", ", &format!("subordinate[{i}]."));
            text.open_clause = true;
        }
        text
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
        verb_first: false,
    }
    .np(np, case, "np", None, &mut out);
    RealizedText::project_emitted(out, cfg)
}
/// Strojit prostoje prjedlozzenije bjez konczenogo znakogo.
pub fn realize_clause<L, R: ResolveLexeme<L>>(
    clause: &Clause<L>,
    lex: &R,
    cfg: &RealizeConfig,
) -> RealizedText {
    let order = clause.ordered_slots();
    Plan::new(clause, lex, cfg).realize(&order, cfg)
}
/// Sojedinjajet czasti zapjatoj i stavit konczenyj znak.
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
            match c.link {
                // Odino podljezzaszczeje: `i` jest dostatoczno.
                Some(Conj::I | Conj::Ili) if c.subject.is_none() || c.silent_subject => " ",
                Some(Conj::Dvojetoczije) => ": ",
                _ => ", ",
            },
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
        assert_eq!(form(&n.clone().definite()), "dobraja kniga");
        assert_eq!(form(&n.clone().with_det(Det::That)), "ta dobraja kniga");
        let pjerv = Lexeme::adj("pjerv");
        assert_eq!(form(&n.with_adj(pjerv)), "dobraja pjervaja kniga");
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
    fn infinitive(s: &str, args: Vec<(Role, Arg<Lexeme>)>, reflexive: bool) -> Arg<Lexeme> {
        let mut c = Clause::new(Predicate::Verbal {
            verb: Lexeme::verb(s),
            tense: TenseMood::Infinitive,
            voice: Voice::Active,
            reflexive,
        });
        c.args = args;
        Arg::Clause(Box::new(c))
    }
    #[test]
    fn the_link_decides_the_agreement() {
        let books = || noun("kniga").with_number(Number::Plural);
        for (conj, singular, plural) in [
            (Conj::I, "dom i kniga ljezzajetje", "dom i knigi ljezzajut"),
            (
                Conj::Ili,
                "dom ili kniga ljezzajet",
                "dom ili knigi ljezzajut",
            ),
            (Conj::A, "dom a kniga ljezzajet", "dom a knigi ljezzajut"),
            (Conj::No, "dom no kniga ljezzajet", "dom no knigi ljezzajut"),
            (
                Conj::Jako,
                "dom jako kniga ljezzajet",
                "dom jako knigi ljezzajet",
            ),
        ] {
            let mut c = clause("ljezzatj", TenseMood::Present);
            c.subject = Some(noun("dom").link(conj, noun("kniga")));
            assert_eq!(text(&c), singular);
            c.subject = Some(noun("dom").link(conj, books()));
            assert_eq!(text(&c), plural);
        }
        // Blizzajszaja jest ta, kotoraja stoit rjadom s glagolom.
        let mut c = clause("ljezzatj", TenseMood::Present);
        c.subject = Some(noun("dom").link(Conj::Ili, books()));
        c.order = ClauseOrder::Explicit(vec![Slot::Predicate]);
        assert_eq!(text(&c), "ljezzajet dom ili knigi");
        c.order = ClauseOrder::Default;
        c.subject = Some(
            noun("dom")
                .link(Conj::Zapjataja, noun("gorod"))
                .link(Conj::Ili, noun("kniga")),
        );
        assert_eq!(text(&c), "dom, gorod ili kniga ljezzajet");
    }
    #[test]
    fn links_keep_the_case_and_literals_stay_untouched() {
        let mut c = clause("vidjetj'", TenseMood::Present);
        c.args.push((
            Role::DirectObject,
            Arg::Np(noun("kniga").link(Conj::Jako, noun("rjeka"))),
        ));
        assert_eq!(text(&c), "on vidit knigu jako rjeku");
        let path = Np::new(Head::Literal("git".into()));
        let r = realize_np(
            &noun("kniga").link(Conj::Prilozzenije, path),
            Case::Genitive,
            &DirectLexicon,
            &cfg(),
        );
        assert_eq!(
            (r.latin.as_str(), r.cyrillic.as_str()),
            ("knigi git", "книги git")
        );
    }
    #[test]
    fn an_infinitive_keeps_its_object_and_raises_its_clitics() {
        let mut c = clause("mogti", TenseMood::Present);
        c.args = vec![(
            Role::DirectObject,
            infinitive(
                "pisatj'",
                vec![mi(), (Role::DirectObject, Arg::Np(noun("kniga")))],
                false,
            ),
        )];
        assert_eq!(text(&c), "on mi mozzet pisatj knigu");
        c.args = vec![(Role::DirectObject, infinitive("uczitj", vec![], true))];
        assert_eq!(text(&c), "on sja mozzet uczitj");
        // Odino `sja` dlja dvoh glagolov.
        if let Predicate::Verbal { reflexive, .. } = &mut c.predicate {
            *reflexive = true;
        }
        assert_eq!(text(&c), "on sja mozzet uczitj");
    }
    #[test]
    fn the_clitic_follows_an_imperative_that_looks_like_an_adjective() {
        for (verb, expected) in [
            ("uczitj", "uczi sja moju domu"),
            ("bitj", "bij sja moju domu"),
        ] {
            let mut c = clause(verb, TenseMood::Imperative);
            c.subject = None;
            if let Predicate::Verbal { reflexive, .. } = &mut c.predicate {
                *reflexive = true;
            }
            let mut np = noun("dom");
            np.det = Some(Det::Possessive {
                person: Person::First,
                poss_number: Number::Singular,
                poss_gender: Gender::Masculine,
            });
            c.args.push((Role::IndirectObject, Arg::Np(np)));
            assert_eq!(text(&c), expected);
        }
    }
    #[test]
    fn bare_imperative_and_comma_list() {
        let mut c = clause("czitatj", TenseMood::Imperative);
        c.subject = None;
        let mut np = noun("dom");
        np.coord = vec![(Conj::Zapjataja, noun("kniga")), (Conj::I, noun("zakon"))];
        c.args.push((Role::DirectObject, Arg::Np(np)));
        assert_eq!(text(&c), "czitaj dom, knigu i zakon");
        c.subject = Some(noun("dom"));
        assert!(text(&c).starts_with("dom czitajet"));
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
    fn clitics_follow_the_whole_first_phrase_or_the_verb() {
        let say = |src: &str| {
            let tree = crate::sexpr::parse(src).unwrap();
            let s = crate::sexpr::sentence(&tree[0]).unwrap();
            realize_sentence(&s, &DirectLexicon, &cfg()).latin
        };
        assert_eq!(
            say("(otmjenjatj (izmjenjenije kazzd (po< provjerka)) ona)"),
            "kazzdoje izmjenjenije po provjerci ju otmjenjajet."
        );
        assert_eq!(
            say("(! (czitatj (^ (po< (ili pauza sboj zamjena))) on))"),
            "po pauzi, sboji ili zamjeni czitaj go."
        );
        assert_eq!(
            say("(! (czitatj (^ (po< pauza)) on))"),
            "po pauzi go czitaj."
        );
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
