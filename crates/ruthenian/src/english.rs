//! Anglijskije okonczanija: jima tolkovanija jesut napisana.

/// Forma anglijskogo glagologo.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Form {
    /// `cut`.
    Base,
    /// `cuts`.
    Third,
    /// `cutting`.
    Ing,
    /// `cut`, `torn`.
    Done,
}

/// Glagoly s njepraviljnom priczastijem.
const DONE: &[(&str, &str)] = &[
    ("arise", "arisen"),
    ("be", "been"),
    ("bear", "borne"),
    ("beat", "beaten"),
    ("become", "become"),
    ("begin", "begun"),
    ("bend", "bent"),
    ("bind", "bound"),
    ("bite", "bitten"),
    ("blow", "blown"),
    ("break", "broken"),
    ("bring", "brought"),
    ("build", "built"),
    ("buy", "bought"),
    ("catch", "caught"),
    ("choose", "chosen"),
    ("come", "come"),
    ("cut", "cut"),
    ("dig", "dug"),
    ("do", "done"),
    ("draw", "drawn"),
    ("drink", "drunk"),
    ("drive", "driven"),
    ("eat", "eaten"),
    ("fall", "fallen"),
    ("feed", "fed"),
    ("feel", "felt"),
    ("fight", "fought"),
    ("find", "found"),
    ("fly", "flown"),
    ("forget", "forgotten"),
    ("freeze", "frozen"),
    ("get", "got"),
    ("give", "given"),
    ("go", "gone"),
    ("grow", "grown"),
    ("hang", "hung"),
    ("have", "had"),
    ("hear", "heard"),
    ("hide", "hidden"),
    ("hit", "hit"),
    ("hold", "held"),
    ("keep", "kept"),
    ("know", "known"),
    ("lay", "laid"),
    ("lead", "led"),
    ("leave", "left"),
    ("let", "let"),
    ("lie", "lain"),
    ("lose", "lost"),
    ("make", "made"),
    ("meet", "met"),
    ("pay", "paid"),
    ("put", "put"),
    ("read", "read"),
    ("ride", "ridden"),
    ("ring", "rung"),
    ("rise", "risen"),
    ("run", "run"),
    ("say", "said"),
    ("see", "seen"),
    ("seek", "sought"),
    ("sell", "sold"),
    ("send", "sent"),
    ("sew", "sewn"),
    ("shake", "shaken"),
    ("shine", "shone"),
    ("shut", "shut"),
    ("sing", "sung"),
    ("sink", "sunk"),
    ("sit", "sat"),
    ("sleep", "slept"),
    ("sow", "sown"),
    ("speak", "spoken"),
    ("spin", "spun"),
    ("split", "split"),
    ("spread", "spread"),
    ("stand", "stood"),
    ("steal", "stolen"),
    ("strike", "struck"),
    ("swim", "swum"),
    ("take", "taken"),
    ("teach", "taught"),
    ("tear", "torn"),
    ("tell", "told"),
    ("think", "thought"),
    ("throw", "thrown"),
    ("understand", "understood"),
    ("weave", "woven"),
    ("weep", "wept"),
    ("win", "won"),
    ("wring", "wrung"),
    ("write", "written"),
];

/// Sostojanija: anglijskij jazyk nje govorit `is knowing`.
const STATES: &[&str] = &[
    "be",
    "believe",
    "belong",
    "can",
    "contain",
    "cost",
    "fear",
    "hate",
    "have",
    "hear",
    "know",
    "like",
    "love",
    "mean",
    "must",
    "need",
    "own",
    "remember",
    "see",
    "seem",
    "understand",
    "want",
    "wish",
];

/// Znaczit li anglijskij glagol sostojanije?
pub(crate) fn is_state(verb: &str) -> bool {
    STATES.contains(&verb)
}

const VOWELS: [char; 5] = ['a', 'e', 'i', 'o', 'u'];

/// `cut`, `stop`: korotk glasnyj i odin soglasnyj sja udvajajut.
fn doubles(verb: &str) -> bool {
    let mut end = verb.chars().rev();
    let last = end
        .next()
        .is_some_and(|c| !VOWELS.contains(&c) && !"wxyh".contains(c));
    let short = end.next().is_some_and(|c| VOWELS.contains(&c));
    let closed = end.next().is_none_or(|c| !VOWELS.contains(&c));
    last && short && closed && verb.chars().filter(|c| VOWELS.contains(c)).count() == 1
}

/// Anglijskij glagol v formi; po njem mogut stojatj slova (`pick up`).
pub fn verb(phrase: &str, form: Form) -> String {
    let (head, tail) = phrase.split_once(' ').unwrap_or((phrase, ""));
    let bare = head
        .strip_suffix('e')
        .filter(|s| !s.ends_with(['e', 'i', 'y', 'o']) && s.len() > 1);
    let consonant_y = head.strip_suffix('y').filter(|s| !s.ends_with(VOWELS));
    let twice = head
        .chars()
        .last()
        .filter(|_| doubles(head))
        .map(String::from)
        .unwrap_or_default();
    let word = match (form, head) {
        (Form::Base, _) => head.to_owned(),
        (Form::Third, "be") => "is".into(),
        (Form::Third, "have") => "has".into(),
        (Form::Third, _) => match consonant_y {
            Some(stem) => format!("{stem}ies"),
            None if head.ends_with(['s', 'x', 'z', 'o'])
                || head.ends_with("ch")
                || head.ends_with("sh") =>
            {
                format!("{head}es")
            }
            None => format!("{head}s"),
        },
        (Form::Ing, "lie" | "die" | "tie") => format!("{}ying", head.trim_end_matches("ie")),
        (Form::Ing, _) => format!("{}{twice}ing", bare.unwrap_or(head)),
        (Form::Done, _) => match DONE.iter().find(|(verb, _)| *verb == head) {
            Some((_, done)) => (*done).to_owned(),
            None => match (consonant_y, head.ends_with('e')) {
                (Some(stem), _) => format!("{stem}ied"),
                (_, true) => format!("{head}d"),
                _ => format!("{head}{twice}ed"),
            },
        },
    };
    if tail.is_empty() {
        word
    } else {
        format!("{word} {tail}")
    }
}

/// `a` ili `an`.
pub fn article(phrase: &str) -> String {
    let an = phrase.starts_with(VOWELS) && !phrase.starts_with("one");
    format!("{} {phrase}", if an { "an" } else { "a" })
}
