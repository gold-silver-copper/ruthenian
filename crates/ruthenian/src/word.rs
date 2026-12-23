//! Slovo jest drjevo: korjenj, affiks na slovi ili dva slova vmjestje. Pisjmo, grammatika i smysl
//! jesut tri cztjenija odinogo drjevogo.
use crate::affix::{AFFIXES, Affix, HAVING, Life, WITHOUT};
use crate::root::{Pos, Root, roots};
use ruthenian_core::Gender;
use ruthenian_core::spelling::{Palatal, join, mutate_present_stem, palatalize};
use std::collections::{BTreeSet, HashMap};
use std::sync::LazyLock;

/// Drjevo slovogo.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Word {
    /// Prostoje slovo korjenjego.
    Root(&'static Root),
    /// Affiks na slovi.
    Affixed(&'static Affix, Box<Word>),
    /// Slovoslozzenije: osnova pjervogo slovogo, `-o-` i vtoroje slovo.
    Joined(Box<Word>, Box<Word>),
}

/// Grammatika slovogo.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Class {
    /// Czastj rjeczi.
    pub pos: Pos,
    /// Rod suszczestvitjeljnogo.
    pub gender: Gender,
    /// Oduszevljeno li jest?
    pub animate: bool,
}

const VOWELS: [char; 6] = ['a', 'e', 'i', 'o', 'u', 'y'];

fn vowels(word: &str) -> usize {
    word.chars().filter(|c| VOWELS.contains(c)).count()
}

fn capital(word: &str) -> bool {
    word.starts_with(char::is_uppercase)
}

fn with_case(word: String, big: bool) -> String {
    let mut chars = word.chars();
    match chars.next() {
        Some(first) if big => first.to_uppercase().chain(chars).collect(),
        Some(first) => first.to_lowercase().chain(chars).collect(),
        None => word,
    }
}

/// Osnova suszczestvitjeljnogo ili prilagatjeljnogo i jeje mjagkostj.
fn nominal_stem(lemma: &str) -> (String, bool) {
    let low = lemma.trim_end_matches('\'').to_lowercase();
    for (end, soft) in [
        ("ije", false),
        ("ija", false),
        ("ja", true),
        ("je", true),
        ("a", false),
        ("o", false),
        ("e", false),
        ("j", true),
    ] {
        if let Some(stem) = low.strip_suffix(end).filter(|stem| !stem.is_empty()) {
            // `zmija`, `kraj`: po glasnom `j` jest soglasnyj osnovy.
            return match stem.ends_with(VOWELS) && soft {
                true => (format!("{stem}j"), false),
                false => (stem.to_owned(), soft),
            };
        }
    }
    (low, false)
}

/// Osnova glagologo bjez tjematiczeskogo glasnogo.
fn verb_root(stem: &str) -> &str {
    ["ova", "nu", "je", "i", "a"]
        .iter()
        .find_map(|theme| stem.strip_suffix(theme).filter(|root| vowels(root) > 0))
        .unwrap_or(stem)
}

/// Stupjenj korjenjego, u kotorogo glasnyj jest vidjen toljko v nastojaszczem vrjemjeni:
/// `bratj'`, `bjeru` imjejet `bor-` v imjeni i `bir-` v dlitjeljnom glagoli; `slatj'` imjejet `syl-`.
struct Grades {
    /// `sbor`, `otpor`, `tok`.
    noun: String,
    /// `sbiratj`, `posylatj`, `umiratj`.
    often: String,
}

