//! Deterministic 5-layer Ruthenian Wiktionary compiler (`slovnik-compile`).
//!
//! Pure function of `(pinned Kaikki JSONL dumps + MANIFEST.sha256, Bibles, checked-in rules)`
//! emitting:
//! 1. Standard Wiktextract JSONL dump (`slovnik-qru.jsonl`, `lang_code: "qru"`, `lang: "Ruthenian"`),
//! 2. Sharded static site search & entry detail JSON (`site-data/search/`, `site-data/entries/`),
//! 3. `site-data/colophon.json` with verified SHA-256 manifest and checked superset proof,
//! 4. Precomputed datasets of the pages (`site-data/stations/`).
//!
//! Zero timestamps, zero randomness, zero `HashMap`/`HashSet` iteration order,
//! `#![forbid(unsafe_code)]`, and zero panics outside tests.

#![forbid(unsafe_code)]
#![cfg_attr(
    not(test),
    deny(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::indexing_slicing,
        clippy::panic
    )
)]

pub mod compiler;
pub mod core;
pub mod emit;
pub mod equivalents;
pub mod etym;
pub mod families;
pub mod guess;
pub mod layer0;
pub mod layer1;
pub mod manifest;
pub mod model;
pub mod origin;
pub mod ortho;
pub mod paradigm;
pub mod qru_site;
pub mod raw;
pub mod roots;
pub mod stations;

use std::fmt;

pub use compiler::{CompileConfig, CompiledLexicon, compile_lexicon};
pub use emit::{emit_colophon, emit_jsonl, emit_search_and_entry_shards};
pub use qru_site::emit_ui_qru_catalog;
pub use roots::emit_roots;
pub use stations::emit_all_stations;

/// Structured error returned by compilation or emission stages.
#[derive(Debug)]
pub enum CompileError {
    Io {
        path: String,
        source: std::io::Error,
    },
    Serialize {
        path: String,
        source: serde_json::Error,
    },
    ManifestMismatch(String),
    SupersetInvariantViolation(String),
    CliUsage(String),
}

impl fmt::Display for CompileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io { path, source } => write!(f, "I/O error at {path}: {source}"),
            Self::Serialize { path, source } => write!(f, "JSON error at {path}: {source}"),
            Self::ManifestMismatch(msg) => write!(f, "manifest verification failed: {msg}"),
            Self::SupersetInvariantViolation(msg) => {
                write!(f, "superset totality invariant failed: {msg}")
            }
            Self::CliUsage(msg) => write!(f, "CLI usage error: {msg}"),
        }
    }
}

impl std::error::Error for CompileError {}

