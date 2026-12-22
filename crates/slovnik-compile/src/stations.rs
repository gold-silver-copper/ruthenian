//! Precomputed datasets the pages read (`out/site-data/stations/`):
//! `bible_parallel.json`, `featured_entries.json` and the word lists of the
//! East Slavic text converter, with Russian and Ukrainian input keys.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use serde::Serialize;
use slovnik_ling::{
    EastSlavicLang, Pos, TransducerLexicon, is_morph_rule_source, sanitize_ruthenian_ascii,
    transduce_east_slavic,
};
use slovnik_phonology::{
    derive_adjective, derive_psl, is_valid_ruthenian_ascii, project_trace_to_russian,
    project_trace_to_ukrainian,
};

use crate::CompileError;
use crate::compiler::CompiledLexicon;
use crate::model::{CompiledEntry, Layer};
use crate::qru_site::{PureProvenanceOut, pos_to_ruthenian, pure_provenance};
use crate::raw::pos_to_ling;

fn write_station_json<T: Serialize>(
    stations_dir: &Path,
    filename: &str,
    value: &T,
) -> Result<(), CompileError> {
    let path = stations_dir.join(filename);
    if filename == MT_LEXICON {
        crate::emit::write_json_compact(&path, value)
    } else {
        crate::emit::write_json_pretty(&path, value)
    }
}

// ---------------------------------------------------------------------------
// 1. Commuting Square (Pure-Ruthenian Projection)
// ---------------------------------------------------------------------------

// ---------------------------------------------------------------------------
// 2 & 3. Bible Parallel + Corpus Stats (100% Pure Ruthenian)
// ---------------------------------------------------------------------------

#[derive(Debug, Serialize)]
struct ParallelVerse {
    verse: usize,
    ruthenian_from_ru: String,
    ruthenian_from_uk: String,
}

#[derive(Debug, Serialize)]
struct ParallelPassage {
    id: String,
    title: String,
    reference: String,
    verses: Vec<ParallelVerse>,
}

#[derive(Debug, Serialize)]
struct BibleParallelReport {
    passages: Vec<ParallelPassage>,
}