fn grades(word: &str) -> Option<Grades> {
    use ruthenian_core::{Number::Singular, Person::First, verb};
    let past = ruthenian_core::infinitive_stem(word);
    let present = verb(word, First, Singular);
    let present = present.strip_suffix('u')?;
    if past.ends_with("ja") && word.ends_with('\'') && past.len() <= present.len() + 1 {
        // Staryj nosovoj: `najatj'`, `najem`, `najimatj`; `naczatj'`, `naczinatj`.
        let (head, last) = present.split_at_checked(present.len() - 1)?;
        let bare = head.strip_suffix('i').unwrap_or(head);
        return Some(Grades {
            noun: format!("{bare}je{last}"),
            often: format!("{bare}i{last}"),
        });
    }
    let bare = ruthenian_core::verb::has_bare_root(word) && word.ends_with('\'');
    // `slatj'`, `zvatj'`: pjerjed `l` i `v` jest byl tvjerdyj jer: `posylatj`, `nazyvatj`, `posol`.
    if let Some(root) = past.strip_suffix('a').filter(|_| bare)
        && let Some((at, 'l' | 'v')) = root.char_indices().last()
    {
        let (head, last) = root.split_at(at);
        return Some(Grades {
            noun: format!("{head}o{last}"),
            often: format!("{head}y{last}"),
        });
    }
    let steady = !past.ends_with(VOWELS) || past.ends_with("erje");
    let at = present.rfind("je").filter(|_| bare || steady);
    match at {
        Some(at) if present.len() == at + 3 => {
            let (head, last) = (present.get(..at)?, present.get(at + 2..)?);
            let zero = bare || past.ends_with("erje");
            Some(Grades {
                noun: format!("{head}o{last}"),
                often: format!("{head}{}{last}", if zero { "i" } else { "je" }),
            })
        }
        _ if bare => {
            let (at, _) = present.char_indices().last()?;
            let (head, last) = present.split_at(at);
            Some(Grades {
                noun: format!("{head}o{last}"),
                often: format!("{head}y{last}"),
            })
        }
        _ => None,
    }
}

/// Vidjen li jest glasnyj korjenjego v infinitivi?
fn steady_root(word: &str) -> bool {
    !ruthenian_core::verb::has_bare_root(word)
}

/// Stavit pristavku.
fn with_prefix(prefix: &str, base: &str) -> String {
    let low = base.to_lowercase();
    // Staryj nosovoj korjenj `*ęti` imjejet `n` po pristavci: `prinjatj'`, no `vzjatj'`, `ob'jatj'`.
    if low.starts_with("jatj") && prefix != "ob" {
        let n = if prefix.ends_with('z') { "" } else { "n" };
        return format!("{prefix}{n}{low}");
    }
    let closed = !prefix.ends_with(VOWELS);
    let cluster = |first: &[char]| {
        low.strip_prefix(first)
            .is_some_and(|rest| !rest.starts_with(VOWELS) && !rest.starts_with(['j', 'z']))
    };
    let seam = match closed {
        true if low.starts_with('j') => "'",
        true if low.starts_with("idti") || prefix == "s" && cluster(&['s', 'z']) => "o",
        _ => "",
    };
    format!("{prefix}{seam}{low}")
}

/// Osnova i rod slovogo v citatnoj formi: ih pokazyvajet samo pisjmo.
pub(crate) fn cited(form: &str, pos: Pos) -> (String, Gender) {
    let gender = match form {
        form if form.ends_with("j'") => Gender::Feminine,
        form if form.ends_with('\'') => Gender::Masculine,
        form if form.ends_with('a') => Gender::Feminine,
        form if form.ends_with(['o', 'e']) => Gender::Neuter,
        _ => Gender::Masculine,
    };
    // Zaimstvovano prilagatjeljnoje jest v spisku dolgo: osnova jest bjez okonczanijego.
    let short = plain(form, pos);
    match pos {
        Pos::Adjective if vowels(&short) > 0 => (short, gender),
        _ => (form.to_owned(), gender),
    }
}

impl Word {
    /// Slovo s jeszcze odinom affiksom, jesli affiks prinimajet jego czastj rjeczi.
    pub fn with(self, affix: &'static Affix) -> Word {
        Word::Affixed(affix, Box::new(self))
    }

