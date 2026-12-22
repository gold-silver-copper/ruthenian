//! Law and invariant tests for `slovnik-phonology`.
//!
//! Verifies §2.6 sound correspondences, §2.6a OCS learned doublets, §12.3
//! borrowings, synchronic IPA/syllabification/phonotactics, same-run
//! determinism, Ukrainian/Belarusian orthography round-trips, playground
//! execution + DoS bounds, and universal Ruthenian ASCII validity.

use slovnik_phonology::{
    LoanDeclension, LoanGender, adapt_greek, adapt_latin, adapt_modern_ipa, adapt_sanskrit,
    be_to_ruthenian, derive_psl, derive_psl_ablate, derive_psl_mechanical, generate_nonce_words,
    generate_ocs_doublet, is_eligible_for_ocs_doublet, is_valid_ruthenian_ascii, levenshtein_chars,
    normalize_psl,
    ocs_doublet::{OCS_DOUBLET_LAWS, ocs_doublet_program},
    phoneme_stats, project_to_polish_approx, project_to_russian, project_to_ukrainian,
    project_trace_to_russian, project_trace_to_ukrainian,
    psl::PSL_LAWS,
    psl_overrides, psl_program, run_custom_rules, ruthenian_to_be, ruthenian_to_uk,
    sound_law_label, syllabify, uk_to_ruthenian, validate_phonotactics, verify_be_round_trip,
    verify_uk_round_trip,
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
        ("*lěsъ", "ljes"),
        ("*světъ", "svjet"),
        ("*věra", "vjera"),
        ("*rěka", "rjeka"),
        ("*sněgъ", "snjeg"),
        ("*květъ", "cvjet"),
        ("*dervo", "djerjevo"),
        ("*vermę", "vjerjemja"),
        ("*chlěbъ", "hljeb"),
        ("*xlěbъ", "hljeb"),
        ("*pekti", "pjekti"),
        ("*mogti", "mogti"),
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

    // `*světja` derives `svjetcza` purely mechanically (zero override needed under *ě -> je)
    let mech = derive_psl("*světja");
    assert_eq!(mech.output, "svjetcza");
    assert!(mech.override_reason.is_none());
    assert!(mech.has_yat);
    assert_eq!(mech.russian_yat_form, "svjetcza");
    assert_eq!(mech.ukrainian_yat_form, "svitcza");
}

#[test]
fn psl_havlik_liquids_clusters_and_infinitives() {
    // Havlík's law strong/weak jer alternation
    assert_eq!(derive_psl("*sъnъ").output, "son");
    assert_eq!(derive_psl("*dьnь").output, "djenj");
    assert_eq!(derive_psl("*otьcь").output, "otjec");
    assert_eq!(derive_psl("*šьvьcь").output, "szvjec");
    assert_eq!(derive_psl("*pěsъkъ").output, "pjesok");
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
    assert_eq!(derive_psl("*obъjězdъ").output, "ob'jezd");
    assert_eq!(derive_psl("*polьdza").output, "poljza");
    assert_eq!(derive_psl("*orǫžьje").output, "oruzzjje");
    assert_eq!(derive_psl("*pľьvati").output, "pljevatj");
    // Word-final soft jer after hushing consonants preserves `-j` phonologically (§3.2/§3.6).
    assert_eq!(derive_psl("*mǫžь").output, "muzzj");

    // Second palatalization across v & dz -> z
    assert_eq!(derive_psl("*květъ").output, "cvjet");
    assert_eq!(derive_psl("*gvězda").output, "zvjezda");
    assert_eq!(derive_psl("*pěnędzь").output, "pjenjazj");

    // Infinitives: vowel-stem -ti -> -tj; consonant-stem -sti/-kti/-gti stay -ti (§7.3)
    assert_eq!(derive_psl("*dati").output, "datj");
    assert_eq!(derive_psl("*piti").output, "pitj");
    assert_eq!(derive_psl("*byti").output, "bytj");
    assert_eq!(derive_psl("*bьrati").output, "bratj");
    assert_eq!(derive_psl("*ľubiti").output, "ljubitj");
    assert_eq!(derive_psl("*nesti").output, "njesti");
    assert_eq!(derive_psl("*pekti").output, "pjekti");
    assert_eq!(derive_psl("*mogti").output, "mogti");
    assert_eq!(derive_psl("*bergti").output, "bjerjegti");
    assert_eq!(derive_psl("*telkti").output, "tolokti");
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
    for ineligible in ["dom", "ruka", "okno", "ljes", "mylo"] {
        assert!(
            !is_eligible_for_ocs_doublet(ineligible),
            "{ineligible} should not be eligible for OCS doublet"
        );
    }
}

#[test]
fn commuting_square_projections_work_for_ru_uk_pl() {
    let les = derive_psl("*lěsъ");
    assert_eq!(les.output, "ljes");
    assert_eq!(project_trace_to_russian(&les), "лес");
    assert_eq!(project_trace_to_ukrainian(&les, false), "ліс");

    let volk = derive_psl("*vьlkъ");
    assert_eq!(volk.output, "volk");
    assert_eq!(project_trace_to_russian(&volk), "волк");
    assert_eq!(project_trace_to_ukrainian(&volk, false), "вовк");

    let pekti = derive_psl("*pekti");
    assert_eq!(pekti.output, "pjekti");
    assert_eq!(project_trace_to_russian(&pekti), "печь");
    assert_eq!(project_trace_to_ukrainian(&pekti, true), "пекти");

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
    assert_eq!(
        levenshtein_chars("голова", "глава"),
        levenshtein_chars("глава", "голова")
    );
    assert!(
        levenshtein_chars("город", "граде")
            <= levenshtein_chars("город", "град") + levenshtein_chars("град", "граде")
    );
}

