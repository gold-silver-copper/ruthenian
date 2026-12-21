//! Procjedurnyj djetjerminirovanyj pjerjevodczik iz anglijska jazyka v rusinskij
//! (`en -> qru`) i ocziszczenije tjekstogo do normativna rusinska pisjma v
//! `ASCII` (§2).
//!
//! Imit dvje zadaczi:
//! 1. Pjerjevoditj vsje ~1.77M sobranyh tolkovanijev vikislovarjego (`glosses`)
//!    v grammaticzeskij rusinskij tjekst v czistom `ASCII` pri raboti
//!    `slovnik-compile`, s oporoj na polnyj sobranyj dvujazycznyj slovarj
//!    `en -> qru` v 963k zapisjev i na `ruthenian-core`.
//! 2. Procjedurno stroitj vjesj tjekst sajtogo, opisanija stancijev,
//!    grammaticzeskije mjetki i izmjenjajemyje soobszczenija (i pri kompiljaciji,
//!    i zzivo v `slovnik-wasm`), s tvjerdoj garantijej: ni odinogo anglijskogo
//!    sluzzebnogo slovogo, ni odinoj kirilliczeskoj bukvy, ni odinogo czuzzogo
//!    nadstrocznogo znakogo, ni odinoj zaprjetnoj bukvy `q/w/x` v prozi.

use crate::Pos;
use ruthenian_core::{
    Animacy, Case, Gender, Number, Person, adjective, bytj, comparative, fallback::is_unreadable,
    l_participle, noun, numeral, ordinal, pronoun, short_adjective, superlative, that, this, verb,
};
use ruthenian_orthography::to_latin_mixed;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Stjepjenj sravnjenijego prilagatjeljnogo (§4.3).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum AdjDegree {
    /// Sravnitjeljnaja stjepjenj: suffiks `-jejsz-`.
    Comparative,
    /// Prjevoshodnaja stjepjenj: `naj-` + sravnitjeljnaja stjepjenj.
    Superlative,
}

/// Dvujazycznyj anglijsko-rusinskij slovarj otkrytyh klassov dlja
/// pjerjevodczikogo.
///
/// Kljuczi jesut anglijskije citatnyje formy v malyh bukvah `ASCII`; znaczenija
/// jesut `(ruthenian_citation, Pos)`, gdje `ruthenian_citation` mozzet njesti
/// znaki citaty po §2.1 (`'` ili vjelikuju pjervuju bukvu dlja
/// oduszevljennosti), da `ruthenian-core` sklonjajet slovo toczno.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct EnQruLexicon {
    /// Anglijskoje slovo → rusinskaja citatnaja forma i czastj rjeczi.
    entries: BTreeMap<String, (String, Pos)>,
}

impl EnQruLexicon {
    /// Pustoj slovarj.
    pub fn new() -> Self {
        Self::default()
    }

    /// Dobavljajet zapisj. Kljucz privodit k malym bukvam; pustyje stroki
    /// propuskajet.
    pub fn insert(&mut self, english: &str, ruthenian_citation: &str, pos: Pos) {
        let key = english.trim().to_ascii_lowercase();
        if !key.is_empty() && !ruthenian_citation.trim().is_empty() {
            self.entries
                .insert(key, (ruthenian_citation.trim().to_owned(), pos));
        }
    }

    /// Nahodit zapisj po anglijskomu slovu v malyh bukvah.
    pub fn get(&self, english: &str) -> Option<(&str, Pos)> {
        self.entries.get(english).map(|(w, p)| (w.as_str(), *p))
    }

    /// Czislo zapisjev.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Jest li slovarj pust.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

/// Oprjedjeljennostj, kotoruju anglijskij artiklj pjerjedajet prilagatjeljnomu
/// (§4, §10.3). Artikljego v rusinskom jazyci nje jest: oprjedjeljennostj
/// vyrazzajet polnaja ili kratkaja forma prilagatjeljnogo.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Definiteness {
    /// Bjez artikljego.
    None,
    /// Artiklj `a` ili `an`: kratkaja forma.
    Indefinite,
    /// Artiklj `the`: polnaja forma.
    Definite,
}