    /// Mozzet li slovo prinjatj affiks?
    ///
    /// Imja bjez suffiksogo jest strojeno toljko iz prostogo glagologo i jest zakryto soglasnym:
    /// `sbor`, no `da-` nje dajet `d`. Suffiks na `k` trjebujet soglasnogo pjerjed soboj.
    pub fn takes(&self, affix: &'static Affix) -> bool {
        if affix.from != self.class().pos || reflexive(self) {
            return false;
        }
        if affix.prefix {
            return true;
        }
        if affix.from != Pos::Verb {
            // Imja djejstvijego nje strojit novogo glagologo: glagol juzze jest.
            let action = matches!(self, Word::Affixed(last, _) if last.from == Pos::Verb);
            return !(affix.to == Pos::Verb
                && (action && affix.shape != "i" || affix.shape == "a" && !self.is_root()));
        }
        let closed = !self.stem().0.ends_with(VOWELS);
        match affix.shape {
            "" => self.is_primary() && !self.clone().with(affix).spell().ends_with(VOWELS),
            "a" | "ja" | "ok" | "j" | "tj" | "snj" | "nja" if affix.to == Pos::Noun => {
                self.is_primary()
            }
            "k" | "ka" => closed,
            "va" => !closed,
            "yva" => closed,
            _ => true,
        }
    }

    /// Korjenj slovogo; v slozznom slovi korjenj poslednjej czasti.
    pub fn root(&self) -> &'static Root {
        match self {
            Word::Root(root) => root,
            Word::Affixed(_, base) => base.root(),
            Word::Joined(_, head) => head.root(),
        }
    }

    /// Affiksy ot korjenja.
    pub fn affixes(&self) -> Vec<&'static Affix> {
        match self {
            Word::Root(_) => Vec::new(),
            Word::Affixed(affix, base) => {
                let mut all = base.affixes();
                all.push(affix);
                all
            }
            Word::Joined(_, head) => head.affixes(),
        }
    }

    /// Grammatika slovogo.
    pub fn class(&self) -> Class {
        match self {
            Word::Root(root) => {
                let animate = capital(root.form);
                let gender = cited(root.form, root.pos).1;
                Class {
                    pos: root.pos,
                    gender,
                    animate,
                }
            }
            Word::Affixed(affix, base) if affix.prefix && affix.from == affix.to => base.class(),
            Word::Affixed(affix, base) => Class {
                pos: affix.to,
                gender: affix.noun.0,
                animate: match affix.noun.1 {
                    Life::Yes => true,
                    Life::No => false,
                    Life::Same => base.class().animate,
                },
            },
            Word::Joined(_, head) => head.class(),
        }
    }

    /// Slovo v citatnoj formi. Prilagatjeljnoje jest dolgo, jesli jest strojeno.
    pub fn lemma(&self) -> String {
        match self.class().pos {
            Pos::Adjective => match self {
                Word::Root(root) => root.form.to_owned(),
                _ => join(&self.spell(), "yj"),
            },
            _ => self.spell(),
        }
    }

    /// Pisjmo slovogo: prilagatjeljnoje jest tut golaja osnova.
    pub fn spell(&self) -> String {
        match self {
            Word::Root(root) => cited(root.form, root.pos).0,
            Word::Joined(left, right) => {
                let (stem, soft) = left.stem();
                let link = if soft { "je" } else { "o" };
                let word = format!("{}{}", join(&stem, link), right.spell().to_lowercase());
                with_case(word, self.class().animate)
            }
            Word::Affixed(affix, base) if affix.prefix && affix.to == affix.from => {
                let word = base.spell();
                with_case(with_prefix(affix.shape, &word), capital(&word))
            }
            Word::Affixed(affix, base) if affix.prefix => {
                let stem = seam(base, "n", affix.soft);
                format!("{}{}", affix.shape, join(&stem, "n"))
            }
            Word::Affixed(affix, base) => self.suffixed(affix, base),
        }
    }

    fn is_root(&self) -> bool {
        matches!(self, Word::Root(_))
    }

    /// Prostoj glagol ili jego pristavka: jego korjenj jeszcze mjenjajet stupjenj.
    fn is_primary(&self) -> bool {
        match self {
            Word::Root(root) => root.pos == Pos::Verb,
            Word::Affixed(affix, base) => affix.prefix && base.is_primary(),
            Word::Joined(..) => false,
        }
    }

    fn stem(&self) -> (String, bool) {
        if let Word::Affixed(affix, base) = self
            && affix.shape == "sja"
        {
            return base.stem();
        }
        let word = self.spell();
        // Drjevo znajet, gdje jest pristavka: `nabitj` jest `na-` i `bi-`, a nje `nab-`.
        if let Word::Affixed(affix, base) = self
            && affix.prefix
            && self.class().pos == Pos::Verb
        {
            return (with_prefix(affix.shape, &base.stem().0), false);
        }
        match self.class().pos {
            Pos::Verb => {
                let stem = ruthenian_core::infinitive_stem(&word);
                (verb_root(&stem).to_owned(), false)
            }
            Pos::Adjective => (word.to_lowercase(), false),
            _ => nominal_stem(&word),
        }
    }

    fn suffixed(&self, affix: &Affix, base: &Word) -> String {
        let word = base.spell();
        if affix.shape == "sja" {
            return format!("{}sja", word.trim_end_matches('\''));
        }
        let formed = match affix.from {
            Pos::Verb => verbal(&word, &base.stem().0, affix),
            _ => {
                let (_, soft) = base.stem();
                if affix.shape == "ja" {
                    let (stem, _) = base.stem();
                    return self.cite(join(&mutate_present_stem(&stem), "a"));
                }
                let stem = seam(base, affix.shape, affix.soft);
                let shape = match affix.shape.strip_prefix('o') {
                    Some(rest) if soft && !rest.starts_with('k') => format!("je{rest}"),
                    _ => affix.shape.to_owned(),
                };
                match shape.as_str() {
                    // `Bogynja`: `y` ostajet i po zadnjejazycznom.
                    "ynja" => format!("{stem}ynja"),
                    _ => join(&stem, &shape),
                }
            }
        };
        self.cite(formed)
    }

    /// Znaky citatnoj formy na gotovoj osnovi.
    fn cite(&self, formed: String) -> String {
        match self.class().pos {
            Pos::Verb => format!("{formed}tj"),
            Pos::Noun => {
                let class = self.class();
                let mark = class.gender == Gender::Feminine && formed.ends_with('j');
                with_case(
                    format!("{formed}{}", if mark { "'" } else { "" }),
                    class.animate,
                )
            }
            _ => formed,
        }
    }
}

