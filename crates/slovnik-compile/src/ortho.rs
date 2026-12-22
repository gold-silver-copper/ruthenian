//! Normalization, cross-Slavic orthographic fallback conversion, cognate-aligned
//! yat/palatalization/nasal recovery, and guaranteed valid Ruthenian ASCII sanitization.

use std::collections::BTreeMap;

pub use slovnik_phonology::slavic::*;

use crate::model::Provenance;
use crate::raw::GrammaticalHints;

/// Give a noun an ending that says its gender (§3.2, §3.9). A plural without a singular gets one,
/// a neuter takes `-o`, `-je` on its full stem, a feminine takes `-a`, and a masculine on a vowel
/// keeps it and takes the mark `'`.
fn cited_in_its_gender(word: &str, hints: &GrammaticalHints) -> String {
    let hushing = |stem: &str| ["cz", "sz", "zz"].iter().any(|h| stem.ends_with(h));
    let marked = word.ends_with('\'');
    let Some(last) = word.chars().last().filter(|_| !marked) else {
        return word.to_owned();
    };
    let stem = &word[..word.len() - last.len_utf8()];
    // `-i` after a velar or a hushing consonant is `-y` (§3.8).
    let hard = last == 'y' || last == 'i' && (hushing(stem) || stem.ends_with(['k', 'g', 'h']));
    let plural = hints.plural_only > 0 && matches!(last, 'y' | 'i');
    if hints.is_neuter() && last == 'a' {
        let bare = stem.strip_suffix('j').unwrap_or(stem);
        return match &hints.stem {
            Some(full) if full.starts_with(bare) => format!("{full}o"),
            _ if word.ends_with("mja") => format!("{stem}eno"),
            _ if stem.ends_with('j') || hushing(stem) => format!("{stem}e"),
            _ => format!("{stem}o"),
        };
    }
    if hints.is_feminine() && matches!(last, 'e' | 'i' | 'y' | 'o') {
        return match last {
            'i' if plural && !hard => {
                format!("{}j'", stem.strip_suffix('j').unwrap_or(stem))
            }
            'e' if stem.ends_with('i') => format!("{stem}ja"),
            'i' if !hard && !stem.ends_with('j') => format!("{stem}ja"),
            _ => format!("{stem}a"),
        };
    }
    if hints.is_masculine() {
        return match last {
            // The plural hides the vowel of `-ok`, `-jec`, and one stem shows it: `вершки`, `отцы`.
            'y' | 'i' if plural && hard => {
                let inner = &stem[..stem.len() - 1];
                let vowelless =
                    inner.ends_with(|c: char| !"aeiouy'".contains(c.to_ascii_lowercase()));
                match stem.chars().last() {
                    Some('k') if vowelless => {
                        format!("{}ok", inner.strip_suffix('j').unwrap_or(inner))
                    }
                    Some('c') if vowelless && !hushing(stem) => {
                        format!("{}jec", inner.strip_suffix('j').unwrap_or(inner))
                    }
                    _ => stem.to_owned(),
                }
            }
            'i' if plural => format!("{}j", stem.strip_suffix('j').unwrap_or(stem)),
            // A noun that is an adjective: Polish `starszy`, Serbo-Croatian `korejski`. After a
            // velar only the suffix `-sk-` shows one: `Helsinki` is no adjective.
            'y' | 'i'
                if hard
                    && (hushing(stem)
                        || !stem.ends_with(['k', 'g', 'h'])
                        || stem.ends_with("sk")
                        || stem.ends_with("ck")) =>
            {
                format!("{word}j")
            }
            'a' | 'o' | 'e' | 'i' | 'u' => format!("{word}'"),
            _ => word.to_owned(),
        };
    }
    word.to_owned()
}

/// Apply §2.1 & §3.2–§3.7 citation-form normalization to a noun
/// using gender and animacy evidence from Wiktionary:
/// 1. Masculine hushing nouns (`czj`, `szj`, `zzj`, `szczj`): strip word-final `-j`
///    (`muzzj` → `muzz`, `nozzj` → `nozz`, `meczj` → `mecz`, `kljuczj` → `kljucz`, `borszczj` → `borszcz`).
/// 2. Feminine Declension III consonant/soft i-stems: ensure trailing `'` citation mark
///    (`noczj` → `noczj'`, `myszj` → `myszj'`, `kostj` → `kostj'`).
/// 3. Animate nouns: capitalize the first ASCII letter (`drug` → `Drug`, `muzz` → `Muzz`).
pub fn apply_section_2_1_citation_form(word: &str, pos: &str, hints: &GrammaticalHints) -> String {
    // A verb that drops the vowel before `-tj` is cited with the mark (§2.1, §7.3): `pisatj'`,
    // `pisz-`; `vidjetj'`, `vid-`.
    if pos == "verb"
        && (word.ends_with("atj") || word.ends_with("etj"))
        && !word.contains(' ')
        && hints.softened > hints.unsoftened
    {
        return format!("{word}'");
    }
    if pos != "noun"
        || word.is_empty()
        || word.contains(' ')
        || word.starts_with('-')
        || word.ends_with('-')
        || word.starts_with("znak-")
        || !word.chars().any(|c| c.is_ascii_alphabetic())
    {
        return word.to_owned();
    }

    let mut form = cited_in_its_gender(word, hints);

    // 1. Masculine hushing nouns drop word-final `-j` (`muzzj` -> `muzz`, `nozzj` -> `nozz`).
    if hints.is_masculine() {
        let bare = form.trim_end_matches('\'');
        if (bare.ends_with("szczj")
            || bare.ends_with("czj")
            || bare.ends_with("szj")
            || bare.ends_with("zzj"))
            && let Some(stripped) = bare.strip_suffix('j')
        {
            form = stripped.to_owned();
        }
    }

    // 2. Feminine Declension III (consonant/soft i-stem) nouns take the §2.1 `'` mark
    //    (`noczj` -> `noczj'`, `myszj` -> `myszj'`, `kostj` -> `kostj'`).
    if hints.is_feminine() && !form.ends_with('\'') {
        let lower = form.to_ascii_lowercase();
        let ends_vowel = lower.ends_with(['a', 'o', 'e', 'u', 'y', 'i']);
        if !ends_vowel {
            if lower.ends_with('j') {
                form.push('\'');
            } else if lower.ends_with(['k', 'g', 'h']) {
                // A velar is never soft at the end: `tjektonika`.
                form.push('a');
            } else if lower.ends_with("szcz")
                || lower.ends_with("cz")
                || lower.ends_with("sz")
                || lower.ends_with("zz")
            {
                form.push_str("j'");
            } else {
                // Soft/hard consonant feminine i-stem (e.g. `ljubov` -> `ljubovj'`, `mat` -> `matj'`)
                form.push_str("j'");
            }
        }
    }

    // 3. Animate nouns take an initial capital ASCII letter (§2.1 / §3.7: `Drug`, `Muzz`, `Myszj'`).
    if hints.is_animate() {
        let mut chars = form.chars();
        if let Some(first) = chars.next()
            && first.is_ascii_lowercase()
        {
            let mut cap = String::with_capacity(form.len());
            cap.push(first.to_ascii_uppercase());
            cap.push_str(chars.as_str());
            form = cap;
        }
    }

    form
}

