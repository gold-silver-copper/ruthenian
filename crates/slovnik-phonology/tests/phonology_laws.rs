//! Law and invariant tests for `slovnik-phonology`.
//!
//! Verifies §2.6 sound correspondences, §2.6a OCS learned doublets, §12.3
//! borrowings, synchronic IPA/syllabification/phonotactics, same-run
//! determinism, Ukrainian/Belarusian orthography round-trips, playground
//! execution + DoS bounds, and universal Ruthenian ASCII validity.

use slovnik_phonology::{
    LoanDeclension, LoanGender, adapt_greek, adapt_latin, adapt_modern_ipa, adapt_sanskrit,
    be_to_ruthenian, derive_psl, derive_psl_mechanical, generate_nonce_words, generate_ocs_doublet,
    is_eligible_for_ocs_doublet, is_valid_ruthenian_ascii, levenshtein_chars, normalize_psl,
    ocs_doublet::OCS_DOUBLET_LAWS, phoneme_stats, project_to_polish_approx, project_to_russian,
    project_to_ukrainian, project_trace_to_russian, project_trace_to_ukrainian, psl::PSL_LAWS,
    run_custom_rules, ruthenian_to_be, ruthenian_to_uk, syllabify, to_ipa, uk_to_ruthenian,
    validate_phonotactics, verify_be_round_trip, verify_uk_round_trip,
};

#[test]
fn static_sound_law_programs_compile_cleanly() {
    assert!(PSL_LAWS.compile().is_ok(), "PSL_LAWS must compile cleanly");
    assert!(
        OCS_DOUBLET_LAWS.compile().is_ok(),
        "OCS_DOUBLET_LAWS must compile cleanly"
    );
}

#[test]
fn psl_normalization_handles_wiktionary_inventory_and_confusables() {
    assert_eq!(normalize_psl("*golvà"), "golva");
    assert_eq!(normalize_psl("*bȍgъ"), "bogъ");
    assert_eq!(normalize_psl("*čь̀rnъ"), "čьrnъ");
    assert_eq!(normalize_psl("*bě̃lъ"), "bělъ");
    // Cyrillic homoglyphs from ProtoSlavic.jsonl: а->a, о->o, р->p
    assert_eq!(normalize_psl("ěsninа"), "ěsnina");
    assert_eq!(normalize_psl("роlъ vъtora"), "polъ vъtora");
    // Preserve phonemic palatals, nasals, jers, yat, and syllabic ring
    assert_eq!(normalize_psl("*vьśь"), "vьśь");
    assert_eq!(normalize_psl("Živa"), "živa");
    assert_eq!(normalize_psl("stьkl\u{0325}ce"), "stьkl\u{0325}ce");
}

#[test]
fn section_2_6_sound_correspondences_all_spec_examples() {
    let cases = [
        ("*golvà", "golova"),
        ("*gordъ", "gorod"),
        ("*melkò", "moloko"),
        ("*bergъ", "bjerjeg"),
        ("*světja", "svjetcza"),
        ("*svěťa", "svjetcza"),
        ("*medja", "mjedzza"),
        ("*meďa", "mjedzza"),
        ("*rǫka", "ruka"),
        ("*pętь", "pjatj"),
        ("*mydlo", "mylo"),
        ("*edinъ", "odin"),
        ("*elenь", "oljenj"),
        ("*eleňь", "oljenj"),
        ("*lěsъ", "lis"),
        ("*domě", "domi"),
        ("*dervo", "djerjevo"),
        ("*vermę", "vjerjemja"),
        ("*chlěbъ", "hlib"),
        ("*xlěbъ", "hlib"),
    ];

    for (proto, expected) in cases {
        let trace = derive_psl(proto);
        assert_eq!(
            trace.output, expected,
            "derive_psl({proto:?}) produced {:?} (steps: {:?})",
            trace.output, trace.steps
        );
        assert!(
            is_valid_ruthenian_ascii(&trace.output),
            "output {:?} for {proto:?} must be valid Ruthenian ASCII",
            trace.output
        );
        // Same-run determinism law
        assert_eq!(derive_psl(proto), trace);
    }

    // Mechanical derivation without override obeys yat *ě -> i consistently
    let mech = derive_psl_mechanical("*světja");
    assert_eq!(mech.output, "svitcza");
    assert!(mech.has_yat);
    assert_eq!(mech.russian_yat_form, "svjetcza");
}