/// Imjennaja osnova pjerjed suffiksom.
fn seam(base: &Word, shape: &str, soft: bool) -> String {
    let (stem, _) = base.stem();
    let stem = match soft {
        true => palatalize(&stem, Palatal::First),
        false => stem,
    };
    ruthenian_orthography::before_jer(&stem, shape)
}

/// Glagoljnaja osnova i suffiks.
fn verbal(word: &str, root: &str, affix: &Affix) -> String {
    let shape = affix.shape;
    match affix.senses.first() {
        Some(crate::affix::Sense::Active) => {
            return ruthenian_core::present_active_participle(word);
        }
        Some(crate::affix::Sense::Passive) if shape == "jem" => {
            return ruthenian_core::present_passive_participle(word);
        }
        Some(crate::affix::Sense::Passive) => return ruthenian_core::past_passive_participle(word),
        _ => {}
    }
    let past = ruthenian_core::infinitive_stem(word);
    let vocalic = root.ends_with(VOWELS);
    let causative = past.ends_with('i') && !vocalic;
    let mutated = |root: &str| join(&mutate_present_stem(root), "a");
    if let Some(grades) = grades(word) {
        match shape {
            "" => return grades.noun,
            "a" if affix.to == Pos::Noun => return format!("{}a", grades.noun),
            "a" => return format!("{}a", grades.often),
            // `posylka`, `sborka`; `sbornyj`.
            "ka" if !steady_root(word) => return format!("{}ka", grades.often),
            "n" | "nik" | "szczik" => {
                return join(
                    &ruthenian_orthography::before_jer(&grades.noun, shape),
                    shape,
                );
            }
            _ => {}
        }
    }
    match shape {
        "ja" => mutated(root),
        "nije" if past.ends_with("nu") => format!("{past}tije"),
        "nije" if causative => join(&mutate_present_stem(root), "jenije"),
        "nije" if !past.ends_with(VOWELS) => join(&palatalize(&past, Palatal::First), "jenije"),
        "nije" if vocalic && past != "da" => format!("{past}tije"),
        "tjelj" | "tjeljn" if !past.ends_with(VOWELS) => {
            join(&palatalize(&past, Palatal::First), &format!("i{shape}"))
        }
        "nije" | "tjelj" | "tjeljn" | "lo" => format!("{past}{shape}"),
        "a" if affix.to == Pos::Verb && causative => join(&mutate_present_stem(root), "ja"),
        // `piti` → `napoj`, `biti` → `boj`: korjenj na `i` imjejet `oj`.
        "" | "nu" | "a" if vocalic => match root.strip_suffix('i') {
            Some(bare) => format!("{bare}oj{shape}"),
            None => format!("{root}{shape}"),
        },
        "tj" if root.ends_with(['d', 't', 'b']) => format!("{root}stj"),
        "ba" => join(&palatalize(root, Palatal::First), "jba"),
        _ => {
            let stem = match affix.soft {
                true => palatalize(root, Palatal::First),
                false => root.to_owned(),
            };
            join(&ruthenian_orthography::before_jer(&stem, shape), shape)
        }
    }
}