/// West and South Slavic cite an adjective in `-y` or `-i` (Czech
/// `nitrosvalový`, Polish `nowy`, Serbo-Croatian `novi`); the Ruthenian long
/// form ends in `-yj`, `-ij` (§5). A word East Slavic attests is already cited
/// that way, and an inherited adjective is cited in its short form.
pub fn long_adjective_citation(word: &str, pos: &str, provenance: &Provenance) -> String {
    let attested = |langs: &[&str]| {
        langs
            .iter()
            .any(|l| provenance.attested_sources.contains_key(*l))
    };
    // Russian writes the one ending `*-ъjь` as `-ой` where it bears the stress.
    let stressed = |sources: &Vec<String>| sources.iter().any(|w| w.ends_with("ой"));
    if pos == "adj"
        && !word.contains(' ')
        && provenance.attested_sources.get("ru").is_some_and(stressed)
        && let Some(stem) = word.strip_suffix("oj")
        && stem.contains(['a', 'e', 'i', 'o', 'u', 'y'])
        && !stem.ends_with(['a', 'e', 'i', 'o', 'u', 'y', 'j'])
    {
        let back =
            stem.ends_with(['k', 'g', 'h']) || ["cz", "sz", "zz"].iter().any(|h| stem.ends_with(h));
        return format!("{stem}{}", if back { "ij" } else { "yj" });
    }
    let chars: Vec<char> = word.chars().collect();
    let ending = chars.len() >= 4
        && matches!(chars.last(), Some('y' | 'i'))
        && chars
            .get(chars.len() - 2)
            .is_some_and(|c| c.is_ascii_alphabetic() && !"aeiouyj".contains(*c));
    if pos == "adj"
        && ending
        && !word.contains(' ')
        && attested(&["pl", "cs", "sh"])
        && !attested(&["ru", "uk", "be", "orv"])
    {
        format!("{word}j")
    } else {
        word.to_owned()
    }
}

/// Three spellings that a source language keeps and Ruthenian does not:
///
/// - `y` after a velar in the long ending: Czech `studentský` is `studjentskij` (§3.8);
/// - Polish and Belarusian `y` for `i` in an international suffix after `t d r`:
///   `absolutyzm`, `krytyka`; the word needs a vowel before it (`styczny` is from `tyk-`), and
///   `real_y` says that East Slavic or an inherited root shows a `y` of its own;
/// - a verb in a vowel and `-itj`: the `j` of the stem is heard, `svoj` gives `prisvojitj`.
pub fn lawful_spelling(word: String, pos: &str, real_y: bool) -> String {
    const VOWELS: [char; 6] = ['a', 'e', 'i', 'o', 'u', 'y'];
    // No word begins with `y`: `йети` is `jeti`, Ukrainian `индик` is `indik`.
    let mut word = match word.strip_prefix(['y', 'Y']) {
        Some(rest) if rest.starts_with(VOWELS) => {
            format!("{}{rest}", if word.starts_with('Y') { "J" } else { "j" })
        }
        Some(rest) if rest.len() > 1 && !word.starts_with("yj") => {
            format!("{}{rest}", if word.starts_with('Y') { "I" } else { "i" })
        }
        _ => word,
    };
    word = hard_latin_l(loan_au(word));
    word = with_soft_seams(word, pos);
    if pos == "noun" {
        word = with_ok(word);
    }
    // `c` is hard or soft by its place, and `e` after it is `je` as after every consonant but a
    // hush: Polish `proces` is `procjes`, like `cjelj` and `cjentr`.
    word = word.replace("ce", "cje").replace("Ce", "Cje");
    word = word.replace("he", "hje").replace("He", "Hje");
    word = without_stray_sign(&word);
    if !real_y {
        for (from, to) in [
            ("yzm", "izm"),
            ("ystyc", "istic"),
            ("ystyk", "istik"),
            ("ystka", "istka"),
            ("ysta'", "ista'"),
            ("yczn", "iczn"),
            ("ystovsk", "istovsk"),
            ("ystostv", "istostv"),
            ("yka", "ika"),
        ] {
            let Some(at) = word.rfind(from) else { continue };
            let (head, tail) = word.split_at(at);
            if (from != "yka" || tail == from)
                && head.ends_with(['t', 'd', 'r'])
                && head.contains(VOWELS)
            {
                word = format!("{head}{to}{}", tail.strip_prefix(from).unwrap_or(""));
            }
        }
    }
    if pos == "adj"
        && let Some(stem) = word.strip_suffix("yj")
        && stem.ends_with(['k', 'g', 'h'])
    {
        return format!("{stem}ij");
    }
    if pos == "verb"
        && let Some((stem, tail)) = ["itj", "itj'", "itjsja"]
            .iter()
            .find_map(|tail| Some((word.strip_suffix(tail)?, tail)))
        && stem.ends_with(VOWELS)
    {
        return format!("{stem}j{tail}");
    }
    word
}

