//! Zzivaja pisocznica zvukovyh zakonov poljzovatjeljego. Modulj bjezopasno
//! rozbirajet kratkij opisatjeljnyj jazyk pravilov v [`sound_law::RuleSet`] /
//! [`sound_law::Program`] i vypolnjajet pravila s poszagovym sljedom. Strogije
//! granicy zaszcziszczajut `WASM` ot pjerjegruzki (`DoS`).
//!
//! Sintaksis (odino objavljenije v stroczci; `#` ili `//` naczinajet
//! kommjentarij). Po porjadku: klass zvukov, otobrazzenije, pravilo bjez
//! kontjekstogo, pravilo s kontjekstom, pravilo s opcijami i s zaprjeszczenym
//! kontjekstom:
//! - `class V = a, e, i, o, u`
//! - `map PAL = k => cz, g => zz, h => sz`
//! - `name: target => replacement`
//! - `name: target => replacement / left _ right`
//! - `name[rtl, once]: target => replacement / left _ right unless ex_left _ ex_right`

use serde::{Deserialize, Serialize};
use sound_law::{Class, Map, Program, Rule, RuleSet};

use crate::psl::DerivationStep;

/// Najboljszeje czislo klassov v odinoj programmi.
const MAX_CLASSES: usize = 32;
/// Najboljszeje czislo otobrazzenijev v odinoj programmi.
const MAX_MAPS: usize = 16;
/// Najboljszeje czislo czljenov odinogo klassogo.
const MAX_CLASS_MEMBERS: usize = 64;
/// Najboljszeje czislo pravilov v odinoj programmi.
const MAX_RULES: usize = 64;
/// Najboljszeje czislo vhodnyh slovov v odinom zaprosi.
const MAX_WORDS: usize = 256;
/// Najboljszaja dlina vhodnogo slovogo v bajtah.
const MAX_WORD_LEN: usize = 128;
/// Najboljszaja dlina odinoj stroczki pravilov v bajtah.
const MAX_LINE_LEN: usize = 512;
/// Najboljszaja dlina promjezzutocznoj formy v bajtah. Jesli pravilo rostit
/// slovo daljsze sjej granicy, vypolnjenije sja ostanavlivajet s oszibkoj.
const MAX_INTERMEDIATE_LEN: usize = 256;

/// Sljed dlja odinogo vhodnogo slovogo v pisocznici.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlaygroundWordResult {
    /// Vhodnoje slovo.
    pub input: String,
    /// Slovo po vsjeh pravilah.
    pub output: String,
    /// Srabotavszije pravila po porjadoku.
    pub steps: Vec<DerivationStep>,
}

/// Polnyj rjezuljtat vypolnjenijego programmy poljzovatjeljego v pisocznici.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlaygroundOutput {
    /// Czislo klassov v programmi.
    pub class_count: usize,
    /// Czislo pravilov v programmi.
    pub rule_count: usize,
    /// Sljedy, po odinomu na kazzdoje vhodnoje slovo, v porjadoci vhodogo.
    pub results: Vec<PlaygroundWordResult>,
}

/// Klass zvukov iz stroczki `class`. Struktura hranit sobstvjennyje stroki, na
/// kotoryje potom ssylajet sja `sound_law::Class`.
struct OwnedClass {
    /// Nazvanije klassogo.
    name: String,
    /// Czljeny klassogo.
    members: Vec<String>,
}

/// Otobrazzenije iz stroczki `map`. Struktura hranit sobstvjennyje stroki, na
/// kotoryje potom ssylajet sja `sound_law::Map`.
struct OwnedMap {
    /// Nazvanije otobrazzenijego.
    name: String,
    /// Pary "czto → vo czto".
    entries: Vec<(String, String)>,
}

/// Pravilo, rozobranoje iz odinoj stroczki. Struktura hranit sobstvjennyje
/// stroki, na kotoryje potom ssylajet sja `sound_law::Rule`.
struct OwnedRule {
    /// Nazvanije pravilogo; ono popadajet v sljed.
    name: String,
    /// Cjelj: to, czto pravilo zamjenjajet.
    target: String,
    /// Zamjena: to, czto pravilo stavit vmjesto cjeljego.
    replacement: String,
    /// Kontjekst sliva ot cjelja. Pustaja stroka znaczit ljuboj kontjekst.
    left: String,
    /// Kontjekst sprava ot cjelja. Pustaja stroka znaczit ljuboj kontjekst.
    right: String,
    /// Zaprjeszczenyj kontjekst po slovi `unless`: para "sliva, sprava".
    excluded: Option<(String, String)>,
    /// Opcija `rtl`: pravilo prohodit slovo sprava nalivo.
    rtl: bool,
    /// Opcija `once`: pravilo srabatyvajet toljko odin raz.
    once: bool,
    /// Opcija `iterative`: pravilo sja primjenjajet povtorno.
    iterative: bool,
}

