use crate::dispatch_json;
use serde_json::{Value, json};

fn call(op: &str, request: Value) -> Value {
    let mut result: Value = serde_json::from_str(&dispatch_json(op, &request.to_string())).unwrap();
    assert_eq!(result["ok"], true, "{op}: {result}");
    assert!(!result["data"].is_null(), "{op}");
    result["data"].take()
}

#[test]
fn all_advertised_operations_are_deterministic() {
    let requests = json!({
        "ping":{},
        "inflect_noun":{"lemma":"dom"},
        "inflect_adj":{"lemma":"dobr"},
        "inflect_verb":{"lemma":"czitatj"},
        "inflect_pronoun":{"kind":"personal","person":1,"number":"du"},
        "inflect_numeral":{"value":42},
        "analyze_form":{"surface":"domogo","known_lemmas":{"dom":["noun"]}},
        "derive_psl":{"proto":"*gordъ"},
        "derive_adjective":{"proto":"*silьnъ"},
        "derive_psl_ablate":{"proto":"*lěsъ","skip":["yat_to_je"]},
        "ocs_doublet":{"word":"gorod"},
        "adapt_loan":{"source_lang":"latin","lemma":"natio","genitive":"nationis"},
        "derive_root":{"root":"pjek-","steps":2},
        "derive_children":{"word":"pjekti","pos":"verb","path":["-ti"]},
        "grade_words":{"stem":"tek"},
        "syllabify":{"word":"dom"},
        "ortho_convert":{"script":"ru","direction":"to_qru","text":"подъезд"},
        "mt_transduce":{"source_lang":"ru","text":"дом"},
        "syntax_lemmas":{"sentence":"Ja czitaju."},
        "syntax_check":{"sentence":"Ja czitaju.","lexicon":{"czitatj":["verb"]}},
        "syntax_fix":{"sentence":"iz domogo","lexicon":{"dom":["noun"]}}
    });
    let mut requests = requests.as_object().unwrap().clone();
    requests.insert("write".into(), json!({ "source": "(davatj zakon slovo)" }));
    requests.insert("lib_stored".into(), json!({}));
    requests.insert(
        "lib_word".into(),
        json!({"word": "vodnyj", "etymons": ["voda"]}),
    );
    requests.insert(
        "lib_write".into(),
        json!({"source": "(vidjetj ja zvjezda)"}),
    );
    requests.insert("lib_read".into(), json!({"text": "Vidzzu zvjezdu."}));
    requests.insert("ast_reader".into(), json!({}));
    let ping = call("ping", json!({}));
    let ops = ping["ops"].as_array().unwrap();
    assert_eq!(ops.len(), requests.len());
    for (op, req) in &requests {
        assert!(ops.contains(&json!(op)), "{op}");
        assert_eq!(call(op, req.clone()), call(op, req.clone()), "{op}");
    }
}

#[test]
fn syntax_fix_reports_verified_repairs() {
    for (sentence, fixed) in [
        ("iz domogo", "iz doma"),
        ("dva doma jesut", "dva doma jestje"),
    ] {
        let data = call(
            "syntax_fix",
            json!({"sentence": sentence, "lexicon": {"dom": ["noun"]}}),
        );
        assert_eq!(data["original"], sentence);
        assert_eq!(data["fixed"], fixed);
        assert_eq!(data["changed"], true);
        assert_eq!(data["remaining_issues"], json!([]));
    }
}

#[test]
fn ast_reader_works_over_json() {
    let works = call(
        "ast_reader",
        json!({ "register": "Liturgical", "script": "Cyrillic" }),
    );
    let works_arr = works.as_array().unwrap();
    assert_eq!(works_arr.len(), 4);
    let quine = works_arr
        .iter()
        .find(|w| w["id"] == "hramatyka_quine")
        .unwrap();
    assert!(!quine["rules"].as_array().unwrap().is_empty());
    let john = works_arr
        .iter()
        .find(|w| w["id"] == "biblija_in_1")
        .unwrap();
    assert!(!john["verses"].as_array().unwrap().is_empty());
}