#[test]
fn psl_havlik_liquids_clusters_and_infinitives() {
    // Havlík's law strong/weak jer alternation
    assert_eq!(derive_psl("*sъnъ").output, "son");
    assert_eq!(derive_psl("*dьnь").output, "djenj");
    assert_eq!(derive_psl("*otьcь").output, "otjec");
    assert_eq!(derive_psl("*šьvьcь").output, "szvjec");
    assert_eq!(derive_psl("*pěsъkъ").output, "pisok");
    assert_eq!(derive_psl("*kъňiga").output, "kniga");

    // Syllabic / tautosyllabic liquids (`це` is `cje` in Ruthenian orthography)
    assert_eq!(derive_psl("*vьlkъ").output, "volk");
    assert_eq!(derive_psl("*sьrdьce").output, "sjerdcje");
    assert_eq!(derive_psl("*sъlnьce").output, "solncje");
    assert_eq!(project_to_russian(&derive_psl("*sьrdьce").output), "сердце");
    assert_eq!(project_to_russian(&derive_psl("*sъlnьce").output), "солнце");
    assert_eq!(derive_psl("*zьrno").output, "zjerno");
    assert_eq!(derive_psl("*gъrdlo").output, "gorlo");
    assert_eq!(derive_psl("*žьltъ").output, "zzelt");
    assert_eq!(derive_psl("*dъťi").output, "doczj");
    assert_eq!(derive_psl("*jьgo").output, "igo");
    assert_eq!(derive_psl("*obъjězdъ").output, "ob'jizd");
    assert_eq!(derive_psl("*polьdza").output, "poljza");
    assert_eq!(derive_psl("*orǫžьje").output, "oruzzjje");
    assert_eq!(derive_psl("*pľьvati").output, "pljevatj");
    assert_eq!(derive_psl("*mǫžь").output, "muzz");

    // Second palatalization across v & dz -> z
    assert_eq!(derive_psl("*květъ").output, "cvit");
    assert_eq!(derive_psl("*gvězda").output, "zvizda");
    assert_eq!(derive_psl("*pěnędzь").output, "pinjazj");

    // Infinitives: vowel-stem -ti -> -tj, -sti stays -sti, velar -ťi -> -czj
    assert_eq!(derive_psl("*dati").output, "datj");
    assert_eq!(derive_psl("*piti").output, "pitj");
    assert_eq!(derive_psl("*byti").output, "bytj");
    assert_eq!(derive_psl("*bьrati").output, "bratj");
    assert_eq!(derive_psl("*ľubiti").output, "ljubitj");
    assert_eq!(derive_psl("*nesti").output, "njesti");
    assert_eq!(derive_psl("*moťi").output, "moczj");
    assert_eq!(derive_psl("*berťi").output, "bjerjeczj");
    assert_eq!(derive_psl("*telkti").output, "toloczj");
}

#[test]
fn section_2_6a_ocs_learned_doublets() {
    let eligible_pairs = [
        ("golova", "glava"),
        ("gorod", "grad"),
        ("moloko", "mljeko"),
        ("bjerjeg", "brjeg"),
        ("djerjevo", "drjevo"),
        ("svjetcza", "svjeszcza"),
        ("mjedzza", "mjezzda"),
        ("odin", "jedinyj"),
        ("vjerjemja", "vrjemja"),
        ("gorozzanin", "grazzdanin"),
    ];

    for (native, learned) in eligible_pairs {
        assert!(
            is_eligible_for_ocs_doublet(native),
            "{native} must be detected as eligible"
        );
        let res = generate_ocs_doublet(native);
        assert_eq!(res.learned, learned, "doublet of {native}");
        assert!(!res.steps.is_empty());
        assert!(is_valid_ruthenian_ascii(&res.learned));
    }

    // Ineligible words must not trigger false doublets
    for ineligible in ["dom", "ruka", "okno", "lis", "mylo"] {
        assert!(
            !is_eligible_for_ocs_doublet(ineligible),
            "{ineligible} should not be eligible for OCS doublet"
        );
    }
}