/// Ubirajet probjely i dvojnyje kavyczki v naczali i v konjeci znaczenijego.
/// Znaki `0` i `∅` znaczat pustuju stroku.
fn unquote(s: &str) -> String {
    let t = s.trim();
    if t.len() >= 2 && t.starts_with('"') && t.ends_with('"') {
        t[1..(t.len() - 1)].to_owned()
    } else if t == "0" || t == "∅" {
        String::new()
    } else {
        t.to_owned()
    }
}

/// Ubirajet kommjentarij iz stroczki. Stroczka, kotoraja sja naczinajet znakom
/// `#`, cjelikom jest kommjentarij. Vnutri pravilogo znak `#` sja sohranjajet,
/// potomu czto tam on znaczit granicu slovogo. Znaki `//` naczinajut
/// kommjentarij v ljubom mjesti stroczki.
fn strip_comment(line: &str) -> &str {
    // Strip `//` comments; keep `#` when used as a word-boundary metacharacter inside a rule,
    // and treat leading `#` lines as comments.
    let trimmed = line.trim();
    if trimmed.starts_with('#') {
        return "";
    }
    match trimmed.find("//") {
        Some(idx) => trimmed[..idx].trim(),
        None => trimmed,
    }
}

/// Zaszczita ot katastroficzeska pjerjebora v obrazjecah iz njenadjezzna
/// vhoda `WASM`: v odinoj czasti obrazjecogo jest dopuszczen toljko odin
/// njeograniczenyj kvantifikator (`*` ili `+`). Znak po `\` sja nje sczitajet.
fn check_pattern_complexity(rule_name: &str, pat: &str) -> Result<(), String> {
    // Guard against catastrophic backtracking in untrusted WASM inputs by
    // limiting unbounded quantifiers (`*`, `+`) per pattern segment to at most 1.
    let mut unbounded = 0usize;
    let mut prev_escape = false;
    for c in pat.chars() {
        if prev_escape {
            prev_escape = false;
            continue;
        }
        if c == '\\' {
            prev_escape = true;
            continue;
        }
        if c == '*' || c == '+' {
            unbounded += 1;
            if unbounded > 1 {
                return Err(format!(
                    "rule `{rule_name}`: at most one `*` or `+` quantifier allowed per pattern segment"
                ));
            }
        }
    }
    Ok(())
}

/// Rozbirajet okruzzenije `sliva _ sprava` v paru strokov. Mjesto cjeljego jest
/// odinokij znak `_` vni skobkov `{...}`. Funkcija trjebujet rovno odin takij
/// znak; inacze ona vozvraszczajet oszibku s nazvanijem pravilogo `rule_name`.
fn parse_context_pair(ctx: &str, rule_name: &str) -> Result<(String, String), String> {
    // Find the standalone `_` slot outside `{...}` class/capture braces.
    let mut depth = 0usize;
    let mut slot_pos = None;
    for (idx, c) in ctx.char_indices() {
        match c {
            '{' => depth += 1,
            '}' => depth = depth.saturating_sub(1),
            '_' if depth == 0 => {
                if slot_pos.is_some() {
                    return Err(format!(
                        "rule `{rule_name}`: environment `{ctx}` contains multiple `_` slots"
                    ));
                }
                slot_pos = Some(idx);
            }
            _ => {}
        }
    }
    let Some(pos) = slot_pos else {
        return Err(format!(
            "rule `{rule_name}`: environment `{ctx}` must contain `_`"
        ));
    };
    Ok((unquote(&ctx[..pos]), unquote(&ctx[(pos + 1)..])))
}