/// Slovo dlja srovnjenija: bjez vjelikoj bukvy, znakogo i okonczanijego prilagatjeljnogo.
pub fn plain(word: &str, pos: Pos) -> String {
    let low = word.trim_end_matches('\'').to_lowercase();
    match pos {
        Pos::Adjective => low
            .strip_suffix("yj")
            .or(low.strip_suffix("ij"))
            .map_or(low.clone(), str::to_owned),
        _ => low,
    }
}

/// Najdlinnjejszyj putj ot korjenja, izze iszczet [`read`].
const DEPTH: usize = 3;

/// Soglasnyje slovogo. Bukvy, jazze sja prjevraszczajut odina v druguju, jesut tut odina bukva:
/// `k`, `t`, `c`, `cz`; `g`, `d`, `z`, `zz`; `h`, `s`, `sz`. `l` po gubnom jest toljko sljed `j`.
fn frame(word: &str) -> String {
    let low = word.to_lowercase();
    let low = low
        .replace("szcz", "sk")
        .replace("cz", "k")
        .replace("sz", "s")
        .replace("zz", "g");
    let low = ["p", "b", "m", "v"]
        .iter()
        .fold(low, |word, lip| word.replace(&format!("{lip}lj"), lip));
    let low = match low.strip_suffix('l') {
        Some(lip) if lip.ends_with(['p', 'b', 'm', 'v']) => lip.to_owned(),
        _ => low,
    };
    low.chars()
        .filter(|c| c.is_ascii_alphabetic() && !VOWELS.contains(c) && *c != 'j')
        .map(|c| match c {
            'c' | 't' => 'k',
            'z' | 'd' => 'g',
            'h' => 's',
            c => c,
        })
        .collect()
}

/// Slova bjez pristavok, jazze dajut to pisjmo.
///
/// Suffiks toljko prodolzzajet slovo, poetomu soglasnyje kazzdogo drjevogo na putji jesut naczalo
/// soglasnyh slovogo. Czto tomu nje sootvjetstvujet, dalje nje rostet.
fn without_prefix(text: &str, only: Only) -> Vec<Word> {
    let target = text.trim_end_matches('\'').to_lowercase();
    let whole = frame(&target);
    let room = vowels(&target);
    // Do posljednjogo glasnogo slovo juzze nje mjenjajet sja: tut bukvy sut toczno te zze.
    let settled = |stem: &str| {
        let low = stem.to_lowercase();
        let head = low
            .rfind(VOWELS)
            .and_then(|at| low.get(..at))
            .unwrap_or_default();
        target.starts_with(head)
    };
    let begins = |stem: &str| stem.to_lowercase().get(..1) == target.get(..1);
    let opens = |stem: &str| {
        let first = |word: &str| word.trim_start_matches('j').starts_with(VOWELS);
        first(&stem.to_lowercase()) == first(&target)
            && vowels(stem) <= room
            && whole.starts_with(&frame(stem))
    };
    // `psovatj`, `psuju`: v nastojaszczem vrjemji `-ov-` jest `-uj-`.
    let present = |stem: &str| {
        let bare = stem.strip_suffix("ova").or(stem.strip_suffix("ov"));
        bare.map(|bare| format!("{bare}u"))
    };
    let rooted = |stem: &str| opens(stem) || present(stem).is_some_and(|stem| opens(&stem));
    let both = |stem: &str| settled(stem) && opens(stem);
    let fits = |stem: &str| both(stem) || present(stem).is_some_and(|stem| both(&stem));
    let mut level: Vec<Word> = roots()
        .iter()
        .filter(|root| allowed(only, root))
        .map(Word::Root)
        .filter(|word| begins(&word.stem().0) && rooted(&word.stem().0))
        .collect();
    let useful: Vec<&'static Affix> = AFFIXES
        .iter()
        .filter(|affix| !affix.prefix)
        // Priczastije imjejet `-t-` ili `-n-`: `bit`, `idjen`.
        .filter(|affix| affix.shape == "t" || whole.contains(&frame(affix.shape)))
        .collect();
    let mut found = Vec::new();
    let mut seen = BTreeSet::new();
    for depth in 0..=DEPTH {
        let mut next = Vec::new();
        for word in level {
            for affix in useful.iter().filter(|_| depth < DEPTH) {
                if word.takes(affix) && !word.affixes().contains(affix) {
                    let new = word.clone().with(affix);
                    let key = (new.spell(), new.root().etymon, new.class().pos);
                    let stem = new.stem().0;
                    if fits(&stem) && seen.insert(key) {
                        next.push(new);
                    }
                }
            }
            if plain(&word.lemma(), word.class().pos) == plain(text, word.class().pos) {
                found.push(word);
            }
        }
        level = next;
    }
    found
}