/// Vid zapisi v zakrytom spisoci.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum ClosedKind {
    /// Artiklj: slovogo pjerjevodczik nje piszet, no pomnit oprjedjeljennostj.
    DropArticle(Definiteness),
    /// Prjedlog i padjezz, kotorym on upravljajet (§9.2).
    Prep(&'static str, Case),
    /// Njeizmjenjajemoje slovo ili gotovaja forma.
    Fixed(&'static str),
    /// Licznoje mistoimjenije i jego padjezz bjez prjedlogogo.
    Personal(Person, Number, Gender, Case),
    /// Pritjazzatjeljnaja forma trjetogo licogo nje sja sklonjajet (§5.3).
    Possessive(Number, Gender),
    /// Voprositjeljnoje mistoimjenije `kto` ili `czto` (§5.5).
    Interrogative(Animacy, Case),
    /// Ukazatjeljnoje mistoimjenije: blizkoje ili daljnoje.
    Demonstrative(bool, Number),
    /// Koliczestvjennoje czislitjeljnoje.
    Cardinal(u64),
    /// Stradatjeljnoje priczastije proszedszego vjerjemjy po infinitivu (§7.12).
    Passive(&'static str),
    /// Porjadkovoje czislitjeljnoje.
    Ordinal(u64),
    /// Svjazka i jeje lico i czislo bjez podljezzaszczego.
    Copula(Person, Number),
    /// Pjerfjekt: infinitiv i czislo bjez podljezzaszczego.
    Past(&'static str, Number),
    /// Citatnaja forma suszczestvitjeljnogo.
    Noun(&'static str),
    /// Citatnaja forma prilagatjeljnogo.
    Adj(&'static str),
    /// Infinitiv glagologo.
    Verb(&'static str),
}

/// Otobranoje jadro zakrytyh klassov, slovarnyje tjerminy i slova
/// vyczislitjeljnoj lingvistiki i sajtogo, s normativnymi rusinskimi
/// sootvjetstvijami.
macro_rules! kernel {
    ($($($key:literal)|+ => $entry:expr,)*) => {
        /// Vozvraszczajet zapisj iz jadra po anglijskomu slovu.
        fn lookup_closed(word: &str) -> Option<ClosedKind> {
            use ClosedKind::*;
            use Gender::*;
            use Number::*;
            use Person::*;
            Some(match word {
                $($($key)|+ => $entry,)*
                _ => return None,
            })
        }

        /// Vsje kljuczi dlja provjerki pravopisanijego.
        #[cfg(test)]
        const KERNEL_KEYS: &[&str] = &[$($($key,)+)*];
    };
}

kernel! {
        // Articles -> §4/§10.3 definiteness without articles
        "a" | "an" => DropArticle(Definiteness::Indefinite),
        "the" => DropArticle(Definiteness::Definite),

        // Prepositions with §9.2 Ruthenian case government
        "of" => Prep("", Case::Genitive),
        "from" => Prep("iz", Case::Ablative),
        "without" => Prep("bjez", Case::Genitive),
        "for" => Prep("dlja", Case::Genitive),
        "to" | "toward" | "towards" => Prep("k", Case::Dative),
        "with" => Prep("s", Case::Instrumental),
        "in" | "inside" | "within" => Prep("v", Case::Locative),
        "on" | "upon" => Prep("na", Case::Locative),
        "about" | "concerning" => Prep("o", Case::Locative),
        "into" => Prep("v", Case::Accusative),
        "onto" => Prep("na", Case::Accusative),
        "through" | "across" => Prep("czerjez", Case::Accusative),
        "via" => Prep("skvozj", Case::Accusative),
        "regarding" => Prep("pro", Case::Accusative),
        "under" | "beneath" | "below" => Prep("pod", Case::Instrumental),
        "over" | "above" => Prep("nad", Case::Instrumental),
        "before" => Prep("pjerjed", Case::Instrumental),
        "after" => Prep("po", Case::Locative),
        "between" | "among" | "amongst" => Prep("mjezzdu", Case::Instrumental),
        "against" | "versus" | "vs" => Prep("protiv", Case::Genitive),
        "near" | "beside" => Prep("u", Case::Genitive),
        "around" => Prep("okolo", Case::Genitive),
        "at" | "during" => Prep("pri", Case::Locative),
        "by" => Prep("ot", Case::Ablative),
        "until" | "till" => Prep("do", Case::Ablative),
        "since" => Prep("ot", Case::Ablative),
        "except" | "besides" => Prep("kromje", Case::Genitive),
        "behind" => Prep("za", Case::Instrumental),
        "beyond" => Prep("za", Case::Instrumental),
        "throughout" => Prep("po", Case::Dative),
        "per" => Prep("na", Case::Accusative),
        "along" => Prep("po", Case::Dative),
        "off" => Prep("s", Case::Ablative),
        "out" => Prep("iz", Case::Ablative),
        "like" => Fixed("kak"),
        "than" => Fixed("czem"),

        // Conjunctions, pronouns, determiners, copulas, auxiliaries
        "and" => Fixed("i"),
        "or" => Fixed("ili"),
        "nor" => Fixed("ni"),
        "but" => Fixed("no"),
        "yet" => Fixed("odnako"),
        "so" => Fixed("tak"),
        "because" => Fixed("potomu czto"),
        "if" => Fixed("jesli"),
        "unless" => Fixed("jesli nje"),
        "although" | "though" => Fixed("hotja"),
        "while" | "whereas" => Fixed("poka"),
        "as" => Fixed("kak"),
        "that" => Fixed("czto"),
        "which" => Fixed("kotoryj"),
        "who" => Interrogative(Animacy::Animate, Case::Nominative),
        "whom" => Interrogative(Animacy::Animate, Case::Accusative),
        "whose" => Fixed("czij"),
        "what" => Interrogative(Animacy::Inanimate, Case::Nominative),
        "where" => Fixed("gdje"),
        "when" => Fixed("kogda"),
        "why" => Fixed("poczemu"),
        "how" => Fixed("kak"),
        "whether" => Fixed("li"),
        "not" => Fixed("nje"),
        "no" => Fixed("nje"),
        "yes" => Fixed("da"),
        "none" => Fixed("niczto"),
        "nothing" => Fixed("niczto"),
        "nobody" => Fixed("nikto"),
        "never" => Fixed("nikogda"),
        "nowhere" => Fixed("nigdje"),
        "always" => Fixed("vsjegda"),
        "often" => Fixed("czasto"),
        "sometimes" => Fixed("inogda"),
        "usually" | "normally" | "typically" => Fixed("obyczno"),
        "generally" => Fixed("obyczno"),
        "especially" | "particularly" => Fixed("osobjenno"),
        "specifically" => Fixed("osobjenno"),
        "mainly" | "mostly" | "chiefly" | "primarily" => Fixed("glavnoje"),
        "only" | "solely" | "merely" | "just" => Fixed("toljko"),
        "also" | "too" => Fixed("takzze"),
        "even" => Fixed("dazze"),
        "still" => Fixed("jeszcze"),
        "already" => Fixed("uzze"),
        "then" => Fixed("togda"),
        "now" => Fixed("tjepjerj"),
        "here" => Fixed("zdjesj"),
        "there" => Fixed("tam"),
        "very" => Fixed("vjesjma"),
        "more" => Fixed("bolje"),
        "most" => Fixed("naibolje"),
        "less" => Fixed("mjenje"),
        "least" => Fixed("naimjenje"),
        "much" | "many" | "multiple" | "several" => Fixed("mnogo"),
        "few" => Fixed("malo"),
        "all" => Fixed("vsje"),
        "every" | "each" => Fixed("kazzdyj"),
        "any" => Fixed("ljuboj"),
        "some" => Fixed("njekotoryj"),
        "both" => Fixed("oba"),
        "either" => Fixed("ljuboj iz dvuh"),
        "neither" => Fixed("ni odin"),
        "such" => Fixed("takoj"),
        "same" => Fixed("tot zze"),
        "other" | "another" => Fixed("drugoj"),
        "own" => Fixed("svoj"),
        "this" => Demonstrative(true, Singular),
        "these" => Demonstrative(true, Plural),
        "those" => Demonstrative(false, Plural),
        "i" => Personal(First, Singular, Masculine, Case::Nominative),
        "me" => Personal(First, Singular, Masculine, Case::Accusative),
        "my" => Fixed("moj"),
        "we" => Personal(First, Plural, Masculine, Case::Nominative),
        "us" => Personal(First, Plural, Masculine, Case::Accusative),
        "our" => Fixed("nasz"),
        "you" => Personal(Second, Singular, Masculine, Case::Nominative),
        "your" => Fixed("tvoj"),
        "he" => Personal(Third, Singular, Masculine, Case::Nominative),
        "him" => Personal(Third, Singular, Masculine, Case::Accusative),
        "his" => Possessive(Singular, Masculine),
        "she" => Personal(Third, Singular, Feminine, Case::Nominative),
        "her" => Personal(Third, Singular, Feminine, Case::Genitive),
        "it" => Personal(Third, Singular, Neuter, Case::Nominative),
        "its" => Possessive(Singular, Neuter),
        "they" => Personal(Third, Plural, Masculine, Case::Nominative),
        "them" => Personal(Third, Plural, Masculine, Case::Accusative),
        "their" => Possessive(Plural, Masculine),
        "self" | "oneself" | "itself" | "himself" | "herself" | "themselves" => Fixed("sja"),
        "someone" | "somebody" => Fixed("kto-to"),
        "something" => Fixed("czto-to"),
        "anyone" | "anybody" => Fixed("kto-libo"),
        "anything" => Fixed("czto-libo"),
        "everyone" | "everybody" => Fixed("kazzdyj"),
        "everything" => Fixed("vsjo"),
        "is" => Copula(Third, Singular),
        "are" => Copula(Third, Plural),
        "am" => Copula(First, Singular),
        "was" | "been" => Past("bytj", Singular),
        "were" => Past("bytj", Plural),
        "be" => Fixed("bytj"),
        "being" => Fixed("suszczij"),
        "have" | "has" => Fixed("imjejet"),
        "had" => Past("imjetj", Singular),
        "having" => Fixed("imjejuszczij"),
        "do" | "does" => Fixed("djelajet"),
        "did" => Past("djelatj", Singular),
        "done" => Passive("sdjelatj"),
        "can" | "may" | "might" => Fixed("mozzet"),
        "could" => Fixed("mog"),
        "will" | "shall" => Fixed("budjet"),
        "would" => Fixed("by"),
        "must" | "should" => Fixed("dolzzen"),
        "cannot" | "cant" => Fixed("nje mozzet"),
        "etc" => Fixed("i tak dalje"),
        "eg" => Fixed("naprimjer"),
        "ie" => Fixed("to jest"),
        "up" => Fixed("vvjerh"),
        "down" => Fixed("vniz"),
        "away" => Fixed("procz"),
        "back" => Fixed("nazad"),
        "together" => Fixed("vmjestje"),
        "apart" => Fixed("otdjeljno"),
        "again" => Fixed("snova"),
        "further" => Fixed("dalje"),
        "once" => Fixed("odin raz"),
        "twice" => Fixed("dva raza"),
        "well" => Fixed("horoszo"),
        "instead" => Prep("vmjesto", Case::Genitive),
        "rather" => Fixed("skorje"),
        "almost" | "nearly" => Fixed("poczti"),
        "fully" | "completely" | "entirely" | "wholly" => Fixed("polnostju"),
        "directly" => Fixed("prjamo"),
        "exactly" => Fixed("toczno"),
        "strictly" => Fixed("strogo"),
        "locally" => Fixed("mistno"),
        "offline" => Fixed("avtonomno"),
        "live" => Fixed("zzivo"),
        "deterministically" => Fixed("djetjerminirovano"),
        "procedurally" => Fixed("procjedurno"),
        "automatically" => Fixed("avtomaticzeski"),
        "alphabetically" => Fixed("po alfavitu"),
        "correctly" => Fixed("praviljno"),
        "properly" => Fixed("praviljno"),
        "roughly" | "approximately" => Fixed("priblizitjeljno"),
        "closely" => Fixed("blizko"),
        "formerly" | "previously" => Fixed("ranje"),
        "originally" => Fixed("iznaczaljno"),
        "currently" => Fixed("nynje"),
        "actually" | "truly" => Fixed("istino"),
        "easily" => Fixed("ljegko"),
        "quickly" | "fast" | "instantly" => Fixed("bystro"),
        "slowly" => Fixed("mjedljenno"),

        // Numbers
        "zero" => Cardinal(0),
        "one" => Cardinal(1),
        "two" => Cardinal(2),
        "three" => Cardinal(3),
        "four" => Cardinal(4),
        "five" => Cardinal(5),
        "six" => Cardinal(6),
        "seven" => Cardinal(7),
        "eight" => Cardinal(8),
        "nine" => Cardinal(9),
        "ten" => Cardinal(10),
        "hundred" => Cardinal(100),
        "thousand" => Cardinal(1_000),
        "million" => Cardinal(1_000_000),

        // Core Ruthenian nouns (with normative §2.1 citation marks for ruthenian-core!)
        "person" | "human" | "man" => Noun("Czelovjek"),
        "woman" => Noun("Zzena"),
        "child" => Noun("Ditja"),
        "friend" => Noun("Drug"),
        "father" => Noun("Otjec"),
        "mother" => Noun("Matj'"),
        "brother" => Noun("Brat"),
        "sister" => Noun("Sjesta"),
        "son" => Noun("Syn"),
        "daughter" => Noun("Doczj'"),
        "people" => Fixed("ljudji"),
        "god" => Noun("Bog"),
        "spirit" => Noun("Duh"),
        "soul" => Noun("dusza"),
        "head" => Noun("golova"),
        "hand" | "arm" => Noun("ruka"),
        "foot" | "leg" => Noun("noga"),
        "eye" => Noun("oko"),
        "ear" => Noun("uho"),
        "mouth" => Noun("usta"),
        "heart" => Noun("sjerdce"),
        "blood" => Noun("krovj'"),
        "bone" => Noun("kostj'"),
        "body" => Noun("tilo"),
        "water" => Noun("voda"),
        "fire" => Noun("ogonj"),
        "earth" | "land" | "ground" | "soil" => Noun("zjemlja"),
        "sky" | "heaven" => Noun("njebo"),
        "sun" => Noun("solnce"),
        "moon" => Noun("luna"),
        "star" => Noun("zvjezda"),
        "light" => Noun("svit"),
        "darkness" => Noun("tjma"),
        "night" => Noun("noczj'"),
        "day" => Noun("djenj"),
        "year" => Noun("god"),
        "time" => Noun("vjerjemja"),
        "house" | "home" => Noun("dom"),
        "city" | "town" => Noun("gorod"),
        "village" => Noun("sjelo"),
        "road" | "way" | "path" => Noun("putj"),
        "forest" | "wood" => Noun("lis"),
        "tree" => Noun("djerjevo"),
        "stone" | "rock" => Noun("kamjenj"),
        "mountain" => Noun("gora"),
        "river" => Noun("rika"),
        "sea" => Noun("morje"),
        "wind" => Noun("vitjer"),
        "rain" => Noun("dozzdj"),
        "snow" => Noun("snig"),
        "bread" => Noun("hlib"),
        "milk" => Noun("moloko"),
        "fish" => Noun("Ryba"),
        "bird" => Noun("Ptica"),
        "dog" => Noun("Sobaka"),
        "horse" => Noun("Konj"),
        "mouse" => Noun("Myszj'"),
        "wolf" => Noun("Volk"),
        "candle" => Noun("svjetcza"),
        "book" => Noun("kniga"),
        "desk" => Noun("stol"),
        "window" => Noun("okno"),
        "door" => Noun("dvjerj'"),
        "knife" => Noun("nozz"),
        "field" => Noun("polje"),
        "garden" => Noun("sad"),
        "bridge" => Noun("most"),
        "wall" => Noun("stina"),
        "world" => Noun("mir"),
        "life" => Noun("zziznj'"),
        "death" => Noun("smjertj'"),
        "truth" => Noun("pravda"),
        "power" | "strength" | "force" => Noun("sila"),
        "work" | "labor" | "job" => Noun("rabota"),
        "act" | "action" | "deed" => Noun("djejstvije"),
        "activity" => Noun("djejatjeljnostj'"),
        "operation" => Noun("opjeracija"),
        "state" => Noun("sostojanije"),
        "quality" => Noun("kaczestvo"),
        "condition" => Noun("uslovije"),
        "property" | "attribute" | "feature" => Noun("svojstvo"),
        "process" => Noun("process"),
        "result" | "outcome" | "output" => Noun("rjezuljtat"),
        "input" => Noun("vhod"),
        "effect" => Noun("effjekt"),
        "cause" | "reason" => Noun("priczina"),
        "purpose" | "goal" | "aim" => Noun("cilj'"),
        "thing" => Noun("vjeszczj'"),
        "object" | "item" => Noun("prjedmjet"),
        "part" | "piece" | "portion" => Noun("czastj'"),
        "whole" => Noun("ciloje"),
        "kind" | "type" | "sort" | "species" => Noun("vid"),
        "class" | "category" => Noun("klass"),
        "group" | "cluster" => Noun("gruppa"),
        "set" | "collection" => Noun("mnozzestvo"),
        "series" | "sequence" | "chain" => Noun("rjad"),
        "list" | "index" => Noun("spisok"),
        "table" => Noun("tablica"),
        "matrix" => Noun("matrica"),
        "graph" | "network" => Noun("sjetj'"),
        "map" | "chart" | "plot" => Noun("karta"),
        "curve" => Noun("krivaja"),
        "line" | "row" => Noun("stroka"),
        "column" => Noun("stolbjec"),
        "cell" => Noun("jaczejka"),
        "value" => Noun("znaczenije"),
        "count" | "amount" | "quantity" => Noun("koliczestvo"),
        "number" => Noun("czislo"),
        "rate" | "ratio" | "proportion" => Noun("dolja"),
        "score" => Noun("ocjenka"),
        "rank" => Noun("rang"),
        "order" => Noun("porjadok"),
        "level" | "tier" | "layer" => Noun("sloj"),
        "stage" | "step" => Noun("szag"),
        "place" | "location" | "position" | "slot" => Noun("misto"),
        "area" | "region" | "zone" => Noun("oblastj'"),
        "side" => Noun("storona"),
        "edge" | "border" | "boundary" => Noun("granica"),
        "point" => Noun("toczka"),
        "center" | "centre" => Noun("centr"),
        "beginning" | "start" => Noun("naczalo"),
        "end" | "ending" => Noun("konjec"),
        "change" | "shift" => Noun("izmjenjenije"),
        "difference" | "distance" => Noun("rasstojanije"),
        "relation" | "relationship" => Noun("otnoszenije"),
        "connection" | "link" => Noun("svjazj'"),
        "system" => Noun("sistjema"),
        "structure" => Noun("struktura"),
        "pattern" => Noun("obrazjec"),
        "model" => Noun("modjelj'"),
        "method" | "mode" => Noun("sposob"),
        "tool" | "instrument" | "engine" => Noun("instrumjent"),
        "machine" | "automaton" => Noun("avtomat"),
        "device" | "apparatus" => Noun("pribor"),
        "material" | "substance" => Noun("vjeszczestvo"),
        "color" | "colour" => Noun("cvit"),
        "size" => Noun("razmjer"),
        "shape" | "form" => Noun("forma"),
        "weight" => Noun("vjes"),
        "measure" | "unit" => Noun("mira"),
        "degree" => Noun("stjepjenj'"),
        "art" => Noun("iskusstvo"),
        "science" => Noun("nauka"),
        "study" | "research" => Noun("issljedovanije"),
        "theory" => Noun("tjeorija"),
        "law" => Noun("zakon"),
        "rule" => Noun("pravilo"),
        "principle" => Noun("princip"),
        "proof" | "evidence" => Noun("dokazatjeljstvo"),
        "test" | "check" | "audit" | "verification" => Noun("provjerka"),
        "error" | "mistake" | "failure" | "miss" => Noun("oszibka"),
        "warning" => Noun("prjeduprezdjenije"),
        "example" | "sample" | "instance" | "witness" => Noun("primjer"),
        "note" | "comment" => Noun("primjeczanje"),
        "summary" | "overview" => Noun("obzor"),
        "report" => Noun("otczet"),
        "data" | "dataset" => Noun("danyje"),
        "file" => Noun("fajl"),
        "record" | "entry" => Noun("statja"),
        "dictionary" | "lexicon" | "vocabulary" => Noun("slovnik"),
        "reference" => Noun("spravka"),
        "definition" | "gloss" | "meaning" | "sense" => Noun("znaczenije"),
        "concept" | "idea" | "notion" => Noun("ponjatije"),
        "thought" | "mind" => Noun("myslj'"),
        "knowledge" => Noun("znanije"),
        "information" => Noun("informacija"),
        "memory" => Noun("pamjatj'"),
        "name" => Noun("imja"),
        "title" => Noun("nazvanije"),
        "label" | "tag" | "mark" | "marker" | "sign" | "symbol" => Noun("znak"),
        "code" => Noun("kod"),
        "hash" | "digest" | "checksum" => Noun("hjesz"),
        "manifest" => Noun("manifjest"),

        // Linguistics & Slovnik domain nouns
        "language" | "tongue" => Noun("jazyk"),
        "speech" => Noun("riczj'"),
        "word" | "headword" | "lemma" | "lexeme" => Noun("slovo"),
        "term" => Noun("tjermin"),
        "phrase" | "expression" => Noun("vyrazzenije"),
        "clause" => Noun("klauza"),
        "sentence" => Noun("prjedlozzenije"),
        "text" | "passage" => Noun("tjekst"),
        "verse" => Noun("stih"),
        "chapter" => Noun("glava"),
        "bible" => Noun("biblija"),
        "corpus" => Noun("korpus"),
        "token" => Noun("slovoupotrjebljenije"),
        "letter" | "character" | "grapheme" => Noun("bukva"),
        "alphabet" | "script" => Noun("alfavit"),
        "orthography" | "spelling" => Noun("orfografija"),
        "separator" | "apostrophe" => Noun("razdjelitjelj"),
        "digraph" => Noun("digraf"),
        "sound" | "phone" => Noun("zvuk"),
        "phoneme" => Noun("fonjema"),
        "phonology" => Noun("fonologija"),
        "phonetics" => Noun("fonjetika"),
        "phonotactics" => Noun("fonotaktika"),
        "vowel" => Noun("glasnyj"),
        "consonant" => Noun("soglasnyj"),
        "syllable" => Noun("slog"),
        "stress" | "accent" => Noun("udarjenije"),
        "palatalization" => Noun("palatalizacija"),
        "pleophony" => Noun("polnoglasije"),
        "assimilation" => Noun("assimiljacija"),
        "morphology" => Noun("morfologija"),
        "inflection" => Noun("slovoizmjenjenije"),
        "declension" => Noun("sklonjenije"),
        "conjugation" => Noun("sprjazzenije"),
        "paradigm" => Noun("paradigma"),
        "derivation" => Noun("slovoobrazovanije"),
        "segmentation" => Noun("sjegrjentacija"),
        "compound" => Noun("slozzenije"),
        "root" | "etymon" => Noun("korjenj"),
        "stem" => Noun("osnova"),
        "affix" => Noun("affiks"),
        "prefix" => Noun("pristavka"),
        "suffix" => Noun("suffiks"),
        "desinence" => Noun("okonczanije"),
        "etymology" | "origin" | "provenance" => Noun("proishozdjenije"),
        "cognate" => Noun("rodstvjennik"),
        "doublet" => Noun("dubljet"),
        "loan" | "loanword" | "borrowing" => Noun("zaimstvovanije"),
        "fallback" => Noun("zapasnyj sloj"),
        "family" => Noun("sjemja"),
        "descendant" => Noun("potomok"),
        "ancestor" => Noun("prjedok"),
        "reflex" => Noun("rjefljeks"),
        "synonym" => Noun("sinonim"),
        "antonym" => Noun("antonim"),
        "homograph" | "homonym" => Noun("omograf"),
        "polysemy" => Noun("mnogoznacznostj'"),
        "colexification" => Noun("koljeksifikacija"),
        "semantics" => Noun("sjemantika"),
        "syntax" => Noun("sintaksis"),
        "grammar" => Noun("grammatika"),
        "agreement" => Noun("soglasovanije"),
        "government" => Noun("upravljenije"),
        "clitic" => Noun("klitika"),
        "case" => Noun("padjezz"),
        "nominative" => Noun("imjenitjeljnyj"),
        "vocative" => Noun("zvatjeljnyj"),
        "accusative" => Noun("vinitjeljnyj"),
        "genitive" => Noun("roditjeljnyj"),
        "ablative" => Noun("otlozznyj"),
        "dative" => Noun("datjeljnyj"),
        "instrumental" => Noun("tvoritjeljnyj"),
        "locative" => Noun("mistnyj"),
        "singular" => Noun("jedinstvjennoje"),
        "dual" => Noun("dvojstvjennoje"),
        "plural" => Noun("mnozzestvjennoje"),
        "gender" => Noun("rod"),
        "masculine" => Adj("muzzskoj"),
        "feminine" => Adj("zzenskij"),
        "neuter" => Adj("srjednij"),
        "animate" => Adj("oduszevljenyj"),
        "inanimate" => Adj("njeoduszevljenyj"),
        "animacy" => Noun("oduszevljennostj'"),
        "tense" => Noun("vjerjemja"),
        "mood" => Noun("naklonjenije"),
        "aspect" => Noun("vid"),
        "voice" => Noun("zalog"),
        "noun" => Noun("suszczestvitjeljnoje"),
        "verb" => Noun("glagol"),
        "adjective" => Noun("prilagatjeljnoje"),
        "adverb" => Noun("narjeczije"),
        "pronoun" => Noun("mistoimjenije"),
        "preposition" => Noun("prjedlog"),
        "conjunction" => Noun("sojuz"),
        "numeral" => Noun("czislitjeljnoje"),
        "particle" => Noun("czastica"),
        "interjection" => Noun("mjezzdomjetije"),
        "determiner" => Noun("oprjedjelitjelj"),
        "participle" => Noun("priczastije"),
        "gerund" => Noun("djejepriczastije"),
        "infinitive" => Noun("infinitiv"),
        "imperative" => Noun("povjelitjeljnoje"),
        "present" => Noun("nastojaszczeje"),
        "past" => Noun("proszedszeje"),
        "future" => Noun("buduszczeje"),
        "conditional" => Noun("uslovnoje"),
        "comparative" => Noun("sravnitjeljnaja"),
        "superlative" => Noun("prjevoshodnaja"),
        "diminutive" => Noun("umjenjszitjeljnoje"),
        "augmentative" => Noun("uvjeliczitjeljnoje"),
        "syncretism" => Noun("sinkrjetizm"),
        "entropy" => Noun("entropija"),
        "complexity" => Noun("slozznostj'"),
        "regularity" => Noun("rjeguljarnostj'"),
        "accuracy" => Noun("tocznostj'"),
        "coverage" => Noun("ohvat"),
        "totality" => Noun("polnota"),
        "superset" => Noun("nadmnozzestvo"),
        "frequency" => Noun("czastota"),
        "distribution" => Noun("rasprjedjeljenije"),
        "concordance" => Noun("konkordans"),
        "translation" | "transduction" => Noun("prjevod"),
        "dialectometry" => Noun("dialjektomjetrija"),
        "typology" => Noun("tipologija"),
        "lexicography" => Noun("ljeksikografija"),
        "lexicostatistics" => Noun("ljeksikostatistika"),
        "linguistics" => Noun("lingvistika"),
        "station" => Noun("stancija"),
        "colophon" => Noun("kolofon"),
        "search" | "query" => Noun("poisk"),
        "filter" => Noun("filjtr"),
        "button" => Noun("knopka"),
        "menu" => Noun("mjenju"),
        "navigation" => Noun("navigacija"),
        "status" => Noun("status"),
        "compiler" => Noun("kompiljator"),
        "parser" | "analyzer" => Noun("analizator"),
        "generator" => Noun("gjenjerator"),
        "transducer" => Noun("prjeobrazovatjelj"),
        "transition" => Noun("pjerjehod"),
        "register" => Noun("rjegistr"),
        "diglossia" => Noun("diglossija"),
        "sight" | "vision" => Noun("zrenije"),
        "organ" => Noun("organ"),
        "sensitivity" => Noun("czuvstvitjeljnostj'"),
        "article" => Noun("statja"),
        "page" => Noun("stranica"),
        "site" | "website" => Noun("sajt"),
        "browser" => Noun("brauzjer"),
        "source" => Noun("istocznik"),
        "target" => Noun("cilj'"),
        "pair" => Noun("para"),
        "comparison" => Noun("sravnjenije"),
        "metric" => Noun("mjetrika"),
        "statistic" | "statistics" => Noun("statistika"),
        "percentage" | "percent" => Noun("procent"),
        "prediction" => Noun("prjedskazanije"),
        "evaluation" => Noun("ocjenka"),
        "baseline" => Noun("baza"),
        "training" => Noun("obuczenije"),
        "testing" => Noun("ispytanije"),
        "split" => Noun("razdjeljenije"),
        "trace" => Noun("sljed"),
        "seed" => Noun("zerno"),
        "tail" => Noun("hvost"),
        "core" => Noun("jadro"),
        "spine" => Noun("hriebjet"),
        "lens" => Noun("linza"),

        // Language names (always in pure Ruthenian!)
        "ruthenian" | "qru" => Adj("rusinskij"),
        "russian" | "ru" => Adj("russkij"),
        "ukrainian" | "uk" => Adj("ukrainskij"),
        "belarusian" => Adj("bjelorusskij"),
        "polish" | "pl" => Adj("poljskij"),
        "english" | "en" => Adj("anglijskij"),
        "czech" | "cs" => Adj("czeszkij"),
        "bulgarian" | "bg" => Adj("bolgarskij"),
        "serbo-croatian" | "serbian" | "croatian" | "sh" => Adj("sjerbohorvatskij"),
        "slavic" | "slavonic" => Adj("slavjanskij"),
        "east" => Adj("vostocznyj"),
        "west" => Adj("zapadnyj"),
        "south" => Adj("juzznyj"),
        "north" => Adj("sjevjernyj"),
        "latin" | "la" => Adj("latinskij"),
        "greek" | "grc" => Adj("grjeczeskij"),
        "sanskrit" | "sa" => Adj("sanskritskij"),
        "ancient" => Adj("drjevnij"),
        "old" => Adj("staryj"),
        "proto-slavic" => Adj("praslavjanskij"),
        "proto-indo-european" | "pie" => Adj("praindojevropjejskij"),
        "balto-slavic" => Adj("baltoslavjanskij"),
        "church" => Adj("cjerkovnyj"),
        "ocs" => Adj("starocjerkovnoslavjanskij"),
        "wasm" => Fixed("VASM"),
        "ascii" => Fixed("ASKI"),
        "fst" => Fixed("KA"),
        "mt" => Fixed("MP"),
        "pcfp" => Fixed("PKFP"),
        "kwic" => Fixed("KVIK"),
        "mds" => Fixed("MDS"),
        "sha" | "sha256" => Fixed("SZA-256"),
        "zipf" => Fixed("Cipfa"),
        "heaps" => Fixed("Hipsa"),
        "wackernagel" => Fixed("Vakjernagjelja"),
        "flexion" => Fixed("fljeksija"),
        "wiktionary" => Noun("vikislovnik"),
        "slovnik" => Noun("slovnik"),

        // Core Ruthenian adjectives
        "good" => Adj("dobryj"),
        "bad" | "evil" => Adj("zloj"),
        "new" => Adj("novyj"),
        "young" => Adj("molodoj"),
        "great" | "big" | "large" => Adj("vjelikij"),
        "small" | "little" => Adj("malyj"),
        "long" => Adj("dolgij"),
        "short" => Adj("korotkij"),
        "high" | "tall" => Adj("vysokij"),
        "low" => Adj("nizkij"),
        "wide" | "broad" => Adj("szirokij"),
        "narrow" => Adj("uzkij"),
        "deep" => Adj("glubokij"),
        "strong" | "powerful" => Adj("siljnyj"),
        "weak" => Adj("slabyj"),
        "hard" | "firm" | "solid" => Adj("tvjerdyj"),
        "soft" => Adj("mjagkij"),
        "hot" | "warm" => Adj("tjeploj"),
        "cold" => Adj("holodnyj"),
        "white" => Adj("bilyj"),
        "black" => Adj("czernyj"),
        "red" => Adj("krasnyj"),
        "green" => Adj("zjeljenyj"),
        "blue" => Adj("sinij"),
        "yellow" => Adj("zzeltyj"),
        "bright" | "clear" | "clean" => Adj("czistyj"),
        "dark" => Adj("tjemnyj"),
        "true" | "real" | "actual" => Adj("istinnyj"),
        "false" => Adj("lozznyj"),
        "right" | "correct" | "valid" => Adj("praviljnyj"),
        "wrong" | "invalid" => Adj("njepraviljnyj"),
        "full" | "complete" | "total" | "entire" => Adj("polnyj"),
        "empty" => Adj("pustoj"),
        "open" => Adj("otkrytyj"),
        "closed" => Adj("zakrytyj"),
        "free" => Adj("svobodnyj"),
        "fixed" => Adj("postojannyj"),
        "variable" | "mobile" => Adj("podvizznyj"),
        "regular" => Adj("rjeguljarnyj"),
        "irregular" => Adj("njerjeguljarnyj"),
        "exact" | "strict" => Adj("tocznyj"),
        "approximate" => Adj("priblizitjeljnyj"),
        "simple" | "plain" => Adj("prostoj"),
        "complex" => Adj("slozznyj"),
        "easy" => Adj("ljegkij"),
        "difficult" => Adj("trudnyj"),
        "common" | "general" | "shared" => Adj("obszczij"),
        "special" | "specific" | "particular" => Adj("osobyj"),
        "unique" | "distinct" => Adj("unikaljnyj"),
        "different" | "various" | "diverse" => Adj("raznyj"),
        "similar" | "alike" => Adj("podobnyj"),
        "equal" | "identical" => Adj("ravnyj"),
        "single" | "sole" => Adj("jedinyj"),
        "double" | "twofold" => Adj("dvojnoj"),
        "first" | "primary" | "initial" => Ordinal(1),
        "second" | "secondary" => Ordinal(2),
        "third" => Ordinal(3),
        "last" | "final" => Adj("posljednij"),
        "next" => Adj("sljedujuszczij"),
        "previous" | "prior" | "earlier" => Adj("prjedyduszczij"),
        "main" | "chief" | "principal" => Adj("glavnyj"),
        "basic" | "central" => Adj("osnovnoj"),
        "native" | "inherited" => Adj("iskonnyj"),
        "learned" | "classical" => Adj("knizznyj"),
        "modern" => Adj("sovrjemjennyj"),
        "historical" => Adj("istoriczeskij"),
        "computational" => Adj("vyczislitjeljnyj"),
        "statistical" => Adj("statisticzeskij"),
        "linguistic" => Adj("lingvisticzeskij"),
        "grammatical" => Adj("grammaticzeskij"),
        "ungrammatical" => Adj("njegrammaticzeskij"),
        "morphological" => Adj("morfologiczeskij"),
        "derivational" => Adj("slovoobrazovatjeljnyj"),
        "inflectional" => Adj("slovoizmjenitjeljnyj"),
        "phonological" => Adj("fonologiczeskij"),
        "phonetic" => Adj("fonjeticzeskij"),
        "orthographic" => Adj("orfograficzeskij"),
        "syntactic" => Adj("sintaksiczeskij"),
        "semantic" => Adj("sjemanticzeskij"),
        "lexical" => Adj("ljeksiczeskij"),
        "typological" => Adj("tipologiczeskij"),
        "literary" => Adj("litjeraturnyj"),
        "analytic" => Adj("analiticzeskij"),
        "synthetic" => Adj("sintjeticzeskij"),
        "deterministic" => Passive("djetjerminirovatj"),
        "procedural" => Adj("procjedurnyj"),
        "interactive" => Adj("intjeraktivnyj"),
        "direct" => Adj("prjamoj"),
        "reverse" => Adj("obratnyj"),
        "parallel" => Adj("paralljeljnyj"),
        "minimal" => Adj("minimaljnyj"),
        "maximal" => Adj("maksimaljnyj"),
        "definite" => Adj("oprjedjeljenyj"),
        "indefinite" => Adj("njeoprjedjeljenyj"),
        "possible" => Adj("vozmozznyj"),
        "impossible" => Adj("njevozmozznyj"),
        "necessary" | "required" => Adj("njeobhodimyj"),
        "ready" => Adj("gotovyj"),
        "able" | "capable" => Adj("sposobnyj"),
        "approved" => Adj("odobrjenyj"),
        "verified" => Adj("provjerjenyj"),
        "unreconstructed" => Adj("njevosstanovljenyj"),
        "attested" => Passive("zasvidjetjeljstvovatj"),
        "derived" => Adj("proizvodnyj"),
        "borrowed" => Passive("zaimstvovatj"),
        "marked" => Adj("otmjeczenyj"),
        "unmarked" | "bare" => Adj("njeotmjeczenyj"),
        "surface" => Adj("povjerhnostnyj"),
        "held-out" => Adj("kontroljnyj"),
        "honest" => Adj("czestnyj"),
        "empirical" => Adj("empiriczeskij"),
        "normative" => Adj("normativnyj"),
        "pure" => Adj("czistyj"),
        "productive" => Adj("produktivnyj"),
        "rare" => Adj("rjedkij"),
        "frequent" => Adj("czastyj"),
        "missing" | "absent" => Adj("otsutstvujuszczij"),
        "known" => Adj("izvjestnyj"),
        "unknown" => Adj("njeizvjestnyj"),
        "available" => Adj("dostupnyj"),
        "unavailable" => Adj("njedostupnyj"),
        "active" => Adj("aktivnyj"),
        "passive" => Adj("passivnyj"),
        "natural" => Adj("prirodnyj"),
        "alive" | "living" => Adj("zzivoj"),
        "dead" => Adj("mjertvyj"),
        "used" => Adj("ispoljzujemyj"),
        "made" => Passive("sdjelatj"),
        "relating" => Adj("otnosjaszczijsja"),
        "pertaining" => Adj("prinadljezzaszczij"),
        "working" => Adj("rabotajuszczij"),
        "loading" => Adj("zagruzzajuszczij"),
        "running" => Adj("rabotajuszczij"),
        "listing" => Adj("pjerjeczisljajuszczij"),
        "ordered" => Adj("uporjadoczenyj"),
        "sorted" => Adj("uporjadoczenyj"),
        "ranked" => Passive("ranzzirovatj"),
        "generated" => Adj("porozzdenyj"),
        "compiled" => Passive("skompilirovatj"),
        "computed" => Adj("vyczisljenyj"),
        "translated" => Adj("prjevjedjenyj"),
        "converted" => Passive("prjeobrazovatj"),
        "linked" => Passive("svjazatj"),
        "stored" => Adj("hranimyj"),
        "printed" => Passive("pjerjeczatatj"),
        "written" => Passive("napisatj"),
        "spoken" => Adj("ustnyj"),
        "given" => Adj("danyj"),
        "found" => Adj("najdjenyj"),
        "shown" | "displayed" => Passive("pokazatj"),
        "selected" => Passive("vybratj"),
        "combined" => Adj("sojedinjenyj"),
        "separated" => Adj("razdjeljenyj"),
        "dependent" => Adj("zavisimyj"),
        "independent" => Adj("njezavisimyj"),

        // Core Ruthenian verbs (normative §2.1 infinitives)
        "read" => Verb("czitatj"),
        "write" => Verb("pisatj'"),
        "see" | "view" => Verb("vidjetj"),
        "know" => Verb("znatj"),
        "say" | "tell" | "speak" => Verb("govoritj"),
        "make" | "create" | "build" | "construct" => Verb("djelatj"),
        "give" | "provide" | "supply" => Verb("davatj"),
        "take" => Verb("bratj"),
        "get" | "receive" | "obtain" => Verb("poluczatj"),
        "go" | "walk" | "move" => Verb("idti"),
        "come" => Verb("prihoditj"),
        "put" => Verb("stavitj"),
        "keep" | "hold" | "preserve" | "retain" => Verb("djerzzatj"),
        "use" | "employ" => Verb("ispoljzovatj"),
        "operate" => Verb("rabotatj"),
        "find" | "discover" => Verb("nahoditj"),
        "show" | "display" => Verb("pokazyvatj"),
        "look" | "watch" => Verb("smotrjetj"),
        "think" => Verb("dumatj"),
        "feel" => Verb("czuvstvovatj"),
        "become" => Verb("stanovitjsja"),
        "begin" | "commence" => Verb("naczinatj"),
        "stop" | "finish" => Verb("konczatj"),
        "alter" | "modify" => Verb("mjenjatj"),
        "turn" => Verb("povoraczivatj"),
        "carry" | "bear" => Verb("nositj"),
        "bring" => Verb("prinositj"),
        "send" => Verb("posylatj"),
        "call" => Verb("nazyvatj"),
        "mean" | "signify" | "denote" => Verb("oznaczatj"),
        "define" => Verb("oprjedjeljatj"),
        "describe" => Verb("opisyvatj"),
        "explain" => Verb("objasnjatj"),
        "compare" => Verb("sravnivatj"),
        "verify" | "validate" => Verb("provjerjatj"),
        "analyze" | "analyse" | "parse" => Verb("analizirovatj"),
        "generate" | "produce" => Verb("porozzdatj"),
        "derive" => Verb("vyvoditj"),
        "inflect" | "decline" | "conjugate" => Verb("sklonjatj"),
        "translate" | "transduce" | "convert" => Verb("prjevoditj"),
        "transform" => Verb("prjeobrazovatj"),
        "apply" => Verb("primjenjatj"),
        "run" | "execute" => Verb("vypolnjatj"),
        "compute" | "calculate" => Verb("vyczisljatj"),
        "seek" => Verb("iskatj"),
        "load" => Verb("zagruzzatj"),
        "close" => Verb("zakryvatj"),
        "return" => Verb("vozvraszczatj"),
        "reset" => Verb("ocziszczatj"),
        "copy" => Verb("kopirovatj"),
        "enter" => Verb("vvoditj"),
        "select" | "choose" | "pick" => Verb("vybiratj"),
        "click" | "press" => Verb("nazzimatj"),
        "follow" => Verb("sljedovatj"),
        "contain" | "include" => Verb("sodjerzzatj"),
        "consist" => Verb("sostojatj"),
        "belong" => Verb("prinadljezzatj"),
        "depend" => Verb("zavisjetj"),
        "require" | "need" => Verb("trjebovatj"),
        "allow" | "permit" | "enable" => Verb("pozvoljatj"),
        "prevent" | "forbid" => Verb("zaprjeszczatj"),
        "join" | "combine" | "merge" | "connect" => Verb("sojedinjatj"),
        "divide" | "separate" | "segment" => Verb("razdjeljatj"),
        "remove" | "delete" | "drop" | "strip" => Verb("udaljatj"),
        "add" | "append" | "insert" => Verb("dobavljatj"),
        "replace" | "substitute" => Verb("zamjenjatj"),
        "match" => Verb("sovpadatj"),
        "predict" => Verb("prjedskazyvatj"),
        "learn" | "train" => Verb("izuczatj"),
        "grow" => Verb("rasti"),
        "eat" => Verb("jisti"),
        "drink" => Verb("pitj"),
        "sleep" => Verb("spatj"),
        "hear" | "listen" => Verb("slyszatj"),
        "love" => Verb("ljubitj"),
        "help" => Verb("pomogatj"),
        "play" => Verb("igratj"),
        "stand" => Verb("stojatj"),
        "sit" => Verb("sidjetj"),
        "lie" => Verb("ljezzatj"),
        "cut" => Verb("rjezatj"),
        "strike" | "hit" | "beat" => Verb("bitj"),
        "throw" => Verb("brosatj"),
        "break" => Verb("lomatj"),
        "burn" => Verb("goritj"),
        "shine" => Verb("svititj"),
        "flow" => Verb("tjeczj"),
        "fly" => Verb("ljetatj"),
        "swim" => Verb("plavatj"),
        "draw" => Verb("risovatj"),
        "sing" => Verb("pjetj"),
        "transcribe" => Verb("transkribovatj"),
        "simplify" => Verb("uproszczatj"),
        "explore" => Verb("issljedovatj"),
        "inspect" => Verb("osmatrivatj"),
        "carries" => Fixed("njesjet"),
        "reader" => Noun("czitatjelj"),
        "citation" => Noun("citata"),
        "metrics" => Fixed("mjetriki"),
        "growth" => Noun("rost"),
        "context" => Noun("kontjekst"),
        "checker" => Noun("provjerka"),
        "glossing" => Noun("glossirovanije"),
        "ordering" => Noun("porjadok"),
        "competition" => Noun("konkurjencija"),
        "profile" => Noun("profilj"),
        "conversion" => Noun("pjerjevod"),
        "automata" => Fixed("avtomaty"),
        "reversed" => Adj("obratnyj"),
        "indo-european" => Adj("praindojevropjejskij"),
        "proto-balto-slavic" => Adj("prabaltoslavjanskij"),
        "finite-state" => Adj("konjecznoavtomatnyj"),
        "cross-linguistic" => Adj("mjezz'jazykovoj"),
        "information-theoretic" => Adj("informacionnyj"),
        "five-layer" => Adj("pjatislojnyj"),
        "sharded" => Adj("razdjeljenyj"),
        "neighbor-joining" => Fixed("sojedinjenija sosjedjej"),
        "zero-inflection" => Adj("bjezfljeksijnyj"),
        "32-letter" => Adj("32-bukvjennyj"),
        "single-occurrence" => Adj("jedinicznyj"),
        "cryptographic" => Adj("kriptograficzeskij"),
        "quantitative" => Adj("koliczestvjennyj"),
        "ancestral" => Adj("prjedkovyj"),
        "traced" => Adj("prosljezzenyj"),
        "syllabification" => Noun("slogodjeljenije"),
        "census" => Noun("pjerjepisj"),
        "measurement" => Noun("izmjerjenije"),
        "filling" => Noun("zapolnjenije"),
        "reduction" => Noun("uproszczenije"),
        "runtime" => Noun("srjeda"),
        "validator" => Noun("provjerka"),
        "diagnostic" => Noun("diagnostika"),
        "divergence" => Noun("raszhozzdjenije"),
        "interlinear" => Adj("podstrocznyj"),
        "isogloss" => Noun("izoglossa"),
        "dialect" => Noun("dialjekt"),
        "phylogenetic" => Adj("filogjenjeticzeskij"),
        "layered" => Adj("mnogoslojnyj"),
        "featured" => Passive("izbratj"),
        "top" => Noun("vjerh"),
        "non-past" => Adj("njeproszedszij"),
        "compilation" => Noun("kompiljacija"),
        "adaptation" => Noun("adaptacija"),
        "guarantee" => Noun("garantija"),
        "matrices" => Fixed("matricy"),
}

/// Snimajet znaki citaty po §2.1 (konjecznyj `'` i vjelikuju pjervuju bukvu
/// oduszevljennosti) dlja svjaznogo rusinskogo tjekstogo (§2.1: v svjaznom
/// tjeksti znakov citaty nikogda nje jest).
pub fn strip_citation_marks(word: &str) -> String {
    let trimmed = word.trim_end_matches('\'');
    trimmed.to_ascii_lowercase()
}

/// Privodit ukrainskije, bjelorusskije, sjerbskije, bolgarskije i
/// starocjerkovnoslavjanskije kirilliczeskije bukvy k osnovnoj russkoj
/// kirillici, da `ruthenian_orthography::to_latin_mixed` nikogda nje tjerjajet
/// rasszirjenyh slavjanskih bukvov (`і`, `ї`, `є`, `ґ`, `ў`, `ѣ`, `ѫ`, `ѧ` i
/// drugih). Jatj `ѣ` dajet `и` (§2.6), nosovyje `ѫ` i `ѧ` dajut `у` i `я`.
fn normalize_extended_cyrillic(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len() + 8);
    for ch in raw.chars() {
        match ch {
            // Strip combining stress/accent marks
            '\u{0300}'..='\u{036F}' => {}
            'і' => out.push('и'),
            'І' => out.push('И'),
            'ї' => out.push_str("йи"),
            'Ї' => out.push_str("Йи"),
            'є' => out.push('е'),
            'Є' => out.push('Е'),
            'ґ' => out.push('г'),
            'Ґ' => out.push('Г'),
            'ў' => out.push('в'),
            'Ў' => out.push('В'),
            'ѣ' => out.push('и'),
            'Ѣ' => out.push('И'),
            'ѫ' => out.push('у'),
            'Ѫ' => out.push('У'),
            'ѧ' => out.push('я'),
            'Ѧ' => out.push('Я'),
            'ё' => out.push('е'),
            'Ё' => out.push('Е'),
            'ѵ' => out.push('и'),
            'Ѵ' => out.push('И'),
            'ѳ' => out.push('ф'),
            'Ѳ' => out.push('Ф'),
            'ѕ' => out.push('з'),
            'Ѕ' => out.push('З'),
            'ћ' => out.push('ч'),
            'Ћ' => out.push('Ч'),
            'ђ' => out.push_str("дж"),
            'Ђ' => out.push_str("Дж"),
            'љ' => out.push_str("ль"),
            'Љ' => out.push_str("Ль"),
            'њ' => out.push_str("нь"),
            'Њ' => out.push_str("Нь"),
            'џ' => out.push_str("дж"),
            'Џ' => out.push_str("Дж"),
            'ј' => out.push('й'),
            'Ј' => out.push('Й'),
            _ => out.push(ch),
        }
    }
    out
}

/// Prjevraszczajet ljubuju stroku `Unicode` (kirillicu, poljskije, czeszskije i
/// latinskije nadstrocznyje znaki, praslavjanskije znaki ili njeizvjestnyje
/// anglijskije slova) v czistyje normativnyje rusinskije bukvy `ASCII` po §2
/// (`a`–`z`, `'`): bjez `q/w/x`, bjez kirillicy, bjez nadstrocznyh znakov.
pub fn adapt_word_to_ruthenian(raw: &str) -> String {
    if raw.is_empty() {
        return String::new();
    }
    // 1. If it contains Cyrillic, transliterate directly with ruthenian-orthography
    //    and skip English digraph rules (so `othod` never becomes `otod`).
    let has_cyr = raw.chars().any(|c| ('\u{0400}'..='\u{052F}').contains(&c));
    if has_cyr {
        let norm = normalize_extended_cyrillic(raw);
        let lat = to_latin_mixed(&norm).0;
        let clean = sanitize_ruthenian_ascii(&lat).to_ascii_lowercase();
        let filtered: String = clean
            .chars()
            .filter(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, '\'' | '-'))
            .collect();
        return enforce_ruthenian_ortho(&filtered);
    }
    let ascii_seed = raw.to_owned();

    // 2. Fold any remaining Latin/Slavic diacritics into pure ASCII digraphs.
    let mut folded = String::with_capacity(ascii_seed.len() + 4);
    for ch in ascii_seed.chars() {
        let lower = ch.to_lowercase().next().unwrap_or(ch);
        match lower {
            'a'..='z' => folded.push(lower),
            '0'..='9' | '-' => folded.push(lower),
            '\'' | '’' | 'ʼ' => folded.push('\''),
            'á' | 'à' | 'â' | 'ä' | 'ã' | 'å' | 'ā' | 'ă' | 'ą' => folded.push('a'),
            'é' | 'è' | 'ê' | 'ë' | 'ē' | 'ĕ' | 'ė' | 'ę' => folded.push('e'),
            'ě' => folded.push_str("je"),
            'í' | 'ì' | 'î' | 'ï' | 'ĩ' | 'ī' | 'ĭ' | 'į' => folded.push('i'),
            'ó' | 'ò' | 'ô' | 'ö' | 'õ' | 'ø' | 'ō' | 'ŏ' | 'ő' => folded.push('o'),
            'ú' | 'ù' | 'û' | 'ü' | 'ũ' | 'ū' | 'ŭ' | 'ů' | 'ű' | 'ų' => folded.push('u'),
            'ý' | 'ÿ' => folded.push('y'),
            'ć' | 'č' | 'ç' => folded.push_str("cz"),
            'š' | 'ś' | 'ş' => folded.push_str("sz"),
            'ž' | 'ź' | 'ż' => folded.push_str("zz"),
            'ł' | 'ĺ' | 'ľ' => folded.push('l'),
            'ń' | 'ň' | 'ñ' => folded.push_str("nj"),
            'ř' | 'ŕ' => folded.push('r'),
            'ť' | 'ţ' => folded.push_str("tj"),
            'ď' | 'đ' => folded.push_str("dj"),
            'ß' => folded.push_str("ss"),
            'æ' => folded.push_str("je"),
            'œ' => folded.push('e'),
            'θ' | 'þ' => folded.push('t'),
            'ð' => folded.push('d'),
            'ə' | 'ɐ' => folded.push('a'),
            'ɔ' => folded.push('o'),
            'ɛ' => folded.push('e'),
            'ɪ' => folded.push('i'),
            'ʊ' => folded.push('u'),
            'ŋ' => folded.push_str("ng"),
            'ʃ' => folded.push_str("sz"),
            'ʒ' => folded.push_str("zz"),
            _ => {}
        }
    }

    // 3. Apply English/Latin -> Ruthenian orthographic spelling adaptation
    //    (eliminating q, w, x and English digraphs ch/sh/ph/th/ck/oo/ee).
    let bytes = folded.as_bytes();
    let mut out = String::with_capacity(folded.len() + 4);
    let mut i = 0;
    while i < bytes.len() {
        let cur = bytes.get(i).copied().unwrap_or(b' ');
        let next = bytes.get(i + 1).copied();
        let next2 = bytes.get(i + 2).copied();
        let next3 = bytes.get(i + 3).copied();

        if cur == b't' && next == Some(b'i') && next2 == Some(b'o') && next3 == Some(b'n') {
            out.push_str("cija");
            i += 4;
            continue;
        }
        if cur == b's' && next == Some(b'i') && next2 == Some(b'o') && next3 == Some(b'n') {
            out.push_str("sija");
            i += 4;
            continue;
        }
        if cur == b'c' && next == Some(b'h') {
            out.push_str("cz");
            i += 2;
            continue;
        }
        if cur == b's' && next == Some(b'h') {
            out.push_str("sz");
            i += 2;
            continue;
        }
        if cur == b'z' && next == Some(b'h') {
            out.push_str("zz");
            i += 2;
            continue;
        }
        if cur == b'p' && next == Some(b'h') {
            out.push('f');
            i += 2;
            continue;
        }
        if cur == b't' && next == Some(b'h') {
            out.push('t');
            i += 2;
            continue;
        }
        if cur == b'c' && next == Some(b'k') {
            out.push('k');
            i += 2;
            continue;
        }
        if cur == b'q' && next == Some(b'u') {
            out.push_str("kv");
            i += 2;
            continue;
        }
        if cur == b'w' && next == Some(b'h') {
            out.push('v');
            i += 2;
            continue;
        }
        if cur == b'e' && next == Some(b'e') {
            out.push('i');
            i += 2;
            continue;
        }
        if cur == b'o' && next == Some(b'o') {
            out.push('u');
            i += 2;
            continue;
        }
        match cur {
            b'q' => out.push('k'),
            b'w' => out.push('v'),
            b'x' => out.push_str("ks"),
            b'c' => {
                // Keep normative Ruthenian digraph `cz` (and `szcz`) or `c` before e/i/y
                if matches!(next, Some(b'z' | b'e' | b'i' | b'y')) {
                    out.push('c');
                } else {
                    out.push('k');
                }
            }
            _ => out.push(cur as char),
        }
        i += 1;
    }

    // 4. Enforce §2.2 Rule 2a (never `j` after `cz`/`szcz`/`sz`/`zz`/`j` before a vowel)
    //    and strip trailing citation apostrophes in running prose.
    enforce_ruthenian_ortho(&out)
}

/// Ocziszczajet stroku, uzze pisanuju po-rusinski (ili v zapisi istoriczeskih
/// korjenjev), do czista normativna rusinska pisjma `ASCII`, bjez pravilov dlja
/// anglijskih digrafov (sohranjajet `cz`, `sz`, `zz`, `szcz`, `ja`, `je`, `jo`,
/// `ju`, `'`).
pub fn sanitize_ruthenian_ascii(raw: &str) -> String {
    let has_cyr = raw.chars().any(|c| ('\u{0400}'..='\u{052F}').contains(&c));
    let seed = if has_cyr {
        let norm = normalize_extended_cyrillic(raw);
        to_latin_mixed(&norm).0
    } else {
        raw.to_owned()
    };
    let mut out = String::with_capacity(seed.len() + 4);
    for ch in seed.chars() {
        match ch {
            'A'..='Z' => {
                let l = ch.to_ascii_lowercase();
                match l {
                    'q' => out.push('K'),
                    'w' => out.push('V'),
                    'x' => out.push_str("Ks"),
                    _ => out.push(ch),
                }
            }
            'a'..='z' => match ch {
                'q' => out.push('k'),
                'w' => out.push('v'),
                'x' => out.push_str("ks"),
                _ => out.push(ch),
            },
            '0'..='9'
            | ' '
            | '.'
            | ','
            | ';'
            | ':'
            | '!'
            | '?'
            | '-'
            | '('
            | ')'
            | '['
            | ']'
            | '/'
            | '%'
            | '+'
            | '='
            | '*'
            | '<'
            | '>'
            | '\''
            | '·'
            | '→'
            | '—'
            | '–'
            | '…'
            | '§'
            | '≤'
            | '≥'
            | '×'
            | '≠'
            | '✓'
            | '\n' => out.push(ch),
            'á' | 'à' | 'â' | 'ä' | 'ã' | 'å' | 'ā' | 'ă' | 'ą' => out.push('a'),
            'Á' | 'À' | 'Â' | 'Ä' | 'Ã' | 'Å' | 'Ā' | 'Ă' | 'Ą' => out.push('A'),
            'é' | 'è' | 'ê' | 'ë' | 'ē' | 'ĕ' | 'ė' | 'ę' => out.push('e'),
            'É' | 'È' | 'Ê' | 'Ë' | 'Ē' | 'Ĕ' | 'Ė' | 'Ę' => out.push('E'),
            'ě' => out.push_str("je"),
            'Ě' => out.push_str("Je"),
            'í' | 'ì' | 'î' | 'ï' | 'ĩ' | 'ī' | 'ĭ' | 'į' => out.push('i'),
            'Í' | 'Ì' | 'Î' | 'Ï' | 'Ĩ' | 'Ī' | 'Ĭ' | 'Į' => out.push('I'),
            'ó' | 'ò' | 'ô' | 'ö' | 'õ' | 'ø' | 'ō' | 'ŏ' | 'ő' => out.push('o'),
            'Ó' | 'Ò' | 'Ô' | 'Ö' | 'Õ' | 'Ø' | 'Ō' | 'Ŏ' | 'Ő' => out.push('O'),
            'ú' | 'ù' | 'û' | 'ü' | 'ũ' | 'ū' | 'ŭ' | 'ů' | 'ű' | 'ų' => out.push('u'),
            'Ú' | 'Ù' | 'Û' | 'Ü' | 'Ũ' | 'Ū' | 'Ŭ' | 'Ů' | 'Ű' | 'Ų' => out.push('U'),
            'ý' | 'ÿ' => out.push('y'),
            'Ý' => out.push('Y'),
            'ć' | 'č' | 'ç' => out.push_str("cz"),
            'Ć' | 'Č' | 'Ç' => out.push_str("Cz"),
            'š' | 'ś' | 'ş' => out.push_str("sz"),
            'Š' | 'Ś' | 'Ş' => out.push_str("Sz"),
            'ž' | 'ź' | 'ż' => out.push_str("zz"),
            'Ž' | 'Ź' | 'Ż' => out.push_str("Zz"),
            'ł' | 'ĺ' | 'ľ' => out.push('l'),
            'Ł' | 'Ĺ' | 'Ľ' => out.push('L'),
            'ń' | 'ň' | 'ñ' => out.push_str("nj"),
            'Ń' | 'Ň' | 'Ñ' => out.push_str("Nj"),
            'ř' | 'ŕ' => out.push('r'),
            'Ř' | 'Ŕ' => out.push('R'),
            'ť' | 'ţ' => out.push_str("tj"),
            'ď' | 'đ' => out.push_str("dj"),
            'ь' | 'ъ' | '’' | 'ʼ' => out.push('\''),
            'α' => out.push('a'),
            'β' => out.push('b'),
            '²' => out.push_str("^2"),
            _ => {}
        }
    }
    out
}

/// Primjenjajet pravilo 2a (§2.2): po `cz`, `szcz`, `sz`, `zz` pjerjed glasnym
/// bukva `j` nje jest pisana. Takzze svodit `''` i `jj` k odinomu znaku i
/// snimajet krajevyje apostrofy.
fn enforce_ruthenian_ortho(word: &str) -> String {
    let mut s = word.replace("''", "'");
    // §2.2 Rule 2a: never `j` after cz/szcz/sz/zz before a vowel
    for (pat, rep) in [
        ("czja", "cza"),
        ("czje", "cze"),
        ("czji", "czi"),
        ("czjo", "czo"),
        ("czju", "czu"),
        ("szja", "sza"),
        ("szje", "sze"),
        ("szji", "szi"),
        ("szjo", "szo"),
        ("szju", "szu"),
        ("zzja", "zza"),
        ("zzje", "zze"),
        ("zzji", "zzi"),
        ("zzjo", "zzo"),
        ("zzju", "zzu"),
        ("czjy", "czy"),
        ("szjy", "szy"),
        ("zzjy", "zzy"),
        ("jj", "j"),
    ] {
        while s.contains(pat) {
            s = s.replace(pat, rep);
        }
    }
    s.trim_matches('\'').to_owned()
}

/// Sklonjajet suszczestvitjeljnoje. Jesli jadro nje dajet czitajemoj formy,
/// vozvraszczajet citatnuju formu bjez znakov citaty.
fn inflect_noun_safe(citation: &str, case: Case, number: Number) -> String {
    if !is_unreadable(citation) && !citation.contains(' ') {
        let f = noun(citation, case, number);
        if !f.is_empty() && !is_unreadable(&f) {
            return f;
        }
    }
    strip_citation_marks(citation)
}

/// Czitajet rod i oduszevljennostj s citatnoj formy (§2.1, §3.2). Vjelikaja
/// pjervaja bukva znaczit oduszevljennoje slovo. Okonczanije `-a` jest zzenskij
/// rod, a s znakom `'` muzzskoj; `-o` i `-e` jest srjednij rod; `-j` s znakom
/// `'` jest zzenskij rod; vsje ostaljnoje jest muzzskoj rod.
fn noun_gender_and_animacy(citation: &str) -> (Gender, Animacy) {
    let animacy = if citation
        .chars()
        .next()
        .is_some_and(|c| c.is_ascii_uppercase())
    {
        Animacy::Animate
    } else {
        Animacy::Inanimate
    };
    let lc = citation.to_ascii_lowercase();
    let marked = lc.ends_with('\'');
    let base = lc.trim_end_matches('\'');
    let gender = if base.ends_with('a') {
        if marked {
            Gender::Masculine
        } else {
            Gender::Feminine
        }
    } else if base.ends_with('o') || base.ends_with('e') {
        Gender::Neuter
    } else if base.ends_with('j') && marked {
        Gender::Feminine
    } else {
        Gender::Masculine
    };
    (gender, animacy)
}

/// Osnova prilagatjeljnogo dlja jadrogo: citatnaja forma bjez `-yj`, `-ij` ili
/// `-oj`.
fn adj_stem_for_core(citation: &str) -> &str {
    let base = citation.trim_end_matches('\'');
    base.strip_suffix("yj")
        .or_else(|| base.strip_suffix("ij"))
        .or_else(|| base.strip_suffix("oj"))
        .unwrap_or(base)
}

/// Sklonjajet prilagatjeljnoje v soglasovaniji s suszczestvitjeljnym: kratkaja
/// forma pri njeoprjedjeljennosti, inacze polnaja (§4). Pri njeudaczi
/// vozvraszczajet citatnuju formu bjez znakov citaty.
fn inflect_adj_safe(
    citation: &str,
    gender: Gender,
    case: Case,
    number: Number,
    animacy: Animacy,
    def: Definiteness,
) -> String {
    if !citation.contains(' ') {
        let stem = adj_stem_for_core(citation);
        if !stem.is_empty() && !is_unreadable(stem) {
            let f = match def {
                Definiteness::Indefinite => short_adjective(stem, case, number, gender, animacy),
                Definiteness::Definite | Definiteness::None => {
                    adjective(stem, case, number, gender, animacy)
                }
            };
            if !f.is_empty() && !is_unreadable(&f) {
                return f;
            }
        }
    }
    strip_citation_marks(citation)
}

/// Glagol v trjetom lici jedinstvjennogo czislogo; pri njeudaczi vozvraszczajet
/// citatnuju formu.
fn inflect_verb_3sg_safe(citation: &str) -> String {
    if !is_unreadable(citation) {
        let f = verb(citation, Person::Third, Number::Singular);
        if !f.is_empty() && !is_unreadable(&f) {
            return f;
        }
    }
    strip_citation_marks(citation)
}

/// Lico, czislo i rod podljezzaszczego dlja svjazki i priczastijego.
type Subject = (Person, Number, Gender);

/// Pjerfjekt (§7.7): svjazka i priczastije na `-l` v soglasovaniji s podljezzaszczim.
fn inflect_verb_past_safe(citation: &str, (person, number, gender): Subject) -> String {
    let form = l_participle(citation, gender, number);
    if form.is_empty() || is_unreadable(&form) {
        return strip_citation_marks(citation);
    }
    format!("{} {form}", bytj(person, number))
}

/// Anglijskoje slovo po razbori: czto pjerjevodczik piszet po-rusinski.
#[derive(Clone, Debug)]
enum ResolvedWord {
    /// Gotovaja stroka.
    Fixed(String),
    /// Suszczestvitjeljnoje.
    Noun {
        /// Citatnaja forma.
        citation: String,
        /// Jest li anglijskoje slovo v mnozzestvjennom czisli.
        plural: bool,
    },
    /// Prilagatjeljnoje.
    Adj {
        /// Citatnaja forma.
        citation: String,
        /// Stjepjenj sravnjenijego, jesli jest.
        degree: Option<AdjDegree>,
    },
    /// Glagol.
    Verb {
        /// Citatnaja forma, to jest infinitiv.
        citation: String,
        /// Forma, kotoruju trjebujet anglijskoje slovo.
        form: VerbForm,
    },
    /// Narjeczije, gotovaja forma.
    Adv(String),
}

/// Forma glagologo, kotoruju stroit pjerjevodczik.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum VerbForm {
    /// Infinitiv.
    Infinitive,
    /// Trjetoje lico jedinstvjennogo czislogo.
    ThirdSg,
    /// Svjazka i priczastije na `-l`.
    Past,
}

/// Razbirajet anglijskoje slovo v malyh bukvah po szagam:
/// 1. otobranoje jadro zakrytyh klassov i tjerminov;
/// 2. polnyj sobranyj `EnQruLexicon` v 963k zapisjev;
/// 3. anglijskaja morfologija (`-s/-es/-ies/-ves`, `-ing`, `-ed`, `-er`, `-est`, `-ly`);
/// 4. zapasnyj sloj: prisposobljenije napisanijego k czistomu rusinskomu `ASCII`,
///    kotoroje vsjegda dajet otvjet.
///
/// Morfologija s odinjem jadrom idjet pjerjed polnym slovarjem, da otobranyje
/// slova sklonjajet `ruthenian-core`. Slovo s djefisom funkcija djelit na czasti.
fn resolve_english_word(
    lower: &str,
    lexicon: &EnQruLexicon,
    subject: Option<Subject>,
    case: Option<Case>,
) -> ResolvedWord {
    if let Some(closed) = lookup_closed(lower) {
        return match closed {
            ClosedKind::DropArticle(_) => ResolvedWord::Fixed(String::new()),
            ClosedKind::Prep(p, _) => ResolvedWord::Fixed(p.to_owned()),
            ClosedKind::Fixed(s) => ResolvedWord::Fixed(s.to_owned()),
            ClosedKind::Personal(p, n, g, default) => {
                ResolvedWord::Fixed(pronoun(p, n, g, case.unwrap_or(default)))
            }
            ClosedKind::Possessive(n, g) => {
                ResolvedWord::Fixed(pronoun(Person::Third, n, g, Case::Genitive))
            }
            ClosedKind::Interrogative(animacy, default) => {
                let form = if animacy == Animacy::Animate {
                    ruthenian_core::who
                } else {
                    ruthenian_core::what
                };
                ResolvedWord::Fixed(form(case.unwrap_or(default)))
            }
            ClosedKind::Demonstrative(near, n) => {
                let demonstrative = if near { this } else { that };
                ResolvedWord::Fixed(demonstrative(
                    case.unwrap_or(Case::Nominative),
                    n,
                    Gender::Masculine,
                    Animacy::Inanimate,
                ))
            }
            ClosedKind::Cardinal(value) => ResolvedWord::Fixed(numeral(
                value,
                case.unwrap_or(Case::Nominative),
                Gender::Masculine,
                Animacy::Inanimate,
            )),
            ClosedKind::Passive(inf) => ResolvedWord::Adj {
                citation: ruthenian_core::past_passive_participle(inf),
                degree: None,
            },
            ClosedKind::Ordinal(value) => ResolvedWord::Adj {
                citation: ordinal(value),
                degree: None,
            },
            ClosedKind::Copula(p, n) => {
                let (p, n, _) = subject.unwrap_or((p, n, Gender::Masculine));
                ResolvedWord::Fixed(bytj(p, n))
            }
            ClosedKind::Past(inf, n) => ResolvedWord::Fixed(inflect_verb_past_safe(
                inf,
                subject.unwrap_or((Person::Third, n, Gender::Masculine)),
            )),
            ClosedKind::Noun(n) => ResolvedWord::Noun {
                citation: n.to_owned(),
                plural: false,
            },
            ClosedKind::Adj(a) => ResolvedWord::Adj {
                citation: a.to_owned(),
                degree: None,
            },
            ClosedKind::Verb(v) => ResolvedWord::Verb {
                citation: v.to_owned(),
                form: VerbForm::Infinitive,
            },
        };
    }

    // Check closed-class morphological inflection BEFORE the noisy open Wiktionary
    // lexicon so curated words like `words`, `tables`, `rules`, `laws`, `roots`
    // inflect cleanly via `ruthenian-core` instead of hitting Layer 4 plural loans!
    let empty_lex = EnQruLexicon::new();
    if let Some(res) = resolve_morphological(lower, &empty_lex) {
        return res;
    }

    if let Some((qru, pos)) = lexicon.get(lower) {
        return match pos {
            Pos::Noun => ResolvedWord::Noun {
                citation: qru.to_owned(),
                plural: false,
            },
            Pos::Adjective => ResolvedWord::Adj {
                citation: qru.to_owned(),
                degree: None,
            },
            Pos::Verb => ResolvedWord::Verb {
                citation: qru.to_owned(),
                form: VerbForm::Infinitive,
            },
            Pos::Adverb => ResolvedWord::Adv(strip_citation_marks(qru)),
            _ => ResolvedWord::Fixed(strip_citation_marks(qru)),
        };
    }

    if let Some(res) = resolve_morphological(lower, lexicon) {
        return res;
    }

    // Split hyphenated compounds (e.g. `case-preserving`, `word-final`) recursively
    if lower.contains('-') {
        let parts: Vec<String> = lower
            .split('-')
            .filter(|p| !p.is_empty())
            .map(|p| match resolve_english_word(p, lexicon, None, None) {
                ResolvedWord::Noun { citation, plural } => {
                    if plural {
                        inflect_noun_safe(&citation, Case::Nominative, Number::Plural)
                    } else {
                        strip_citation_marks(&citation)
                    }
                }
                ResolvedWord::Adj { citation, .. } | ResolvedWord::Verb { citation, .. } => {
                    strip_citation_marks(&citation)
                }
                ResolvedWord::Adv(s) | ResolvedWord::Fixed(s) => s,
            })
            .filter(|s| !s.is_empty())
            .collect();
        if !parts.is_empty() {
            return ResolvedWord::Fixed(parts.join("-"));
        }
    }

    // Total fallback: deterministic pure-ASCII Ruthenian spelling adaptation.
    ResolvedWord::Fixed(adapt_word_to_ruthenian(lower))
}

/// Snimajet anglijskoje okonczanije i nahodit osnovu v slovarji. Okonczanija
/// `-ies`, `-ves`, `-es`, `-s` dajut mnozzestvjennoje czislo ili trjetoje lico;
/// `-ing` dajet infinitiv; `-ed` dajet pjerfjekt; `-est` i `-er` dajut
/// stjepjeni sravnjenijego; `-ly` dajet narjeczije na `-o` (§9.1).
fn resolve_morphological(lower: &str, lexicon: &EnQruLexicon) -> Option<ResolvedWord> {
    // 1. Plurals / 3sg `-ies` -> `-y`
    if let Some(stem) = lower.strip_suffix("ies")
        && stem.len() >= 2
    {
        let cand = format!("{stem}y");
        if let Some(res) = lookup_base_as_plural_or_3sg(&cand, lexicon) {
            return Some(res);
        }
    }
    // 2. `-ves` -> `-f` / `-fe`
    if let Some(stem) = lower.strip_suffix("ves")
        && stem.len() >= 2
    {
        for suf in ["f", "fe"] {
            let cand = format!("{stem}{suf}");
            if let Some(res) = lookup_base_as_plural_or_3sg(&cand, lexicon) {
                return Some(res);
            }
        }
    }
    // 3. `-es`
    if let Some(stem) = lower.strip_suffix("es")
        && stem.len() >= 2
        && let Some(res) = lookup_base_as_plural_or_3sg(stem, lexicon)
    {
        return Some(res);
    }
    // 4. `-s`
    if let Some(stem) = lower.strip_suffix('s')
        && !lower.ends_with("ss")
        && stem.len() >= 2
        && let Some(res) = lookup_base_as_plural_or_3sg(stem, lexicon)
    {
        return Some(res);
    }
    // 5. `-ing` -> verb
    if let Some(stem) = lower.strip_suffix("ing")
        && stem.len() >= 3
    {
        for cand in [stem.to_owned(), format!("{stem}e")] {
            if let Some(v) = lookup_base_verb(&cand, lexicon) {
                return Some(ResolvedWord::Verb {
                    citation: v,
                    form: VerbForm::Infinitive,
                });
            }
        }
    }
    // 6. `-ed` -> past
    if let Some(stem) = lower.strip_suffix("ed")
        && stem.len() >= 2
    {
        for cand in [stem.to_owned(), format!("{stem}e")] {
            if let Some(v) = lookup_base_verb(&cand, lexicon) {
                return Some(ResolvedWord::Verb {
                    citation: v,
                    form: VerbForm::Past,
                });
            }
        }
        if let Some(i_stem) = stem.strip_suffix('i') {
            let cand = format!("{i_stem}y");
            if let Some(v) = lookup_base_verb(&cand, lexicon) {
                return Some(ResolvedWord::Verb {
                    citation: v,
                    form: VerbForm::Past,
                });
            }
        }
    }
    // 7. `-er` / `-est` -> comparative / superlative adjective
    if let Some(stem) = lower.strip_suffix("est")
        && stem.len() >= 3
    {
        for cand in [stem.to_owned(), format!("{stem}e")] {
            if let Some(a) = lookup_base_adj(&cand, lexicon) {
                return Some(ResolvedWord::Adj {
                    citation: a,
                    degree: Some(AdjDegree::Superlative),
                });
            }
        }
    }
    if let Some(stem) = lower.strip_suffix("er")
        && stem.len() >= 3
    {
        for cand in [stem.to_owned(), format!("{stem}e")] {
            if let Some(a) = lookup_base_adj(&cand, lexicon) {
                return Some(ResolvedWord::Adj {
                    citation: a,
                    degree: Some(AdjDegree::Comparative),
                });
            }
        }
    }
    // 8. `-ly` -> adverb
    if let Some(stem) = lower.strip_suffix("ly")
        && stem.len() >= 3
        && let Some(a) = lookup_base_adj(stem, lexicon)
    {
        let base = strip_citation_marks(&a);
        let stem_adj = base
            .strip_suffix("yj")
            .or_else(|| base.strip_suffix("ij"))
            .or_else(|| base.strip_suffix("oj"))
            .unwrap_or(&base);
        return Some(ResolvedWord::Adv(format!("{stem_adj}o")));
    }
    None
}

/// Osnova bjez `-s`: suszczestvitjeljnoje dajet mnozzestvjennoje czislo, glagol
/// dajet trjetoje lico.
fn lookup_base_as_plural_or_3sg(base: &str, lexicon: &EnQruLexicon) -> Option<ResolvedWord> {
    if let Some(closed) = lookup_closed(base) {
        return match closed {
            ClosedKind::Noun(n) => Some(ResolvedWord::Noun {
                citation: n.to_owned(),
                plural: true,
            }),
            ClosedKind::Verb(v) => Some(ResolvedWord::Verb {
                citation: v.to_owned(),
                form: VerbForm::ThirdSg,
            }),
            _ => None,
        };
    }
    if let Some((qru, pos)) = lexicon.get(base) {
        return match pos {
            Pos::Noun => Some(ResolvedWord::Noun {
                citation: qru.to_owned(),
                plural: true,
            }),
            Pos::Verb => Some(ResolvedWord::Verb {
                citation: qru.to_owned(),
                form: VerbForm::ThirdSg,
            }),
            _ => None,
        };
    }
    None
}

/// Nahodit infinitiv dlja anglijskoj glagoljnoj osnovy.
fn lookup_base_verb(base: &str, lexicon: &EnQruLexicon) -> Option<String> {
    if let Some(ClosedKind::Verb(v)) = lookup_closed(base) {
        return Some(v.to_owned());
    }
    if let Some((qru, Pos::Verb)) = lexicon.get(base) {
        return Some(qru.to_owned());
    }
    None
}

/// Nahodit prilagatjeljnoje dlja anglijskoj osnovy.
fn lookup_base_adj(base: &str, lexicon: &EnQruLexicon) -> Option<String> {
    if let Some(ClosedKind::Adj(a)) = lookup_closed(base) {
        return Some(a.to_owned());
    }
    if let Some((qru, Pos::Adjective)) = lexicon.get(base) {
        return Some(qru.to_owned());
    }
    None
}

/// Kusok tjekstogo mjezzdu probjelami: znaki pjerjed slovom, slovo i znaki po
/// slovi.
struct TokenPiece<'a> {
    /// Znaki pjerjed slovom.
    lead: &'a str,
    /// Samo slovo.
    core: &'a str,
    /// Znaki po slovi.
    trail: &'a str,
}

/// Djelit kusok na naczaljnyje znaki, slovo i konjecznyje znaki.
fn split_token(tok: &str) -> TokenPiece<'_> {
    let start = tok
        .char_indices()
        .find(|(_, c)| c.is_alphanumeric())
        .map(|(i, _)| i)
        .unwrap_or(tok.len());
    let end = tok
        .char_indices()
        .rev()
        .find(|(_, c)| c.is_alphanumeric())
        .map(|(i, c)| i + c.len_utf8())
        .unwrap_or(start);
    let lead = tok.get(..start).unwrap_or("");
    let core = tok.get(start..end).unwrap_or("");
    let trail = tok.get(end..).unwrap_or("");
    TokenPiece { lead, core, trail }
}

/// Djelajet pjervuju bukvu vjelikoj.
fn capitalize_first(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        Some(c) => {
            let mut out = String::with_capacity(s.len());
            out.push(c.to_ascii_uppercase());
            out.push_str(chars.as_str());
            out
        }
        None => String::new(),
    }
}