/// A passive participle has one `n` in every form (§7.12): Russian `ожиданный` and
/// `согласованность` are `ozzidanyj`, `soglasovanostj'` because the verbs `ozzidatj` and
/// `soglasovatj` stand. `vojennyj` comes from no verb, and in `korjennyj`, `bannyj` the first `n`
/// is the noun's own (`korjenj`, `banja`) and the second one is the suffix: they keep both.
pub fn participle_with_one_n(
    word: &str,
    is_verb: impl Fn(&str) -> bool,
    is_noun: impl Fn(&str) -> bool,
) -> Option<String> {
    let (stem, tail) = ["nyj", "nostj'", "nostj", "nje", "no"]
        .iter()
        .find_map(|tail| Some((word.strip_suffix(tail)?, *tail)))?;
    if !stem.ends_with('n') {
        return None;
    }
    let low = stem.to_lowercase();
    if ["", "a", "ja", "o", "j", "j'"]
        .iter()
        .any(|end| is_noun(&format!("{low}{end}")))
    {
        return None;
    }
    let verb = |infinitive: &str| {
        let bare = infinitive.strip_prefix("nje").unwrap_or(infinitive);
        [infinitive, bare].iter().any(|verb| {
            ["", "'", "sja"]
                .iter()
                .any(|end| is_verb(&format!("{verb}{end}")))
        })
    };
    let participle = if let Some(theme) = low.strip_suffix("an") {
        verb(&format!("{theme}atj"))
    } else {
        // `-jen-` softens the consonant of the verb: `ljubljen` from `ljubitj`. The `j` may be
        // the verb's own: `rozdvojen` from `rozdvojitj`.
        let softened = [
            ("bl", "b"),
            ("pl", "p"),
            ("vl", "v"),
            ("ml", "m"),
            ("fl", "f"),
            ("szcz", "st"),
            ("szcz", "t"),
            ("zzd", "d"),
            ("zz", "d"),
            ("zz", "z"),
            ("sz", "s"),
            ("cz", "t"),
            ("tcz", "t"),
        ];
        let roots = [low.strip_suffix("jen"), low.strip_suffix("en")];
        roots.into_iter().flatten().any(|root| {
            let plain = softened
                .iter()
                .filter_map(|(soft, hard)| Some(format!("{}{hard}", root.strip_suffix(soft)?)));
            std::iter::once(root.to_owned())
                .chain(plain)
                .any(|root| verb(&format!("{root}itj")) || verb(&format!("{root}jetj")))
        })
    };
    participle.then(|| format!("{}{tail}", stem.strip_suffix('n').unwrap_or(stem)))
}

/// The long form of an adjective whose last vowel is an old jer: `siljen` gives `siljnyj`,
/// `krajen` gives `krajnyj`, `sladok` gives `sladkij`. The suffix is `*-ьn-` or `*-ъk-`, and
/// the front jer softens `l`.
pub fn long_stem(word: String) -> String {
    if let Some(stem) = ["ok", "ak"].iter().find_map(|e| word.strip_suffix(e)) {
        return format!("{stem}kij");
    }
    let Some(stem) = ["jen", "en", "an"]
        .iter()
        .find_map(|e| word.strip_suffix(e))
    else {
        return word;
    };
    let glide = if stem.ends_with(['a', 'e', 'i', 'o', 'u', 'y']) {
        "j"
    } else {
        ""
    };
    let stem = ruthenian_orthography::before_jer(&format!("{stem}{glide}"), "nyj");
    format!("{stem}nyj")
}

/// Restore the stem velar of an infinitive that a sister language fused.
///
/// Russian `печь` and `мочь` (`-czj`) hide the `k` and `g` that `пеку` and
/// `могу` show; the Ruthenian infinitive keeps them (§7.3: `pjekti`, `mogti`).
/// The page's own inflected forms decide; without one the spelling stays. The
/// velar may stand before a suffix (`pomaknem`, `zapobiegnę`).
///
/// Serbo-Croatian fused the prefixed verb `go` the same way, and its forms show
/// a dental instead: `podići` is `podoidti` by `podiđem`, `podigti` by `podignem`.
pub fn restore_velar_infinitive<'a>(
    lang: &str,
    infinitive: &str,
    forms: impl IntoIterator<Item = &'a str>,
) -> String {
    let (base, reflexive) = infinitive
        .strip_suffix("sja")
        .map_or((infinitive, ""), |base| (base, "sja"));
    let Some(stem) = base.strip_suffix("czj") else {
        return infinitive.to_owned();
    };
    let skeleton = consonant_skeleton(stem);
    let ending = forms.into_iter().find_map(|form| {
        let form = slavic_ortho_to_ruthenian(lang, form);
        let form = form
            .strip_suffix("sja")
            .or_else(|| form.strip_suffix("sj"))
            .unwrap_or(&form);
        match consonant_skeleton(form)
            .strip_prefix(skeleton.as_str())?
            .chars()
            .next()?
        {
            'k' => Some("kti"),
            'g' | 'h' => Some("gti"),
            'd' if lang == "sh" => Some("idti"),
            _ => None,
        }
    });
    match ending {
        Some("idti") => {
            let prefix = stem.strip_suffix('i').unwrap_or(stem);
            // `izaći` has the linking vowel of `izoidti` as `a`.
            let prefix = ["iz", "raz", "uz", "od", "ob", "pod", "nad"]
                .into_iter()
                .find(|p| prefix.strip_suffix('a') == Some(p))
                .unwrap_or(prefix);
            let prefix = if prefix == "raz" { "roz" } else { prefix };
            format!("{}{reflexive}", slovnik_ling::attach_prefix(prefix, "idti"))
        }
        Some(ending) => format!("{stem}{ending}{reflexive}"),
        None => infinitive.to_owned(),
    }
}

/// Restore the root an infinitive in `-sti` hides (§7.3), from the page's own present: `грести`,
/// `гребу` is `grjebsti`, `брести`, `бреду` is `brjedsti`. `нести`, `несу` hides nothing.
pub fn restore_root_before_sti<'a>(
    lang: &str,
    infinitive: &str,
    presents: impl IntoIterator<Item = &'a str>,
) -> String {
    let (base, reflexive) = infinitive
        .strip_suffix("sja")
        .map_or((infinitive, ""), |base| (base, "sja"));
    let Some(root) = base.strip_suffix("sti") else {
        return infinitive.to_owned();
    };
    if root.ends_with(['d', 't', 'b', 'p']) {
        return infinitive.to_owned();
    }
    let skeleton = consonant_skeleton(root);
    let last = presents.into_iter().find_map(|form| {
        let form = slavic_ortho_to_ruthenian(lang, form);
        if form
            .strip_prefix(root)
            .is_some_and(|rest| rest.starts_with("st"))
        {
            return Some("st");
        }
        match consonant_skeleton(&form)
            .strip_prefix(skeleton.as_str())?
            .chars()
            .next()?
        {
            'd' => Some("d"),
            't' => Some("t"),
            'b' => Some("b"),
            'p' => Some("p"),
            _ => None,
        }
    });
    match last {
        Some(last) => {
            let own = ruthenian_core::verb::citation(&format!("{root}{last}"));
            format!("{own}{reflexive}")
        }
        None => infinitive.to_owned(),
    }
}

/// Consonant skeleton of a Ruthenian ASCII word, one symbol per consonant
/// phoneme (digraphs folded), ignoring vowels, `j` and the soft sign.
fn consonant_skeleton(word: &str) -> String {
    word.to_ascii_lowercase()
        .replace("szcz", "S")
        .replace("cz", "C")
        .replace("sz", "S")
        .replace("zz", "Z")
        .chars()
        .filter(|c| c.is_ascii_alphabetic() && !"aeiouyj".contains(*c))
        .collect()
}