/// To zze drjevo s pristavkoj na prostom glagoli: `po-` i `sylka` dajetje `posylka` iz `poslatj'`.
/// Slovo bjez glagologo prinimajet pristavku samo.
fn prefixed(word: &Word, prefix: &'static Affix) -> Vec<Word> {
    let mut places = match word {
        Word::Affixed(affix, base) => prefixed(base, prefix)
            .into_iter()
            .map(|inner| inner.with(affix))
            .collect(),
        _ => Vec::new(),
    };
    if word.takes(prefix) {
        places.push(word.clone().with(prefix));
    }
    places
}

/// Praslavjanskije slova, od jih sja dozvoljajet korjenj. Bjez spiska sut dozvoljeny vsje.
type Only<'a> = Option<&'a [&'a str]>;

fn allowed(only: Only, root: &Root) -> bool {
    only.is_none_or(|etymons| etymons.contains(&root.etymon.trim_start_matches('*')))
}

/// Vsje drjeva, jazze dajut to pisjmo. Pjervoje jest najkorotczejszoje.
///
/// Slovo sja rozbirajet s kraja: snaczala pristavky, potom korjenj i suffiksy.
pub fn read(text: &str) -> Vec<Word> {
    read_only(text, None)
}

/// Jako [`read`], no toljko iz korjenjev, jih etimologija slovogo znajet. Etimony sut bjez `*`.
///
/// Pisjmo samo mozzet obmanutj: `podluzznyj` jest ot `dolg`, a nje ot `lug`.
///
/// ```
/// use ruthenian::read_from;
/// assert!(read_from("podluzznyj", &["dьlgъ"]).iter().all(|w| w.root().form != "lug"));
/// assert_eq!(read_from("vodnyj", &["voda"])[0].root().form, "voda");
/// ```
pub fn read_from(text: &str, etymons: &[&str]) -> Vec<Word> {
    if !roots().iter().any(|root| allowed(Some(etymons), root)) {
        return Vec::new();
    }
    read_only(text, Some(etymons))
}

fn read_only(text: &str, only: Only) -> Vec<Word> {
    let mut found = peel(text, 2, only);
    if found.is_empty() {
        found = joined(text, only);
    }
    // Pri rovnom putji pjervo jest imja: `vodnyj` jest ot vody, a potom ot `voditj`.
    let rank = |word: &Word| {
        let root = word.root();
        let verbal = word
            .affixes()
            .iter()
            .filter(|a| a.from == Pos::Verb && !a.prefix)
            .count();
        (word.affixes().len(), verbal, root.tier)
    };
    found.sort_by_key(rank);
    found.dedup();
    // Dolgyj putj pri korotkom jest sluczajno sovpadjenije, a nje dvuznacznostj.
    let least = found.first().map_or(0, |word| word.affixes().len());
    found.retain(|word| word.affixes().len() <= least.max(1) + 1);
    // Znak dan v zapisi rozliczajet glagoly: `pisatj'`, a nje `pisatj`.
    if text.ends_with('\'') && found.iter().any(|word| word.lemma().ends_with('\'')) {
        found.retain(|word| word.lemma().ends_with('\''));
    }
    found
}

/// Slozzno slovo: dvje osnovi i `-o-` ili `-je-` mjezzdu jimi. Kazzdaja imjejet tri bukvy ili boleje:
/// v korotkih czastjah sovpadjenije jest sluczajno.
fn joined(text: &str, only: Only) -> Vec<Word> {
    static STEMS: LazyLock<HashMap<String, Vec<&'static Root>>> = LazyLock::new(|| {
        let mut all: HashMap<String, Vec<&'static Root>> = HashMap::new();
        for root in roots()
            .iter()
            .filter(|r| matches!(r.pos, Pos::Noun | Pos::Adjective))
        {
            all.entry(Word::Root(root).stem().0).or_default().push(root);
        }
        all
    });
    let low = text.trim_end_matches('\'').to_lowercase();
    let mut found = Vec::new();
    for link in ["o", "je", "e"] {
        for (at, _) in low.match_indices(link) {
            let (left, right) = (low.get(..at), low.get(at + link.len()..));
            let (Some(left), Some(right)) = (left, right) else {
                continue;
            };
            if left.len() < 3 || right.len() < 3 {
                continue;
            }
            let firsts = STEMS.get(left).into_iter().flatten();
            for first in firsts.filter(|root| allowed(only, root)) {
                let first = Box::new(Word::Root(first));
                let mut heads: Vec<Word> = peel(right, 1, only)
                    .into_iter()
                    .filter(|w| w.affixes().len() <= 2)
                    .collect();
                // `bjelo-nog`: imja bjez okonczanijego dajet prilagatjeljnoje.
                let bare = right.trim_end_matches("yj").trim_end_matches("ij");
                let nouns = STEMS
                    .get(bare)
                    .into_iter()
                    .flatten()
                    .filter(|r| r.pos == Pos::Noun && allowed(only, r));
                let having = nouns
                    .map(|r| Word::Joined(first.clone(), Box::new(Word::Root(r))).with(&HAVING));
                found.extend(having);
                heads.truncate(4);
                found.extend(
                    heads
                        .into_iter()
                        .map(|w| Word::Joined(first.clone(), Box::new(w))),
                );
            }
        }
    }
    found.retain(|word| {
        let pos = word.class().pos;
        plain(&word.lemma(), pos) == plain(text, pos)
    });
    found
}