/// Primjenjajet czastyje obrazjecy naczalogo tolkovanijev vikislovarjego pjerjed
/// pjerjevodom, da morfologiczeskije i slovarnyje tolkovanija jesut
/// jestjestvjenny po-rusinski. Vozvraszczajet rusinskoje naczalo, ostatok i
/// padjezz, kotorym naczalo upravljajet.
fn apply_definition_template(trimmed: &str) -> Option<(&'static str, &str, Option<Case>)> {
    let lower = trimmed.to_ascii_lowercase();
    let templates: &[(&str, &str, Option<Case>)] = &[
        (
            "third-person singular simple present indicative of ",
            "trjetoje lico jedinstvjennoje czislo ot ",
            Some(Case::Ablative),
        ),
        (
            "simple past and past participle of ",
            "proszedszeje vjerjemja ot ",
            Some(Case::Ablative),
        ),
        (
            "present participle and gerund of ",
            "priczastije nastojaszczego vjerjemjy ot ",
            Some(Case::Ablative),
        ),
        (
            "present participle of ",
            "priczastije nastojaszczego vjerjemjy ot ",
            Some(Case::Ablative),
        ),
        (
            "past participle of ",
            "priczastije proszedszego vjerjemjy ot ",
            Some(Case::Ablative),
        ),
        (
            "past tense of ",
            "proszedszeje vjerjemja ot ",
            Some(Case::Ablative),
        ),
        (
            "alternative form of ",
            "inaja forma ot ",
            Some(Case::Ablative),
        ),
        (
            "alternative spelling of ",
            "inoje napisanije ot ",
            Some(Case::Ablative),
        ),
        (
            "plural of ",
            "mnozzestvjennoje czislo ot ",
            Some(Case::Ablative),
        ),
        (
            "singular of ",
            "jedinstvjennoje czislo ot ",
            Some(Case::Ablative),
        ),
        (
            "dual of ",
            "dvojstvjennoje czislo ot ",
            Some(Case::Ablative),
        ),
        (
            "diminutive of ",
            "umjenjszitjeljnoje ot ",
            Some(Case::Ablative),
        ),
        (
            "augmentative of ",
            "uvjeliczitjeljnoje ot ",
            Some(Case::Ablative),
        ),
        (
            "comparative form of ",
            "sravnitjeljnaja stjepjenj ot ",
            Some(Case::Ablative),
        ),
        (
            "superlative form of ",
            "prjevoshodnaja stjepjenj ot ",
            Some(Case::Ablative),
        ),
        ("inflection of ", "forma ot ", Some(Case::Ablative)),
        ("form of ", "forma ot ", Some(Case::Ablative)),
        ("synonym of ", "sinonim k ", Some(Case::Dative)),
        ("antonym of ", "antonim k ", Some(Case::Dative)),
        (
            "of or relating to ",
            "otnosjaszczijsja k ",
            Some(Case::Dative),
        ),
        (
            "of or pertaining to ",
            "otnosjaszczijsja k ",
            Some(Case::Dative),
        ),
        ("relating to ", "otnosjaszczijsja k ", Some(Case::Dative)),
        (
            "pertaining to ",
            "prinadljezzaszczij k ",
            Some(Case::Dative),
        ),
        ("a person who ", "czelovjek, izze ", None),
        ("person who ", "czelovjek, izze ", None),
        ("one who ", "tot, kto ", None),
        ("someone who ", "tot, kto ", None),
        ("the act of ", "djejstvije ", Some(Case::Genitive)),
        ("act of ", "djejstvije ", Some(Case::Genitive)),
        ("the process of ", "process ", Some(Case::Genitive)),
        ("process of ", "process ", Some(Case::Genitive)),
        ("the state of ", "sostojanije ", Some(Case::Genitive)),
        (
            "state or quality of ",
            "sostojanije ili kaczestvo ",
            Some(Case::Genitive),
        ),
        ("a type of ", "vid ", Some(Case::Genitive)),
        ("a kind of ", "vid ", Some(Case::Genitive)),
        ("a sort of ", "vid ", Some(Case::Genitive)),
        ("type of ", "vid ", Some(Case::Genitive)),
        ("kind of ", "vid ", Some(Case::Genitive)),
        ("a member of ", "czlen ", Some(Case::Genitive)),
        ("used to ", "ispoljzujemyj dlja ", None),
        ("used for ", "ispoljzujemyj dlja ", Some(Case::Genitive)),
        ("capable of ", "sposobnyj k ", Some(Case::Dative)),
        ("similar to ", "podobnyj ", Some(Case::Dative)),
        (
            "characteristic of ",
            "harakternyj dlja ",
            Some(Case::Genitive),
        ),
        ("for the sake of ", "radi ", Some(Case::Genitive)),
        ("out of ", "iz ", Some(Case::Ablative)),
    ];
    for &(prefix, qru_prefix, gov_case) in templates {
        if lower.starts_with(prefix) {
            let rest = trimmed.get(prefix.len()..).unwrap_or("");
            return Some((qru_prefix, rest, gov_case));
        }
    }
    None
}