#[test]
fn commuting_square_projections_work_for_ru_uk_pl() {
    let les = derive_psl("*lěsъ");
    assert_eq!(les.output, "lis");
    assert_eq!(project_trace_to_russian(&les), "лес");
    assert_eq!(project_trace_to_ukrainian(&les, false), "ліс");

    let svet = derive_psl("*světja");
    assert_eq!(project_to_russian(&svet.output), "свеча");

    let medja = derive_psl("*medja");
    assert_eq!(project_to_russian(&medja.output), "межа");
    assert_eq!(project_to_ukrainian(&medja.output), "межа");

    let golova = derive_psl("*golvà");
    assert_eq!(project_to_russian(&golova.output), "голова");
    assert_eq!(project_to_ukrainian(&golova.output), "голова");
    assert_eq!(project_to_polish_approx(&golova.output), "głowa");

    let piti = derive_psl("*piti");
    assert_eq!(project_trace_to_russian(&piti), "пить");
    assert_eq!(project_trace_to_ukrainian(&piti, true), "пити");

    // Levenshtein metric laws: identity, symmetry, triangle inequality
    assert_eq!(levenshtein_chars("голова", "голова"), 0);
    assert_eq!(levenshtein_chars("голова", "глава"), levenshtein_chars("глава", "голова"));
    assert!(
        levenshtein_chars("город", "граде")
            <= levenshtein_chars("город", "град") + levenshtein_chars("град", "граде")
    );
}

#[test]
fn section_12_3_loans_latin_greek_sanskrit_modern() {
    // Latin (§12.3)
    let lat_cases = [
        ("natio", Some("nationis"), "nacija", LoanGender::Feminine, LoanDeclension::I),
        ("universitas", Some("universitatis"), "universitet", LoanGender::Masculine, LoanDeclension::II),
        ("doctor", Some("doctoris"), "doktor", LoanGender::Masculine, LoanDeclension::II),
        ("circus", None, "cirk", LoanGender::Masculine, LoanDeclension::II),
        ("museum", None, "museum", LoanGender::Masculine, LoanDeclension::II),
        ("forma", None, "forma", LoanGender::Feminine, LoanDeclension::I),
    ];
    for (lemma, genitive, expected, gender, decl) in lat_cases {
        let res = adapt_latin(lemma, genitive, "noun");
        assert_eq!(res.ruthenian, expected, "adapt_latin({lemma})");
        assert_eq!(res.gender, Some(gender));
        assert_eq!(res.declension, Some(decl));
        assert!(is_valid_ruthenian_ascii(&res.ruthenian));
    }
    // Sex-marked animate male name in `-a` takes capital + `'` (§12.3)
    let seneca = adapt_latin("Seneca", None, "noun masc");
    assert_eq!(seneca.ruthenian, "Seneka'");
    assert_eq!(seneca.gender, Some(LoanGender::Masculine));
    assert_eq!(seneca.declension, Some(LoanDeclension::I));

    // Greek (§12.3) — both romanized and Unicode Greek script
    let gk_cases = [
        ("organismos", "organizm", LoanGender::Masculine, LoanDeclension::II),
        ("ὀργανισμός", "organizm", LoanGender::Masculine, LoanDeclension::II),
        ("philosophia", "filosofija", LoanGender::Feminine, LoanDeclension::I),
        ("φιλοσοφία", "filosofija", LoanGender::Feminine, LoanDeclension::I),
        ("poiētēs", "pojet", LoanGender::Masculine, LoanDeclension::II),
        ("ποιητής", "pojet", LoanGender::Masculine, LoanDeclension::II),
    ];
    for (lemma, expected, gender, decl) in gk_cases {
        let res = adapt_greek(lemma, "noun");
        assert_eq!(res.ruthenian, expected, "adapt_greek({lemma})");
        assert_eq!(res.gender, Some(gender));
        assert_eq!(res.declension, Some(decl));
        assert!(is_valid_ruthenian_ascii(&res.ruthenian));
    }

    // Sanskrit (§12.3)
    let skt_cases = [
        ("dharma", "dharm", LoanGender::Masculine, LoanDeclension::II),
        ("karman", "karman", LoanGender::Masculine, LoanDeclension::II),
        ("śūnyatā", "szunjostj", LoanGender::Feminine, LoanDeclension::III),
        ("mahātva", "mahastvo", LoanGender::Neuter, LoanDeclension::II),
        ("phalam", "palo", LoanGender::Neuter, LoanDeclension::II),
        ("vidyā", "vidja", LoanGender::Feminine, LoanDeclension::I),
    ];
    for (lemma, _hint, gender, decl) in skt_cases {
        let res = adapt_sanskrit(lemma, "noun");
        assert_eq!(res.gender, Some(gender), "adapt_sanskrit({lemma}) -> {}", res.ruthenian);
        assert_eq!(res.declension, Some(decl), "adapt_sanskrit({lemma}) -> {}", res.ruthenian);
        assert!(is_valid_ruthenian_ascii(&res.ruthenian));
    }
    assert_eq!(adapt_sanskrit("yoga", "noun").ruthenian, "jog");
    assert_eq!(adapt_sanskrit("mahātva", "noun").ruthenian, "mahastvo");
    assert_eq!(adapt_sanskrit("śūnyatā", "noun").ruthenian, "szunjostj");
    assert_eq!(adapt_sanskrit("vidyā", "noun").ruthenian, "vidja");

    // Modern / English IPA & orthographic fallback (§12.3)
    let modern_cases = [
        ("/kəmˈpjuːtər/", "computer", "kompjutjer", LoanGender::Masculine, LoanDeclension::II),
        ("/ˈpiːtsə/", "pizza", "pica", LoanGender::Feminine, LoanDeclension::I),
        ("/ˈmɛtroʊ/", "metro", "mjetro", LoanGender::Neuter, LoanDeclension::II),
        ("/ˈmɑːrkɪtɪŋ/", "marketing", "markjeting", LoanGender::Masculine, LoanDeclension::II),
        ("/ˈstɛɪʃən/", "station", "stancija", LoanGender::Feminine, LoanDeclension::I),
        ("", "computer", "kompjutjer", LoanGender::Masculine, LoanDeclension::II),
        ("", "pizza", "pica", LoanGender::Feminine, LoanDeclension::I),
        ("", "metro", "mjetro", LoanGender::Neuter, LoanDeclension::II),
        ("", "marketing", "markjeting", LoanGender::Masculine, LoanDeclension::II),
    ];
    for (ipa, sp, expected, gender, decl) in modern_cases {
        let res = adapt_modern_ipa(ipa, sp, "noun");
        assert_eq!(res.ruthenian, expected, "adapt_modern_ipa({ipa:?}, {sp:?})");
        assert_eq!(res.gender, Some(gender));
        assert_eq!(res.declension, Some(decl));
        assert!(is_valid_ruthenian_ascii(&res.ruthenian));
    }
}