/// Do two Ruthenian spellings have the same consonants, in order? Vowels, `j`
/// and the citation mark are ignored, and `g`/`h` and Belarusian `dz` folded,
/// as the regular differences between the Slavic languages are vocalic.
///
/// This is how a word is told from the others of its family: etymology trees
/// list Czech `hlavička` and `hlavolam` under `*golva`, but only `hlava` is its
/// reflex, and a reflex never gains or loses a consonant.
pub fn same_consonants(a: &str, b: &str) -> bool {
    // A vowel prefix adds no consonant (`opisatj` is not `pisatj`), so the two
    // must also agree on beginning with a vowel.
    let vowel_initial = |w: &str| {
        w.trim_start_matches(['j', 'J'])
            .chars()
            .next()
            .is_some_and(|c| "aeiouy".contains(c.to_ascii_lowercase()))
    };
    consonants(a) == consonants(b) && vowel_initial(a) == vowel_initial(b)
}

/// No Slavic word begins with `a`, and no `β` stands before a voiceless sound: `автор` has the `au`
/// of its donor. `Авраам` can have a `β`.
pub fn loan_au(word: String) -> String {
    for (read, own) in [("av", "au"), ("Av", "Au")] {
        if let Some(rest) = word.strip_prefix(read)
            && rest.starts_with(['c', 'f', 'h', 'k', 'p', 's', 't'])
        {
            return format!("{own}{rest}");
        }
    }
    word
}

/// The laws of soft seams hold in a word of any origin: `o` of the suffix `-ov-` is `e` after a soft
/// consonant (`nuljevyj`), Greek `ἀντι-` has its `i`, and an adjective drops `j` after a hush as a
/// noun does: `nasz`, `godzz`.
fn with_soft_seams(word: String, pos: &str) -> String {
    let word = match word
        .strip_prefix("anty")
        .or_else(|| word.strip_prefix("Anty"))
    {
        Some(rest) => format!("{}nti{rest}", if word.starts_with('A') { "A" } else { "a" }),
        None => word,
    };
    if pos == "adj"
        && let Some(stem) = word.strip_suffix('j')
        && ["cz", "sz", "zz"].iter().any(|hush| stem.ends_with(hush))
    {
        return stem.to_owned();
    }
    if pos == "verb" {
        return word;
    }
    const TAILS: [&str; 14] = [
        "yj", "y", "ka", "jec", "anin", "janin", "skij", "o", "ostj", "nik", "ina", "nja", "ica",
        "",
    ];
    TAILS
        .iter()
        .find_map(|tail| {
            let stem = word
                .trim_end_matches('\'')
                .strip_suffix(tail)?
                .strip_suffix("jov")?;
            let mark = if word.ends_with('\'') { "'" } else { "" };
            (stem.len() > 1 && !stem.ends_with(['a', 'e', 'i', 'o', 'u', 'y']))
                .then(|| format!("{stem}jev{tail}{mark}"))
        })
        .unwrap_or(word)
}

/// The sign `'` inside a word stands before `j` with a vowel (`ob'jasnitj`) or keeps two letters from
/// being read as one (`bjez'zakonnica`). Anywhere else it says nothing: `polukoljcje`, `prosjba`.
fn without_stray_sign(word: &str) -> String {
    // `*-unьja` is `-unija` as `*sǫdьja` is `sudija`, and after `j` a vowel needs no sign.
    let mut word = word.replace("j'j", "ij");
    for vowel in ['a', 'e', 'i', 'o', 'u', 'y'] {
        word = word.replace(&format!("j'{vowel}"), &format!("j{vowel}"));
    }
    let mut out = String::with_capacity(word.len());
    let mut rest = word.as_str();
    while let Some((head, tail)) = rest.split_once('\'') {
        out.push_str(head);
        let glide = tail
            .strip_prefix('j')
            .is_some_and(|after| after.starts_with(['a', 'e', 'i', 'o', 'u', 'y']))
            && !out.ends_with(['j', 'a', 'e', 'i', 'o', 'u', 'y']);
        let digraph = tail.starts_with('z') && out.ends_with(['z', 's', 'c'])
            || tail.starts_with("cz") && out.ends_with("sz");
        // A final sign is the mark of the citation, and a phrase has several words.
        let last = tail.is_empty() || tail.starts_with([' ', '-', '\'']);
        if glide || digraph || last {
            out.push('\'');
        }
        rest = tail;
    }
    out.push_str(rest);
    out
}

/// A loan has `j` after its consonant, no syllable: `компьютер` is `kompjutjer`. In a Slavic word
/// `ью` stands before an ending or `щ` (`пьющий`, `pijuszczij`), and in the roots of `вить`, `лить`
/// (`вьюга`). `sources` are the attested words.
pub fn with_loan_ju<'a>(word: &str, mut sources: impl Iterator<Item = &'a str>) -> Option<String> {
    const AFTER: [char; 11] = ['т', 'р', 'з', 'ч', 'л', 'с', 'н', 'к', 'м', 'г', 'п'];
    let is_loan = |source: &str| {
        ["ью", "'ю", "’ю"].iter().any(|sign| {
            source
                .split(sign)
                .skip(1)
                .any(|rest| rest.starts_with(AFTER))
        })
    };
    let (head, tail) = word.split_once("iju")?;
    (!head.is_empty()
        && !head
            .to_lowercase()
            .ends_with(['a', 'e', 'i', 'o', 'u', 'y', 'j', 'v', 'l'])
        && sources.any(is_loan))
    .then(|| format!("{head}ju{tail}"))
}

/// Latin `l` is hard before the `a` of `-lat-` and `-ular-`, as in `kompilacija` and `ablativ`:
/// Russian writes `ля` there for want of a sign.
fn hard_latin_l(word: String) -> String {
    [
        ("ljacij", "lacij"),
        ("ljator", "lator"),
        ("ljativ", "lativ"),
        ("uljarn", "ularn"),
    ]
    .into_iter()
    .fold(word, |word, (read, own)| word.replace(read, own))
}

/// The prefix `*sъ-` is `s-` before a voiced sound too: `*sъblaznь` is `sblaznj'`. In `*sъdorvъ`
/// nobody sees a prefix: `is_root` tells whether another word begins with the rest.
pub fn lawful_s_prefix(word: &str, etymon: &str, is_root: impl Fn(&str) -> bool) -> Option<String> {
    let rest = word.strip_prefix('z')?;
    let root: String = etymon.strip_prefix("*sъ")?.chars().take(4).collect();
    (rest.starts_with(['b', 'd', 'g']) && root.chars().count() == 4 && is_root(&root))
        .then(|| format!("s{rest}"))
}