/// Procjedurno pjerjevodit anglijskuju prozu ili tolkovanije vikislovarjego v
/// grammaticzeskij rusinskij tjekst v czistom normativnom `ASCII` (§2).
///
/// Prilagatjeljnoje pjerjevodczik piszet po tom, kak jest izvjestno
/// suszczestvitjeljnoje, i soglasujet s jim rod, czislo i padjezz. Prjedlog
/// zadavajet padjezz (§9.2). Po glagoli sljedujet vinitjeljnyj padjezz. Znak
/// prjepinanijego sbrasyvajet padjezz i oprjedjeljennostj. Po imjenitjeljnom
/// padjezzi svjazka soglasujet sja s podljezzaszczim v lici i czisli, a
/// priczastije na `-l` v rodi i czisli (§7.7).
pub fn translate_en_to_qru(text: &str, lexicon: &EnQruLexicon) -> String {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    let starts_upper = trimmed
        .chars()
        .next()
        .is_some_and(|c| c.is_ascii_uppercase());

    // Handle leading template prefix if present.
    let (prefix_qru, body, initial_case) =
        if let Some((pq, rest, gov)) = apply_definition_template(trimmed) {
            (pq, rest, gov)
        } else {
            ("", trimmed, None)
        };

    let raw_tokens: Vec<&str> = body.split_whitespace().collect();
    let pieces: Vec<TokenPiece<'_>> = raw_tokens.iter().map(|t| split_token(t)).collect();

    let mut out_words: Vec<String> = Vec::with_capacity(pieces.len() + 4);
    if !prefix_qru.is_empty() {
        out_words.push(prefix_qru.trim_end().to_owned());
    }

    let mut subject = None;
    let mut pending_case: Option<Case> = initial_case;
    let mut pending_def = Definiteness::None;
    let mut pending_adjs: Vec<(String, String, Option<AdjDegree>, Definiteness)> = Vec::new();

    let flush_pending_adjs = |adjs: &mut Vec<(String, String, Option<AdjDegree>, Definiteness)>,
                              out: &mut Vec<String>,
                              gender: Gender,
                              case: Case,
                              number: Number,
                              animacy: Animacy| {
        for (lead, cit, deg, def) in adjs.drain(..) {
            let surface = if let Some(d) = deg {
                let stem = adj_stem_for_core(&cit);
                if !stem.is_empty() && !is_unreadable(stem) && !cit.contains(' ') {
                    let c = match d {
                        AdjDegree::Comparative => comparative(stem),
                        AdjDegree::Superlative => superlative(stem),
                    };
                    if !c.is_empty() && !is_unreadable(&c) {
                        c
                    } else {
                        strip_citation_marks(&cit)
                    }
                } else {
                    strip_citation_marks(&cit)
                }
            } else {
                inflect_adj_safe(&cit, gender, case, number, animacy, def)
            };
            out.push(format!("{lead}{surface}"));
        }
    };

    let mut idx = 0;
    while idx < pieces.len() {
        let Some(p) = pieces.get(idx) else {
            break;
        };

        // Pure punctuation / numeric token
        if p.core.is_empty() {
            flush_pending_adjs(
                &mut pending_adjs,
                &mut out_words,
                Gender::Masculine,
                pending_case.unwrap_or(Case::Nominative),
                Number::Singular,
                Animacy::Inanimate,
            );
            let clean = sanitize_ruthenian_ascii(p.lead);
            if !clean.is_empty() {
                out_words.push(clean);
            }
            if p.lead.contains('.') || p.lead.contains(';') || p.lead.contains(',') {
                subject = None;
                pending_case = None;
                pending_def = Definiteness::None;
            }
            idx += 1;
            continue;
        }

        // Preserve pure numeric / version / section tokens (e.g., `12.4`, `2026`, `100%`)
        if p.core.chars().all(|c| c.is_ascii_digit()) {
            flush_pending_adjs(
                &mut pending_adjs,
                &mut out_words,
                Gender::Masculine,
                pending_case.unwrap_or(Case::Nominative),
                Number::Singular,
                Animacy::Inanimate,
            );
            out_words.push(format!(
                "{}{}{}",
                sanitize_ruthenian_ascii(p.lead),
                p.core,
                sanitize_ruthenian_ascii(p.trail)
            ));
            idx += 1;
            continue;
        }

        let lower = p.core.to_ascii_lowercase();
        let clean_lead = sanitize_ruthenian_ascii(p.lead);
        let clean_trail = sanitize_ruthenian_ascii(p.trail);
        let breaks_phrase = p.trail.contains(',')
            || p.trail.contains(';')
            || p.trail.contains('.')
            || p.trail.contains(':')
            || p.trail.contains(')');

        // Handle leading infinitive marker `"to <verb>"` (e.g. `"to read a book"`)
        if lower == "to" && p.lead.is_empty() && p.trail.is_empty() {
            if let Some(next_p) = pieces.get(idx + 1) {
                let next_l = next_p.core.to_ascii_lowercase();
                if matches!(
                    resolve_english_word(&next_l, lexicon, None, None),
                    ResolvedWord::Verb { .. }
                ) {
                    // Drop the English infinitive marker.
                    pending_case = None;
                    pending_def = Definiteness::None;
                    idx += 1;
                    continue;
                }
            }
        }

        // Use the same government path for simple and compound prepositions.
        let mut closed = lookup_closed(&lower);
        if p.trail.is_empty()
            && let Some((tail, prep, case)) = match lower.as_str() {
                "out" => Some(("of", "iz", Case::Ablative)),
                "instead" => Some(("of", "vmjesto", Case::Genitive)),
                "thanks" => Some(("to", "blagodarja", Case::Dative)),
                _ => None,
            }
            && pieces
                .get(idx + 1)
                .is_some_and(|next| next.core.eq_ignore_ascii_case(tail))
        {
            closed = Some(ClosedKind::Prep(prep, case));
            idx += 1;
        }
        if let Some(closed) = closed {
            match closed {
                ClosedKind::DropArticle(def) => {
                    pending_def = def;
                    if !clean_lead.is_empty() {
                        out_words.push(clean_lead);
                    }
                    idx += 1;
                    continue;
                }
                ClosedKind::Prep(qru_prep, gov_case) => {
                    flush_pending_adjs(
                        &mut pending_adjs,
                        &mut out_words,
                        Gender::Masculine,
                        pending_case.unwrap_or(Case::Nominative),
                        Number::Singular,
                        Animacy::Inanimate,
                    );
                    if !qru_prep.is_empty() {
                        out_words.push(format!("{clean_lead}{qru_prep}{clean_trail}"));
                    } else if !clean_lead.is_empty() {
                        out_words.push(clean_lead);
                    }
                    pending_case = Some(gov_case);
                    pending_def = Definiteness::None;
                    idx += 1;
                    continue;
                }
                _ => {}
            }
        }

        let resolved = resolve_english_word(&lower, lexicon, subject, pending_case);
        match resolved {
            ResolvedWord::Adj { citation, degree } => {
                // Buffer adjective until following noun so it agrees in gender/number/case!
                let def = if pending_def != Definiteness::None {
                    pending_def
                } else {
                    Definiteness::Definite
                };
                if breaks_phrase {
                    let case = pending_case.unwrap_or(Case::Nominative);
                    flush_pending_adjs(
                        &mut pending_adjs,
                        &mut out_words,
                        Gender::Masculine,
                        case,
                        Number::Singular,
                        Animacy::Inanimate,
                    );
                    let surface = if let Some(d) = degree {
                        let stem = adj_stem_for_core(&citation);
                        if !stem.is_empty() && !is_unreadable(stem) && !citation.contains(' ') {
                            let c = match d {
                                AdjDegree::Comparative => comparative(stem),
                                AdjDegree::Superlative => superlative(stem),
                            };
                            if !c.is_empty() && !is_unreadable(&c) {
                                c
                            } else {
                                strip_citation_marks(&citation)
                            }
                        } else {
                            strip_citation_marks(&citation)
                        }
                    } else {
                        inflect_adj_safe(
                            &citation,
                            Gender::Masculine,
                            case,
                            Number::Singular,
                            Animacy::Inanimate,
                            def,
                        )
                    };
                    out_words.push(format!("{clean_lead}{surface}{clean_trail}"));
                    pending_case = None;
                    pending_def = Definiteness::None;
                } else {
                    pending_adjs.push((clean_lead, citation, degree, def));
                }
            }
            ResolvedWord::Noun { citation, plural } => {
                let case = pending_case.unwrap_or(Case::Nominative);
                let number = if plural {
                    Number::Plural
                } else {
                    Number::Singular
                };
                let (gender, animacy) = noun_gender_and_animacy(&citation);
                if case == Case::Nominative {
                    subject = Some((Person::Third, number, gender));
                }
                flush_pending_adjs(
                    &mut pending_adjs,
                    &mut out_words,
                    gender,
                    case,
                    number,
                    animacy,
                );
                let surface = inflect_noun_safe(&citation, case, number);
                out_words.push(format!("{clean_lead}{surface}{clean_trail}"));
                pending_case = None;
                pending_def = Definiteness::None;
            }
            ResolvedWord::Verb { citation, form } => {
                flush_pending_adjs(
                    &mut pending_adjs,
                    &mut out_words,
                    Gender::Masculine,
                    pending_case.unwrap_or(Case::Nominative),
                    Number::Singular,
                    Animacy::Inanimate,
                );
                let surface = match form {
                    VerbForm::Infinitive => strip_citation_marks(&citation),
                    VerbForm::ThirdSg => inflect_verb_3sg_safe(&citation),
                    VerbForm::Past => inflect_verb_past_safe(
                        &citation,
                        subject.unwrap_or((Person::Third, Number::Singular, Gender::Masculine)),
                    ),
                };
                out_words.push(format!("{clean_lead}{surface}{clean_trail}"));
                // Direct object following a verb defaults to Accusative unless another prep intervenes
                pending_case = if breaks_phrase {
                    None
                } else {
                    Some(Case::Accusative)
                };
                pending_def = Definiteness::None;
            }
            ResolvedWord::Adv(adv) => {
                flush_pending_adjs(
                    &mut pending_adjs,
                    &mut out_words,
                    Gender::Masculine,
                    pending_case.unwrap_or(Case::Nominative),
                    Number::Singular,
                    Animacy::Inanimate,
                );
                out_words.push(format!("{clean_lead}{adv}{clean_trail}"));
                if breaks_phrase {
                    pending_case = None;
                    pending_def = Definiteness::None;
                }
            }
            ResolvedWord::Fixed(word_qru) => {
                flush_pending_adjs(
                    &mut pending_adjs,
                    &mut out_words,
                    Gender::Masculine,
                    pending_case.unwrap_or(Case::Nominative),
                    Number::Singular,
                    Animacy::Inanimate,
                );
                match closed {
                    Some(ClosedKind::Personal(p, n, g, default)) => {
                        if pending_case.unwrap_or(default) == Case::Nominative {
                            subject = Some((p, n, g));
                        }
                        pending_case = None;
                    }
                    Some(ClosedKind::Demonstrative(_, n)) if pending_case.is_none() => {
                        subject = Some((Person::Third, n, Gender::Masculine));
                    }
                    _ => {}
                }
                if !word_qru.is_empty() {
                    out_words.push(format!("{clean_lead}{word_qru}{clean_trail}"));
                }
                if breaks_phrase
                    || matches!(
                        lower.as_str(),
                        "and" | "or" | "but" | "that" | "which" | "who"
                    )
                {
                    pending_case = None;
                    pending_def = Definiteness::None;
                }
            }
        }
        if breaks_phrase {
            subject = None;
        }
        idx += 1;
    }

    // Flush any trailing adjectives
    flush_pending_adjs(
        &mut pending_adjs,
        &mut out_words,
        Gender::Masculine,
        pending_case.unwrap_or(Case::Nominative),
        Number::Singular,
        Animacy::Inanimate,
    );

    let joined = out_words
        .into_iter()
        .filter(|w| !w.is_empty())
        .collect::<Vec<_>>()
        .join(" ");
    let sanitized = sanitize_ruthenian_ascii(&joined);
    if starts_upper {
        capitalize_first(&sanitized)
    } else {
        sanitized
    }
}