#[test]
fn an_ablated_adjective_is_cited_like_its_headword() {
    let word = |skip: &[&str]| {
        let data = call("derive_adjective", json!({"proto":"*pьstrъ","skip":skip}));
        data["trace"]["output"].clone()
    };
    assert_eq!(word(&[]), "pjestr");
    assert_eq!(word(&["Zapisj mjagkogo je"]), "pjestr");
    assert_eq!(word(&["long_ending"]), "pjestryj");
}

#[test]
fn ablation_reports_counterfactual_steps() {
    let data = call(
        "derive_psl_ablate",
        json!({"proto":"*lěsъ","skip":["yat_to_je"]}),
    );
    assert_eq!(data["trace"]["output"], "lis");
    assert_eq!(data["skipped"], json!(["yat_to_je"]));
    let steps = data["steps"].as_array().unwrap();
    assert!(steps.iter().all(|s| s["rule"] != "yat_to_je"));
    assert!(
        steps
            .iter()
            .any(|s| s["rule"] == "render_retained" && s["after"] == "lis")
    );
}

#[test]
fn invalid_input_is_an_error_envelope() {
    for (op, req) in [
        ("ping", "{"),
        ("ping", "[]"),
        ("unknown", "{}"),
        ("inflect_noun", "{}"),
        ("inflect_verb", r#"{"lemma":"!"}"#),
        ("inflect_verb", r#"{"lemma":"najti"}"#),
        ("inflect_pronoun", r#"{"kind":"who","number":"bogus"}"#),
        (
            "generate_nonce",
            r#"{"seed":0,"count":201,"min_syllables":1,"max_syllables":3}"#,
        ),
        (
            "generate_nonce",
            r#"{"seed":0,"count":1,"min_syllables":7,"max_syllables":7}"#,
        ),
        (
            "ortho_convert",
            r#"{"script":"ru","direction":"to_qru","mode":"strict","text":"cat дом"}"#,
        ),
        (
            "run_rule_playground",
            r#"{"rules_text":"bad","words":["dom"]}"#,
        ),
    ] {
        let result: Value = serde_json::from_str(&dispatch_json(op, req)).unwrap();
        assert_eq!(result["ok"], false, "{op}: {result}");
        assert!(!result["error"].as_str().unwrap().is_empty());
    }
}

#[test]
fn paradigms_cover_their_axes() {
    for (lemma, gender, declension, stem) in [
        ("Sluga'", "Masculine", "I", "slug"),
        ("Polje", "Neuter", "II", "pol"),
        ("Notczj'", "Feminine", "III", "notcz"),
        ("Czudoviszcze", "Neuter", "II", "czudoviszcz"),
    ] {
        let data = call("inflect_noun", json!({"lemma":lemma}));
        assert_eq!(data["animacy"], "Animate");
        assert_eq!(data["gender"], gender);
        assert_eq!(data["declension"], declension);
        assert_eq!(data["stem"], stem);
        let cells = data["paradigm"].as_array().unwrap();
        let axes: std::collections::BTreeSet<_> = cells
            .iter()
            .map(|v| (v["case"].as_str(), v["number"].as_str()))
            .collect();
        assert_eq!(axes.len(), 8 * 3);
    }
    let adj = call("inflect_adj", json!({"lemma":"dobryj"}));
    for key in ["long", "short"] {
        assert_eq!(adj[key].as_array().unwrap().len(), 8 * 3 * 3 * 2);
    }
    let verb = call("inflect_verb", json!({"lemma":"czitatj"}));
    for key in ["imperative", "non_past", "l_participle"] {
        assert_eq!(verb[key].as_array().unwrap().len(), 9);
    }
    assert_eq!(verb["participles"].as_object().unwrap().len(), 6);
    assert_eq!(
        verb["examples"],
        json!({"perfect":"jesm czital","pluperfect":"jesm byl czital","future":"budu czitatj","conditional":"czital by"})
    );
    for (lemma, present, past) in [("pasti", "pasu", "pasl by"), ("padsti", "padu", "pal by")] {
        let data = call("inflect_verb", json!({"lemma":lemma}));
        assert_eq!(data["non_past"][0]["form"], present);
        assert_eq!(data["examples"]["conditional"], past);
    }
    let copula = call("inflect_verb", json!({"lemma":"bytj"}));
    assert_eq!(copula["examples"]["future"], "budu");
    for kind in [
        "personal",
        "clitic",
        "reflexive",
        "clitic_reflexive",
        "this",
        "that",
        "who",
        "what",
        "relative",
    ] {
        let data = call("inflect_pronoun", json!({"kind":kind}));
        assert!(data["paradigm"].as_array().unwrap().len() >= 8);
    }
}

#[test]
fn adapted_paradigms_replay_through_core_routes() {
    for (lang, lemma, pos) in [
        ("latin", "natio", "noun"),
        ("greek", "logos", "adj"),
        ("sanskrit", "yoga", "noun"),
        ("modern", "test", "verb"),
    ] {
        let data = call(
            "adapt_loan",
            json!({"source_lang":lang,"lemma":lemma,"pos":pos}),
        );
        let paradigm = &data["paradigm"];
        assert_eq!(
            paradigm,
            &call(
                &format!("inflect_{pos}"),
                json!({"lemma":paradigm["lemma"]})
            )
        );
    }
}

#[test]
fn witnesses_replay_and_mixed_spans_are_byte_offsets() {
    for (script, text) in [("ru", "подъезд"), ("uk", "мова"), ("be", "мова")] {
        let forward = call(
            "ortho_convert",
            json!({"script":script,"direction":"to_qru","text":text}),
        );
        let reverse = call(
            "ortho_convert",
            json!({"script":script,"direction":"from_qru","text":forward["output"]}),
        );
        assert_eq!(forward["round_trip"], reverse["output"]);
        assert_eq!(forward["exact"], reverse["output"] == text);
    }
    let mixed = call(
        "ortho_convert",
        json!({"script":"ru","direction":"to_qru","text":"дом cat"}),
    );
    assert_eq!(mixed["strict_error"]["offset"], "дом ".len());
    assert_eq!(mixed["skipped"][0]["start"], "дом ".len());
}

#[test]
fn a_slavic_loan_takes_the_gender_it_is_given() {
    for (lang, lemma, pos, word) in [
        ("pl", "przyjaźń", "noun fem inan", "prijaznj'"),
        ("cs", "budoucnost", "noun", "buducnostj'"),
        ("cs", "budoucnost", "noun fem inan", "buducnostj'"),
        ("la", "natio", "noun fem inan", "nacija"),
        ("de", "Zeitgeist", "noun", "cajtgajst"),
    ] {
        let data = call(
            "adapt_loan",
            json!({"source_lang": lang, "lemma": lemma, "pos": pos}),
        );
        assert_eq!(data["paradigm"]["lemma"], word, "{lemma} {pos}");
    }
}

#[test]
fn a_word_is_read_only_from_its_attested_root() {
    let word =
        |word: &str, etymons: &[&str]| call("lib_word", json!({"word": word, "etymons": etymons}));
    // `podluzznyj` jest ot `*dьlgъ`; pisjmo samo dajetje `lug`.
    let long = word("podluzznyj", &["dьlgъ"]);
    assert!(long["readings"].as_array().unwrap().is_empty(), "{long}");
    assert_eq!(long["roots"][0]["etymon"], "*dьlgъ");
    // Bjez etimologijy jest toljko zapisano slovo.
    assert!(
        word("vodnyj", &[])["readings"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    let water = word("voda", &[]);
    assert_eq!(water["readings"][0]["meaning"], "water");
    assert_eq!(water["readings"][0]["attested"], false);
    assert_eq!(word("voda", &["voda"])["readings"][0]["attested"], true);
}

#[test]
fn a_tree_and_its_text_agree() {
    for source in ["(vidjetj ja (zvjezda mal))", "(see I (star small))"] {
        let own = call("lib_write", json!({ "source": source }));
        assert!(own["unknown"].as_array().unwrap().is_empty(), "{own}");
        let back = call("lib_read", json!({"text": own["text"]}));
        assert!(
            back.as_array()
                .unwrap()
                .iter()
                .any(|r| r["tree"] == own["tree"]),
            "{own} {back}"
        );
    }
}
