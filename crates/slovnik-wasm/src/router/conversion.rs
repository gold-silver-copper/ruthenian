use super::{Response, json, morphology, ph};
use ruthenian_orthography::{self as ru, Cyrillic, Ruthenian};

pub(super) fn loan(
    lang: &str,
    lemma: &str,
    genitive: Option<&str>,
    ipa: Option<&str>,
    pos: &str,
) -> Response {
    let adaptation = ph::adopt(lang, lemma, genitive, ipa, pos)
        .ok_or_else(|| format!("no laws for this spelling: {lang}"))?;
    let word = &adaptation.ruthenian;
    let paradigm = match pos.split_whitespace().next().unwrap_or("noun") {
        "noun" | "name" => morphology::noun_table(word),
        "adj" | "adjective" => morphology::adj_table(word),
        // The phonological engine returns stems, not infinitives. Use the
        // productive -ovatj class unless the result is already an infinitive.
        "verb"
            if !word.trim_end_matches('\'').ends_with("tj")
                && !word.trim_end_matches('\'').ends_with("ti")
                && !word.trim_end_matches('\'').ends_with("czj") =>
        {
            morphology::verb_table(&format!("{word}ovatj"), None)
        }
        "verb" => morphology::verb_table(word, None),
        _ => return Err(format!("invalid loan pos: {pos}")),
    }?;
    Ok(json!({"adaptation":adaptation,"paradigm":paradigm}))
}

pub(super) fn ortho(script: &str, direction: &str, text: &str, mode: Option<&str>) -> Response {
    if !matches!(mode, None | Some("strict" | "mixed")) {
        return Err("expected strict or mixed mode".into());
    }
    let mut skipped = Vec::new();
    let mut strict_error = None;
    let (output, back) = match (script, direction) {
        ("ru", "to_qru") => {
            let out = match Cyrillic::parse(text) {
                Ok(c) => ru::to_latin(&c).as_str().to_owned(),
                Err(e) if mode == Some("strict") => return Err(e.to_string()),
                Err(e) => {
                    strict_error = Some(
                        json!({"offset":e.offset,"found":e.found,"kind":format!("{:?}",e.kind)}),
                    );
                    let (out, spans) = ru::to_latin_mixed(text);
                    skipped.extend(spans.iter().map(
                        |s| json!({"start":s.start,"end":s.end,"kind":format!("{:?}",s.kind)}),
                    ));
                    out
                }
            };
            let back = Ruthenian::parse(&out)
                .ok()
                .map(|r| ru::to_cyrillic(&r).as_str().to_owned());
            (out, back)
        }
        ("ru", "from_qru") => {
            let r = Ruthenian::parse(text).map_err(|e| e.to_string())?;
            let out = ru::to_cyrillic(&r);
            (
                out.as_str().to_owned(),
                Some(ru::to_latin(&out).as_str().to_owned()),
            )
        }
        ("uk", "to_qru") => {
            let r = ph::verify_uk_round_trip(text);
            (r.ruthenian, Some(r.round_tripped))
        }
        ("be", "to_qru") => {
            let r = ph::verify_be_round_trip(text);
            (r.ruthenian, Some(r.round_tripped))
        }
        ("uk", "from_qru") => {
            let out = ph::ruthenian_to_uk(text);
            let back = ph::uk_to_ruthenian(&out);
            (out, Some(back))
        }
        ("be", "from_qru") => {
            let out = ph::ruthenian_to_be(text);
            let back = ph::be_to_ruthenian(&out);
            (out, Some(back))
        }
        _ => return Err(format!("unsupported conversion: {script}/{direction}")),
    };
    Ok(
        json!({"output":output,"round_trip":back,"exact":back.as_deref()==Some(text),"skipped":skipped,"strict_error":strict_error}),
    )
}