/// Udaljajet iz tolkovanija vsje vstavki v skobkah.
fn strip_parentheticals(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut depth = 0usize;
    for c in text.chars() {
        match c {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth = depth.saturating_sub(1),
            _ if depth == 0 => out.push(c),
            _ => {}
        }
    }
    out
}

/// Djelit anglijskoje tolkovanije na korotkije slovarnyje varianty (v malyh
/// bukvah; odino slovo ili dva slovi, toljko prostyje bukvy `ASCII`). Varianty,
/// pohozzije na prjedlozzenije, i formy s ciframi, djefisami ili bukvami nje iz
/// `ASCII` otbrasyvajet: zamjena slovo za slovom nje dajet vjernogo
/// pjerjevodogo.
pub fn gloss_alternatives(gloss: &str) -> Vec<String> {
    let stripped = strip_parentheticals(gloss);
    let mut out = Vec::new();
    for alt in stripped.split([',', ';', '/']) {
        let alt = alt.trim().trim_end_matches(['.', '!', '?', ':']);
        let mut words: Vec<&str> = alt.split_whitespace().collect();
        // "a surname", "a village", "an abbreviation": an indefinite article marks
        // a category label, not an equivalent, so the alternative is skipped.
        if words
            .first()
            .is_some_and(|w| matches!(w.to_ascii_lowercase().as_str(), "a" | "an"))
        {
            continue;
        }
        while words
            .first()
            .is_some_and(|w| matches!(w.to_ascii_lowercase().as_str(), "to" | "the"))
        {
            words.remove(0);
        }
        if words.is_empty() || words.len() > 2 {
            continue;
        }
        if !words
            .iter()
            .all(|w| w.len() >= 2 && w.chars().all(|c| c.is_ascii_alphabetic()))
        {
            continue;
        }
        let joined = words.join(" ").to_ascii_lowercase();
        if !out.contains(&joined) {
            out.push(joined);
        }
    }
    out
}