/// A labial of a verb in `-itj` takes `l` before `-jen-`, as in its participle: `ustavljenije`
/// from `ustavitj`; `tjerpjenije` is from `tjerpjetj`.
pub fn with_labial_l(word: &str, is_verb: impl Fn(&str) -> bool) -> Option<String> {
    [
        "jenije", "jenyj", "jeni", "jenostj'", "jenostj", "jeno", "jenje",
    ]
    .iter()
    .find_map(|end| {
        let stem = word.strip_suffix(end)?;
        let low = stem.to_lowercase();
        // `njetrafljenyj` is from `trafitj`.
        let low = low.strip_prefix("nje").unwrap_or(&low);
        (stem.ends_with(['b', 'p', 'v', 'm', 'f'])
            && is_verb(&format!("{low}itj"))
            && !is_verb(&format!("{low}jetj")))
        .then(|| format!("{stem}l{end}"))
    })
}

/// A word made from a verb in `-titj`, `-ditj` has the sound of its present in full: `platczu`,
/// `doplatczivatj`; `sadzzu`, `usadzzivatj`. Russian writes `ч`, `ж`. Another base in the same
/// letters leaves it undecided: `muczenije` is from `muczitj`. `is_prefixed` tells whether a verb is
/// an inherited one under a prefix: `zakaczatj` follows `kaczatj`, `spoczivatj` `poczivatj`.
pub fn with_full_iotation(
    word: &str,
    is_verb: impl Fn(&str) -> bool,
    is_prefixed: impl Fn(&str) -> bool,
) -> Option<String> {
    const TAILS: [&str; 6] = ["atj", "ivatj", "atjsja", "ivatjsja", "enije", "enyj"];
    [
        (
            "cz",
            "titj",
            "tcz",
            ["czitj", "katj", "czatj'", "kitj", "kti"],
        ),
        (
            "zz",
            "ditj",
            "dzz",
            ["zzitj", "gatj", "zitj", "zatj", "gti"],
        ),
    ]
    .into_iter()
    .find_map(|(soft, base, full, others)| {
        TAILS.iter().find_map(|tail| {
            let stem = word.strip_suffix(tail)?.strip_suffix(soft)?;
            let low = stem.to_lowercase();
            let is = |end: &str| is_verb(&format!("{low}{end}"));
            let hard = !low.ends_with(['s', 't', 'd', 'z', 'c']);
            let inherited = ["atj", "ivatj"]
                .iter()
                .any(|end| is_prefixed(&format!("{low}{soft}{end}")));
            (hard && is(base) && !inherited && !others.into_iter().any(is))
                .then(|| format!("{stem}{full}{tail}"))
        })
    })
}

/// Polish `-iony`, `-lony` of a verb in `-itj` is the participle in `-jen-`: `utulony` from
/// `utulić` is `utuljenyj`.
pub fn with_participle_jen(word: &str, is_verb: impl Fn(&str) -> bool) -> Option<String> {
    ["onyj", "ono", "onostj'", "onostj"].iter().find_map(|end| {
        let stem = word.strip_suffix(end)?;
        let stem = match stem.strip_suffix('j') {
            Some(soft) => soft,
            None => Some(stem).filter(|stem| stem.ends_with('l'))?,
        };
        let low = stem.to_lowercase();
        let bare = low.strip_prefix("nje").unwrap_or(&low);
        let rest = end.strip_prefix('o')?;
        (is_verb(&format!("{low}itj")) || is_verb(&format!("{bare}itj")))
            .then(|| format!("{stem}je{rest}"))
    })
}

/// The suffix `-ok` after a hushing sound: Russian writes `ек` without stress (`цветочек`) and
/// `ок` with it (`петушок`).
pub fn with_ok(word: String) -> String {
    let hush = ["cz", "sz"].into_iter().find(|hush| {
        word.strip_suffix("ek")
            .and_then(|stem| stem.strip_suffix(hush))
            .is_some_and(|stem| stem.ends_with(['a', 'e', 'i', 'o', 'u', 'y']))
    });
    match word.strip_suffix("ek").filter(|_| hush.is_some()) {
        Some(stem) => format!("{stem}ok"),
        None => word,
    }
}

/// A verb with a present in `-uj-` is cited with `-ova-`, which shows it, after a soft sound too:
/// `vojovatj`, `vojujet`; `noczovatj`, `pljovatj`. After `c` stands no `j`: `tancovatj`.
pub fn verbal_ova(word: &str) -> String {
    // Belarusian writes the unstressed `-ова-` as `-ава-`: `шанаваць`, `шануе`.
    for (end, own) in [
        ("evatj", "ovatj"),
        ("evatjsja", "ovatjsja"),
        ("avatj", "ovatj"),
        ("avatjsja", "ovatjsja"),
    ] {
        if let Some(stem) = word.strip_suffix(end) {
            let stem = match stem.strip_suffix('j') {
                Some(hard) if hard.ends_with('c') => hard,
                _ => stem,
            };
            return format!("{stem}{own}");
        }
    }
    // `*žьvati`, `*žujetь` lost its jer: `zzovatj`, `zzujet`.
    match word.strip_suffix("vatj") {
        Some(stem) if !stem.is_empty() && !stem.ends_with(['a', 'e', 'i', 'o', 'u', 'y']) => {
            format!("{stem}ovatj")
        }
        _ => word.to_owned(),
    }
}

/// A word made from a verb with a present in `-uj-` keeps the stem of that verb: beside
/// `tancovatj` `танцевальный` is `tancovaljnyj` and `завоёвывать` is `zavojovyvatj`. A compound
/// follows it too: `samobiczovanije`. `is_contracted` knows only the verbs of `verbal_ova`.
/// A plain verb goes first: `obljevatj`, "pour over", has its own `obljevanije`.
pub fn with_verbal_ova(
    word: &str,
    is_verb: impl Fn(&str) -> bool,
    is_contracted: impl Fn(&str) -> bool,
) -> Option<String> {
    const AFTER_STEM: [&str; 6] = ["nn", "nyj", "nost", "nije", "lj", "tjelj"];
    word.match_indices("eva")
        .chain(word.match_indices("evyva"))
        .find_map(|(at, seam)| {
            let rest = word.get(at + seam.len()..)?;
            let agent = ["cz", "czka"].contains(&rest);
            if seam == "eva" && !agent && !AFTER_STEM.iter().any(|tail| rest.starts_with(tail)) {
                return None;
            }
            let read = format!("{}evatj", word.get(..at)?);
            if is_verb(&read.to_lowercase()) {
                return None;
            }
            let own = verbal_ova(&read);
            let low = own.to_lowercase();
            let second = low
                .match_indices('o')
                .any(|(link, _)| link > 1 && low.get(link + 1..).is_some_and(&is_contracted));
            if !is_contracted(&low) && !second {
                return None;
            }
            let stem = own.strip_suffix("atj")?;
            Some(format!("{stem}{}{rest}", seam.strip_prefix("ev")?))
        })
}