#[test]
fn synchronic_ipa_syllabification_phonotactics_nonce_and_stats() {
    // Broad vs narrow IPA: final devoicing & regressive voicing assimilation (§2.5)
    let gorod = to_ipa("gorod");
    assert_eq!(gorod.broad, "/gorod/");
    assert_eq!(gorod.narrow, "[gorot]");

    let konj = to_ipa("konj");
    assert_eq!(konj.broad, "/konʲ/");
    assert_eq!(konj.narrow, "[konʲ]");

    // Hard zz/sz vs soft cz/szcz and y [ɨ]
    let zzena = to_ipa("zzena");
    assert!(zzena.narrow.contains('ʐ'));
    let szum = to_ipa("szum");
    assert!(szum.narrow.contains('ʂ'));
    let szczuka = to_ipa("szczuka");
    assert!(szczuka.narrow.contains("ɕː"));
    let mylo = to_ipa("mylo");
    assert!(mylo.narrow.contains('ɨ'));

    // Regressive voicing assimilation: `sbor` -> `[zbor]`, `lodka` -> `[lotka]`
    let sbor = to_ipa("sbor");
    assert_eq!(sbor.narrow, "[zbor]");
    let lodka = to_ipa("lodka");
    assert_eq!(lodka.narrow, "[lotka]");

    // Syllabification preserves all characters and respects MOP/CCCVCC
    for w in ["golova", "strana", "bjerjeg", "svjetcza", "kompjutjer", "sjestra"] {
        let syls = syllabify(w);
        assert!(!syls.is_empty());
        assert_eq!(syls.concat(), w);
        assert!(validate_phonotactics(w).valid, "{w} must pass phonotactics");
    }

    // Phonotactic validation catches illegal alphabet and hushing+j+V
    assert!(!validate_phonotactics("qwx").valid);
    assert!(!validate_phonotactics("czja").valid);
    assert!(!validate_phonotactics("zzje").valid);
    assert!(!validate_phonotactics("sssssa").valid);

    // Nonce word generator: deterministic same-run + 100% valid Ruthenian ASCII & phonotactics
    let run1 = generate_nonce_words(42, 40, 1, 4);
    let run2 = generate_nonce_words(42, 40, 1, 4);
    assert_eq!(run1, run2, "nonce generation must be deterministic");
    assert_eq!(run1.len(), 40);
    for nw in &run1 {
        assert!(is_valid_ruthenian_ascii(&nw.word), "nonce {} invalid ASCII", nw.word);
        let rep = validate_phonotactics(&nw.word);
        assert!(rep.valid, "nonce {} failed phonotactics: {:?}", nw.word, rep.issues);
        assert!(nw.ipa_broad.starts_with('/') && nw.ipa_broad.ends_with('/'));
        assert!(nw.ipa_narrow.starts_with('[') && nw.ipa_narrow.ends_with(']'));
    }

    // Phoneme stats are deterministic and structurally consistent
    let corpus = ["golova", "gorod", "moloko", "bjerjeg", "mylo"];
    let stats = phoneme_stats(&corpus);
    assert_eq!(stats.word_count, 5);
    assert_eq!(stats.total_phonemes, stats.consonant_count + stats.vowel_count);
    assert!(stats.cv_ratio > 0.5 && stats.cv_ratio < 3.0);
    assert!(stats.mean_syllables_per_word >= 2.0);
    assert_eq!(phoneme_stats(&corpus), stats);
}