#[test]
fn section_12_3_loans_latin_greek_sanskrit_modern() {
    // Latin (§12.3)
    let lat_cases = [
        (
            "natio",
            Some("nationis"),
            "nacija",
            LoanGender::Feminine,
            LoanDeclension::I,
        ),
        (
            "universitas",
            Some("universitatis"),
            "universitet",
            LoanGender::Masculine,
            LoanDeclension::II,
        ),
        (
            "doctor",
            Some("doctoris"),
            "doktor",
            LoanGender::Masculine,
            LoanDeclension::II,
        ),
        (
            "circus",
            None,
            "cirk",
            LoanGender::Masculine,
            LoanDeclension::II,
        ),
        (
            "museum",
            None,
            "museum",
            LoanGender::Masculine,
            LoanDeclension::II,
        ),
        (
            "forma",
            None,
            "forma",
            LoanGender::Feminine,
            LoanDeclension::I,
        ),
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
        (
            "organismos",
            "organizm",
            LoanGender::Masculine,
            LoanDeclension::II,
        ),
        (
            "ὀργανισμός",
            "organizm",
            LoanGender::Masculine,
            LoanDeclension::II,
        ),
        (
            "philosophia",
            "filosofija",
            LoanGender::Feminine,
            LoanDeclension::I,
        ),
        (
            "φιλοσοφία",
            "filosofija",
            LoanGender::Feminine,
            LoanDeclension::I,
        ),
        (
            "poiētēs",
            "pojet",
            LoanGender::Masculine,
            LoanDeclension::II,
        ),
        (
            "ποιητής",
            "pojet",
            LoanGender::Masculine,
            LoanDeclension::II,
        ),
    ];
    for (lemma, expected, gender, decl) in gk_cases {
        let res = adapt_greek(lemma, "noun");
        assert_eq!(res.ruthenian, expected, "adapt_greek({lemma})");
        assert_eq!(res.gender, Some(gender));
        assert_eq!(res.declension, Some(decl));
        assert!(is_valid_ruthenian_ascii(&res.ruthenian));
    }

    // Sanskrit (§12.3: short -a and long -ā both stay -a -> decl. I)
    let skt_cases = [
        ("dharma", "darma", LoanGender::Feminine, LoanDeclension::I),
        (
            "karman",
            "karman",
            LoanGender::Masculine,
            LoanDeclension::II,
        ),
        (
            "śūnyatā",
            "szunjostj'",
            LoanGender::Feminine,
            LoanDeclension::III,
        ),
        (
            "mahātva",
            "mahastvo",
            LoanGender::Neuter,
            LoanDeclension::II,
        ),
        ("phalam", "palo", LoanGender::Neuter, LoanDeclension::II),
        ("vidyā", "vidja", LoanGender::Feminine, LoanDeclension::I),
    ];
    for (lemma, expected, gender, decl) in skt_cases {
        let res = adapt_sanskrit(lemma, "noun");
        assert_eq!(res.ruthenian, expected, "adapt_sanskrit({lemma})");
        assert_eq!(
            res.gender,
            Some(gender),
            "adapt_sanskrit({lemma}) -> {}",
            res.ruthenian
        );
        assert_eq!(
            res.declension,
            Some(decl),
            "adapt_sanskrit({lemma}) -> {}",
            res.ruthenian
        );
        assert!(is_valid_ruthenian_ascii(&res.ruthenian));
    }
    assert_eq!(adapt_sanskrit("yoga", "noun").ruthenian, "joga");
    assert_eq!(adapt_sanskrit("dharma", "noun").ruthenian, "darma");
    assert_eq!(adapt_sanskrit("mahātva", "noun").ruthenian, "mahastvo");
    assert_eq!(adapt_sanskrit("śūnyatā", "noun").ruthenian, "szunjostj'");
    assert_eq!(adapt_sanskrit("vidyā", "noun").ruthenian, "vidja");

    // Modern / English IPA & orthographic fallback (§12.3)
    let modern_cases = [
        (
            "/kəmˈpjuːtər/",
            "computer",
            "kompjutjer",
            LoanGender::Masculine,
            LoanDeclension::II,
        ),
        (
            "/ˈpiːtsə/",
            "pizza",
            "pica",
            LoanGender::Feminine,
            LoanDeclension::I,
        ),
        (
            "/ˈmɛtroʊ/",
            "metro",
            "mjetro",
            LoanGender::Neuter,
            LoanDeclension::II,
        ),
        (
            "/ˈmɑːrkɪtɪŋ/",
            "marketing",
            "markjeting",
            LoanGender::Masculine,
            LoanDeclension::II,
        ),
        (
            "/ˈstɛɪʃən/",
            "station",
            "stacija",
            LoanGender::Feminine,
            LoanDeclension::I,
        ),
        (
            "",
            "computer",
            "kompjutjer",
            LoanGender::Masculine,
            LoanDeclension::II,
        ),
        ("", "pizza", "pica", LoanGender::Feminine, LoanDeclension::I),
        (
            "",
            "metro",
            "mjetro",
            LoanGender::Neuter,
            LoanDeclension::II,
        ),
        (
            "",
            "marketing",
            "markjeting",
            LoanGender::Masculine,
            LoanDeclension::II,
        ),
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
fn synchronic_syllabification_phonotactics_nonce_and_stats() {
    // Syllabification preserves all characters and respects MOP/CCCVCC
    for w in [
        "golova",
        "strana",
        "bjerjeg",
        "svjetcza",
        "kompjutjer",
        "sjestra",
    ] {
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
        assert!(
            is_valid_ruthenian_ascii(&nw.word),
            "nonce {} invalid ASCII",
            nw.word
        );
        let rep = validate_phonotactics(&nw.word);
        assert!(
            rep.valid,
            "nonce {} failed phonotactics: {:?}",
            nw.word, rep.issues
        );
    }

    // Phoneme stats are deterministic and structurally consistent
    let corpus = ["golova", "gorod", "moloko", "bjerjeg", "mylo"];
    let stats = phoneme_stats(&corpus);
    assert_eq!(stats.word_count, 5);
    assert_eq!(
        stats.total_phonemes,
        stats.consonant_count + stats.vowel_count
    );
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
    let out =
        run_custom_rules(script, &["ruki", "drugi", "duhi", "selo"]).expect("valid rules must run");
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

// ---------------------------------------------------------------------------
// Regression law tests for the 8 blind adversarial counterexamples
// ---------------------------------------------------------------------------

#[test]
fn law_1_nfd_nfc_equivalence_for_psl_and_loans() {
    // Proto-Slavic NFD inputs must match their NFC counterparts identically.
    let psl_nfd_nfc = [
        ("le\u{030c}sъ", "lěsъ", "ljes"),
        ("pe\u{0328}tь", "pętь", "pjatj"),
        ("ro\u{0328}ka", "rǫka", "ruka"),
        ("med\u{030c}a", "meďa", "mjedzza"),
        ("*ro\u{0328}\u{0304}ka", "*rǭka", "ruka"),
        ("*le\u{030c}\u{0300}sъ", "*lě̀sъ", "ljes"),
        ("*vьs\u{0301}ь", "*vьśь", "vjesj"),
    ];
    for (nfd, nfc, expected) in psl_nfd_nfc {
        let t_nfd = derive_psl(nfd);
        let t_nfc = derive_psl(nfc);
        assert_eq!(t_nfd.output, expected, "NFD derive_psl({nfd:?})");
        assert_eq!(
            t_nfd.output, t_nfc.output,
            "NFD/NFC output mismatch for {nfc:?}"
        );
        assert_eq!(
            t_nfd.normalized, t_nfc.normalized,
            "NFD/NFC normalization mismatch for {nfc:?}"
        );
    }

    // Sanskrit NFD inputs must preserve long ā -> feminine I / -tā -> fem III -ostj.
    let vidya_nfd = adapt_sanskrit("vidya\u{0304}", "noun");
    let vidya_nfc = adapt_sanskrit("vidyā", "noun");
    assert_eq!(vidya_nfd.ruthenian, "vidja");
    assert_eq!(vidya_nfd.gender, Some(LoanGender::Feminine));
    assert_eq!(vidya_nfd.declension, Some(LoanDeclension::I));
    assert_eq!(vidya_nfd.ruthenian, vidya_nfc.ruthenian);
    assert_eq!(vidya_nfd.gender, vidya_nfc.gender);
    assert_eq!(vidya_nfd.declension, vidya_nfc.declension);

    let samata_nfd = adapt_sanskrit("samata\u{0304}", "noun");
    let samata_nfc = adapt_sanskrit("samatā", "noun");
    assert_eq!(samata_nfd.ruthenian, "samostj'");
    assert_eq!(samata_nfd.gender, Some(LoanGender::Feminine));
    assert_eq!(samata_nfd.declension, Some(LoanDeclension::III));
    assert_eq!(samata_nfd.ruthenian, samata_nfc.ruthenian);
    assert_eq!(samata_nfd.gender, samata_nfc.gender);
    assert_eq!(samata_nfd.declension, samata_nfc.declension);

    let sunyata_nfd = adapt_sanskrit("s\u{0301}u\u{0304}nyata\u{0304}", "noun");
    assert_eq!(sunyata_nfd.ruthenian, "szunjostj'");
    assert_eq!(sunyata_nfd.gender, Some(LoanGender::Feminine));
    assert_eq!(sunyata_nfd.declension, Some(LoanDeclension::III));

    // Latin & Greek NFD inputs match NFC identically.
    assert_eq!(
        adapt_latin("natio\u{0304}nem", None, "noun").ruthenian,
        adapt_latin("natiōnem", None, "noun").ruthenian
    );
    assert_eq!(
        adapt_greek("poie\u{0304}te\u{0304}s", "noun").ruthenian,
        adapt_greek("poiētēs", "noun").ruthenian
    );
    assert_eq!(
        adapt_greek("ο\u{0313}ργανισμο\u{0301}ς", "noun").ruthenian,
        "organizm"
    );
}

#[test]
fn law_2_word_final_soft_sign_preserved_after_hushing_consonants() {
    // §3.2/§3.6 feminine hushing i-stems keep word-final `-j` (matching RU ночь, мышь, печь, речь, рожь).
    let cases = [
        ("*noťь", "noczj", "ночь"),
        ("*nočь", "noczj", "ночь"),
        ("*myšь", "myszj", "мышь"),
        ("*peťь", "pjeczj", "печь"),
        ("*moťь", "moczj", "мочь"),
        ("*vъšь", "voszj", "вошь"),
        ("*rъžь", "rozzj", "рожь"),
        ("*rěčь", "rjeczj", "речь"),
    ];
    for (proto, expected_qru, expected_ru) in cases {
        let trace = derive_psl(proto);
        assert_eq!(
            trace.output, expected_qru,
            "derive_psl({proto:?}) gave {:?}",
            trace.output
        );
        assert_eq!(
            project_trace_to_russian(&trace),
            expected_ru,
            "RU projection for {proto:?}"
        );
        assert!(
            validate_phonotactics(&trace.output).valid,
            "{} must pass phonotactics",
            trace.output
        );
    }

    // §3.8 rule 2a still forbids `j` after hushing consonants before vowels.
    assert_eq!(derive_psl("*žena").output, "zzena");
    assert_eq!(derive_psl("*čęstь").output, "czastj");
    assert!(!validate_phonotactics("noczja").valid);
    assert!(!validate_phonotactics("myszje").valid);
}

#[test]
fn law_3_belarusian_short_u_round_trips_in_all_positions() {
    let cases = [
        "я ў Мінску",
        "ўвага",
        "Ўвага",
        "ЎВАГА",
        "Я Ў МІНСКУ",
        "я у Мінску",
        "увага",
        "Увага",
        "праўда",
        "воўк",
        "быў",
        "чуў",
        "аудыторыя",
        "ўў",
        "ўу",
        "кў",
        "йў",
        "йу",
    ];
    for text in cases {
        let rep = verify_be_round_trip(text);
        assert!(
            rep.exact,
            "BE round-trip failed for {text:?}: ruthenian={:?}, back={:?}",
            rep.ruthenian, rep.round_tripped
        );
        assert!(
            is_valid_ruthenian_ascii(&rep.ruthenian),
            "BE encoding {:?} for {text:?} must be valid Ruthenian ASCII",
            rep.ruthenian
        );
    }
    // Distinct encodings for `ў` vs `у` in standalone and word-initial position.
    assert_ne!(be_to_ruthenian("я ў Мінску"), be_to_ruthenian("я у Мінску"));
    assert_ne!(be_to_ruthenian("ўвага"), be_to_ruthenian("увага"));
}

#[test]
fn law_4_class_5_verb_infinitive_eti_and_root_yat_uniformly_give_je() {
    let vid = derive_psl("*viděti");
    assert_eq!(vid.output, "vidjetj");
    assert_eq!(project_trace_to_russian(&vid), "видеть");
    assert_eq!(project_trace_to_ukrainian(&vid, true), "видіти");

    let let_v = derive_psl("*letěti");
    assert_eq!(let_v.output, "ljetjetj");
    assert_eq!(project_trace_to_russian(&let_v), "лететь");
    assert_eq!(project_trace_to_ukrainian(&let_v, true), "летіти");

    // Both root yat `*ě` and thematic `-ěti` give `je` uniformly (Option A, §2.6).
    let sed = derive_psl("*sěděti");
    assert_eq!(sed.output, "sjedjetj");
    assert!(sed.has_yat);
    assert_eq!(project_trace_to_ukrainian(&sed, true), "сідіти");

    let bel = derive_psl("*bělěti");
    assert_eq!(bel.output, "bjeljetj");
    assert_eq!(project_trace_to_russian(&bel), "белеть");
    assert_eq!(project_trace_to_ukrainian(&bel, true), "біліти");

    let gre = derive_psl("*grěti");
    assert_eq!(gre.output, "grjetj");
    assert_eq!(project_trace_to_russian(&gre), "греть");
    assert_eq!(project_trace_to_ukrainian(&gre, true), "гріти");

    // Lexical yat gives `je`, and hushing + `-ěti` still backs to `-atj`.
    assert_eq!(derive_psl("*lěsъ").output, "ljes");
    assert_eq!(derive_psl("*xlěbъ").output, "hljeb");
    assert_eq!(derive_psl("*slyšěti").output, "slyszatj");
    assert_eq!(derive_psl("*ležěti").output, "ljezzatj");
}

#[test]
fn law_6_latin_accusative_oblique_forms_match_section_12_3() {
    let cases = [
        (
            "natiōnem",
            "natio",
            "nacija",
            LoanGender::Feminine,
            LoanDeclension::I,
        ),
        (
            "nationem",
            "natio",
            "nacija",
            LoanGender::Feminine,
            LoanDeclension::I,
        ),
        (
            "universitātem",
            "universitas",
            "universitet",
            LoanGender::Masculine,
            LoanDeclension::II,
        ),
        (
            "universitatem",
            "universitas",
            "universitet",
            LoanGender::Masculine,
            LoanDeclension::II,
        ),
        (
            "doctōrem",
            "doctor",
            "doktor",
            LoanGender::Masculine,
            LoanDeclension::II,
        ),
        (
            "doctorem",
            "doctor",
            "doktor",
            LoanGender::Masculine,
            LoanDeclension::II,
        ),
    ];
    for (acc, nom, expected, gender, decl) in cases {
        let r_acc = adapt_latin(acc, None, "noun");
        let r_nom = adapt_latin(nom, None, "noun");
        assert_eq!(r_acc.ruthenian, expected, "adapt_latin({acc:?})");
        assert_eq!(r_acc.gender, Some(gender));
        assert_eq!(r_acc.declension, Some(decl));
        // Accusative and nominative inputs converge to the exact same Ruthenian lemma & class.
        assert_eq!(r_acc.ruthenian, r_nom.ruthenian);
        assert_eq!(r_acc.gender, r_nom.gender);
        assert_eq!(r_acc.declension, r_nom.declension);
    }
}

#[test]
fn law_7_phonotactics_rejects_nucleus_free_consonant_clusters() {
    for bad in ["bb", "bc", "sd", "bcd", "cz", "sz", "zz", "b", "d", "j"] {
        let rep = validate_phonotactics(bad);
        assert!(
            !rep.valid,
            "nucleus-free string {bad:?} must fail validate_phonotactics"
        );
    }
    // Single-letter nonsyllabic Slavic clitic prepositions remain valid.
    for clitic in ["v", "s", "k"] {
        let rep = validate_phonotactics(clitic);
        assert!(
            rep.valid,
            "nonsyllabic Slavic clitic {clitic:?} must pass validate_phonotactics: {:?}",
            rep.issues
        );
    }
}

#[test]
fn law_8_empty_and_unsupported_non_ascii_inputs_never_claim_valid_noun() {
    for bad in ["", "   ", "-", "'", "🐺"] {
        assert!(
            !is_valid_ruthenian_ascii(bad),
            "is_valid_ruthenian_ascii({bad:?}) must be false"
        );
    }

    for bad in ["", "   ", "🐺", "---"] {
        let lat = adapt_latin(bad, None, "noun");
        assert!(lat.ruthenian.is_empty() && !is_valid_ruthenian_ascii(&lat.ruthenian));
        assert_eq!(
            lat.gender, None,
            "adapt_latin({bad:?}) must not claim a gender"
        );
        assert_eq!(
            lat.declension, None,
            "adapt_latin({bad:?}) must not claim a declension"
        );

        let gk = adapt_greek(bad, "noun");
        assert!(gk.ruthenian.is_empty() && !is_valid_ruthenian_ascii(&gk.ruthenian));
        assert_eq!(
            gk.gender, None,
            "adapt_greek({bad:?}) must not claim a gender"
        );
        assert_eq!(
            gk.declension, None,
            "adapt_greek({bad:?}) must not claim a declension"
        );

        let skt = adapt_sanskrit(bad, "noun");
        assert!(skt.ruthenian.is_empty() && !is_valid_ruthenian_ascii(&skt.ruthenian));
        assert_eq!(
            skt.gender, None,
            "adapt_sanskrit({bad:?}) must not claim a gender"
        );
        assert_eq!(
            skt.declension, None,
            "adapt_sanskrit({bad:?}) must not claim a declension"
        );

        let mod_ipa = adapt_modern_ipa(bad, bad, "noun");
        assert!(mod_ipa.ruthenian.is_empty() && !is_valid_ruthenian_ascii(&mod_ipa.ruthenian));
        assert_eq!(
            mod_ipa.gender, None,
            "adapt_modern_ipa({bad:?}) must not claim a gender"
        );
        assert_eq!(
            mod_ipa.declension, None,
            "adapt_modern_ipa({bad:?}) must not claim a declension"
        );
    }
}

// ---------------------------------------------------------------------------
// Regression tests for loan citation forms, regular -tion, sound_law_label,
// and Ruthenian override reasons
// ---------------------------------------------------------------------------

#[test]
fn all_four_loan_adapters_emit_self_describing_citation_forms() {
    // 1. Sanskrit `-tā` -> `-ostj'` carries the §3.2 feminine III citation mark `'`.
    for (skt, expected) in [("śūnyatā", "szunjostj'"), ("samatā", "samostj'")] {
        let res = adapt_sanskrit(skt, "noun");
        assert_eq!(res.ruthenian, expected, "adapt_sanskrit({skt})");
        assert_eq!(res.gender, Some(LoanGender::Feminine));
        assert_eq!(res.declension, Some(LoanDeclension::III));
        assert!(res.ruthenian.ends_with("j'"));
    }

    // 2. Animate capital & sex-marked citation marks work uniformly across ALL FOUR adapters.
    let anim_and_sex_cases = [
        // Latin
        (
            adapt_latin("doctor", Some("doctoris"), "noun anim"),
            "Doktor",
            LoanGender::Masculine,
            LoanDeclension::II,
        ),
        (
            adapt_latin("doctor", Some("doctoris"), "noun masc"),
            "Doktor",
            LoanGender::Masculine,
            LoanDeclension::II,
        ),
        (
            adapt_latin("nauta", None, "noun masc"),
            "Nauta'",
            LoanGender::Masculine,
            LoanDeclension::I,
        ),
        (
            adapt_latin("nauta", None, "noun masc inan"),
            "nauta'",
            LoanGender::Masculine,
            LoanDeclension::I,
        ),
        (
            adapt_latin("Seneca", None, "noun masc"),
            "Seneka'",
            LoanGender::Masculine,
            LoanDeclension::I,
        ),
        (
            adapt_latin("Ceres", None, "noun fem"),
            "Ceresj'",
            LoanGender::Feminine,
            LoanDeclension::III,
        ),
        // Greek
        (
            adapt_greek("poiētēs", "noun anim"),
            "Pojet",
            LoanGender::Masculine,
            LoanDeclension::II,
        ),
        (
            adapt_greek("Artemis", "noun fem"),
            "Artemisj'",
            LoanGender::Feminine,
            LoanDeclension::III,
        ),
        // Sanskrit
        (
            adapt_sanskrit("deva", "noun masc"),
            "Deva'",
            LoanGender::Masculine,
            LoanDeclension::I,
        ),
        (
            adapt_sanskrit("rājā", "noun masc"),
            "Radzza'",
            LoanGender::Masculine,
            LoanDeclension::I,
        ),
        // Modern
        (
            adapt_modern_ipa("", "hacker", "noun anim"),
            "Hakjer",
            LoanGender::Masculine,
            LoanDeclension::II,
        ),
        (
            adapt_modern_ipa("", "pasha", "noun masc"),
            "Pasza'",
            LoanGender::Masculine,
            LoanDeclension::I,
        ),
        (
            adapt_modern_ipa("", "madam", "noun fem"),
            "Madamj'",
            LoanGender::Feminine,
            LoanDeclension::III,
        ),
        (
            adapt_modern_ipa("", "madam", "noun fem inan"),
            "madamj'",
            LoanGender::Feminine,
            LoanDeclension::III,
        ),
    ];

    for (res, expected, gender, decl) in anim_and_sex_cases {
        assert_eq!(res.ruthenian, expected, "source={}", res.source);
        assert_eq!(res.gender, Some(gender), "gender for {}", res.ruthenian);
        assert_eq!(
            res.declension,
            Some(decl),
            "declension for {}",
            res.ruthenian
        );
        assert!(is_valid_ruthenian_ascii(&res.ruthenian));

        // Contract: citation form shape itself agrees with (gender, declension).
        let w = &res.ruthenian;
        if w.ends_with("a'") {
            assert_eq!(
                (res.gender, res.declension),
                (Some(LoanGender::Masculine), Some(LoanDeclension::I))
            );
        } else if w.ends_with("j'") {
            assert_eq!(
                (res.gender, res.declension),
                (Some(LoanGender::Feminine), Some(LoanDeclension::III))
            );
        } else if w.to_ascii_lowercase().ends_with('a') {
            assert_eq!(
                (res.gender, res.declension),
                (Some(LoanGender::Feminine), Some(LoanDeclension::I))
            );
        } else {
            assert_eq!(
                (res.gender, res.declension),
                (Some(LoanGender::Masculine), Some(LoanDeclension::II))
            );
        }
    }

    // 3. `inanimate` must not trigger `animate`, and non-nouns must not take noun marks.
    let inan = adapt_latin("doctor", Some("doctoris"), "noun inanimate");
    assert_eq!(inan.ruthenian, "doktor");
    let adj = adapt_sanskrit("śūnyatā", "adj");
    assert_eq!(adj.gender, None);
    assert_eq!(adj.declension, None);
    assert!(!adj.ruthenian.ends_with('\''));
}

#[test]
fn modern_tion_rule_is_regular_without_station_special_case() {
    for (spelling, expected) in [
        ("station", "stacija"),
        ("nation", "nacija"),
        ("action", "akcija"),
        ("function", "funkcija"),
    ] {
        let res = adapt_modern_ipa("", spelling, "noun");
        assert_eq!(res.ruthenian, expected, "adapt_modern_ipa({spelling})");
        assert_eq!(res.gender, Some(LoanGender::Feminine));
        assert_eq!(res.declension, Some(LoanDeclension::I));
    }
}

#[test]
fn every_psl_and_ocs_rule_gets_a_specific_sound_law_label_and_dead_arms_are_gone() {
    for rule in psl_program().rules() {
        let name = rule.name.as_ref();
        let label = sound_law_label(name);
        assert_ne!(
            label, "Zvukovoj zakon",
            "PSL_LAWS rule `{name}` fell through to generic label"
        );
    }
    for rule in ocs_doublet_program().rules() {
        let name = rule.name.as_ref();
        let label = sound_law_label(name);
        assert_ne!(
            label, "Zvukovoj zakon",
            "OCS_DOUBLET_LAWS rule `{name}` fell through to generic label"
        );
    }

    assert_eq!(
        sound_law_label("s_voicing_zdorov"),
        "Ozvonczenije *s pjerjed zvonkim"
    );
    // Rules of `grade`, which run before the Proto-Slavic program.
    for word in slovnik_phonology::grade_words("žek", slovnik_phonology::YatSource::Unknown) {
        for step in word.steps {
            assert_ne!(
                sound_law_label(&step.rule),
                "Zvukovoj zakon",
                "{}",
                step.rule
            );
        }
    }
    // Dead arms removed: unknown rule names fall through to the generic label.
    assert_eq!(sound_law_label("second_palatalization"), "Zvukovoj zakon");
    assert_eq!(sound_law_label("unknown_rule_xyz"), "Zvukovoj zakon");
}

#[test]
fn psl_override_reasons_are_ruthenian_and_cite_sections() {
    let english = [
        "the",
        "and",
        "with",
        "prescribe",
        "keeping",
        "rather",
        "class",
        "mechanical",
    ];
    for ov in psl_overrides() {
        assert!(!ov.reason.is_empty());
        assert!(
            ov.reason.contains('§'),
            "override {} reason must cite a section: {:?}",
            ov.normalized_proto,
            ov.reason
        );
        for word in ov
            .reason
            .split(|c: char| !(c.is_alphabetic() || c == '\''))
            .filter(|w| !w.is_empty())
        {
            let lower = word.to_ascii_lowercase();
            assert!(
                !english.contains(&lower.as_str()),
                "override {} reason contains English word `{word}`: {:?}",
                ov.normalized_proto,
                ov.reason
            );
            assert!(
                word.chars().all(|c| c == '\''
                    || (c.is_ascii_alphabetic()
                        && !matches!(c.to_ascii_lowercase(), 'q' | 'w' | 'x'))),
                "override {} reason contains non-Ruthenian word `{word}`: {:?}",
                ov.normalized_proto,
                ov.reason
            );
        }
    }
}

#[test]
fn law_9_ablation_idempotence_and_subset_invariants() {
    let protos = [
        "*golvà", "*gordъ", "*lěsъ", "*rǫka", "*pętь", "*světъ", "*svěťa", "*medja", "*noťь",
        "*melko",
    ];

    for proto in protos {
        let base = derive_psl(proto);
        // Empty skip set equals derive_psl identically.
        let empty = derive_psl_ablate(proto, &[]);
        assert_eq!(empty, base, "empty skip must equal derive_psl for {proto}");

        // Skipping non-firing / unknown rules equals mechanical derivation (without overrides).
        let noop = derive_psl_ablate(proto, &["nonexistent_rule".into(), "bogus_law".into()]);
        assert_eq!(
            noop,
            derive_psl_mechanical(proto),
            "non-firing skip must equal derive_psl_mechanical for {proto}"
        );

        // Duplicate and reversed skip lists produce identical traces.
        let firing: Vec<String> = base
            .steps
            .iter()
            .filter(|s| !s.rule.starts_with("render_") && !s.rule.starts_with("clean_"))
            .map(|s| s.rule.clone())
            .collect();
        if firing.len() >= 2 {
            let a = vec![firing[0].clone(), firing[1].clone()];
            let rev = vec![firing[1].clone(), firing[0].clone()];
            let dup = vec![firing[0].clone(), firing[1].clone(), firing[0].clone()];
            let tr_a = derive_psl_ablate(proto, &a);
            assert_eq!(
                tr_a,
                derive_psl_ablate(proto, &rev),
                "skip order invariance for {proto}"
            );
            assert_eq!(
                tr_a,
                derive_psl_ablate(proto, &dup),
                "skip idempotence for {proto}"
            );
            for skipped in &a {
                assert!(
                    tr_a.steps.iter().all(|s| &s.rule != skipped),
                    "skipped rule {skipped} still appeared for {proto}"
                );
            }
        }
    }
}

#[test]
fn law_10_east_slavic_exhaustive_singles_and_pairs_round_trip() {
    // All 32 Ukrainian letters excluding ґ (documented lossy merger with г -> g).
    let uk_alpha: Vec<char> = "абвгдеєжзиіїйклмнопрстуфхцчшщьюя".chars().collect();
    let mut uk_failures = Vec::new();
    for &a in &uk_alpha {
        // Word-initial ь is phonotactically impossible; `j` without a preceding consonant is `й`.
        if a == 'ь' {
            continue;
        }
        let s = a.to_string();
        let r = verify_uk_round_trip(&s);
        if !r.exact {
            uk_failures.push(format!("{s} -> {} -> {}", r.ruthenian, r.round_tripped));
        }
        for &b in &uk_alpha {
            // `ь` only occurs after a consonant; `й` after a consonant can occur in compounds.
            if b == 'ь' && "аеєиіїоуюяйь".contains(a) {
                continue;
            }
            let pair: String = [a, b].into_iter().collect();
            let r = verify_uk_round_trip(&pair);
            if !r.exact {
                uk_failures.push(format!("{pair} -> {} -> {}", r.ruthenian, r.round_tripped));
            }
        }
    }
    assert!(
        uk_failures.is_empty(),
        "UK round-trip failures ({}): {:?}",
        uk_failures.len(),
        &uk_failures[..uk_failures.len().min(20)]
    );

    // All 32 Belarusian letters including ў.
    let be_alpha: Vec<char> = "абвгдеёжзійклмнопрстуўфхцчшыьэюя".chars().collect();
    let mut be_failures = Vec::new();
    for &a in &be_alpha {
        if a == 'ь' {
            continue;
        }
        let s = a.to_string();
        let r = verify_be_round_trip(&s);
        if !r.exact {
            be_failures.push(format!("{s} -> {} -> {}", r.ruthenian, r.round_tripped));
        }
        for &b in &be_alpha {
            if b == 'ь' && "аеёіоуыэюяйь".contains(a) {
                continue;
            }
            let pair: String = [a, b].into_iter().collect();
            let r = verify_be_round_trip(&pair);
            if !r.exact {
                be_failures.push(format!("{pair} -> {} -> {}", r.ruthenian, r.round_tripped));
            }
        }
    }
    assert!(
        be_failures.is_empty(),
        "BE round-trip failures ({}): {:?}",
        be_failures.len(),
        &be_failures[..be_failures.len().min(20)]
    );

    // Real Ukrainian consonant+й words (regression for `d'j` decoding as `ь` instead of `й`),
    // plus tricky 3-letter boundary triples across both alphabets.
    for word in [
        "підйом",
        "зйомка",
        "обйом",
        "відйом",
        "вйо",
        "Підйом",
        "ПІДЙОМ",
        "м'ясо",
        "з'їзд",
        "об'єкт",
        "бьа",
    ] {
        let r = verify_uk_round_trip(word);
        assert!(
            r.exact,
            "UK word round-trip failed for {word}: {} -> {}",
            r.ruthenian, r.round_tripped
        );
    }
    let uk_tricky: Vec<char> = "бдзсцчшщйьаеєиіїоуюя".chars().collect();
    let mut uk_triples = Vec::new();
    for &a in &uk_tricky {
        if a == 'ь' {
            continue;
        }
        for &b in &uk_tricky {
            if b == 'ь' && "аеєиіїоуюяйь".contains(a) {
                continue;
            }
            for &c in &uk_tricky {
                if c == 'ь' && "аеєиіїоуюяйь".contains(b) {
                    continue;
                }
                let s: String = [a, b, c].into_iter().collect();
                let r = verify_uk_round_trip(&s);
                if !r.exact {
                    uk_triples.push(format!("{s} -> {} -> {}", r.ruthenian, r.round_tripped));
                }
            }
        }
    }
    assert!(
        uk_triples.is_empty(),
        "UK triple round-trip failures ({}): {:?}",
        uk_triples.len(),
        &uk_triples[..uk_triples.len().min(20)]
    );

    let be_tricky: Vec<char> = "бдзсцчшйьуўаеёіоэюя".chars().collect();
    let mut be_triples = Vec::new();
    for &a in &be_tricky {
        if a == 'ь' {
            continue;
        }
        for &b in &be_tricky {
            if b == 'ь' && "аеёіоуэюяйь".contains(a) {
                continue;
            }
            for &c in &be_tricky {
                if c == 'ь' && "аеёіоуэюяйь".contains(b) {
                    continue;
                }
                let s: String = [a, b, c].into_iter().collect();
                let r = verify_be_round_trip(&s);
                if !r.exact {
                    be_triples.push(format!("{s} -> {} -> {}", r.ruthenian, r.round_tripped));
                }
            }
        }
    }
    assert!(
        be_triples.is_empty(),
        "BE triple round-trip failures ({}): {:?}",
        be_triples.len(),
        &be_triples[..be_triples.len().min(20)]
    );
}

#[test]
fn law_11_ocs_doublet_idempotence_and_orthography() {
    let words = [
        "golova", "gorod", "moloko", "bjerjeg", "djerjevo", "svjetcza", "mjedzza", "odin",
        "oljenj", "dom", "kniga", "voda", "polje", "ruka", "noczj", "ljes", "svjet", "vorota",
        "zoloto", "poroh",
    ];
    for w in words {
        let d1 = generate_ocs_doublet(w);
        assert!(
            is_valid_ruthenian_ascii(&d1.learned),
            "OCS doublet of {w:?} is not valid Ruthenian ASCII: {:?}",
            d1.learned
        );
        if d1.eligible {
            assert_ne!(
                d1.learned, d1.native,
                "eligible OCS doublet of {w:?} must differ from native"
            );
            // Applying OCS doublet conversion a second time is idempotent.
            let d2 = generate_ocs_doublet(&d1.learned);
            assert_eq!(
                d2.learned, d1.learned,
                "OCS doublet not idempotent for {w:?} -> {:?} -> {:?}",
                d1.learned, d2.learned
            );
        } else {
            assert_eq!(
                d1.learned, d1.native,
                "ineligible word {w:?} must return native unchanged"
            );
        }
    }
}

/// Naczaljnoje `*a-` prinimajet `j`; sojuz `*a` i slova s nim ostajut bjez nego.
#[test]
fn initial_a_takes_prothetic_j_except_the_conjunction() {
    for (proto, expected) in [
        ("*aviti", "javitj"),
        ("*agoda", "jagoda"),
        ("*azъ", "jaz"),
        ("*avorъ", "javor"),
        ("*a", "a"),
        ("*abo", "abo"),
        ("*aby", "aby"),
        ("*ale", "alje"),
        ("*axati", "ahatj"),
    ] {
        assert_eq!(
            slovnik_phonology::derive_psl(proto).output,
            expected,
            "{proto}"
        );
    }
}

/// A tense jer stays after a word-initial cluster and falls elsewhere.
#[test]
fn tense_jer_after_an_initial_cluster_is_i() {
    for (proto, word) in [
        ("*smьjati", "smijatj"),
        ("*zmьja", "zmija"),
        ("*trьje", "trije"),
        ("*kopьje", "kopjje"),
        ("*ostrьje", "ostrjje"),
    ] {
        assert_eq!(slovnik_phonology::derive_psl(proto).output, word, "{proto}");
    }
    let one = slovnik_phonology::derive_psl("*pьjanъ").output;
    assert!(!one.contains('i'), "{one}");
}