/// Run the entire end-to-end compilation and emit `slovnik-qru.jsonl` + `site-data/`.
pub fn run_full_build(config: &CompileConfig) -> Result<CompiledLexicon, CompileError> {
    let lexicon = compile_lexicon(config)?;
    let site_data_dir = config.out_dir.join("site-data");
    emit_jsonl(&config.out_dir, &lexicon)?;
    emit_ui_qru_catalog(&site_data_dir)?;
    emit_colophon(&site_data_dir, &lexicon)?;
    emit_search_and_entry_shards(&site_data_dir, &lexicon)?;
    emit_all_stations(&site_data_dir, &config.bibles_dir, &lexicon)?;
    emit_roots(&config.dumps_dir, &site_data_dir)?;
    let entries: Vec<&model::CompiledEntry> = lexicon.entries.values().collect();
    let families = families::Families::new(&entries);
    let summary = families::emit_families(
        &site_data_dir,
        &config.out_dir,
        &entries,
        &families,
        &lexicon,
    )?;
    println!("roots and paths: {summary}");
    let mt = stations::build_mt_lexicon(&lexicon);
    core::emit_core(&site_data_dir, &lexicon.core, &lexicon.entries, |line| {
        stations::transduce_ru_sentence(line, &mt)
    })?;
    Ok(lexicon)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::manifest::sha256_file;
    use crate::model::Layer;
    use std::collections::BTreeMap;
    use std::fs;
    use std::path::{Path, PathBuf};

    fn make_temp_dir(label: &str) -> PathBuf {
        let base = std::env::temp_dir().join(format!(
            "slovnik_compile_test_{}_{}",
            std::process::id(),
            label
        ));
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(&base).unwrap();
        base
    }

    fn write_fixture_dumps(dumps_dir: &Path, bibles_dir: &Path) {
        fs::create_dir_all(dumps_dir).unwrap();
        fs::create_dir_all(bibles_dir).unwrap();

        // Layer 0: PIE, PBS, Latin, AncientGreek, Sanskrit
        fs::write(
            dumps_dir.join("ProtoIndoEuropean.jsonl"),
            concat!(
                r#"{"word":"*gelH-","pos":"root","lang_code":"ine-pro","senses":[{"glosses":["head, round object"]}],"descendants":[{"lang_code":"ine-bsl-pro","word":"*galˀwā́ˀ","descendants":[{"lang_code":"sla-pro","word":"*golvà"}]},{"lang_code":"sa","word":"gala"},{"lang_code":"la","word":"glomus"}]}"#,
                "\n"
            ),
        )
        .unwrap();

        fs::write(
            dumps_dir.join("ProtoBaltoSlavic.jsonl"),
            concat!(
                r#"{"word":"*galˀwā́ˀ","pos":"noun","lang_code":"ine-bsl-pro","senses":[{"glosses":["head"]}],"descendants":[{"lang_code":"sla-pro","word":"*golvà"}]}"#,
                "\n"
            ),
        )
        .unwrap();

        fs::write(
            dumps_dir.join("Latin.jsonl"),
            concat!(
                r#"{"word":"natio","pos":"noun","lang_code":"la","forms":[{"form":"nātiōnis","tags":["genitive","singular"]}]}"#,
                "\n",
                r#"{"word":"universitas","pos":"noun","lang_code":"la","forms":[{"form":"ūniversitātis","tags":["genitive","singular"]}]}"#,
                "\n",
                r#"{"word":"museum","pos":"noun","lang_code":"la","forms":[{"form":"mūsēī","tags":["genitive","singular"]}]}"#,
                "\n"
            ),
        )
        .unwrap();

        fs::write(
            dumps_dir.join("AncientGreek.jsonl"),
            concat!(
                r#"{"word":"φιλοσοφία","pos":"noun","lang_code":"grc","forms":[{"form":"philosophía","tags":["romanization"]}]}"#,
                "\n"
            ),
        )
        .unwrap();

        fs::write(
            dumps_dir.join("Sanskrit.jsonl"),
            concat!(
                r#"{"word":"योग","pos":"noun","lang_code":"sa","forms":[{"form":"yoga","tags":["romanization"]}]}"#,
                "\n"
            ),
        )
        .unwrap();

        // Layer 1: Proto-Slavic with descendants across RU, UK, PL, CU, BE, CS, SH, BG
        fs::write(
            dumps_dir.join("ProtoSlavic.jsonl"),
            concat!(
                r#"{"word":"*golvà","pos":"noun","lang_code":"sla-pro","senses":[{"glosses":["head"]}],"descendants":[{"lang_code":"ru","word":"голова́"},{"lang_code":"uk","word":"голова́"},{"lang_code":"be","word":"галава́"},{"lang_code":"pl","word":"głowa"},{"lang_code":"cu","word":"глава"},{"lang_code":"cs","word":"hlava"},{"lang_code":"sh","word":"glava"},{"lang_code":"bg","word":"глава"}]}"#,
                "\n",
                r#"{"word":"*gordъ","pos":"noun","lang_code":"sla-pro","senses":[{"glosses":["city, town"]}],"descendants":[{"lang_code":"ru","word":"го́род"},{"lang_code":"uk","word":"го́род"},{"lang_code":"pl","word":"gród"},{"lang_code":"cu","word":"градъ"}]}"#,
                "\n",
                r#"{"word":"*vodà","pos":"noun","lang_code":"sla-pro","senses":[{"glosses":["water"]}],"descendants":[{"lang_code":"ru","word":"вода́"},{"lang_code":"uk","word":"вода́"},{"lang_code":"pl","word":"woda"},{"lang_code":"cu","word":"вода"}]}"#,
                "\n",
                r#"{"word":"*cěsarь","pos":"noun","lang_code":"sla-pro","senses":[{"glosses":["tsar, emperor"]}],"descendants":[{"lang_code":"ru","word":"царь"},{"lang_code":"uk","word":"цар"},{"lang_code":"pl","word":"car"}]}"#,
                "\n"
            ),
        )
        .unwrap();

        // Russian: includes Layer 1 cognates, derivational form-of (`царица` MUST be kept!),
        // purely inflectional form-of (`воды` MUST be skipped!), §12.3 Latin/Greek loans,
        // and a Layer 5 yat-recoverable word (`хлеб`).
        fs::write(
            dumps_dir.join("Russian.jsonl"),
            concat!(
                r#"{"word":"голова","pos":"noun","lang_code":"ru","senses":[{"glosses":["head (body part)"]}],"forms":[{"form":"голова","tags":["nominative","singular"]},{"form":"головы","tags":["genitive","singular"]},{"form":"голове","tags":["dative","singular"]},{"form":"голову","tags":["accusative","singular"]},{"form":"головой","tags":["instrumental","singular"]},{"form":"голове","tags":["prepositional","singular"]},{"form":"головы","tags":["nominative","plural"]},{"form":"голов","tags":["genitive","plural"]},{"form":"головам","tags":["dative","plural"]},{"form":"головы","tags":["accusative","plural"]},{"form":"головами","tags":["instrumental","plural"]},{"form":"головах","tags":["prepositional","plural"]}]}"#,
                "\n",
                r#"{"word":"царь","pos":"noun","lang_code":"ru","senses":[{"glosses":["tsar"]}]}"#,
                "\n",
                r#"{"word":"царица","pos":"noun","lang_code":"ru","etymology_templates":[{"name":"af","args":{"1":"ru","2":"царь","3":"-ица"}}],"senses":[{"glosses":["female equivalent of царь: tsarina"],"tags":["feminine","form-of"],"categories":["Russian lemmas"],"form_of":[{"word":"царь"}]}]}"#,
                "\n",
                r#"{"word":"воды","pos":"noun","lang_code":"ru","senses":[{"glosses":["genitive singular of вода"],"tags":["form-of","genitive","singular"],"form_of":[{"word":"вода"}]}]}"#,
                "\n",
                r#"{"word":"нация","pos":"noun","lang_code":"ru","etymology_templates":[{"name":"bor+","args":{"1":"ru","2":"la","3":"nātiō"}}],"senses":[{"glosses":["nation"]}]}"#,
                "\n",
                r#"{"word":"университет","pos":"noun","lang_code":"ru","etymology_templates":[{"name":"der","args":{"1":"ru","2":"la","3":"ūniversitās"}}],"senses":[{"glosses":["university"]}]}"#,
                "\n",
                r#"{"word":"философия","pos":"noun","lang_code":"ru","etymology_templates":[{"name":"bor","args":{"1":"ru","2":"grc","3":"φιλοσοφία"}}],"senses":[{"glosses":["philosophy"]}]}"#,
                "\n",
                r#"{"word":"хлеб","pos":"noun","lang_code":"ru","senses":[{"glosses":["bread"]}]}"#,
                "\n"
            ),
        )
        .unwrap();

        // Ukrainian: Layer 1 cognate + Layer 5 yat witness `хліб`
        fs::write(
            dumps_dir.join("Ukrainian.jsonl"),
            concat!(
                r#"{"word":"голова","pos":"noun","lang_code":"uk","senses":[{"glosses":["head"]}]}"#,
                "\n",
                r#"{"word":"хліб","pos":"noun","lang_code":"uk","senses":[{"glosses":["bread"]}]}"#,
                "\n"
            ),
        )
        .unwrap();

        // Polish: Layer 1 cognate + Polish Etymology tree citing Proto-Slavic *lěsъ
        fs::write(
            dumps_dir.join("Polish.jsonl"),
            concat!(
                r#"{"word":"głowa","pos":"noun","lang_code":"pl","senses":[{"glosses":["head"]}]}"#,
                "\n",
                r#"{"word":"las","pos":"noun","lang_code":"pl","etymology_text":"Etymology tree\nProto-Slavic *lěsъ\nPolish las","senses":[{"glosses":["forest, woods"]}]}"#,
                "\n"
            ),
        )
        .unwrap();

        // English: combining acute stress on RU translations (`голова́`, `хле́б`),
        // synonym competition on "head" (golova [L1] vs glava [OCS] vs capitulum [L3]),
        // IPA loan (`computer`), and spelling-only tail (`quasar`).
        fs::write(
            dumps_dir.join("English.jsonl"),
            concat!(
                r#"{"word":"head","pos":"noun","lang_code":"en","senses":[{"glosses":["uppermost part of body"]}],"translations":[{"lang_code":"ru","word":"голова́"},{"lang_code":"uk","word":"голова́"},{"lang_code":"pl","word":"głowa"},{"lang_code":"cu","word":"глава"}]}"#,
                "\n",
                r#"{"word":"bread","pos":"noun","lang_code":"en","senses":[{"glosses":["baked food made of flour"]}],"translations":[{"lang_code":"ru","word":"хле́б"},{"lang_code":"uk","word":"хліб"}]}"#,
                "\n",
                r#"{"word":"computer","pos":"noun","lang_code":"en","sounds":[{"ipa":"/kəmˈpjuːtə(ɹ)/","tags":["Received-Pronunciation"]}],"senses":[{"glosses":["programmable electronic device"]}]}"#,
                "\n",
                r#"{"word":"museum","pos":"noun","lang_code":"en","etymology_templates":[{"name":"bor","args":{"1":"en","2":"la","3":"museum"}}],"senses":[{"glosses":["institution displaying artifacts"]}]}"#,
                "\n",
                r#"{"word":"quasar","pos":"noun","lang_code":"en","senses":[{"glosses":["luminous active galactic nucleus"]}]}"#,
                "\n"
            ),
        )
        .unwrap();

        // Generate valid MANIFEST.sha256 for every dump file created above
        let mut manifest_lines = Vec::new();
        let mut names: Vec<String> = fs::read_dir(dumps_dir)
            .unwrap()
            .filter_map(|e| e.ok())
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        for name in names {
            let (hash, _) = sha256_file(&dumps_dir.join(&name)).unwrap();
            manifest_lines.push(format!("{hash}  {name}"));
        }
        fs::write(
            dumps_dir.join("MANIFEST.sha256"),
            manifest_lines.join("\n") + "\n",
        )
        .unwrap();

        // Minimal parallel Bible fixtures
        fs::write(
            bibles_dir.join("biblija_ru.txt"),
            "== Бытие ==\n=== 1 ===\n1 В начале сотворил Бог небо и землю.\n2 Земля же была безвидна и пуста.\n",
        )
        .unwrap();
        fs::write(
            bibles_dir.join("biblija_ukr.txt"),
            "Буття\n1\nНа поча́тку Бог створив небо та землю.\n2 А земля́ була пуста та порожня.\n",
        )
        .unwrap();
    }

    fn collect_all_files_bytes(root: &Path) -> BTreeMap<String, Vec<u8>> {
        fn walk(base: &Path, dir: &Path, out: &mut BTreeMap<String, Vec<u8>>) {
            let mut entries: Vec<_> = fs::read_dir(dir).unwrap().filter_map(|e| e.ok()).collect();
            entries.sort_by_key(|e| e.file_name());
            for entry in entries {
                let p = entry.path();
                if p.is_dir() {
                    walk(base, &p, out);
                } else {
                    let rel = p.strip_prefix(base).unwrap().to_string_lossy().into_owned();
                    let bytes = fs::read(&p).unwrap();
                    out.insert(rel, bytes);
                }
            }
        }
        let mut out = BTreeMap::new();
        walk(root, root, &mut out);
        out
    }

    #[test]
    fn reconstruction_identity_normalizes_accents_not_yat_or_page_number() {
        use crate::layer1::psl_identity;
        assert_eq!(
            psl_identity("*pàsti", Some(2)),
            psl_identity("pasti", Some(2))
        );
        assert_ne!(
            psl_identity("*pasti", Some(1)),
            psl_identity("pasti", Some(2))
        );
        assert_ne!(psl_identity("lisъ", None), psl_identity("lěsъ", None));
        assert_eq!(psl_identity("bez", None), psl_identity("bez(ъ)", None));
    }

    #[test]
    fn homonyms_keep_their_own_sources_hints_stems_and_equivalents() {
        let work = make_temp_dir("homonyms");
        fs::write(work.join("ProtoSlavic.jsonl"),r#"{"word":"*lisъ","pos":"noun","senses":[{"glosses":["fox"]}],"descendants":[{"lang_code":"ru","word":"лис"}]}
{"word":"*lěsъ","pos":"noun","senses":[{"glosses":["forest, woods"]}],"descendants":[{"lang_code":"ru","word":"лес"}]}
{"word":"*listopadъ","pos":"noun","senses":[{"glosses":["November"]}],"descendants":[{"lang_code":"pl","word":"listopad"}]}
{"word":"*viděti","pos":"verb","senses":[{"glosses":["to see"]}],"descendants":[{"lang_code":"ru","word":"видеть"}]}
{"word":"*věděti","pos":"verb","senses":[{"glosses":["to know"]}],"descendants":[{"lang_code":"ru","word":"ведать"}]}
{"word":"*znati","pos":"verb","senses":[{"glosses":["to know"]}],"descendants":[{"lang_code":"ru","word":"знать"}]}
{"word":"pasti","pos":"verb","etymology_number":"1","forms":[{"form":"paslъ","tags":["l-participle"]}],"senses":[{"glosses":["to pasture"]}],"descendants":[{"lang_code":"uk","word":"пасти"}]}
{"word":"pàsti","pos":"verb","etymology_number":2,"forms":[{"form":"padlъ","tags":["l-participle"]}],"senses":[{"glosses":["to fall"]}],"descendants":[{"lang_code":"uk","word":"пасти"}]}
{"word":"*padati","pos":"verb","senses":[{"glosses":["to fall"]}],"descendants":[{"lang_code":"ru","word":"падать"}]}
{"word":"pьsati","pos":"verb","forms":[{"form":"pišǫ","tags":["first-person","present","singular"]}],"senses":[{"glosses":["to write"]}],"descendants":[{"lang_code":"ru","word":"писать"}]}
"#).unwrap();
        fs::write(work.join("Polish.jsonl"),r#"{"word":"lis","pos":"noun","senses":[{"glosses":["abbreviation of listopad"],"tags":["abbreviation","alt-of"],"alt_of":[{"word":"listopad"}]}]}
"#).unwrap();
        fs::write(work.join("Russian.jsonl"),r#"{"word":"лис","pos":"noun","senses":[{"glosses":["fox"],"tags":["animate"]}]}
{"word":"лес","pos":"noun","senses":[{"glosses":["forest, woods"],"tags":["inanimate"]}]}
{"word":"писать","pos":"verb","etymology_number":"1","forms":[{"form":"пи́шут","tags":["third-person","plural","present"]}],"senses":[{"glosses":["to write"]}]}
{"word":"писать","pos":"verb","etymology_number":"2","senses":[{"glosses":["to urinate, to pee, to piss"]}],"etymology_templates":[{"name":"bor+","args":{"2":"de","3":"pissen"}},{"name":"der","args":{"2":"la-vul","3":"*pissiāre"}}]}
"#).unwrap();
        fs::write(work.join("English.jsonl"),r#"{"word":"know","pos":"verb","senses":[{"glosses":["know"]}],"translations":[{"code":"ru","word":"знать"},{"code":"ru","word":"ведать"}]}
{"word":"fall","pos":"verb","senses":[{"glosses":["fall"]}],"translations":[{"code":"uk","word":"пасти"},{"code":"ru","word":"падать"}]}
{"word":"write","pos":"verb","senses":[{"glosses":["write"]}],"translations":[{"code":"ru","word":"писать"}]}
{"word":"urinate","pos":"verb","senses":[{"glosses":["urinate"]}],"translations":[{"code":"ru","word":"писать"}]}
"#).unwrap();
        let lex = compile_lexicon(&CompileConfig {
            dumps_dir: work.clone(),
            bibles_dir: work.clone(),
            out_dir: work.clone(),
            verify_manifest: false,
            max_entries_per_lang: None,
        })
        .unwrap();
        let lookup =
            |w: &str, p: &str, id: &str| &lex.entries[&(w.to_owned(), p.to_owned(), id.to_owned())];
        assert_eq!(
            lookup("Lis", "noun", "*lisъ").provenance.attested_sources["ru"],
            ["лис"]
        );
        assert_eq!(
            lookup("ljes", "noun", "*lěsъ").provenance.attested_sources["ru"],
            ["лес"]
        );
        assert!(
            !lookup("ljes", "noun", "*lěsъ")
                .provenance
                .attested_sources
                .contains_key("pl")
        );
        assert!(
            lookup("listopad", "noun", "*listopadъ")
                .provenance
                .attested_sources["pl"]
                .iter()
                .any(|w| w == "lis")
        );
        let see = lookup("vidjetj", "verb", "*viděti");
        let know = lookup("vjedjetj", "verb", "*věděti");
        assert_eq!((see.h, know.h), (None, None), "root yat keeps them apart");
        assert_eq!(know.first_gloss(), "znatj");
        assert!(see.senses.is_empty());
        assert_eq!(
            lex.first("znatj", "verb").unwrap().synonyms[0].word,
            know.word
        );
        let graze = lookup("pasti", "verb", "*pasti#1");
        let fall = lookup("pasti", "verb", "*pasti#2");
        assert_ne!(graze.h, fall.h);
        assert_eq!(
            (graze.hidden_stem, fall.hidden_stem),
            (Some('s'), Some('d'))
        );
        for (entry, present, past) in [(graze, "pasu", "pasl"), (fall, "padu", "pal")] {
            let forms = crate::paradigm::generate_entry_forms(entry);
            assert!(forms.iter().any(|f| f.form == present));
            assert!(forms.iter().any(|f| f.form == past));
        }
        assert!(!graze.provenance.attested_sources.contains_key("en"));
        assert_eq!(fall.provenance.attested_sources["en"], ["fall"]);
        assert_eq!(
            lookup("pisatj'", "verb", "*pьsati")
                .provenance
                .attested_sources["en"],
            ["write"]
        );
        assert_eq!(
            lookup("pisatj", "verb", "de:pissen")
                .provenance
                .attested_sources["en"],
            ["urinate"]
        );
        fs::remove_dir_all(work).unwrap();
    }

    #[test]
    fn synthetic_5layer_invariants_and_cognate_merging() {
        let work = make_temp_dir("invariants");
        let dumps = work.join("dumps");
        let bibles = work.join("bibles");
        let out_dir = work.join("out");
        write_fixture_dumps(&dumps, &bibles);

        let cfg = CompileConfig {
            dumps_dir: dumps,
            bibles_dir: bibles,
            out_dir: out_dir.clone(),
            verify_manifest: true,
            max_entries_per_lang: None,
        };
        let lex = run_full_build(&cfg).unwrap();

        // 1. Manifest verified strictly
        assert!(lex.manifest.verified);

        // 2. Checked superset totality invariant holds 100.00%
        assert!(lex.audit.totality_verified);
        for lang in ["ru", "uk", "pl", "en"] {
            assert_eq!(
                lex.audit.source_lemmas_mapped.get(lang),
                lex.audit.source_lemmas_total.get(lang),
                "superset lemma mismatch for {lang}"
            );
            assert_eq!(
                lex.audit.source_senses_mapped.get(lang),
                lex.audit.source_senses_total.get(lang),
                "superset sense mismatch for {lang}"
            );
        }

        // 3. Inflectional form-of (`воды`) skipped, derivational (`царица`) KEPT and replayed via Layer 2!
        assert_eq!(lex.audit.form_of_skipped.get("ru").copied(), Some(1));
        let carica_entry = lex
            .entries
            .values()
            .find(|e| {
                e.provenance
                    .attested_sources
                    .get("ru")
                    .is_some_and(|v| v.iter().any(|w| w == "царица"))
            })
            .expect("derivational lemma царица must be preserved (not filtered as inflectional form-of)");
        assert_eq!(carica_entry.provenance.layer, Layer::Layer2DerivationReplay);
        assert_eq!(carica_entry.word_family_root.as_deref(), Some("cjesarj"));

        // 4. Cognate merging: PSl *golvà merges RU голова + UK голова + PL głowa + EN head into ONE `golova`!
        let golova = lex
            .first("golova", "noun")
            .expect("golova entry must exist");
        assert_eq!(golova.provenance.layer, Layer::Layer1ProtoSlavic);
        assert!(golova.provenance.attested_sources.contains_key("ru"));
        assert!(golova.provenance.attested_sources.contains_key("uk"));
        assert!(golova.provenance.attested_sources.contains_key("pl"));
        assert!(golova.provenance.attested_sources.contains_key("en"));
        assert_eq!(golova.provenance.pie_root.as_deref(), Some("*gelH-"));
        assert_eq!(golova.provenance.ocs_doublet.as_deref(), Some("glava"));
        assert_eq!(
            golova.forms.len(),
            24,
            "Layer 1 noun must emit full 24-cell ruthenian-core paradigm"
        );

        // 5. §2.6a productive OCS doublet `glava` generated AND linked, NOT deleted!
        let glava = lex
            .first("glava", "noun")
            .expect("glava §2.6a OCS doublet must exist");
        assert_eq!(glava.provenance.layer, Layer::Layer1OcsDoublet);
        assert_eq!(glava.provenance.doublet_of.as_deref(), Some("golova"));

        // 6. §12.4 synonym ranking on "head": `golova` (L1) ranks above `glava` (OCS), loser NOT deleted!
        assert!(
            golova.synonyms.iter().any(|s| s.word == "glava"),
            "golova should list glava as a ranked synonym"
        );
        assert!(
            glava
                .synonyms
                .iter()
                .any(|s| s.word == "golova" && s.rank_score == 1),
            "glava should rank golova as rank-1 Layer 1 synonym"
        );

        // 7. §12.3 Learned loans directly from Latin/Greek etymons using Layer 0 genitive stems!
        let nacija = lex
            .first("nacija", "noun")
            .expect("Latin natio -> nacija must exist");
        assert_eq!(nacija.provenance.layer, Layer::Layer3LearnedLoan);

        let univ = lex
            .first("univjersitjet", "noun")
            .expect("Latin universitas -> univjersitjet must exist");
        assert_eq!(univ.provenance.layer, Layer::Layer3LearnedLoan);

        let museum = lex
            .first("muzjej", "noun")
            .expect("Latin museum -> muzjej must exist");
        assert_eq!(museum.provenance.layer, Layer::Layer3LearnedLoan);

        let philo = lex
            .first("filosofija", "noun")
            .expect("Greek φιλοσοφία -> filosofija must exist");
        assert_eq!(philo.provenance.layer, Layer::Layer3LearnedLoan);

        // 8. Polish Etymology tree citing Proto-Slavic *lěsъ -> `ljes`!
        let ljes = lex
            .first("ljes", "noun")
            .expect("Polish las via Etymology tree *lěsъ -> ljes must exist");
        assert_eq!(ljes.provenance.layer, Layer::Layer1ProtoSlavic);

        // 9. Layer 5 cognate-aligned yat recovery: RU `хлеб` + UK `хліб` joined via EN `bread` -> `hljeb`!
        let hljeb = lex
            .first("hljeb", "noun")
            .expect("RU хлеб aligned with UK хліб must confirm yat -> hljeb!");
        assert_eq!(hljeb.provenance.layer, Layer::Layer5FallbackAligned);
        assert!(hljeb.provenance.attested_sources.contains_key("ru"));
        assert!(hljeb.provenance.attested_sources.contains_key("uk"));
        assert!(hljeb.provenance.attested_sources.contains_key("en"));

        // 10. Layer 4 English IPA loan (`computer`) & spelling tail (`quasar` -> valid Ruthenian ASCII, no 'q'!)
        assert!(
            lex.entries
                .values()
                .any(|e| e.provenance.layer == Layer::Layer4ModernIpaLoan)
        );
        let quasar = lex
            .entries
            .values()
            .find(|e| {
                e.provenance
                    .attested_sources
                    .get("en")
                    .is_some_and(|v| v.iter().any(|w| w == "quasar"))
            })
            .expect("English tail word quasar must be mapped");
        assert!(slovnik_phonology::is_valid_ruthenian_ascii(&quasar.word));
        assert!(!quasar.word.contains('q'));

        // 11. The station JSON files + colophon + jsonl + search/entry manifests exist!
        assert!(out_dir.join("slovnik-qru.jsonl").exists());
        assert!(out_dir.join("site-data/colophon.json").exists());
        assert!(out_dir.join("site-data/search/manifest.json").exists());
        assert!(out_dir.join("site-data/entries/manifest.json").exists());
        for station in [
            "site-data/stations/bible_parallel.json",
            "site-data/stations/featured_entries.json",
        ] {
            assert!(out_dir.join(station).exists(), "missing dataset {station}");
        }

        let _ = fs::remove_dir_all(&work);
    }

    #[test]
    fn same_run_byte_identical_determinism() {
        let work = make_temp_dir("determinism");
        let dumps = work.join("dumps");
        let bibles = work.join("bibles");
        let out_a = work.join("out_a");
        let out_b = work.join("out_b");
        write_fixture_dumps(&dumps, &bibles);

        let cfg_a = CompileConfig {
            dumps_dir: dumps.clone(),
            bibles_dir: bibles.clone(),
            out_dir: out_a.clone(),
            verify_manifest: true,
            max_entries_per_lang: None,
        };
        let cfg_b = CompileConfig {
            dumps_dir: dumps,
            bibles_dir: bibles,
            out_dir: out_b.clone(),
            verify_manifest: true,
            max_entries_per_lang: None,
        };

        run_full_build(&cfg_a).unwrap();
        run_full_build(&cfg_b).unwrap();

        let files_a = collect_all_files_bytes(&out_a);
        let files_b = collect_all_files_bytes(&out_b);

        assert!(!files_a.is_empty());
        assert_eq!(
            files_a.keys().collect::<Vec<_>>(),
            files_b.keys().collect::<Vec<_>>(),
            "emitted file sets differ between runs"
        );
        for (rel_path, bytes_a) in &files_a {
            let bytes_b = files_b.get(rel_path).unwrap();
            assert_eq!(
                bytes_a, bytes_b,
                "non-deterministic byte difference in emitted file: {rel_path}"
            );
        }

        let _ = fs::remove_dir_all(&work);
    }

    #[test]
    fn strict_manifest_verification_fails_on_tampered_dump() {
        let work = make_temp_dir("manifest_fail");
        let dumps = work.join("dumps");
        let bibles = work.join("bibles");
        let out_dir = work.join("out");
        write_fixture_dumps(&dumps, &bibles);

        // Tamper with Russian.jsonl without updating MANIFEST.sha256
        fs::write(dumps.join("Russian.jsonl"), "{}\n").unwrap();

        let cfg = CompileConfig {
            dumps_dir: dumps,
            bibles_dir: bibles,
            out_dir,
            verify_manifest: true,
            max_entries_per_lang: None,
        };
        let err = run_full_build(&cfg).unwrap_err();
        assert!(
            matches!(err, CompileError::ManifestMismatch(_)),
            "expected ManifestMismatch, got {err}"
        );

        let _ = fs::remove_dir_all(&work);
    }

    #[test]
    fn section_12_3_sanskrit_collision_and_section_12_4_rank_order_laws() {
        use crate::model::{CompiledEntry, Confidence, Provenance, SourceTier};
        use std::collections::BTreeSet;

        let mk_entry = |word: &str, layer: Layer, sources: &[(&str, &str)]| -> CompiledEntry {
            let mut prov = Provenance {
                layer,
                source_etymon: None,
                pie_root: None,
                pbs_etymon: None,
                derivation_steps: Vec::new(),
                attested_sources: BTreeMap::new(),
                reflexes: BTreeMap::new(),
                tier: SourceTier::Modern,
                confidence: Confidence::ExactSoundLaw,
                english_origin: None,
                doublet_of: None,
                ocs_doublet: None,
            };
            for &(l, w) in sources {
                prov.add_source(l, w);
            }
            CompiledEntry {
                h: None,
                hidden_stem: None,
                word: word.to_owned(),
                pos: "noun".to_owned(),
                provenance: prov,
                senses: Vec::new(),
                synonyms: Vec::new(),
                syllables: Vec::new(),
                forms: Vec::new(),
                word_family_root: None,
                origin: None,
                derived_words: BTreeSet::new(),
            }
        };

        // §12.4 strict ordering:
        // L1 (>=2 Slavic) < L1 (1 Slavic, Primary) < L1 (1 Slavic, Secondary)
        // < OCS < L2 < L3 < L4 < L5_aligned < L5_ortho
        let e_l1_multi = mk_entry(
            "golova",
            Layer::Layer1ProtoSlavic,
            &[("ru", "голова"), ("uk", "голова")],
        );
        let e_l1_single_pri = mk_entry("slovo", Layer::Layer1ProtoSlavic, &[("ru", "слово")]);
        let e_l1_single_sec = mk_entry("grod", Layer::Layer1ProtoSlavic, &[("pl", "gród")]);
        let e_ocs = mk_entry("glava", Layer::Layer1OcsDoublet, &[("cu", "глава")]);
        let e_l2 = mk_entry(
            "dobrostj",
            Layer::Layer2DerivationReplay,
            &[("ru", "добрость")],
        );
        let e_l3 = mk_entry("nacija", Layer::Layer3LearnedLoan, &[("ru", "нация")]);
        let e_l4 = mk_entry(
            "kompjutjer",
            Layer::Layer4ModernIpaLoan,
            &[("en", "computer")],
        );
        let e_l5a = mk_entry(
            "hljeb",
            Layer::Layer5FallbackAligned,
            &[("ru", "хлеб"), ("uk", "хліб")],
        );
        let e_l5o = mk_entry("stol", Layer::Layer5FallbackOrtho, &[("ru", "стол")]);

        let ordered = [
            &e_l1_multi,
            &e_l1_single_pri,
            &e_l1_single_sec,
            &e_ocs,
            &e_l2,
            &e_l3,
            &e_l4,
            &e_l5a,
            &e_l5o,
        ];
        for pair in ordered.windows(2) {
            assert!(
                pair[0].rank_key() < pair[1].rank_key(),
                "§12.4 rank order violated: {} ({:?}) should precede {} ({:?})",
                pair[0].word,
                pair[0].rank_key(),
                pair[1].word,
                pair[1].rank_key()
            );
        }

        // §12.3 Sanskrit collision law: inherited Layer 1 word `dom` wins over Sanskrit loan colliding on `dom`!
        let work = make_temp_dir("sanskrit_collision");
        let dumps = work.join("dumps");
        let bibles = work.join("bibles");
        let out_dir = work.join("out");
        fs::create_dir_all(&dumps).unwrap();
        fs::create_dir_all(&bibles).unwrap();
        fs::write(
            dumps.join("ProtoSlavic.jsonl"),
            r#"{"word":"*domъ","pos":"noun","lang_code":"sla-pro","senses":[{"glosses":["house"]}],"descendants":[{"lang_code":"ru","word":"дом"}]}"#.to_owned() + "\n",
        )
        .unwrap();
        fs::write(
            dumps.join("Sanskrit.jsonl"),
            r#"{"word":"दम्","pos":"noun","lang_code":"sa","forms":[{"form":"dom","tags":["romanization"]}]}"#.to_owned() + "\n",
        )
        .unwrap();
        fs::write(
            dumps.join("Russian.jsonl"),
            concat!(
                r#"{"word":"дом","pos":"noun","lang_code":"ru","senses":[{"glosses":["house"]}]}"#,
                "\n",
                r#"{"word":"бездомный","pos":"adj","lang_code":"ru","senses":[{"glosses":["homeless"]}]}"#,
                "\n",
                r#"{"word":"дом-санскр","pos":"noun","lang_code":"ru","etymology_templates":[{"name":"bor","args":{"1":"ru","2":"sa","3":"दम्"}}],"senses":[{"glosses":["hypothetical Sanskrit loan colliding with dom"]}]}"#,
                "\n"
            ),
        )
        .unwrap();
        let cfg = CompileConfig {
            dumps_dir: dumps,
            bibles_dir: bibles,
            out_dir,
            verify_manifest: false,
            max_entries_per_lang: None,
        };
        let lex = run_full_build(&cfg).unwrap();
        let dom = lex.first("dom", "noun").expect("dom must exist");
        assert_eq!(
            dom.provenance.layer,
            Layer::Layer1ProtoSlavic,
            "inherited Slavic must win over §12.3 Sanskrit collision"
        );
        // Untemplated `бездомный` -> `bjezdomnyj` must be caught by Layer 2 morphological segmentation!
        let bjezdomnyj = lex
            .first("bjezdomnyj", "adj")
            .expect("bjezdomnyj must exist");
        assert_eq!(bjezdomnyj.provenance.layer, Layer::Layer2MorphSegmentation);
        assert_eq!(bjezdomnyj.word_family_root.as_deref(), Some("dom"));

        let _ = fs::remove_dir_all(&work);
    }

    #[test]
    fn section_2_1_gender_animacy_citation_marks_and_letterless_guard() {
        let work = make_temp_dir("citation_marks");
        let dumps = work.join("dumps");
        let bibles = work.join("bibles");
        let out_dir = work.join("out");
        fs::create_dir_all(&dumps).unwrap();
        fs::create_dir_all(&bibles).unwrap();

        // Include masculine hushing (*mǫžь animate, *nožь inanimate),
        // feminine i-stems (*noťь inanimate, *myšь animate, *kostь inanimate),
        // animate velar (*drugъ), AND letterless suffix headword (`-ъ`).
        fs::write(
            dumps.join("ProtoSlavic.jsonl"),
            concat!(
                r#"{"word":"*mǫžь","pos":"noun","lang_code":"sla-pro","forms":[{"form":"mǫžь","tags":["canonical","masculine"]}],"senses":[{"glosses":["man, husband"]}],"descendants":[{"lang_code":"ru","word":"муж"}]}"#,
                "\n",
                r#"{"word":"*nožь","pos":"noun","lang_code":"sla-pro","forms":[{"form":"nožь","tags":["canonical","masculine"]}],"senses":[{"glosses":["knife"]}],"descendants":[{"lang_code":"ru","word":"нож"}]}"#,
                "\n",
                r#"{"word":"*noťь","pos":"noun","lang_code":"sla-pro","forms":[{"form":"noťь","tags":["canonical","feminine"]}],"senses":[{"glosses":["night"]}],"descendants":[{"lang_code":"ru","word":"ночь"}]}"#,
                "\n",
                r#"{"word":"*myšь","pos":"noun","lang_code":"sla-pro","forms":[{"form":"myšь","tags":["canonical","feminine"]}],"senses":[{"glosses":["mouse"]}],"descendants":[{"lang_code":"ru","word":"мышь"}]}"#,
                "\n",
                r#"{"word":"*kostь","pos":"noun","lang_code":"sla-pro","forms":[{"form":"kostь","tags":["canonical","feminine"]}],"senses":[{"glosses":["bone"]}],"descendants":[{"lang_code":"ru","word":"кость"}]}"#,
                "\n",
                r#"{"word":"*drugъ","pos":"noun","lang_code":"sla-pro","forms":[{"form":"drugъ","tags":["canonical","masculine"]}],"senses":[{"glosses":["friend"]}],"descendants":[{"lang_code":"ru","word":"друг"}]}"#,
                "\n",
                r#"{"word":"-ъ","pos":"suffix","lang_code":"sla-pro","senses":[{"glosses":["masculine o-stem ending"]}]}"#,
                "\n"
            ),
        )
        .unwrap();

        fs::write(
            dumps.join("Russian.jsonl"),
            concat!(
                r#"{"word":"муж","pos":"noun","lang_code":"ru","senses":[{"glosses":["husband"],"tags":["animate","masculine"]}]}"#,
                "\n",
                r#"{"word":"нож","pos":"noun","lang_code":"ru","senses":[{"glosses":["knife"],"tags":["inanimate","masculine"]}]}"#,
                "\n",
                r#"{"word":"ночь","pos":"noun","lang_code":"ru","senses":[{"glosses":["night"],"tags":["feminine","inanimate"]}]}"#,
                "\n",
                r#"{"word":"мышь","pos":"noun","lang_code":"ru","senses":[{"glosses":["mouse"],"tags":["animate","feminine"]}]}"#,
                "\n",
                r#"{"word":"кость","pos":"noun","lang_code":"ru","senses":[{"glosses":["bone"],"tags":["feminine","inanimate"]}]}"#,
                "\n",
                r#"{"word":"друг","pos":"noun","lang_code":"ru","senses":[{"glosses":["friend"],"tags":["animate","masculine"]}]}"#,
                "\n"
            ),
        )
        .unwrap();

        let cfg = CompileConfig {
            dumps_dir: dumps,
            bibles_dir: bibles,
            out_dir,
            verify_manifest: false,
            max_entries_per_lang: None,
        };
        let lex = run_full_build(&cfg).unwrap();

        // 1. Masculine hushing nouns drop trailing -j, animate capitalized (`Muzz`, `nozz`)
        let muzz = lex
            .first("Muzz", "noun")
            .expect("masculine animate hushing noun must normalize to `Muzz`");
        assert!(
            muzz.forms
                .iter()
                .any(|f| f.form == "muzza" && f.tags == vec!["accusative", "singular"]),
            "animate Muzz must inflect acc sg as muzza"
        );

        let nozz = lex
            .first("nozz", "noun")
            .expect("masculine inanimate hushing noun must normalize to `nozz`");
        assert!(
            nozz.forms
                .iter()
                .any(|f| f.form == "nozzom" && f.tags == vec!["instrumental", "singular"]),
            "hard masculine hushing nozz must inflect ins sg as nozzom"
        );

        // 2. Feminine i-stems take `'` citation mark (`*noťь` -> `notczj'` or `notczj'`, `*myšь` -> `Myszj'`, `*kostь` -> `kostj'`)
        let notcz = lex
            .entries
            .values()
            .find(|e| {
                e.provenance
                    .attested_sources
                    .get("ru")
                    .is_some_and(|v| v.iter().any(|w| w == "ночь"))
            })
            .expect("feminine i-stem *noťь/ночь must exist");
        assert!(
            notcz.word.ends_with("czj'"),
            "feminine i-stem *noťь must end in `czj'`, got {:?}",
            notcz.word
        );
        assert!(
            notcz
                .forms
                .iter()
                .any(|f| f.form.ends_with("czi") && f.tags == vec!["genitive", "singular"]),
            "Declension III {} must inflect gen sg as -czi",
            notcz.word
        );

        let mysz = lex
            .first("Myszj'", "noun")
            .expect("animate feminine i-stem *myšь must normalize to `Myszj'`");
        assert!(
            mysz.forms
                .iter()
                .any(|f| f.form == "myszi" && f.tags == vec!["genitive", "singular"]),
            "Declension III Myszj' must inflect gen sg as myszi"
        );

        let kost = lex
            .first("kostj'", "noun")
            .expect("feminine i-stem *kostь must normalize to `kostj'`");
        assert!(
            kost.forms
                .iter()
                .any(|f| f.form == "kosti" && f.tags == vec!["genitive", "singular"]),
            "Declension III kostj' must inflect gen sg as kosti"
        );

        // 3. Direct unit checks on post-merge `derive_psl` hushing `-j` outputs
        let masc_inan = crate::raw::GrammaticalHints {
            masculine: 2,
            inanimate: 2,
            ..Default::default()
        };
        let masc_anim = crate::raw::GrammaticalHints {
            masculine: 2,
            animate: 2,
            ..Default::default()
        };
        let fem_inan = crate::raw::GrammaticalHints {
            feminine: 2,
            inanimate: 2,
            ..Default::default()
        };
        assert_eq!(
            crate::ortho::apply_section_2_1_citation_form("muzzj", "noun", &masc_anim),
            "Muzz"
        );
        assert_eq!(
            crate::ortho::apply_section_2_1_citation_form("nozzj", "noun", &masc_inan),
            "nozz"
        );
        assert_eq!(
            crate::ortho::apply_section_2_1_citation_form("meczj", "noun", &masc_inan),
            "mecz"
        );
        assert_eq!(
            crate::ortho::apply_section_2_1_citation_form("kljuczj", "noun", &masc_inan),
            "kljucz"
        );
        assert_eq!(
            crate::ortho::apply_section_2_1_citation_form("borszczj", "noun", &masc_inan),
            "borszcz"
        );
        assert_eq!(
            crate::ortho::apply_section_2_1_citation_form("notczj", "noun", &fem_inan),
            "notczj'"
        );
        assert_eq!(
            crate::ortho::apply_section_2_1_citation_form("myszj", "noun", &fem_inan),
            "myszj'"
        );
        assert_eq!(
            crate::ortho::apply_section_2_1_citation_form("kostj", "noun", &fem_inan),
            "kostj'"
        );
        assert_eq!(
            crate::ortho::apply_section_2_1_citation_form("drug", "noun", &masc_anim),
            "Drug"
        );

        // 4. Animate velar noun capitalized (`Drug`) -> acc sg = druga
        let drug = lex
            .first("Drug", "noun")
            .expect("animate *drugъ must normalize to `Drug`");
        assert!(
            drug.forms
                .iter()
                .any(|f| f.form == "druga" && f.tags == vec!["accusative", "singular"]),
            "animate Drug must inflect acc sg as druga"
        );

        // 4. Every emitted entry (including `-ъ` suffix!) has at least one valid ASCII letter
        for entry in lex.entries.values() {
            assert!(
                entry.word.chars().any(|c| c.is_ascii_alphabetic())
                    && slovnik_phonology::is_valid_ruthenian_ascii(&entry.word),
                "invalid or letterless headword emitted: {:?}",
                entry.word
            );
        }

        let _ = fs::remove_dir_all(&work);
    }

    #[test]
    fn site_data_is_100_percent_pure_ruthenian_zero_foreign_scripts_or_english() {
        let work = make_temp_dir("pure_qru_site");
        let dumps = work.join("dumps");
        let bibles = work.join("bibles");
        let out_dir = work.join("out");
        write_fixture_dumps(&dumps, &bibles);

        let cfg = CompileConfig {
            dumps_dir: dumps,
            bibles_dir: bibles,
            out_dir: out_dir.clone(),
            verify_manifest: true,
            max_entries_per_lang: None,
        };
        run_full_build(&cfg).unwrap();

        let site_data = out_dir.join("site-data");
        assert!(
            site_data.join("ui_qru.json").exists(),
            "ui_qru.json missing"
        );
        assert!(site_data.join("search/qru").exists(), "search/qru missing");
        for forbidden in ["ru", "uk", "pl", "en"] {
            assert!(
                !site_data.join("search").join(forbidden).exists(),
                "foreign search shard {forbidden} must not be emitted"
            );
        }

        let files = collect_all_files_bytes(&site_data);

        // Every living word that a one-word entry cites can be searched for,
        // whichever way that entry was derived.
        let found: std::collections::BTreeSet<(String, String)> = files
            .iter()
            .filter(|(rel, _)| rel.starts_with("search/rev/"))
            .flat_map(|(_, bytes)| serde_json::from_slice::<Vec<serde_json::Value>>(bytes).unwrap())
            .map(|r| {
                (
                    r["s"].as_str().unwrap().to_owned(),
                    r["q"].as_str().unwrap().to_owned(),
                )
            })
            .collect();
        let jsonl = std::fs::read_to_string(out_dir.join("slovnik-qru.jsonl")).unwrap();
        let mut cited = 0;
        for line in jsonl.lines() {
            let entry: serde_json::Value = serde_json::from_str(line).unwrap();
            if entry["word"].as_str().unwrap().contains(' ') {
                continue;
            }
            for lang in ["ru", "uk", "be", "pl"] {
                let sources = entry["provenance"]["attested_sources"][lang].as_array();
                for source in sources.into_iter().flatten() {
                    let q = crate::emit::normalize_source(source.as_str().unwrap());
                    if q.chars().count() < 2 || q.contains(char::is_whitespace) {
                        continue;
                    }
                    cited += 1;
                    let key = (lang.to_owned(), q);
                    assert!(found.contains(&key), "{key:?}");
                }
            }
        }
        assert!(cited > 0);

        let mut violations = Vec::new();
        for (rel, bytes) in &files {
            if !rel.ends_with(".json") {
                continue;
            }
            let val: serde_json::Value =
                serde_json::from_slice(bytes).unwrap_or_else(|e| panic!("bad json {rel}: {e}"));
            if rel.starts_with("search/rev/") {
                // Reverse search keys `q` are foreign source queries; audit Ruthenian targets only.
                if let Some(arr) = val.as_array() {
                    for item in arr {
                        if let Some(w) = item.get("w") {
                            crate::qru_site::audit_pure_ruthenian_json_value(
                                w,
                                rel,
                                &mut violations,
                            );
                        }
                        if let Some(l) = item.get("l") {
                            crate::qru_site::audit_pure_ruthenian_json_value(
                                l,
                                rel,
                                &mut violations,
                            );
                        }
                    }
                }
                continue;
            }
            // Root pages cite roots, kin and senses in their own languages.
            if [
                "stations/etymons",
                "stations/doubts",
                "stations/core",
                "stations/langs",
            ]
            .iter()
            .any(|station| rel.starts_with(station))
            {
                continue;
            }
            if rel == "stations/mt_lexicon.json" {
                // Transducer lexicon keys are Cyrillic ru/uk inputs; audit Ruthenian target values only.
                for section in ["forms", "lemmas"] {
                    if let Some(langs) = val.get(section).and_then(|v| v.as_object()) {
                        for entries in langs.values().filter_map(|v| v.as_object()) {
                            for target in entries.values() {
                                let qru_val =
                                    target.as_array().and_then(|a| a.first()).unwrap_or(target);
                                crate::qru_site::audit_pure_ruthenian_json_value(
                                    qru_val,
                                    rel,
                                    &mut violations,
                                );
                            }
                        }
                    }
                }
                continue;
            }
            crate::qru_site::audit_pure_ruthenian_json_value(&val, rel, &mut violations);
        }
        assert!(
            violations.is_empty(),
            "Found {} non-Ruthenian leaks in site-data:\n{}",
            violations.len(),
            violations
                .iter()
                .take(25)
                .cloned()
                .collect::<Vec<_>>()
                .join("\n")
        );

        let _ = fs::remove_dir_all(&work);
    }
}