/// Rozbirajet odinu stroczku pravilogo:
/// `nazvanije[opcijy]: cjelj => zamjena / sliva _ sprava unless sliva _ sprava`.
/// Opcijy jesut `rtl`, `once` i `iterative`. Vmjesto `=>` mozzno pisatj `->`.
/// Kazzdyj obrazjec prohodit provjerku [`check_pattern_complexity`]. Nomjer
/// stroczki `line_no` popadajet v tjekst oszibki.
fn parse_rule_line(line: &str, line_no: usize) -> Result<OwnedRule, String> {
    let Some((header, body)) = line.split_once(':') else {
        return Err(format!(
            "line {line_no}: expected `name: target => replacement`"
        ));
    };

    let header = header.trim();
    let (name, rtl, once, iterative) = if let Some(bracket) = header.find('[') {
        let end = header
            .find(']')
            .ok_or_else(|| format!("line {line_no}: unclosed `[` in rule header"))?;
        let rname = header[..bracket].trim();
        let opts = &header[(bracket + 1)..end];
        let mut rtl = false;
        let mut once = false;
        let mut iterative = false;
        for opt in opts.split(',').map(str::trim).filter(|s| !s.is_empty()) {
            match opt {
                "rtl" => rtl = true,
                "once" => once = true,
                "iterative" => iterative = true,
                other => {
                    return Err(format!(
                        "line {line_no}: unknown rule option `{other}` (expected rtl, once, iterative)"
                    ));
                }
            }
        }
        (rname.to_owned(), rtl, once, iterative)
    } else {
        (header.to_owned(), false, false, false)
    };

    if name.is_empty() {
        return Err(format!("line {line_no}: rule name cannot be empty"));
    }

    // Split optional `unless ...`
    let (before_unless, excluded) = if let Some((head, excl)) = body.split_once(" unless ") {
        let pair = parse_context_pair(excl.trim(), &name)?;
        (head.trim(), Some(pair))
    } else {
        (body.trim(), None)
    };

    // Split optional `/ left _ right`
    let (rewrite_part, left, right) = if let Some((rew, env)) = before_unless.split_once('/') {
        let (l, r) = parse_context_pair(env.trim(), &name)?;
        (rew.trim(), l, r)
    } else {
        (before_unless, String::new(), String::new())
    };

    let (raw_target, raw_rep) = rewrite_part
        .split_once("=>")
        .or_else(|| rewrite_part.split_once("->"))
        .ok_or_else(|| format!("line {line_no}: rule `{name}` missing `=>`"))?;

    let target = unquote(raw_target);
    let replacement = unquote(raw_rep);

    check_pattern_complexity(&name, &target)?;
    check_pattern_complexity(&name, &left)?;
    check_pattern_complexity(&name, &right)?;
    if let Some((ref el, ref er)) = excluded {
        check_pattern_complexity(&name, el)?;
        check_pattern_complexity(&name, er)?;
    }

    Ok(OwnedRule {
        name,
        target,
        replacement,
        left,
        right,
        excluded,
        rtl,
        once,
        iterative,
    })
}