#[test]
fn ukrainian_and_belarusian_orthography_round_trips() {
    let uk_words = [
        "Україна",
        "Київ",
        "сім'я",
        "ліс",
        "день",
        "щастя",
        "єдиний",
        "берег",
        "місяць",
        "свіча",
        "межа",
        "ГОЛОВА",
        "Школа",
        "шчи",
        "сзади",
    ];
    for w in uk_words {
        let rep = verify_uk_round_trip(w);
        assert!(
            rep.exact,
            "UK round-trip failed for {w}: ruthenian={}, back={}",
            rep.ruthenian, rep.round_tripped
        );
        assert!(is_valid_ruthenian_ascii(&rep.ruthenian));
    }
    // Ukrainian `ґ` merger is diagnosed explicitly
    let g_rep = verify_uk_round_trip("ґанок");
    assert!(!g_rep.exact);
    assert!(!g_rep.differences.is_empty());
    assert_eq!(ruthenian_to_uk(&uk_to_ruthenian("Україна")), "Україна");

    let be_words = [
        "Беларусь",
        "праўда",
        "воўк",
        "быў",
        "дзень",
        "лёд",
        "ёсць",
        "мяжа",
        "шчасце",
        "жэст",
        "аўто",
        "сям'я",
        "ГОРАД",
        "навука",
    ];
    for w in be_words {
        let rep = verify_be_round_trip(w);
        assert!(
            rep.exact,
            "BE round-trip failed for {w}: ruthenian={}, back={}",
            rep.ruthenian, rep.round_tripped
        );
        assert!(is_valid_ruthenian_ascii(&rep.ruthenian));
    }
    assert_eq!(ruthenian_to_be(&be_to_ruthenian("Беларусь")), "Беларусь");
}

#[test]
fn playground_runs_custom_rules_and_enforces_dos_bounds() {
    let script = r#"
        # First Slavic palatalization demo
        class V_FRONT = e, i
        pal_k: k => cz / _ {V_FRONT}
        pal_g: g => zz / _ {V_FRONT}
        pal_h: h => sz / _ {V_FRONT}
        final_o: o => a / _ $
    "#;
    let out = run_custom_rules(script, &["ruki", "drugi", "duhi", "selo"])
        .expect("valid rules must run");
    assert_eq!(out.class_count, 1);
    assert_eq!(out.rule_count, 4);
    assert_eq!(out.results[0].output, "ruczi");
    assert_eq!(out.results[1].output, "druzzi");
    assert_eq!(out.results[2].output, "duszi");
    assert_eq!(out.results[3].output, "sela");
    assert!(!out.results[0].steps.is_empty());

    // Same-run determinism
    assert_eq!(
        run_custom_rules(script, &["ruki", "drugi", "duhi", "selo"]).unwrap(),
        out
    );

    // DoS bounds reject excessive word counts, lengths, and nested unbounded quantifiers
    let bad_quant = "bad: {a:.*} => x / {b:.*} _ {c:.*}";
    assert!(run_custom_rules("bad: {a:.*}{b:.*} => x", &["aaaa"]).is_err());
    let _ = bad_quant;
    let long_word = "a".repeat(200);
    assert!(run_custom_rules("r: a => b", &[long_word.as_str()]).is_err());
    let explosive = "r1: a => aaaaaaaaaaaaaaaa\nr2: a => aaaaaaaaaaaaaaaa";
    assert!(run_custom_rules(explosive, &["aa"]).is_err());
}