fn strip_footnotes_and_stress(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut in_bracket = false;
    for ch in s.chars() {
        if matches!(ch as u32, 0x0300..=0x0302) {
            continue;
        }
        if ch == '[' {
            in_bracket = true;
            continue;
        }
        if ch == ']' {
            in_bracket = false;
            continue;
        }
        if !in_bracket && ch != '_' {
            out.push(ch);
        }
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn parse_leading_verse_num(line: &str) -> Option<(usize, &str)> {
    let trimmed = line.trim();
    let mut digits_end = 0;
    for (idx, c) in trimmed.char_indices() {
        if c.is_ascii_digit() {
            digits_end = idx + c.len_utf8();
        } else {
            break;
        }
    }
    if digits_end == 0 {
        return None;
    }
    let num: usize = trimmed.get(..digits_end)?.parse().ok()?;
    let rest = trimmed.get(digits_end..)?.trim();
    if rest.is_empty() {
        return None;
    }
    Some((num, rest))
}

fn extract_ru_chapter(
    lines: &[&str],
    book_marker: &str,
    chapter: usize,
) -> BTreeMap<usize, String> {
    let mut out = BTreeMap::new();
    let chapter_header = format!("=== {chapter} ===");
    let mut in_book = false;
    let mut in_chapter = false;

    for &raw in lines {
        let s = raw.trim();
        if s.starts_with("== ") && s.ends_with(" ==") {
            if in_book {
                break;
            }
            if s.contains(book_marker) {
                in_book = true;
            }
            continue;
        }
        if !in_book {
            continue;
        }
        if s.starts_with("=== ") && s.ends_with(" ===") {
            if in_chapter {
                break;
            }
            if s == chapter_header {
                in_chapter = true;
            }
            continue;
        }
        if in_chapter && let Some((vnum, text)) = parse_leading_verse_num(s) {
            out.insert(vnum, strip_footnotes_and_stress(text));
        }
    }
    out
}

fn extract_uk_chapter(
    lines: &[&str],
    book_title: &str,
    chapter: usize,
    min_line: usize,
) -> BTreeMap<usize, String> {
    let mut out = BTreeMap::new();
    let chapter_str = chapter.to_string();
    let next_chapter_str = (chapter + 1).to_string();
    let mut in_book = false;
    let mut in_chapter = false;

    for (idx, &raw) in lines.iter().enumerate() {
        if idx < min_line {
            continue;
        }
        let s = raw.trim();
        if s.is_empty() {
            continue;
        }
        if !in_book {
            if s == book_title {
                in_book = true;
            }
            continue;
        }
        if !in_chapter {
            if s == "ПРИПОВІСТЕЙ" || (s.starts_with("КНИГА") && s.contains("ПРИПОВІСТЕЙ"))
            {
                break;
            }
            if s == chapter_str {
                in_chapter = true;
            }
            continue;
        }
        if s == next_chapter_str {
            break;
        }
        if let Some((vnum, text)) = parse_leading_verse_num(s) {
            out.insert(vnum, strip_footnotes_and_stress(text));
        } else if out.is_empty() && s.len() > 25 {
            out.insert(1, strip_footnotes_and_stress(s));
        }
    }
    out
}

const CORPUS_SHARD_DEPTH: usize = 2;
const CORPUS_MAX_POSTINGS_PER_WORD: usize = 6;

#[derive(Debug, Serialize)]
struct CorpusIndexManifest {
    max_depth: usize,
    verses: usize,
    words: usize,
    shards: BTreeMap<String, usize>,
}

fn format_bible_book_abbrev(raw: &str) -> String {
    let trimmed = raw.trim();
    let known = match trimmed {
        "Бытие" => Some("Byt."),
        "Исход" => Some("Ish."),
        "Левит" => Some("Ljev."),
        "Числа" => Some("Czis."),
        "Второзаконие" => Some("Vtor."),
        "Книга Иисуса Навина" => Some("Nav."),
        "Книга Судей израилевых" => Some("Sud."),
        "Книга Руфи" => Some("Rufj"),
        "Первая книга Царств" => Some("1 Car."),
        "Вторая книга Царств" => Some("2 Car."),
        "Третья книга Царств" => Some("3 Car."),
        "Четвертая книга Царств" => Some("4 Car."),
        "Первая книга Паралипоменон" => Some("1 Par."),
        "Вторая книга Паралипоменон" => Some("2 Par."),
        "Первая книга Ездры" => Some("1 Jezd."),
        "Книга Неемии" => Some("Njejem."),
        "Вторая книга Ездры" => Some("2 Jezd."),
        "Книга Товита" => Some("Tov."),
        "Книга Иудифи" => Some("Iudif."),
        "Книга Есфири" => Some("Jesf."),
        "Книга Иова" => Some("Iov"),
        "Псалтирь" => Some("Ps."),
        "Притчи Соломона" => Some("Prit."),
        "Книга Екклезиаста" => Some("Jekkl."),
        "Песнь песней Соломона" => Some("Pjesn."),
        "Книга Премудрости Соломона" => Some("Prjem."),
        "Книга Премудрости Иисуса, сына Сирахова" => Some("Sir."),
        "Книга пророка Исаии" => Some("Is."),
        "Книга пророка Иеремии" => Some("Ijer."),
        "Плач Иеремии" => Some("Placz"),
        "Послание Иеремии" => Some("Posl. Ijer."),
        "Книга пророка Варуха" => Some("Var."),
        "Книга пророка Иезекииля" => Some("Ijez."),
        "Книга пророка Даниила" => Some("Dan."),
        "Книга пророка Осии" => Some("Os."),
        "Книга пророка Иоиля" => Some("Ioil."),
        "Книга пророка Амоса" => Some("Am."),
        "Книга пророка Авдия" => Some("Avd."),
        "Книга пророка Ионы" => Some("Ion."),
        "Книга пророка Михея" => Some("Mih."),
        "Книга пророка Наума" => Some("Naum"),
        "Книга пророка Аввакума" => Some("Avv."),
        "Книга пророка Софонии" => Some("Sof."),
        "Книга пророка Аггея" => Some("Agg."),
        "Книга пророка Захарии" => Some("Zah."),
        "Книга пророка Малахии" => Some("Mal."),
        "Первая книга Маккавейская" => Some("1 Makk."),
        "Вторая книга Маккавейская" => Some("2 Makk."),
        "Третья книга Маккавейская" => Some("3 Makk."),
        "Третья книга Ездры" => Some("3 Jezd."),
        "От Матфея святое благовествование" | "От Матфея" => {
            Some("Mf.")
        }
        "От Марка святое благовествование" | "От Марка" => {
            Some("Mk.")
        }
        "От Луки святое благовествование" | "От Луки" => {
            Some("Lk.")
        }
        "От Иоанна святое благовествование" | "От Иоанна" => {
            Some("In.")
        }
        "Деяния святых апостолов" => Some("Djejan."),
        "Соборное послание святого апостола Иакова" => {
            Some("Iak.")
        }
        "Первое соборное послание святого апостола Петра" => {
            Some("1 Pjet.")
        }
        "Второе соборное послание святого апостола Петра" => {
            Some("2 Pjet.")
        }
        "Первое соборное послание святого апостола Иоанна" => {
            Some("1 In.")
        }
        "Второе соборное послание святого апостола Иоанна" => {
            Some("2 In.")
        }
        "Третье соборное послание святого апостола Иоанна" => {
            Some("3 In.")
        }
        "Соборное послание святого апостола Иуды" => {
            Some("Iud.")
        }
        "Послание к Римлянам святого апостола Павла" => {
            Some("Rim.")
        }
        "Первое послание к Коринфянам святого апостола Павла" => {
            Some("1 Kor.")
        }
        "Второе послание к Коринфянам святого апостола Павла" => {
            Some("2 Kor.")
        }
        "Послание к Галатам святого апостола Павла" => {
            Some("Gal.")
        }
        "Послание к Ефесянам святого апостола Павла" => {
            Some("Jef.")
        }
        "Послание к Филиппийцам святого апостола Павла" => {
            Some("Flp.")
        }
        "Послание к Колоссянам святого апостола Павла" => {
            Some("Kol.")
        }
        "Первое послание к Фессалоникийцам (Солунянам) святого апостола Павла" => {
            Some("1 Fjes.")
        }
        "Второе послание к Фессалоникийцам (Солунянам) святого апостола Павла" => {
            Some("2 Fjes.")
        }
        "Первое послание к Тимофею святого апостола Павла" => {
            Some("1 Tim.")
        }
        "Второе послание к Тимофею святого апостола Павла" => {
            Some("2 Tim.")
        }
        "Послание к Титу святого апостола Павла" => Some("Tit."),
        "Послание к Филимону святого апостола Павла" => {
            Some("Flm.")
        }
        "Послание к Евреям святого апостола Павла" => {
            Some("Jevr.")
        }
        "Откровение святого Иоанна Богослова" => Some("Otkr."),
        _ => None,
    };
    if let Some(abbrev) = known {
        return abbrev.to_owned();
    }
    sanitize_ruthenian_ascii(trimmed)
}

fn format_bible_chapter(raw: &str) -> String {
    let trimmed = raw.trim();
    if !trimmed.is_empty() && trimmed.chars().all(|c| c.is_ascii_digit()) {
        return trimmed.to_owned();
    }
    match trimmed {
        "Предисловие" => "Prjed.".to_owned(),
        "Примечания" => "Prim.".to_owned(),
        other => sanitize_ruthenian_ascii(other),
    }
}

fn format_bible_ref(book: &str, chapter: &str, verse: usize) -> String {
    match (book.is_empty(), chapter.is_empty()) {
        (false, false) => format!("{book} {chapter}:{verse}"),
        (false, true) => format!("{book} {verse}"),
        (true, false) => format!("Bibl. {chapter}:{verse}"),
        (true, true) => format!("Bibl. {verse}"),
    }
}

fn extract_corpus_tokens(verse: &str) -> BTreeSet<String> {
    let mut tokens = BTreeSet::new();
    let mut current = String::new();
    for ch in verse.chars() {
        if ch.is_ascii_alphabetic() {
            current.push(ch.to_ascii_lowercase());
        } else if ch == '\'' && !current.is_empty() {
            current.push('\'');
        } else if current.len() >= 2 {
            tokens.insert(std::mem::take(&mut current));
        } else {
            current.clear();
        }
    }
    if current.len() >= 2 {
        tokens.insert(current);
    }
    tokens
}

fn emit_corpus_index(
    site_data_dir: &Path,
    verses: usize,
    inverted_index: BTreeMap<String, Vec<[String; 2]>>,
) -> Result<(), CompileError> {
    let corpus_dir = site_data_dir.join("corpus");
    let idx_dir = corpus_dir.join("idx");
    fs::create_dir_all(&idx_dir).map_err(|e| CompileError::Io {
        path: idx_dir.display().to_string(),
        source: e,
    })?;

    let words = inverted_index.len();
    let mut shards: BTreeMap<String, BTreeMap<String, Vec<[String; 2]>>> = BTreeMap::new();
    for (word, postings) in inverted_index {
        let key = crate::emit::shard_prefix(&word, CORPUS_SHARD_DEPTH, true);
        shards.entry(key).or_default().insert(word, postings);
    }

    let mut shard_counts: BTreeMap<String, usize> = BTreeMap::new();
    for (key, bucket) in &shards {
        crate::emit::write_json_compact(&idx_dir.join(format!("{key}.json")), bucket)?;
        shard_counts.insert(key.clone(), bucket.len());
    }

    let manifest = CorpusIndexManifest {
        max_depth: CORPUS_SHARD_DEPTH,
        verses,
        words,
        shards: shard_counts,
    };
    write_station_json(&corpus_dir, "manifest.json", &manifest)
}

pub(crate) fn transduce_ru_sentence(ru: &str, mt_lex: &TransducerLexicon) -> String {
    let out = transduce_east_slavic(ru, EastSlavicLang::Ru, mt_lex).output;
    sanitize_ruthenian_ascii(&out)
}

fn transduce_uk_sentence(uk: &str, mt_lex: &TransducerLexicon) -> String {
    let clean = strip_footnotes_and_stress(uk);
    let out = transduce_east_slavic(&clean, EastSlavicLang::Uk, mt_lex).output;
    sanitize_ruthenian_ascii(&out)
}

fn build_passage(
    id: &str,
    title: &str,
    reference: &str,
    ru_verses: &BTreeMap<usize, String>,
    uk_verses: &BTreeMap<usize, String>,
    verse_range: std::ops::RangeInclusive<usize>,
    mt_lex: &TransducerLexicon,
) -> ParallelPassage {
    let mut verses = Vec::new();
    for v in verse_range {
        let ru = ru_verses.get(&v).cloned().unwrap_or_default();
        let uk = uk_verses.get(&v).cloned().unwrap_or_default();
        if ru.is_empty() && uk.is_empty() {
            continue;
        }
        let qru_ru = if ru.is_empty() {
            String::new()
        } else {
            transduce_ru_sentence(&ru, mt_lex)
        };
        let qru_uk = if uk.is_empty() {
            String::new()
        } else {
            transduce_uk_sentence(&uk, mt_lex)
        };
        verses.push(ParallelVerse {
            verse: v,
            ruthenian_from_ru: qru_ru,
            ruthenian_from_uk: qru_uk,
        });
    }
    ParallelPassage {
        id: id.to_owned(),
        title: title.to_owned(),
        reference: reference.to_owned(),
        verses,
    }
}

/// Stihi russkoj Bibliji: glava, nomjer i tjekst.
pub(crate) fn bible_verses(text: &str) -> Vec<(String, usize, String)> {
    let mut out = Vec::new();
    let mut book = String::new();
    let mut chapter = String::new();
    for line in text.lines() {
        let trimmed = line.trim();
        if let Some(ch) = trimmed
            .strip_prefix("=== ")
            .and_then(|r| r.strip_suffix(" ==="))
        {
            chapter = format_bible_chapter(ch);
        } else if let Some(name) = trimmed
            .strip_prefix("== ")
            .and_then(|r| r.strip_suffix(" =="))
        {
            book = format_bible_book_abbrev(name);
            chapter.clear();
        } else if let Some((n, body)) = parse_leading_verse_num(line) {
            let place = format!("{book} {chapter}").trim().to_owned();
            out.push((place, n, strip_footnotes_and_stress(body)));
        }
    }
    out
}

fn emit_bible_and_corpus_stations(
    bibles_dir: &Path,
    site_data_dir: &Path,
    stations_dir: &Path,
    mt_lex: &TransducerLexicon,
) -> Result<(), CompileError> {
    let ru_path = bibles_dir.join("biblija_ru.txt");
    let uk_path = bibles_dir.join("biblija_ukr.txt");

    let ru_text = if ru_path.exists() {
        fs::read_to_string(&ru_path).map_err(|e| CompileError::Io {
            path: ru_path.display().to_string(),
            source: e,
        })?
    } else {
        String::new()
    };
    let uk_text = if uk_path.exists() {
        fs::read_to_string(&uk_path).map_err(|e| CompileError::Io {
            path: uk_path.display().to_string(),
            source: e,
        })?
    } else {
        String::new()
    };

    let ru_lines: Vec<&str> = ru_text.lines().collect();
    let uk_lines: Vec<&str> = uk_text.lines().collect();

    let mut indexed_verses = 0usize;
    let mut inverted_index: BTreeMap<String, Vec<[String; 2]>> = BTreeMap::new();
    let mut current_book = String::new();
    let mut current_chapter = String::new();
    for &line in &ru_lines {
        let trimmed = line.trim();
        if let Some(ch) = trimmed
            .strip_prefix("=== ")
            .and_then(|r| r.strip_suffix(" ==="))
        {
            current_chapter = format_bible_chapter(ch);
            continue;
        }
        if let Some(book) = trimmed
            .strip_prefix("== ")
            .and_then(|r| r.strip_suffix(" =="))
        {
            current_book = format_bible_book_abbrev(book);
            current_chapter.clear();
            continue;
        }
        if let Some((vnum, body)) = parse_leading_verse_num(line) {
            let clean = strip_footnotes_and_stress(body);
            let qru = transduce_ru_sentence(&clean, mt_lex);
            if !qru.is_empty() {
                indexed_verses += 1;
                let reference = format_bible_ref(&current_book, &current_chapter, vnum);
                for token in extract_corpus_tokens(&qru) {
                    let postings = inverted_index.entry(token).or_default();
                    if postings.len() < CORPUS_MAX_POSTINGS_PER_WORD
                        && !postings.iter().any(|[_, existing]| existing == &qru)
                    {
                        postings.push([reference.clone(), qru.clone()]);
                    }
                }
            }
        }
    }

    let gen1_ru = extract_ru_chapter(&ru_lines, "Бытие", 1);
    let gen1_uk = extract_uk_chapter(&uk_lines, "Буття", 1, 900);

    // The Ukrainian source has no Psalter text, so the second Old Testament
    // passage is taken from the Sermon on the Mount instead.
    let mat5_ru = extract_ru_chapter(&ru_lines, "От Матфея", 5);
    let mat5_uk = extract_uk_chapter(&uk_lines, "Матвія", 5, 48_000);

    let mat6_ru = extract_ru_chapter(&ru_lines, "От Матфея", 6);
    let mat6_uk = extract_uk_chapter(&uk_lines, "Матвія", 6, 48_000);

    let john1_ru = extract_ru_chapter(&ru_lines, "От Иоанна", 1);
    let john1_uk = extract_uk_chapter(&uk_lines, "Івана", 1, 55_000);

    let mut passages = vec![
        build_passage(
            "genesis-1",
            "Bytije 1 (Sotvorjenije mira)",
            "Byt. 1:1–10",
            &gen1_ru,
            &gen1_uk,
            1..=10,
            mt_lex,
        ),
        build_passage(
            "matthew-5",
            "Matfjej 5 (Blazzenstva)",
            "Mf. 5:3–12",
            &mat5_ru,
            &mat5_uk,
            3..=12,
            mt_lex,
        ),
        build_passage(
            "matthew-6",
            "Matfjej 6 (Molitva Gospodnja)",
            "Mf. 6:9–13",
            &mat6_ru,
            &mat6_uk,
            9..=13,
            mt_lex,
        ),
        build_passage(
            "john-1",
            "Ioann 1 (Slovo v naczali)",
            "In. 1:1–14",
            &john1_ru,
            &john1_uk,
            1..=14,
            mt_lex,
        ),
    ];

    // A parallel reading needs both columns.
    passages.retain(|p| {
        p.verses.iter().any(|v| !v.ruthenian_from_ru.is_empty())
            && p.verses.iter().any(|v| !v.ruthenian_from_uk.is_empty())
    });

    let bible_report = BibleParallelReport { passages };
    write_station_json(stations_dir, "bible_parallel.json", &bible_report)?;

    emit_corpus_index(site_data_dir, indexed_verses, inverted_index)?;

    Ok(())
}

// ---------------------------------------------------------------------------
// 4. Dialectometry (100% Pure Ruthenian)
// ---------------------------------------------------------------------------

// ---------------------------------------------------------------------------
// 5. Colexification & §12.4 Synonym Layer Showcase (100% Pure Ruthenian)
// ---------------------------------------------------------------------------

// ---------------------------------------------------------------------------
// 6. PCFP Comparison (Pure-Ruthenian Cell Labels)
// ---------------------------------------------------------------------------

// ---------------------------------------------------------------------------
// 7. Word Families (100% Pure Ruthenian)
// ---------------------------------------------------------------------------

// ---------------------------------------------------------------------------
// 8. PIE Roots (100% Pure Ruthenian ASCII)
// ---------------------------------------------------------------------------

// ---------------------------------------------------------------------------
// 9. Phoneme Census
// ---------------------------------------------------------------------------

// ---------------------------------------------------------------------------
// 10. Typology & FST Complexity (100% Pure Ruthenian)
// ---------------------------------------------------------------------------

// ---------------------------------------------------------------------------
// 11. Featured Entries Showcase (40 iconic words across all 5 layers)
// ---------------------------------------------------------------------------

const FEATURED_HEADWORDS: &[&str] = &[
    "golova",
    "glava",
    "gorod",
    "grad",
    "dom",
    "voda",
    "svjetcza",
    "svjeszcza",
    "mjedzza",
    "mjezzda",
    "ljes",
    "notczj'",
    "notczj",
    "drug",
    "otjec",
    "nacija",
    "univjersitjet",
    "muzjej",
    "filosofija",
    "demokratija",
    "doktor",
    "forma",
    "kompjutjer",
    "mjetro",
    "moloko",
    "mljeko",
    "bjerjeg",
    "brjeg",
    "djerjevo",
    "drjevo",
    "ruka",
    "pjatj",
    "mylo",
    "odin",
    "jedinyj",
    "oljenj",
    "zzena",
    "kniga",
    "okno",
    "polje",
    "carica",
    "czitatjelj",
    "dobrostj",
    "vodoprovod",
    "slovo",
    "svjet",
];

#[derive(Debug, Serialize)]
struct FeaturedEntryOut<'a> {
    word: &'a str,
    pos: &'a str,
    pos_qru: &'static str,
    syllables: &'a [String],
    gloss: String,
    provenance: PureProvenanceOut,
}

fn emit_featured_entries(
    stations_dir: &Path,
    lexicon: &CompiledLexicon,
) -> Result<(), CompileError> {
    let mut selected: Vec<&CompiledEntry> = Vec::new();
    let mut seen_words: BTreeSet<&str> = BTreeSet::new();

    for &target in FEATURED_HEADWORDS {
        if selected.len() >= 40 {
            break;
        }
        // Animate nouns are cited with a capital (`Drug`), so the noun is looked
        // up in both spellings before any other part of speech of the word.
        let capitalized: String = {
            let mut chars = target.chars();
            chars
                .next()
                .map(|c| c.to_ascii_uppercase().to_string() + chars.as_str())
                .unwrap_or_default()
        };
        let found = lexicon
            .first(target, "noun")
            .or_else(|| lexicon.first(&capitalized, "noun"))
            .or_else(|| lexicon.first(target, "verb"))
            .or_else(|| lexicon.first(target, "adj"))
            .or_else(|| {
                lexicon
                    .entries
                    .values()
                    .find(|e| e.pos == "noun" && e.word.eq_ignore_ascii_case(target))
            })
            .or_else(|| {
                lexicon
                    .entries
                    .values()
                    .find(|e| e.word.eq_ignore_ascii_case(target))
            });
        if let Some(entry) = found
            && seen_words.insert(entry.word.as_str())
        {
            selected.push(entry);
        }
    }

    if selected.len() < 40 {
        for layer in [
            Layer::Layer1ProtoSlavic,
            Layer::Layer1OcsDoublet,
            Layer::Layer2DerivationReplay,
            Layer::Layer2MorphSegmentation,
            Layer::Layer3LearnedLoan,
            Layer::Layer4ModernIpaLoan,
            Layer::Layer4ModernSpellingLoan,
            Layer::Layer5FallbackAligned,
            Layer::Layer5FallbackOrtho,
        ] {
            let mut added_for_layer = 0usize;
            for entry in lexicon.entries.values() {
                if selected.len() >= 40 || added_for_layer >= 4 {
                    break;
                }
                if entry.provenance.layer == layer && !seen_words.contains(entry.word.as_str()) {
                    seen_words.insert(entry.word.as_str());
                    selected.push(entry);
                    added_for_layer += 1;
                }
            }
        }
    }

    let out: Vec<FeaturedEntryOut<'_>> = selected
        .into_iter()
        .map(|e| FeaturedEntryOut {
            word: &e.word,
            pos: &e.pos,
            pos_qru: pos_to_ruthenian(&e.pos),
            syllables: &e.syllables,
            gloss: e.first_gloss(),
            provenance: pure_provenance(&e.provenance),
        })
        .collect();

    write_station_json(stations_dir, "featured_entries.json", &out)
}

const MT_LEXICON: &str = "mt_lexicon.json";
const MT_LIMIT_PER_LANG: usize = 8_000;

fn mt_source(raw: &str, lang: EastSlavicLang, pos: Pos) -> Option<String> {
    let src = crate::emit::normalize_source(raw);
    if src.is_empty()
        || !src
            .chars()
            .all(|c| ('\u{0400}'..='\u{052f}').contains(&c) && c.is_alphabetic())
        || (src.chars().nth(1).is_none() && !matches!(pos, Pos::Particle | Pos::Conjunction))
        || is_morph_rule_source(lang, &src)
    {
        return None;
    }
    Some(src)
}

/// A source has exactly one winner across both lookup tables. In particular a
/// lower-ranked exact form must not shadow a higher-ranked inflectable lemma.
pub(crate) fn build_mt_lexicon(lexicon: &CompiledLexicon) -> TransducerLexicon {
    let mut ranked: Vec<_> = lexicon
        .entries
        .values()
        .filter(|e| {
            e.provenance.layer <= Layer::Layer3LearnedLoan
                && !e.word.contains(' ')
                && is_valid_ruthenian_ascii(&e.word)
        })
        .collect();
    ranked.sort_by_cached_key(|e| e.rank_key());
    let mut mt_lex = TransducerLexicon::default();
    let mut languages = [
        ("ru", EastSlavicLang::Ru, BTreeSet::new()),
        ("uk", EastSlavicLang::Uk, BTreeSet::new()),
    ];
    for entry in ranked {
        if languages
            .iter()
            .all(|(_, _, seen)| seen.len() >= MT_LIMIT_PER_LANG)
        {
            break;
        }
        let pos = match entry.pos.as_str() {
            "adjective" => Pos::Adjective,
            code => pos_to_ling(code),
        };
        let lemma = match pos {
            Pos::Noun | Pos::Verb | Pos::Adjective => true,
            Pos::Adverb | Pos::Conjunction | Pos::Particle | Pos::Preposition => false,
            Pos::Pronoun | Pos::Numeral | Pos::Other => continue,
        };
        let trace = entry
            .provenance
            .source_etymon
            .as_deref()
            .filter(|s| entry.provenance.layer == Layer::Layer1ProtoSlavic && s.starts_with('*'))
            .map(|s| {
                let proto = s.split_once('#').map_or(s, |(proto, _)| proto);
                match pos {
                    Pos::Adjective => derive_adjective(proto),
                    _ => derive_psl(proto),
                }
            });
        for (code, lang, seen) in &mut languages {
            let projected = trace.as_ref().map(|trace| match lang {
                EastSlavicLang::Ru => project_trace_to_russian(trace),
                EastSlavicLang::Uk => project_trace_to_ukrainian(trace, pos == Pos::Verb),
            });
            let attested = entry
                .provenance
                .attested_sources
                .get(*code)
                .into_iter()
                .flatten();
            for raw in attested.chain(projected.iter()) {
                if seen.len() >= MT_LIMIT_PER_LANG {
                    break;
                }
                let Some(src) = mt_source(raw, *lang, pos) else {
                    continue;
                };
                if !seen.insert(src.clone()) {
                    continue;
                }
                if lemma {
                    mt_lex.insert_lemma(*lang, &src, &entry.word, pos);
                } else {
                    mt_lex.insert_form(*lang, &src, &entry.word);
                }
            }
        }
    }
    mt_lex
}

/// Emit station datasets and offline analyses.
pub fn emit_all_stations(
    site_data_dir: &Path,
    bibles_dir: &Path,
    lexicon: &CompiledLexicon,
) -> Result<(), CompileError> {
    let stations_dir = site_data_dir.join("stations");
    let mt_lex = build_mt_lexicon(lexicon);
    write_station_json(&stations_dir, MT_LEXICON, &mt_lex)?;
    emit_bible_and_corpus_stations(bibles_dir, site_data_dir, &stations_dir, &mt_lex)?;
    emit_featured_entries(&stations_dir, lexicon)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mt_normalizes_before_protecting_grammar_even_for_conflicting_pos() {
        use EastSlavicLang::{Ru, Uk};
        for (lang, src) in [(Ru, "Е́СТЬ"), (Uk, "вони"), (Ru, "него"), (Uk, "для")]
        {
            assert_eq!(mt_source(src, lang, Pos::Noun), None);
        }
        assert_eq!(
            mt_source(" Се́рдце ", Ru, Pos::Noun).as_deref(),
            Some("сердце")
        );
        assert_eq!(mt_source("і", Uk, Pos::Conjunction).as_deref(), Some("і"));
        for bad in ["", "і", "дві мови", "miсто"] {
            assert_eq!(mt_source(bad, Uk, Pos::Noun), None);
        }
    }

    #[test]
    fn bible_corpus_index_is_deterministic_capped_and_pure_ruthenian() {
        let base =
            std::env::temp_dir().join(format!("slovnik_corpus_idx_test_{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        let bibles_dir = base.join("bibles");
        let empty_bibles = base.join("empty_bibles");
        let out_a = base.join("site_a");
        let out_b = base.join("site_b");
        let out_empty = base.join("site_empty");
        fs::create_dir_all(&bibles_dir).unwrap();
        fs::create_dir_all(&empty_bibles).unwrap();

        fs::write(
            bibles_dir.join("biblija_ru.txt"),
            concat!(
                "== Бытие ==\n",
                "=== 1 ===\n",
                "1 В начале сотворил Бог небо и землю.\n",
                "2 Свет и лес над водою.\n",
                "3 Свет воссиял первый раз.\n",
                "4 Свет второй раз.\n",
                "5 Свет третий раз.\n",
                "6 Свет четвертый раз.\n",
                "7 Свет пятый раз.\n",
                "8 Свет шестой раз.\n",
                "9 Свет седьмой раз.\n",
                "== Псалтирь ==\n",
                "=== 22 ===\n",
                "1 Господь — Пастырь мой.\n",
                "== От Матфея святое благовествование ==\n",
                "=== 5 ===\n",
                "3 Блаженны нищие духом.\n",
                "== От Иоанна святое благовествование ==\n",
                "=== 1 ===\n",
                "1 В начале было Слово.\n",
            ),
        )
        .unwrap();

        let mut mt_lex = TransducerLexicon::default();
        mt_lex.insert_lemma(EastSlavicLang::Ru, "бог", "Bog", Pos::Noun);
        mt_lex.insert_lemma(EastSlavicLang::Ru, "лес", "ljes", Pos::Noun);
        mt_lex.insert_lemma(EastSlavicLang::Ru, "слово", "slovo", Pos::Noun);

        emit_bible_and_corpus_stations(&bibles_dir, &out_a, &out_a.join("stations"), &mt_lex)
            .unwrap();
        emit_bible_and_corpus_stations(&bibles_dir, &out_b, &out_b.join("stations"), &mt_lex)
            .unwrap();

        let manifest_a = fs::read(out_a.join("corpus/manifest.json")).unwrap();
        let manifest_b = fs::read(out_b.join("corpus/manifest.json")).unwrap();
        assert_eq!(manifest_a, manifest_b);

        let manifest: serde_json::Value = serde_json::from_slice(&manifest_a).unwrap();
        assert_eq!(manifest["max_depth"], 2);
        assert_eq!(manifest["verses"], 12);
        let shards = manifest["shards"].as_object().unwrap();
        let total_shard_words: usize = shards
            .values()
            .map(|v| usize::try_from(v.as_u64().unwrap()).unwrap())
            .sum();
        assert_eq!(
            manifest["words"].as_u64().unwrap(),
            total_shard_words as u64
        );

        let mut violations = Vec::new();
        crate::qru_site::audit_pure_ruthenian_json_value(
            &manifest,
            "corpus/manifest.json",
            &mut violations,
        );
        for key in shards.keys() {
            let rel = format!("corpus/idx/{key}.json");
            let bytes_a = fs::read(out_a.join(&rel)).unwrap();
            let bytes_b = fs::read(out_b.join(&rel)).unwrap();
            assert_eq!(bytes_a, bytes_b, "non-deterministic shard {rel}");
            let shard_val: serde_json::Value = serde_json::from_slice(&bytes_a).unwrap();
            crate::qru_site::audit_pure_ruthenian_json_value(&shard_val, &rel, &mut violations);
        }
        assert!(
            violations.is_empty(),
            "purity violations in corpus index: {violations:?}"
        );

        let bo: serde_json::Value =
            serde_json::from_slice(&fs::read(out_a.join("corpus/idx/bo.json")).unwrap()).unwrap();
        assert_eq!(bo["bog"][0][0], "Byt. 1:1");

        let lj: serde_json::Value =
            serde_json::from_slice(&fs::read(out_a.join("corpus/idx/lj.json")).unwrap()).unwrap();
        assert_eq!(lj["ljes"][0][0], "Byt. 1:2");

        let pa: serde_json::Value =
            serde_json::from_slice(&fs::read(out_a.join("corpus/idx/pa.json")).unwrap()).unwrap();
        assert_eq!(pa["pastyrj"][0][0], "Ps. 22:1");

        let du: serde_json::Value =
            serde_json::from_slice(&fs::read(out_a.join("corpus/idx/du.json")).unwrap()).unwrap();
        assert_eq!(du["duhom"][0][0], "Mf. 5:3");

        let sl: serde_json::Value =
            serde_json::from_slice(&fs::read(out_a.join("corpus/idx/sl.json")).unwrap()).unwrap();
        assert_eq!(sl["slovo"][0][0], "In. 1:1");

        let sv: serde_json::Value =
            serde_json::from_slice(&fs::read(out_a.join("corpus/idx/sv.json")).unwrap()).unwrap();
        assert_eq!(sv["svjet"].as_array().unwrap().len(), 6);

        // Missing biblija_ru.txt must still emit a valid empty manifest.
        emit_bible_and_corpus_stations(
            &empty_bibles,
            &out_empty,
            &out_empty.join("stations"),
            &mt_lex,
        )
        .unwrap();
        let empty_manifest: serde_json::Value =
            serde_json::from_slice(&fs::read(out_empty.join("corpus/manifest.json")).unwrap())
                .unwrap();
        assert_eq!(empty_manifest["max_depth"], 2);
        assert_eq!(empty_manifest["verses"], 0);
        assert_eq!(empty_manifest["words"], 0);
        assert!(empty_manifest["shards"].as_object().unwrap().is_empty());

        let _ = fs::remove_dir_all(&base);
    }
}