/// Rozbirajet zvukovyje zakony poljzovatjeljego v programmu [`Program`]
/// pakjetogo `sound-law` i vypolnjajet jih na slovah `words` s poszagovym
/// sljedom.
///
/// Snaczala funkcija provjerjajet granicy vhodogo. Potom ona rozbirajet
/// stroczki `class`, `map` i pravila. Ona kompilirujet vjesj nabor, cztoby
/// provjeritj jego cjelostj, i jeszcze kazzdoje pravilo otdjeljno, cztoby zapisatj
/// sljed po szagom. Jesli granica jest naruszena ili stroczka sja nje rozbirajet,
/// funkcija vozvraszczajet tjekst oszibki.
pub fn run_custom_rules(rules_text: &str, words: &[&str]) -> Result<PlaygroundOutput, String> {
    if words.len() > MAX_WORDS {
        return Err(format!(
            "too many input words ({} > max {MAX_WORDS})",
            words.len()
        ));
    }
    for &w in words {
        if w.len() > MAX_WORD_LEN {
            return Err(format!(
                "input word `{}` exceeds max length {MAX_WORD_LEN} bytes",
                w.chars().take(24).collect::<String>()
            ));
        }
    }

    let mut owned_classes: Vec<OwnedClass> = Vec::new();
    let mut owned_maps: Vec<OwnedMap> = Vec::new();
    let mut owned_rules: Vec<OwnedRule> = Vec::new();

    for (idx, raw_line) in rules_text.lines().enumerate() {
        let line_no = idx + 1;
        if raw_line.len() > MAX_LINE_LEN {
            return Err(format!(
                "line {line_no}: exceeds maximum length ({MAX_LINE_LEN} bytes)"
            ));
        }
        let line = strip_comment(raw_line).trim_end_matches(';').trim();
        if line.is_empty() {
            continue;
        }

        if let Some(rest) = line.strip_prefix("class ") {
            if owned_classes.len() >= MAX_CLASSES {
                return Err(format!("too many classes (max {MAX_CLASSES})"));
            }
            let Some((cname, vals)) = rest.split_once('=') else {
                return Err(format!("line {line_no}: expected `class NAME = a, b, c`"));
            };
            let name = cname.trim().to_owned();
            let trimmed_vals = vals.trim().trim_start_matches('[').trim_end_matches(']');
            let members: Vec<String> = trimmed_vals
                .split(',')
                .map(unquote)
                .filter(|s| !s.is_empty())
                .collect();
            if name.is_empty() || members.is_empty() {
                return Err(format!(
                    "line {line_no}: class `{name}` must have a name and at least one member"
                ));
            }
            if members.len() > MAX_CLASS_MEMBERS {
                return Err(format!(
                    "line {line_no}: class `{name}` exceeds max {MAX_CLASS_MEMBERS} members"
                ));
            }
            owned_classes.push(OwnedClass { name, members });
        } else if let Some(rest) = line.strip_prefix("map ") {
            if owned_maps.len() >= MAX_MAPS {
                return Err(format!("too many maps (max {MAX_MAPS})"));
            }
            let Some((mname, vals)) = rest.split_once('=') else {
                return Err(format!(
                    "line {line_no}: expected `map NAME = a => b, c => d`"
                ));
            };
            let name = mname.trim().to_owned();
            let trimmed_vals = vals.trim().trim_start_matches('[').trim_end_matches(']');
            let mut entries = Vec::new();
            for item in trimmed_vals
                .split(',')
                .map(str::trim)
                .filter(|s| !s.is_empty())
            {
                let Some((from, to)) = item.split_once("=>").or_else(|| item.split_once("->"))
                else {
                    return Err(format!(
                        "line {line_no}: map `{name}` entry `{item}` missing `=>`"
                    ));
                };
                entries.push((unquote(from), unquote(to)));
            }
            if name.is_empty() || entries.is_empty() {
                return Err(format!(
                    "line {line_no}: map `{name}` must have a name and at least one entry"
                ));
            }
            owned_maps.push(OwnedMap { name, entries });
        } else {
            if owned_rules.len() >= MAX_RULES {
                return Err(format!("too many rules (max {MAX_RULES})"));
            }
            owned_rules.push(parse_rule_line(line, line_no)?);
        }
    }

    // Build borrowed sound-law structures and compile once.
    let class_member_slices: Vec<Vec<&str>> = owned_classes
        .iter()
        .map(|c| c.members.iter().map(String::as_str).collect())
        .collect();
    let classes: Vec<Class<'_>> = owned_classes
        .iter()
        .zip(class_member_slices.iter())
        .map(|(c, m)| Class::new(c.name.as_str(), m.as_slice()))
        .collect();

    let map_entry_slices: Vec<Vec<(&str, &str)>> = owned_maps
        .iter()
        .map(|m| {
            m.entries
                .iter()
                .map(|(f, t)| (f.as_str(), t.as_str()))
                .collect()
        })
        .collect();
    let maps: Vec<Map<'_>> = owned_maps
        .iter()
        .zip(map_entry_slices.iter())
        .map(|(m, e)| Map::new(m.name.as_str(), e.as_slice()))
        .collect();

    let rules: Vec<Rule<'_>> = owned_rules
        .iter()
        .map(|r| {
            let mut rule = Rule::new(r.name.as_str(), r.target.as_str(), r.replacement.as_str());
            if !r.left.is_empty() || !r.right.is_empty() {
                rule = rule.in_context(r.left.as_str(), r.right.as_str());
            }
            if let Some((ref el, ref er)) = r.excluded {
                rule = rule.unless_context(el.as_str(), er.as_str());
            }
            if r.rtl {
                rule = rule.right_to_left();
            }
            if r.once {
                rule = rule.once();
            }
            if r.iterative {
                rule = rule.iterative();
            }
            rule
        })
        .collect();

    // Validate the full ruleset first, then compile each rule as an individual
    // 1-rule `Program<'static>` so we can trace step-by-step without fighting
    // `Program<'a>` lifetime invariance on local slices.
    let _full = RuleSet::new_with_maps(&classes, &maps, &rules)
        .compile()
        .map_err(|e| e.to_string())?;

    let mut step_programs: Vec<(String, Program<'static>)> = Vec::with_capacity(rules.len());
    for r in &rules {
        let single = RuleSet::new_with_maps(&classes, &maps, std::slice::from_ref(r))
            .compile()
            .map_err(|e| e.to_string())?;
        step_programs.push((r.name().to_owned(), single));
    }

    let mut results = Vec::with_capacity(words.len());
    for &word in words {
        let mut current = word.to_owned();
        let mut steps = Vec::new();
        for (rule_name, single) in &step_programs {
            let after = single.apply(&current);
            if after.len() > MAX_INTERMEDIATE_LEN {
                return Err(format!(
                    "rule `{rule_name}` expanded word `{word}` beyond {MAX_INTERMEDIATE_LEN} bytes",
                ));
            }
            if after != current {
                steps.push(DerivationStep {
                    rule: rule_name.clone(),
                    before: current,
                    after: after.clone(),
                });
                current = after;
            }
        }
        results.push(PlaygroundWordResult {
            input: word.to_owned(),
            output: current,
            steps,
        });
    }

    Ok(PlaygroundOutput {
        class_count: owned_classes.len(),
        rule_count: owned_rules.len(),
        results,
    })
}