/// Pjerjevodit odinu kanoniczeskuju mjetku czasti rjeczi v normativnoje
/// rusinskoje slovo.
pub fn pos_to_ruthenian(pos: &str) -> &'static str {
    match pos {
        "noun" => "suszczestvitjeljnoje",
        "verb" => "glagol",
        "adj" | "adjective" => "prilagatjeljnoje",
        "adv" | "adverb" => "narjeczije",
        "pron" | "pronoun" => "mistoimjenije",
        "prep" | "preposition" => "prjedlog",
        "conj" | "conjunction" => "sojuz",
        "num" | "numeral" => "czislitjeljnoje",
        "particle" => "czastica",
        "intj" | "interjection" => "mjezzdomjetije",
        "det" | "determiner" => "oprjedjelitjelj",
        "name" | "proper" => "imja sobstvjennoje",
        "affix" | "prefix" | "suffix" => "affiks",
        "phrase" => "vyrazzenije",
        _ => "slovo",
    }
}

/// Pjerjevodit kod ili nazvanije slojego v normativnoje rusinskoje nazvanije.
pub fn layer_to_ruthenian(layer: &str) -> &'static str {
    match layer {
        "Layer1ProtoSlavic" | "L1" => "Sloj 1 · Praslavjanskij zakon",
        "Layer1OcsDoublet" | "OCS" => "Sloj 1a · Knizznyj dubljet",
        "Layer2DerivationReplay" | "L2d" => "Sloj 2 · Slovoobrazovanije",
        "Layer2MorphSegmentation" | "L2s" => "Sloj 2 · Morfjemnyj razbor",
        "Layer3LearnedLoan" | "L3" => "Sloj 3 · Knizznoje zaimstvovanije",
        "Layer4ModernIpaLoan" | "L4i" => "Sloj 4 · Fonjeticzeskoje zaimstvovanije",
        "Layer4ModernSpellingLoan" | "L4s" => "Sloj 4 · Orfograficzeskoje zaimstvovanije",
        "Layer5FallbackAligned" | "L5a" => "Sloj 5 · Zapasnoje vyravnivanije",
        "Layer5FallbackOrtho" | "L5o" => "Sloj 5 · Zapasnaja orfografija",
        _ => "Sloj",
    }
}