/// The consonants of a Ruthenian spelling, one symbol each, as `same_consonants` compares them.
pub fn consonants(word: &str) -> String {
    // `печь` and `пекти` are one infinitive (§7.3).
    let fused = word
        .strip_suffix("kti")
        .or_else(|| word.strip_suffix("gti"))
        .map(|stem| format!("{stem}czj"))
        // `вести` and `vjedsti`, `грести`, `гребти` and `grjebsti` too.
        .or_else(|| {
            let (base, tail) = match word.strip_suffix("sja") {
                Some(base) => (base, "sja"),
                None => (word, ""),
            };
            let stem = base.strip_suffix("ti")?;
            let stem = stem.strip_suffix('s').unwrap_or(stem);
            let root = ["st", "d", "t", "b", "p"]
                .iter()
                .find_map(|last| stem.strip_suffix(last))?;
            Some(format!("{root}sti{tail}"))
        });
    consonant_skeleton(fused.as_deref().unwrap_or(word))
        .replace("dz", "d")
        .replace('h', "g")
}

/// Can the adapted classical etymon stand for the word? It must show every consonant of the word:
/// `грамота` is not `γράμμα`, `климат` is not `κλίμα`, and each keeps its own stem. The
/// regular choices of the borrowing languages are one sound here: `θ` is `f` or `t`, `s` is
/// `s` or `z`, `κ` is `k` or `c`, `β` is `b` or `v`, `au` is `av`, and an initial `h` may fall.
pub fn same_loan_consonants(a: &str, b: &str) -> bool {
    loan_consonants(a) == loan_consonants(b)
}

fn loan_consonants(word: &str) -> String {
    let word = word
        .to_ascii_lowercase()
        .replace("au", "av")
        .replace("eu", "ev");
    let mut out: Vec<char> = consonants(&word)
        .trim_start_matches('g')
        .chars()
        .map(|c| match c {
            'f' => 't',
            'z' | 'S' => 's',
            'c' => 'k',
            'b' => 'v',
            _ => c,
        })
        .collect();
    out.dedup();
    out.into_iter().collect()
}

/// Latin and Greek do not say whether `l` is soft; East Slavic does. A loan whose own East Slavic
/// spelling differs from it in nothing else takes that spelling: `modul`, `модуль` give
/// `modulj`. Where the East Slavic languages disagree, most of them decide, then the first.
pub(crate) fn east_slavic_l<'a>(
    word: &str,
    east: impl IntoIterator<Item = (&'a str, &'a str)>,
) -> Option<String> {
    let fold = |w: &str| {
        let bare = w.trim_end_matches('\'');
        bare.to_lowercase().replace("lj", "l")
    };
    let mut votes: Vec<(String, usize)> = Vec::new();
    for (lang, source) in east {
        let spelled = slavic_ortho_to_ruthenian(lang, source).to_lowercase();
        if fold(&spelled) != fold(word) {
            continue;
        }
        match votes.iter_mut().find(|(w, _)| *w == spelled) {
            Some((_, n)) => *n += 1,
            None => votes.push((spelled, 1)),
        }
    }
    let most = votes.iter().map(|(_, n)| *n).max()?;
    let (spelled, _) = votes.into_iter().find(|(_, n)| *n == most)?;
    let own = word.trim_end_matches('\'');
    let same = own.to_lowercase() == spelled.trim_end_matches('\'');
    let upper = own.starts_with(|c: char| c.is_ascii_uppercase());
    (!same).then(|| {
        let mut chars = spelled.chars();
        match chars.next().filter(|_| upper) {
            Some(first) => format!("{}{}", first.to_ascii_uppercase(), chars.as_str()),
            None => spelled,
        }
    })
}

/// What stays of a loan when the spelling habits of its borrowers are folded: `film` and `filjm`,
/// `bejzbol` and `bejsbol` have one shape.
pub fn loan_shape(word: &str) -> String {
    let vowels = word.to_ascii_lowercase().replace('y', "i");
    let vowels: String = vowels.chars().filter(|c| "aeiou".contains(*c)).collect();
    format!("{}/{vowels}", loan_consonants(word))
}

/// Layer 5 cognate-aligned fallback: a lemma that aligns with a cognate through
/// an English translation takes its evidence from both spellings:
/// 1. Yat (`*ě`: RU `е` vs UK `і`) is `je` in roots (§2.6), so the Russian
///    spelling gives the form and the Ukrainian spelling joins it;
/// 2. A Polish nasal vowel (`ą`/`ę`) is noted in the provenance.
///
/// `base` is the word's own Ruthenian spelling.
/// Returns `(ruthenian_form, was_aligned, steps)`.
pub fn cognate_aligned_fallback(
    lang: &str,
    pos: &str,
    word: &str,
    base: String,
    aligned_cognates: &BTreeMap<String, Vec<String>>,
) -> (String, bool, Vec<String>) {
    let mut steps = vec![format!("ortho({lang}): {word} -> {base}")];
    let cognates = |lang: &str| aligned_cognates.get(lang).into_iter().flatten();

    if lang == "ru" {
        for uk_word in cognates("uk") {
            let uk_qru = lemma_ortho("uk", uk_word, pos);
            if is_yat_pair(&base, &uk_qru) {
                steps.push(format!(
                    "cognate_align(ru+uk yat): uk:{uk_word}({uk_qru}) -> {base}"
                ));
                return (base, true, steps);
            }
        }
        for pl_word in cognates("pl") {
            if pl_word.contains(['ą', 'ę']) {
                steps.push(format!("cognate_align(ru+pl nasal evidence): pl:{pl_word}"));
                return (base, true, steps);
            }
        }
    }
    if lang == "uk" {
        for ru_word in cognates("ru") {
            let ru_qru = lemma_ortho("ru", ru_word, pos);
            if is_yat_pair(&ru_qru, &base) {
                steps.push(format!(
                    "cognate_align(uk+ru yat): {base} + ru:{ru_word} -> {ru_qru}"
                ));
                return (ru_qru, true, steps);
            }
        }
    }

    (base, false, steps)
}

