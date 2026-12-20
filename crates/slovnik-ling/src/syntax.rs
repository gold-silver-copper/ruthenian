//! Local constraints (§§5, 6, 9–10). Keep syncretic readings alive until the
//! entire phrase, including its preposition, has been unified.
use crate::analyze::{MorphAnalysis, Pos, analyze_form};
use ruthenian_core::{
    self as r, Animacy,
    Case::{self, *},
    Gender,
    Number::*,
    Person::Third,
};
use serde::{Deserialize, Serialize};

pub fn governed_cases(preposition: &str) -> &'static [Case] {
    match preposition {
        "iz" | "ot" | "do" => &[Ablative],
        "s" => &[Ablative, Instrumental],
        "u" | "bjez" | "dlja" | "okolo" | "protiv" | "vmjesto" | "kromje" | "radi" => &[Genitive],
        "k" | "blagodarja" => &[Dative],
        "po" => &[Dative, Locative],
        "v" | "na" => &[Accusative, Locative],
        "za" | "pod" => &[Accusative, Instrumental],
        "czrjez" | "czerjez" | "pro" | "skvozj" => &[Accusative],
        "nad" | "mjezzdu" | "prjed" | "pjerjed" => &[Instrumental],
        "o" | "pri" => &[Locative],
        _ => &[],
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SyntaxIssue {
    /// Zero-based index in the token stream.
    pub index: usize,
    pub code: String,
    pub message: String,
}

fn issue(index: usize, code: &str, message: &str) -> SyntaxIssue {
    SyntaxIssue {
        index,
        code: code.into(),
        message: message.into(),
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SyntaxReport {
    pub tokens: Vec<String>,
    pub issues: Vec<SyntaxIssue>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CliticPlacement {
    pub tokens: Vec<String>,
    pub position: usize,
    pub cluster: Vec<String>,
    pub issues: Vec<SyntaxIssue>,
}

fn rank(word: &str) -> Option<u8> {
    Some(match word {
        "li" => 0,
        "by" | "zze" | "vot" => 1,
        "mi" | "ti" | "si" | "mu" | "ji" | "ni" | "vi" | "jim" | "jej" | "nam" | "vam" | "im" => 2,
        "mja" | "tja" | "go" | "ju" | "ny" | "vy" | "jih" | "je" | "ih" => 3,
        "sja" => 4,
        _ => return None,
    })
}

fn dual(w: &str) -> bool {
    matches!(
        w,
        "dva" | "dvje" | "dvu" | "dvoma" | "dvuma" | "oba" | "obje" | "obu" | "oboma"
    )
}
fn demonstrative(w: &str) -> bool {
    matches!(
        w,
        "tot"
            | "to"
            | "ta"
            | "tje"
            | "tu"
            | "togo"
            | "toga"
            | "toj"
            | "toju"
            | "tjeh"
            | "tomu"
            | "tjema"
            | "tjem"
            | "tjemi"
            | "tom"
            | "sjeg"
            | "sjej"
            | "sje"
            | "sju"
            | "sjego"
            | "sjega"
            | "sjemu"
            | "sjim"
            | "sjem"
            | "sji"
            | "sjih"
            | "sjimi"
            | "sjeju"
            | "sjima"
    )
}

// An open vocabulary licenses e.g. a hypothetical neuter nominative `domogo`.
// Prefer the documented lexemes over invented homographs, never one case
// over another within a lexeme.
fn known_noun(m: &MorphAnalysis) -> bool {
    m.pos == Pos::Noun
        && matches!(
            m.lemma.to_ascii_lowercase().as_str(),
            "dom"
                | "drug"
                | "kniga"
                | "zzena"
                | "stol"
                | "okno"
                | "polje"
                | "konj"
                | "gorod"
                | "brat"
                | "czelovjek"
                | "ivan"
                | "syn"
                | "zjemlja"
                | "noczj'"
                | "sad"
                | "les"
                | "voda"
                | "slovo"
        )
}
fn known_adj(m: &MorphAnalysis) -> bool {
    m.pos == Pos::Adjective
        && matches!(
            m.lemma.as_str(),
            "dobr" | "nov" | "star" | "krasn" | "velik" | "vjelik" | "mal" | "bjel" | "czjern"
        )
}
struct Word<'a> {
    text: &'a str,
    forms: Vec<MorphAnalysis>,
}
impl<'a> Word<'a> {
    fn new(text: &'a str) -> Self {
        let mut forms = analyze_form(text, None);
        if forms.iter().any(known_noun) {
            forms.retain(known_noun)
        } else if forms.iter().any(known_adj) {
            forms.retain(known_adj)
        }
        Self { text, forms }
    }
    fn modifier(&self) -> bool {
        dual(self.text)
            || demonstrative(self.text)
            || matches!(
                self.text,
                "moja" | "moj" | "moje" | "tvoja" | "tvoj" | "nasz" | "vasz"
            )
            || self.forms.iter().any(|m| {
                known_adj(m)
                    || m.pos == Pos::Adjective
                        && m.form == "long"
                        && ["yj", "ij", "aja", "oje", "yje", "uju"]
                            .into_iter()
                            .any(|s| self.text.ends_with(s))
            })
    }
}

fn host(words: &[Word<'_>]) -> usize {
    let mut i = usize::from(
        words
            .first()
            .is_some_and(|w| !governed_cases(w.text).is_empty() || w.text == "nje"),
    );
    while words.get(i).is_some_and(Word::modifier)
        && words.get(i + 1).is_some_and(|w| {
            rank(w.text).is_none() && (w.modifier() || w.forms.iter().any(|m| m.pos == Pos::Noun))
        })
    {
        i += 1;
    }
    (i + 1).min(words.len())
}

/// Input is a clause without the cluster. Invalid input is reported, not dropped.
pub fn place_clitics(clause_tokens: &[&str], clitics: &[&str]) -> CliticPlacement {
    let lower: Vec<_> = clause_tokens
        .iter()
        .map(|s| s.to_ascii_lowercase())
        .collect();
    let words: Vec<_> = lower.iter().map(|s| Word::new(s)).collect();
    let position = host(&words);
    let mut issues = vec![];
    if !clitics.is_empty()
        && words.first().is_none_or(|w| {
            words.len() == 1 && (!governed_cases(w.text).is_empty() || w.text == "nje")
        })
    {
        issues.push(issue(0, "host", "A clitic needs a stressed host"));
    }
    let mut cluster: Vec<String> = clitics.iter().map(|c| c.to_ascii_lowercase()).collect();
    cluster.sort_by_key(|c| rank(c).unwrap_or(u8::MAX));
    for (i, c) in cluster.iter().enumerate() {
        if rank(c).is_none() {
            issues.push(issue(position + i, "clitic", "Unknown clitic"));
        }
    }
    let mut tokens: Vec<String> = clause_tokens.iter().map(|s| s.to_string()).collect();
    tokens.splice(position..position, cluster.iter().cloned());
    CliticPlacement {
        tokens,
        position,
        cluster,
        issues,
    }
}

fn agrees(w: &Word<'_>, head: &MorphAnalysis, long: bool) -> bool {
    let (Some(c), Some(n), Some(g)) = (head.case, head.number, head.gender) else {
        return false;
    };
    let a = head.animacy.unwrap_or(Animacy::Inanimate);
    if dual(w.text) {
        return n == Dual
            && match w.text {
                "dvu" | "obu" => matches!(c, Genitive | Locative),
                "dvoma" | "dvuma" | "oboma" => matches!(c, Dative | Instrumental | Ablative),
                _ => {
                    matches!(c, Nominative | Accusative | Vocative)
                        && (g == Gender::Feminine) == matches!(w.text, "dvje" | "obje")
                }
            };
    }
    if demonstrative(w.text) {
        return long
            && (r::that(c, n, g, a) == w.text
                || r::this(c, n, g, a) == w.text
                || w.text == "sjeg" && c == Nominative && g == Gender::Masculine && n == Singular);
    }
    if matches!(
        w.text,
        "moja" | "moj" | "moje" | "tvoja" | "tvoj" | "nasz" | "vasz"
    ) {
        return true;
    }
    w.forms.iter().any(|m| {
        m.pos == Pos::Adjective
            && m.case == Some(c)
            && m.number == Some(n)
            && m.gender == Some(g)
            && m.animacy.is_none_or(|v| v == a)
            && m.form == if long { "long" } else { "short" }
    })
}

fn check_clause(words: &[Word<'_>], base: usize, issues: &mut Vec<SyntaxIssue>) {
    let mut previous = None;
    let mut start = 0;
    let mut cases: &[Case] = &[];
    let mut mods = vec![];
    for (i, w) in words.iter().enumerate() {
        let index = base + i;
        let prep = governed_cases(w.text);
        if !prep.is_empty() {
            cases = prep;
            mods.clear();
            start = i + 1;
            continue;
        }
        // Full pronouns can coincide with weak ones (§5.1a).
        let strong = matches!(w.text, "vy" | "ju" | "jih" | "jim" | "jej" | "nam" | "vam")
            && (i == 0 || !cases.is_empty());
        if let Some(r) = rank(w.text).filter(|_| !strong) {
            match previous {
                None if i == 0 || i != host(words) || !cases.is_empty() => issues.push(issue(
                    index,
                    "position",
                    "Place the clitic cluster after the first stressed constituent",
                )),
                Some((j, _)) if i != j + 1 => {
                    issues.push(issue(index, "position", "Keep clitics together"))
                }
                Some((_, p)) if p > r => {
                    issues.push(issue(index, "order", "Use li, by, dative, accusative, sja"))
                }
                _ => {}
            }
            previous = Some((i, r));
            continue;
        }
        if w.modifier() && words.get(i + 1).is_some() {
            mods.push(w);
            continue;
        }
        if !cases.is_empty() || !mods.is_empty() {
            let heads: Vec<_> = w
                .forms
                .iter()
                .filter(|m| matches!(m.pos, Pos::Noun | Pos::Pronoun))
                .filter(|m| cases.is_empty() || m.case.is_some_and(|c| cases.contains(&c)))
                .collect();
            let two = mods.iter().any(|m| dual(m.text));
            if heads.is_empty() && !cases.is_empty() {
                issues.push(issue(
                    index,
                    "government",
                    &format!("Expected {cases:?} after the preposition"),
                ));
            } else if two && !heads.iter().any(|h| h.number == Some(Dual)) {
                issues.push(issue(
                    index,
                    "dual",
                    "Two requires a dual noun and modifiers",
                ));
            } else if !heads.iter().any(|h| {
                [false, true]
                    .into_iter()
                    .any(|long| mods.iter().all(|m| agrees(m, h, long)))
            }) {
                let definite = mods.iter().any(|m| demonstrative(m.text));
                issues.push(issue(index,if definite{"definiteness"}else{"agreement"},"Agree in gender, number, case and definiteness; demonstratives require long adjectives"));
            }
        }
        cases = &[];
        mods.clear();
        start = i + 1;
    }
    if !cases.is_empty() {
        issues.push(issue(
            base + start.saturating_sub(1),
            "government",
            "Missing prepositional object",
        ));
    }
}

pub fn check_sentence(sentence: &str) -> SyntaxReport {
    let mut report = SyntaxReport {
        tokens: vec![],
        issues: vec![],
    };
    for clause in sentence.split(['.', ',', '!', '?', ':', ';']) {
        let lower = clause.to_ascii_lowercase();
        let words: Vec<_> = lower.split_whitespace().map(Word::new).collect();
        check_clause(&words, report.tokens.len(), &mut report.issues);
        report
            .tokens
            .extend(clause.split_whitespace().map(String::from));
    }
    report
}

/// Select a focus NP and predicate. Unspecified dimensions vary independently.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct SentenceSpec {
    /// nom, voc, acc, gen, abl, dat, ins, loc
    pub case: Option<String>,
    /// sg, du, pl
    pub number: Option<String>,
    /// present, past, pluperfect, future, conditional
    pub tense: Option<String>,
    pub definite: Option<bool>,
    pub question: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GlossedSentence {
    pub tokens: Vec<String>,
    pub morphemes: Vec<String>,
    pub glosses: Vec<String>,
    pub english: String,
    pub syntax_tree: String,
}

#[derive(Default)]
struct Line(Vec<(String, String)>);
impl Line {
    fn add(&mut self, form: &str, stem: &str, meaning: &str, features: &str) {
        let suffix = form.strip_prefix(stem).filter(|s| !s.is_empty());
        self.0.push(match suffix {
            Some(end) => (format!("{stem}-{end}"), format!("{meaning}-{features}")),
            None if features.is_empty() => (form.into(), meaning.into()),
            None => (form.into(), format!("{meaning}.{features}")),
        });
    }
    fn word(&mut self, form: &str, meaning: &str) {
        self.add(form, form, meaning, "");
    }
    fn tree(&self, label: &str) -> String {
        let words = self
            .0
            .iter()
            .map(|(m, _)| m.replace('-', ""))
            .collect::<Vec<_>>()
            .join(" ");
        format!("({label} {words})")
    }
}

pub fn generate_sentence(seed: u64, spec: SentenceSpec) -> GlossedSentence {
    let cases = [
        ("nom", Nominative),
        ("voc", Vocative),
        ("acc", Accusative),
        ("gen", Genitive),
        ("abl", Ablative),
        ("dat", Dative),
        ("ins", Instrumental),
        ("loc", Locative),
    ];
    let numbers = [("sg", Singular), ("du", Dual), ("pl", Plural)];
    let tenses = ["present", "past", "pluperfect", "future", "conditional"];
    let (case, c) = cases
        .into_iter()
        .find(|(k, _)| Some(*k) == spec.case.as_deref())
        .or_else(|| cases.get((seed % 8) as usize).copied())
        .unwrap_or(("nom", Nominative));
    let (num, n) = numbers
        .into_iter()
        .find(|(k, _)| Some(*k) == spec.number.as_deref())
        .or_else(|| numbers.get(((seed / 8) % 3) as usize).copied())
        .unwrap_or(("sg", Singular));
    let tense = spec.tense.as_deref().unwrap_or_else(|| {
        tenses
            .get(((seed / 24) % 5) as usize)
            .copied()
            .unwrap_or("present")
    });
    let definite = spec.definite.unwrap_or((seed / 120) % 2 == 1);
    let question = spec.question.unwrap_or((seed / 240) % 2 == 1);
    let (lemma, stem, en, g, a) = match c {
        Ablative => ("dom", "dom", "house", Gender::Masculine, Animacy::Inanimate),
        Accusative | Genitive => (
            "kniga",
            "knig",
            "book",
            Gender::Feminine,
            Animacy::Inanimate,
        ),
        _ => (
            "Drug",
            "drug",
            "friend",
            Gender::Masculine,
            Animacy::Animate,
        ),
    };
    let mut np = Line::default();
    let features = format!(
        "{}.{}.{}",
        if g == Gender::Masculine { "M" } else { "F" },
        num.to_ascii_uppercase(),
        case.to_ascii_uppercase()
    );
    if n == Dual {
        np.add(&r::numeral(2, c, g, a), "dv", "two", &features);
    }
    let adj = if definite {
        r::adjective
    } else {
        r::short_adjective
    };
    np.add(
        &adj("dobr", c, n, g, a),
        "dobr",
        "good",
        &format!("{}.{features}", if definite { "DEF" } else { "INDF" }),
    );
    np.add(
        &r::noun(lemma, c, n),
        if c == Vocative && n == Singular {
            "druzz"
        } else if c == Locative && n == Singular {
            "druz"
        } else if c == Accusative && n == Dual {
            "kniz"
        } else {
            stem
        },
        en,
        &features,
    );
    let article = if c == Vocative {
        ""
    } else if definite {
        "the "
    } else if n == Singular {
        "a "
    } else {
        ""
    };
    let phrase = format!(
        "{article}{}good {en}{}",
        if n == Dual { "two " } else { "" },
        if n == Singular { "" } else { "s" }
    );
    let mut subject = Line::default();
    let (subject_en, sn) = if c == Nominative {
        std::mem::swap(&mut subject, &mut np);
        (phrase.as_str(), n)
    } else {
        subject.word("on", "3SG.M.NOM");
        ("he", Singular)
    };
    let mut cluster = Line::default();
    if question {
        cluster.word("li", "Q");
    }
    if tense == "conditional" {
        cluster.word("by", "COND");
    }
    if c != Dative {
        cluster.word("mi", "1SG.DAT");
    } else {
        cluster.word("go", "3SG.M.ACC");
    }
    let mut vp = Line::default();
    let agr = match sn {
        Singular => "3SG",
        Dual => "3DU",
        Plural => "3PL",
    };
    let sg = sn == Singular;
    let mut aux = "";
    let mut main = "read";
    match tense {
        "past" | "pluperfect" | "conditional" => {
            aux = if tense == "conditional" {
                "would"
            } else if tense == "pluperfect" {
                "had"
            } else if sg {
                "has"
            } else {
                "have"
            };
            if tense != "conditional" {
                vp.add(&r::bytj(Third, sn), "jes", "be", &format!("PRS.{agr}"));
            }
            let ptcp = match sn {
                Singular => "LPTCP.M.SG",
                Dual => "LPTCP.DU",
                Plural => "LPTCP.PL",
            };
            if tense == "pluperfect" {
                vp.add(
                    &r::l_participle("bytj", Gender::Masculine, sn),
                    "by",
                    "be",
                    ptcp,
                );
            }
            vp.add(
                &r::l_participle("czitatj", Gender::Masculine, sn),
                "czita",
                "read",
                ptcp,
            );
        }
        "future" => {
            aux = "will";
            vp.add(
                &r::future_auxiliary(Third, sn),
                "bud",
                "be",
                &format!("FUT.{agr}"),
            );
            vp.add("czitatj", "czita", "read", "INF");
        }
        _ => {
            if question {
                aux = if sg { "does" } else { "do" };
            } else if sg {
                main = "reads";
            }
            vp.add(
                &r::verb("czitatj", Third, sn),
                "czita",
                "read",
                &format!("PRS.{agr}"),
            );
        }
    }
    let mut english = if question {
        format!("{aux} {subject_en} {main}")
    } else if aux.is_empty() {
        format!("{subject_en} {main}")
    } else {
        format!("{subject_en} {aux} {main}")
    };
    if c == Accusative {
        english.push_str(&format!(" {phrase}"));
    }
    english.push_str(if c == Dative { " it" } else { " to me" });
    let mut tree = format!(
        "(S {} {} {}",
        subject.tree("NP-SBJ"),
        cluster.tree("CL"),
        vp.tree("VP")
    );
    let mut line = subject;
    line.0.extend(cluster.0);
    line.0.extend(vp.0);
    let prep = match c {
        Genitive => Some(("bjez", "without")),
        Ablative => Some(("iz", "from")),
        Instrumental => Some(("s", "with")),
        Locative => Some(("o", "about")),
        _ => None,
    };
    if let Some((p, sense)) = prep {
        line.word(p, sense);
        tree.push_str(&format!(" (PP (P {p}) {})", np.tree("NP")));
        english.push_str(&format!(" {sense} {phrase}"));
    } else if c != Nominative {
        tree.push_str(&format!(" {}", np.tree(&format!("NP-{case}"))));
        if c == Vocative {
            english.push_str(&format!(", {phrase}"));
        } else if c == Dative {
            english.push_str(&format!(" to {phrase}"));
        }
    }
    line.0.extend(np.0);
    tree.push(')');
    english.push(if question { '?' } else { '.' });
    if let Some(first) = english.get_mut(..1) {
        first.make_ascii_uppercase();
    }
    let (morphemes, glosses): (Vec<_>, Vec<_>) = line.0.into_iter().unzip();
    let tokens = morphemes.iter().map(|m| m.replace('-', "")).collect();
    GlossedSentence {
        tokens,
        morphemes,
        glosses,
        english,
        syntax_tree: tree,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn constraints() {
        for s in [
            "iz doma",
            "v domi",
            "s domom",
            "u domogo",
            "dva doma",
            "ta dobraja kniga",
            "Ivan mi ju dal",
        ] {
            assert!(check_sentence(s).issues.is_empty(), "{s}");
        }
        for s in [
            "iz domogo",
            "ot domogo",
            "dva domy",
            "oba dom",
            "ta dobra kniga",
            "Ivan ju mi dal",
            "mi Ivan dal",
        ] {
            assert!(!check_sentence(s).issues.is_empty(), "{s}");
        }
    }
    #[test]
    fn cluster() {
        let p = place_clitics(
            &["Ta", "moja", "dobraja", "kniga", "jest"],
            &["sja", "ju", "by", "mi", "li"],
        );
        assert_eq!(p.position, 4);
        assert_eq!(p.cluster, ["li", "by", "mi", "ju", "sja"]);
    }
    #[test]
    fn generated_agreement() {
        for seed in 0..480 {
            let s = generate_sentence(seed, SentenceSpec::default())
                .tokens
                .join(" ");
            let report = check_sentence(&s);
            assert!(report.issues.is_empty(), "{s} {:?}", report.issues);
        }
    }
    #[test]
    fn aligned() {
        for seed in 0..480 {
            let s = generate_sentence(seed, SentenceSpec::default());
            assert_eq!(s.tokens.len(), s.glosses.len());
            assert_eq!(s.tokens.len(), s.morphemes.len());
            for (m, g) in s.morphemes.iter().zip(s.glosses) {
                assert_eq!(m.split('-').count(), g.split('-').count());
            }
        }
    }
}