/// Pjerjevodit kod jazykogo ili jego anglijskoje nazvanije v rusinskoje
/// nazvanije.
pub fn lang_name_to_ruthenian(lang: &str) -> &'static str {
    match lang.to_ascii_lowercase().as_str() {
        "qru" | "ruthenian" => "Rusinskij",
        "ru" | "russian" => "Russkij",
        "uk" | "ukrainian" => "Ukrainskij",
        "be" | "belarusian" => "Bjelorusskij",
        "pl" | "polish" => "Poljskij",
        "en" | "english" => "Anglijskij",
        "cu" | "ocs" | "old church slavonic" => "Starocjerkovnoslavjanskij",
        "orv" | "old east slavic" => "Drjevnjerusskij",
        "cs" | "czech" => "Czeszkij",
        "sh" | "serbo-croatian" => "Sjerbohorvatskij",
        "bg" | "bulgarian" => "Bolgarskij",
        "la" | "latin" => "Latinskij",
        "grc" | "ancient greek" => "Drjevnjegrjeczeskij",
        "sa" | "sanskrit" => "Sanskrit",
        "sla-pro" | "proto-slavic" => "Praslavjanskij",
        "ine-bsl-pro" | "proto-balto-slavic" => "Prabaltoslavjanskij",
        "ine-pro" | "proto-indo-european" => "Praindojevropjejskij",
        _ => "Inoj jazyk",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_kernel_entry_is_orthographic_before_sanitization() {
        let lex = EnQruLexicon::new();
        assert_eq!(
            lang_name_to_ruthenian("cs").to_ascii_lowercase(),
            translate_en_to_qru("czech", &lex)
        );
        for &key in KERNEL_KEYS {
            if let Some(ClosedKind::Prep(prep, case)) = lookup_closed(key)
                && !prep.is_empty()
            {
                assert!(crate::governed_cases(prep).contains(&case), "{key}: {prep}");
            }
            let raw = match resolve_english_word(key, &lex, None, None) {
                ResolvedWord::Fixed(s) | ResolvedWord::Adv(s) => s,
                ResolvedWord::Noun { citation, .. }
                | ResolvedWord::Adj { citation, .. }
                | ResolvedWord::Verb { citation, .. } => citation,
            };
            let rendered = translate_en_to_qru(key, &lex);
            for word in raw.split_whitespace().chain(rendered.split_whitespace()) {
                assert!(!is_unreadable(word), "{key}: {word}");
                assert!(
                    ruthenian_orthography::Ruthenian::parse(word).is_ok(),
                    "{key}: {word}"
                );
                let surface = strip_citation_marks(word).to_ascii_lowercase();
                assert_eq!(enforce_ruthenian_ortho(&surface), surface, "{key}");
            }
        }
    }

    #[test]
    fn kernel_forms_follow_the_paradigms() {
        let lex = EnQruLexicon::new();
        for (input, expected) in [
            ("until the house", "do doma"),
            ("between them", "mjezzdu jimi"),
            ("with whom", "s kjem"),
            ("for the sake of the house", "radi domogo"),
            ("go eat flow", "idti jisti tjeczj"),
            ("after the house", "po domi"),
            ("thanks to the house", "blagodarja domu"),
            ("one seven eight million", "odin sjedmj osmj miljon"),
            ("their her this those whose", "jih jeje sjej tje czij"),
            ("third", "trjetyj"),
            ("time", "vjerjemja"),
            ("written", "napisanyj"),
            ("the written book", "napisanaja kniga"),
            ("i am", "ja jesm"),
            ("you are", "ty jesi"),
            ("we are", "my jesmy"),
            ("books are", "knigi jesut"),
            ("she was", "ona jest byla"),
            ("they were", "oni jesut byli"),
            ("i played", "ja jesm igral"),
            ("she played", "ona jest igrala"),
            ("we played", "my jesmy igrali"),
        ] {
            assert_eq!(translate_en_to_qru(input, &lex), expected, "{input}");
        }
    }

    #[test]
    fn enforces_section_4_definiteness_and_section_9_2_case_government() {
        let lex = EnQruLexicon::new();
        assert_eq!(translate_en_to_qru("a good man", &lex), "dobr czelovjek");
        assert_eq!(
            translate_en_to_qru("the good man", &lex),
            "dobryj czelovjek"
        );
        assert_eq!(translate_en_to_qru("from the house", &lex), "iz doma");
        assert_eq!(translate_en_to_qru("of the house", &lex), "domogo");
        assert_eq!(translate_en_to_qru("in the house", &lex), "v domi");
        assert_eq!(translate_en_to_qru("to the hand", &lex), "k ruci");
        assert_eq!(translate_en_to_qru("to read a book", &lex), "czitatj knigu");
    }

    #[test]
    fn lexicographic_templates_and_zero_foreign_script() {
        let lex = EnQruLexicon::new();
        let plural = translate_en_to_qru("Plural of book", &lex);
        assert_eq!(plural, "Mnozzestvjennoje czislo ot knigi");

        let gloss = translate_en_to_qru(
            "Working correctly and ready to commence operation; approved and able to be put into action.",
            &lex,
        );
        assert!(gloss.is_ascii());
        assert!(!gloss.to_ascii_lowercase().contains("working"));
        assert!(!gloss.to_ascii_lowercase().contains(" and "));
        assert!(!gloss.to_ascii_lowercase().contains(" to "));
        assert!(
            !gloss
                .chars()
                .any(|c| matches!(c, 'q' | 'w' | 'x' | 'Q' | 'W' | 'X'))
        );
    }

    #[test]
    fn sanitizer_strips_cyrillic_polish_and_qwx() {
        let s = sanitize_ruthenian_ascii("голова / głowa / свічка / qwx");
        assert!(s.chars().all(|c| !('\u{0400}'..='\u{04FF}').contains(&c)));
        assert!(!s.contains('ł'));
        assert!(!s.contains('q'));
        assert!(!s.contains('w'));
        assert!(!s.contains('x'));
    }
}