/// Whether a Russian and a Ukrainian spelling of one word differ solely by
/// `je`/`e` ↔ `i`: the two reflexes of yat `*ě` (RU `ljes`, UK `lis`; §2.6).
/// The Russian side is then the Ruthenian root vocalism.
fn is_yat_pair(ru_qru: &str, uk_qru: &str) -> bool {
    let flat = ru_qru.replace("je", "i").replace('e', "i");
    flat != ru_qru
        && uk_qru.contains('i')
        && consonants(ru_qru) == consonants(uk_qru)
        && slovnik_phonology::levenshtein_chars(&flat, uk_qru) <= 1
}

#[cfg(test)]
mod tests {
    use super::{loan_shape, same_consonants, same_loan_consonants, slavic_ortho_to_ruthenian};

    #[test]
    fn a_source_spelling_does_not_outlive_its_language() {
        for (real_y, pos, word, lawful) in [
            (false, "adj", "studjentskyj", "studjentskij"),
            (true, "noun", "proces", "procjes"),
            (true, "noun", "indjeks", "indjeks"),
            (true, "noun", "yndik", "indik"),
            (false, "noun", "absolutyzm", "absolutizm"),
            (false, "adj", "statystycznyj", "statisticznyj"),
            (false, "adj", "stycznyj", "stycznyj"),
            (true, "noun", "motyka", "motyka"),
            (true, "verb", "prisvoitj", "prisvojitj"),
            (true, "verb", "doitjsja", "dojitjsja"),
        ] {
            let spelled = super::lawful_spelling(word.to_owned(), pos, real_y);
            assert_eq!(spelled, lawful);
        }
    }

    #[test]
    fn a_participle_has_one_n() {
        let verbs = [
            "ozzidatj",
            "soglasovatj",
            "rozdjelitj",
            "ljubitj",
            "povysitj",
            "koritj",
            "rozdvojitj",
        ];
        for (word, one) in [
            ("njeozzidannyj", Some("njeozzidanyj")),
            ("soglasovannostj'", Some("soglasovanostj'")),
            ("rozdjeljennyj", Some("rozdjeljenyj")),
            ("ljubljennyj", Some("ljubljenyj")),
            ("povyszenno", Some("povyszeno")),
            ("rozdvojennyj", Some("rozdvojenyj")),
            ("vojennyj", None),
            ("strannyj", None),
            ("korjennyj", None),
            ("dobryj", None),
        ] {
            let found = super::participle_with_one_n(
                word,
                |verb| verbs.contains(&verb),
                |noun| noun == "korjenj",
            );
            assert_eq!(found.as_deref(), one, "{word}");
        }
    }

    #[test]
    fn a_fallen_jer_leaves_the_long_stem() {
        for (short, long) in [
            ("siljen", "siljnyj"),
            ("krajen", "krajnyj"),
            ("opasan", "opasnyj"),
            ("sladok", "sladkij"),
            ("moralan", "moraljnyj"),
        ] {
            assert_eq!(super::long_stem(short.to_owned()), long);
        }
    }

    #[test]
    fn borrowers_spell_one_loan_in_one_shape() {
        assert_eq!(loan_shape("film"), loan_shape("filjm"));
        assert_eq!(loan_shape("bjejzbol"), loan_shape("bjejsbol"));
        assert_ne!(loan_shape("rolj'"), loan_shape("rolja"));
        assert_ne!(loan_shape("bar"), loan_shape("bor"));
    }

    #[test]
    fn east_slavic_decides_the_softness_of_l_in_a_loan() {
        use super::east_slavic_l;
        let l =
            |word, east: &[(&'static str, &'static str)]| east_slavic_l(word, east.iter().copied());
        assert_eq!(l("alkohol", &[("ru", "алкоголь")]), None);
        assert_eq!(
            l("evolucija", &[("ru", "эволюция")]).as_deref(),
            Some("evoljucija")
        );
        assert_eq!(l("modul", &[("ru", "модуль")]).as_deref(), Some("modulj"));
        assert_eq!(
            l("Simulant", &[("uk", "симулянт")]).as_deref(),
            Some("Simuljant")
        );
        assert_eq!(l("filosof", &[("ru", "философ")]), None);
        assert_eq!(l("modul", &[("ru", "лампа")]), None);
        assert_eq!(l("sjehatj", &[("ru", "съехать")]), None);
    }

    #[test]
    fn an_etymon_shows_every_consonant_of_its_loan() {
        for (word, etymon, same) in [
            ("cjentr", "cjentr", true),
            ("avtor", "autor", true),
            ("filosofija", "filozofija", true),
            ("istorija", "historija", true),
            ("biblija", "vivlija", true),
            ("gramota", "grama", false),
            ("klimat", "klima", false),
            ("kuharj", "kok", false),
        ] {
            assert_eq!(same_loan_consonants(word, etymon), same, "{word}");
        }
    }

    #[test]
    fn fused_velar_infinitives_take_the_consonant_of_their_forms() {
        for (lang, word, forms, expected) in [
            ("ru", "печь", vec!["печёт", "пеку"], "pjekti"),
            ("ru", "жечь", vec!["жгу"], "zzjegti"),
            ("ru", "увлечься", vec!["увлекусь"], "uvljektisja"),
            ("pl", "móc", vec!["może", "mogę"], "mogti"),
            ("cs", "moct", vec!["mohu"], "mogti"),
            ("uk", "пекти", vec![], "pjekti"),
            ("ru", "печь", vec!["печёт"], "pjeczj"),
            ("sh", "pomaći", vec!["pomaknuti"], "pomakti"),
            ("pl", "zapobiec", vec!["zapobiegnę"], "zapobjegti"),
            ("sh", "podići", vec!["podignem"], "podigti"),
            ("sh", "podići", vec!["podiđem"], "podoidti"),
            ("sh", "izaći", vec!["izađem"], "izoidti"),
            ("sh", "ići", vec!["iđem"], "idti"),
            ("sh", "doći", vec!["dođem"], "doidti"),
            ("ru", "читать", vec!["читаю"], "czitatj"),
        ] {
            let base = super::lemma_ortho(lang, word, "verb");
            let restored = super::restore_velar_infinitive(lang, &base, forms);
            assert_eq!(
                restored,
                super::sanitize_to_ruthenian_ascii(expected),
                "{word}"
            );
        }
        assert!(same_consonants("pjeczj", "pjekti"));
        assert!(!same_consonants("pjetj", "pjekti"));
    }