fn peel(text: &str, prefixes: usize, only: Only) -> Vec<Word> {
    let mut found = without_prefix(text, only);
    let low = text.to_lowercase();
    if prefixes == 0 {
        return found;
    }
    let same = |word: &Word| {
        let pos = word.class().pos;
        plain(&word.lemma(), pos) == plain(text, pos)
    };
    let mut rests: Vec<(&'static Affix, &str)> = Vec::new();
    for affix in AFFIXES.iter().filter(|affix| affix.prefix) {
        let Some(rest) = low.strip_prefix(affix.shape) else {
            continue;
        };
        let rest = rest.trim_start_matches('\'');
        rests.push((affix, rest));
        // `so-stojatj`, `ot-o-idti`; `pri-n-jatj'`.
        rests.extend(rest.strip_prefix(['o', 'n']).map(|rest| (affix, rest)));
    }
    for (affix, rest) in rests {
        if rest.len() < 2 {
            continue;
        }
        let words = peel(rest, prefixes - 1, only);
        found.extend(
            words
                .iter()
                .filter_map(|word| prefixed(word, affix).into_iter().find(&same)),
        );
    }
    if let Some(rest) = low.strip_prefix("bjez") {
        for word in peel(rest.trim_start_matches('\''), 0, only) {
            if let Word::Affixed(affix, base) = word
                && affix.shape == "n"
                && affix.from == Pos::Noun
            {
                found.extend(Some(base.with(&WITHOUT)).filter(&same));
            }
        }
    }
    found
}

fn reflexive(word: &Word) -> bool {
    word.affixes()
        .last()
        .is_some_and(|affix| affix.shape == "sja")
}