    #[test]
    fn the_ending_of_a_noun_says_its_gender() {
        use crate::raw::GrammaticalHints;
        let cite = |word: &str, gender: char, plural_only: u32, stem: Option<&str>| {
            let hints = GrammaticalHints {
                masculine: u32::from(gender == 'm'),
                feminine: u32::from(gender == 'f'),
                neuter: u32::from(gender == 'n'),
                plural_only,
                stem: stem.map(str::to_owned),
                ..GrammaticalHints::default()
            };
            super::apply_section_2_1_citation_form(word, "noun", &hints)
        };
        for (word, gender, plural, stem, cited) in [
            ("znamja", 'n', 0, Some("znamjen"), "znamjeno"),
            ("znamja", 'n', 0, None, "znamjeno"),
            ("vorota", 'n', 1, None, "voroto"),
            ("kamjenja", 'n', 0, None, "kamjenje"),
            ("vogliszcza", 'n', 1, None, "vogliszcze"),
            ("nozznicy", 'f', 1, None, "nozznica"),
            ("sani", 'f', 1, None, "sanj'"),
            ("tjeljepatie", 'f', 0, None, "tjeljepatija"),
            ("aorte", 'f', 0, None, "aorta"),
            ("czasy", 'm', 1, None, "czas"),
            ("vjerszky", 'm', 1, None, "vjerszok"),
            ("hjelsinki", 'm', 0, None, "hjelsinki'"),
            ("vojevoda", 'm', 0, None, "vojevoda'"),
            ("batko", 'm', 0, None, "batko'"),
            ("starszi", 'm', 0, None, "starszij"),
            ("slovo", 'n', 0, None, "slovo"),
            ("notczj", 'f', 0, None, "notczj'"),
        ] {
            assert_eq!(cite(word, gender, plural, stem), cited, "{word}");
        }
    }

    #[test]
    fn only_direct_reflexes_join_a_root_entry() {
        // The same word in another language, across pleophony / yat / g~h.
        for (lang, word) in [
            ("ru", "голова"),
            ("uk", "голова"),
            ("pl", "głowa"),
            ("cs", "hlava"),
            ("bg", "глава"),
        ] {
            let adapted = slavic_ortho_to_ruthenian(lang, word);
            assert!(
                same_consonants(&adapted, "golova"),
                "{lang} {word} -> {adapted}"
            );
        }
        assert!(same_consonants(
            &slavic_ortho_to_ruthenian("ru", "хлеб"),
            "hljeb"
        ));
        // Members of the word family are not reflexes of the root.
        for (lang, word) in [
            ("cs", "hlavička"),
            ("cs", "hlavolam"),
            ("cs", "dvouhlavý"),
            ("pl", "ogłowa"),
            ("pl", "głowić"),
            ("ru", "головка"),
            ("bg", "главоболие"),
        ] {
            let adapted = slavic_ortho_to_ruthenian(lang, word);
            assert!(
                !same_consonants(&adapted, "golova"),
                "{lang} {word} -> {adapted}"
            );
        }
    }

    #[test]
    fn a_word_keeps_the_ova_of_its_verb() {
        let verbs = ["tancovatj", "zavojovatj", "biczovatj", "noczovatj"];
        for (word, lawful) in [
            ("tancjevaljnyj", Some("tancovaljnyj")),
            ("Zavojevatjelj", Some("Zavojovatjelj")),
            ("zavojevannyj", Some("zavojovannyj")),
            ("zavojevyvatj", Some("zavojovyvatj")),
            ("napjevanije", None),
            ("samobiczevanije", Some("samobiczovanije")),
            ("krizzevaczkij", None),
            ("obljevanije", None),
            ("noczevka", None),
        ] {
            let found = super::with_verbal_ova(
                word,
                |verb| verb == "obljevatj",
                |verb| verbs.contains(&verb),
            );
            assert_eq!(found.as_deref(), lawful, "{word}");
        }
        assert_eq!(super::verbal_ova("zzvatj"), "zzovatj");
        assert_eq!(super::verbal_ova("vojovatj"), "vojovatj");
    }

    #[test]
    fn a_loan_keeps_au_and_a_diminutive_has_ok() {
        for (word, lawful) in [
            ("avtor", "autor"),
            ("Avraam", "Avraam"),
            ("izoljacija", "izolacija"),
            ("kompiljator", "kompilator"),
            ("nuljovka", "nuljevka"),
            ("polukolj'cje", "polukoljcje"),
            ("bjez'zakonnica", "bjez'zakonnica"),
            ("ob'jasnjenije", "ob'jasnjenije"),
            ("kostj'", "kostj'"),
            ("hesz", "hjesz"),
            ("Boltunj'ja", "Boltunija"),
            ("pid'j'om", "pid'jom"),
            ("antypatija", "antipatija"),
            ("cvjetoczek", "cvjetoczok"),
            ("czek", "czek"),
        ] {
            assert_eq!(
                super::lawful_spelling(word.to_owned(), "noun", true),
                lawful
            );
        }
    }

    #[test]
    fn a_labial_and_a_prefix_follow_their_laws() {
        let found = super::with_loan_ju("kompijutjer", ["компьютер"].into_iter());
        assert_eq!(found.as_deref(), Some("kompjutjer"));
        assert_eq!(
            super::with_loan_ju("njepijuszczij", ["непьющий"].into_iter()),
            None
        );
        assert_eq!(super::with_loan_ju("Vijun", ["вьюн"].into_iter()), None);
        let verbs = ["ustavitj", "tjerpjetj", "tjerpitj"];
        let is_verb = |verb: &str| verbs.contains(&verb);
        let found = super::with_labial_l("ustavjenije", is_verb);
        assert_eq!(found.as_deref(), Some("ustavljenije"));
        assert_eq!(super::with_labial_l("tjerpjenije", is_verb), None);
        let found = super::with_labial_l("njeustavjenyj", is_verb);
        assert_eq!(found.as_deref(), Some("njeustavljenyj"));
        let found = super::with_participle_jen("njeutulonyj", |verb| verb == "utulitj");
        assert_eq!(found.as_deref(), Some("njeutuljenyj"));
        assert_eq!(super::with_participle_jen("zjelonyj", |_| false), None);
        let verbs = ["doplatitj", "usaditj", "muczitj", "mutitj", "zakatitj"];
        let is_verb = |verb: &str| verbs.contains(&verb);
        for (word, lawful) in [
            ("doplaczivatj", Some("doplatczivatj")),
            ("usazzivatj", Some("usadzzivatj")),
            ("doplatczivatj", None),
            ("muczenije", None),
            ("zakaczatj", None),
        ] {
            let found = super::with_full_iotation(word, is_verb, |verb| verb == "zakaczatj");
            assert_eq!(found.as_deref(), lawful, "{word}");
        }
        let is_root = |root: &str| root == "blaz";
        let found = super::lawful_s_prefix("zblaznj'", "*sъblaznь", is_root);
        assert_eq!(found.as_deref(), Some("sblaznj'"));
        assert_eq!(super::lawful_s_prefix("zdorov", "*sъdorvъ", is_root), None);
    }
}
