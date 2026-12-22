//! Sintaksis (§§5, 6, 9–10): pravila v gruppi slovov. Kod hranit kazzdyj
//! vozmozznyj rozbor sovpadajuszczej formy, poka cjelaja gruppa nje jest
//! soglasovana vmjestje s jeje prjedlogom.
//!
//! # Sostav
//!
//! - §9.2, prjedlogi i jih upravljenije: [`governed_cases`].
//! - §9.5, otricanije: `check_complements`.
//! - §10.1, porjadok slov: sjej rozdjel i [`generate_sentence`].
//! - §10.1a, klitiki na vtorom mjesti: [`place_clitics`], `host`, `rank`.
//! - §10.2, soglasovanije: `agrees` i `check_clause`.
//! - §10.3, oprjedjeljennostj bjez artikljego: [`SentenceSpec::definite`].
//! - §10.4, voprosy: [`SentenceSpec::question`].
//! - §10.6, padjezzi v upotrjebljeniji: [`generate_sentence`].
//!
//! # Porjadok slov (§10.1)
//!
//! Porjadok slov jest svobodn. On sluzzit informacionnoj strukturi, a nje
//! grammaticzeskim otnoszenijam: jih uzze pokazyvajut padjezzi. Njejtraljnyj
//! porjadok jest `SVO`. Slovo v naczali jest tjema, slovo na konjeci jest fokus.
//!
//! ```text
//! Ivan czitajet knigu.        Ivan reads a book.        (neutral)
//! Knigu czitajet Ivan.        It is Ivan who reads the book.
//! Czitajet Ivan knigu.        Ivan is READING the book.
//! ```
//!
//! Vinitjeljnyj padjezz `knigu` sja otliczajet ot imjenitjeljna `kniga`, potomu
//! kazzdyj porjadok jest jasn. V imjennoj gruppi porjadok jest tvjerd:
//! ukazatjeljnoje mjestoimjenije, pritjazzatjeljnoje mjestoimjenije,
//! prilagatjeljnoje, suszczestvitjeljnoje (`ta moja dobraja kniga`).
//!
//! # Jeszcze nje v kodi
//!
//! - **Porjadok slov (§10.1).** [`generate_sentence`] strojit toljko njejtraljnyj
//!   porjadok; tjemy i fokusogo kod nje rozliczajet. Porjadokogo v imjennoj gruppi
//!   kod nje provjerjajet.
//! - **Klitiki (§10.1a, §9.4).** Kod nje provjerjajet, stojajet li klitika pod
//!   udarjenijem ili odina jako otvjet.
//! - **Soglasovanije (§10.2).** Kod nje provjerjajet rodogo i czislogo
//!   `l`-priczastijego v proszedszom. On nje provjerjajet priczastijev, porjadkovyh
//!   czislitjeljnyh i slovogo `odin`. Pritjazzatjeljnyh mjestoimjenijev on takzze
//!   nje provjerjajet. Svjazka nikogda nje jest opuszczena (§7.9), no kod jeje
//!   otsutstvijego nje vidit.
//! - **Voprosy (§10.4).** Kod strojit toljko vopros s `li`. Voprosogo toljko
//!   intonacijej i voprosogo s voprositjeljnym slovom v naczali on nje strojit.
//! - **Podczinjenije (§10.5).** Kod toljko rozdjeljajet tjekst po zapjatoj;
//!   sojuzov on nje provjerjajet.
//!
//!   | Sojuz | Upotrjebljenije |
//!   |---|---|
//!   | `czto` | dopolnjenije s utvjerzzdjenijem — `znaju, czto on czitajet` |
//!   | `cztoby` | cjelj ili njerjealjnoje dopolnjenije — `hoczu, cztoby on czital` |
//!   | `jesli` | uslovije — `jesli by on czital…` |
//!   | `kogda`, `poka` | vrjemja |
//!   | `jako` | priczina, obraz djejstvijego |
//!
//!   Otnositjeljnoje pridatocznoje prjedlozzenije imit `izze`, jesli ono
//!   ograniczivajet, i `kotoryj`, jesli ono nje ograniczivajet (§5.5).
//!   Otnositjeljnoje mjestoimjenije sja soglasujet s glavnym slovom v rodi i
//!   czisli, no padjezz ono poluczajet v **svojem prjedlozzeniji**:
//!
//!   ```text
//!   czelovjek, jegozze vidzzu…       the man whom I see…      (acc in its clause)
//!   czelovjek, izze czitajet…        the man who reads…       (nom in its clause)
//!   ```
//!
//!   Cjelj po glagoli dvizzenijego imit infinitiv ili prjedlozzenije s `da`:
//!   `idu lovitj`, `idu, da lovlju`. Starocjerkovnoslavjanskij jazyk jest tu
//!   rozliczal supin — `idǫ lovitъ` protiv `idǫ loviti`. Jego jazyk nje
//!   sohranjajet (§13).
//! - **Padjezzi v upotrjebljeniji (§10.6).** Kod nje soobszczajet o mjestnom
//!   padjezzi bjez prjedlogogo. On nje znajet tvoritjeljnogo padjezzogo v
//!   skazujemom, datjeljnogo padjezzogo pri bjezlicznom glagoli, vinitjeljnogo
//!   padjezzogo dlitjeljnosti i otlozznogo padjezzogo pricziny.
use crate::analyze::{MorphAnalysis, Pos, analyze_form};
use ruthenian_core::{
    self as r, Animacy,
    Case::{self, *},
    Gender,
    Number::*,
    Person::Third,
};
use serde::{Deserialize, Serialize};

/// Padjezzi, jihzze trjebujet prjedlog (§9.2).
///
/// Upravljenije jest slovarno, no nabor prjedlogov jest zakryt, potomu tu jest
/// polnyj spisok. Otlozznyj padjezz prinimajet smysly istocznikogo, jihzze russkij
/// jazyk vyrazzajet roditjeljnym padjezzom. Potomu jest sistema jasnjejsza, a
/// nje slozznjejsza.
///
/// | Padjezz | Prjedlogi | Smysl |
/// |---|---|---|
/// | **otlozznyj** | `iz`, `ot`, `s` (vniz s czega-libo), `do` (naczinaja s czega-libo) | **istocznik, proishozzdjenije, dvizzenije proczj** |
/// | roditjeljnyj | `u`, `bjez`, `dlja`, `okolo`, `protiv`, `vmjesto`, `kromje`, `radi` | prinadljezznostj, otnoszenije, otsutstvije |
/// | datjeljnyj | `k`, `po` (vdolj), `blagodarja` | cjelj, poluczatjelj |
/// | vinitjeljnyj | `v`, `na`, `za`, `pod`, `czerjez`, `pro`, `skvozj` | dvizzenije **vnutrj**, napravljenije |
/// | tvoritjeljnyj | `s` (vmjestje s kjem-libo), `za`, `pod`, `nad`, `mjezzdu`, `pjerjed` | soprovozzdjenije, mjesto za ili nad czem-libo |
/// | mjestnyj | `v`, `na`, `o`, `pri`, `po` (v smysli `after`) | mjesto **v** czem-libo, tjema |
///
/// Czetyrje prjedlogi upravljajut dvoma padjezzoma, i raznica imit smysl:
///
/// | | + vinitjeljnyj | + mjestnyj |
/// |---|---|---|
/// | `v` | `v dom` (`into the house`) | `v domi` (`in the house`) |
/// | `na` | `na stol` (`onto the table`) | `na stoli` (`on the table`) |
/// | | **+ vinitjeljnyj** | **+ tvoritjeljnyj** |
/// | `za` | `za dom` (`to behind the house`) | `za domom` (`behind the house`) |
/// | `pod` | `pod dom` (`to under the house`) | `pod domom` (`under the house`) |
///
/// I para otlozznyj / tvoritjeljnyj pri `s`: `s doma` (`down from the house`,
/// otlozznyj) protiv `s domom` (`with the house`, tvoritjeljnyj). Russkij jazyk
/// slivajet pjervoje s roditjeljnym padjezzom i tjerjajet simmjetriju.
///
/// Kod takzze prinimajet knizznyje dubljety `czrjez` i `prjed` i blagozvucznyje
/// formy `vo`, `so`, `ko`, `izo`, `oto`, `podo`, `nado`. Kod nje rozliczajet
/// vjelikih i malyh bukvov. Dlja njeizvjestnogo slovogo funkcija vozvraszczajet
/// pustyj spisok.
pub fn governed_cases(preposition: &str) -> &'static [Case] {
    match preposition.to_ascii_lowercase().as_str() {
        "iz" | "izo" | "ot" | "oto" | "do" => &[Ablative],
        "s" | "so" => &[Ablative, Instrumental],
        "u" | "bjez" | "dlja" | "okolo" | "protiv" | "vmjesto" | "kromje" | "radi" => &[Genitive],
        "k" | "ko" | "blagodarja" => &[Dative],
        "po" => &[Dative, Locative],
        "v" | "vo" | "na" => &[Accusative, Locative],
        "za" | "pod" | "podo" => &[Accusative, Instrumental],
        "czrjez" | "czerjez" | "pro" | "skvozj" => &[Accusative],
        "nad" | "nado" | "mjezzdu" | "prjed" | "pjerjed" => &[Instrumental],
        "o" | "pri" => &[Locative],
        _ => &[],
    }
}

/// Odina oszibka sintaksisa.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SyntaxIssue {
    /// Nomjer slovogo v potoci slovov; sczet idjet ot nolja.
    pub index: usize,
    /// Kratkij kod oszibki: `host`, `clitic`, `position`, `order`, `verb`,
    /// `government`, `dual`, `agreement`, `definiteness`, `negation`, `pronoun`,
    /// `numeral`.
    pub code: String,
    /// Anglijskoje pojasnjenije dlja czitatjeljego.
    pub message: String,
}

/// Strojit [`SyntaxIssue`] iz nomjera, koda i pojasnjenija.
fn issue(index: usize, code: &str, message: &str) -> SyntaxIssue {
    SyntaxIssue {
        index,
        code: code.into(),
        message: message.into(),
    }
}

/// Otvjet funkcijy [`check_sentence`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SyntaxReport {
    /// Slova tjekstogo bjez znakov prjepinanijego, s ishodnymi vjelikimi bukvami.
    pub tokens: Vec<String>,
    /// Najdjeny oszibki. Pustoj spisok znaczit, czto kod nje vidit oszibkov.
    pub issues: Vec<SyntaxIssue>,
}

/// Odina zamjena slovogo; zamjeny idut v porjadoci jih primjenjenijego.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct SyntaxEdit {
    /// Nomjer slovogo ot nolja, jako v [`SyntaxIssue`].
    pub index: usize,
    /// Slovo do zamjeny.
    pub before: String,
    /// Slovo po zamjeni.
    pub after: String,
    /// Kod oszibki, iz-za jejezze jest zamjena.
    pub code: String,
}

/// Otvjet funkcijy [`fix_sentence`].
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct SyntaxFixReport {
    /// Ishodnyj tjekst.
    pub original: String,
    /// Tjekst po zamjenah.
    pub fixed: String,
    /// Jest `true`, jesli tjekst sja jest izmjenil.
    pub changed: bool,
    /// Vsje zamjeny, takzze pri pjerjestanovci klitikov.
    pub edits: Vec<SyntaxEdit>,
    /// Oszibki, jihzze [`check_sentence`] nahodit v novom tjeksti.
    pub remaining_issues: Vec<SyntaxIssue>,
}

/// Otvjet funkcijy [`place_clitics`]: prjedlozzenije s gruppoj klitikov na
/// vtorom mjesti.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CliticPlacement {
    /// Slova prjedlozzenijego vmjestje s klitikami.
    pub tokens: Vec<String>,
    /// Mjesto pjervoj klitiki: czislo slovov pjerjed gruppoj.
    pub position: usize,
    /// Klitiki v praviljnom porjadoci.
    pub cluster: Vec<String>,
    /// Oszibki: prjedlozzenije nje imit obpory, ili klitika jest njeizvjestna.
    pub issues: Vec<SyntaxIssue>,
}

/// Mjesto klitiki v gruppi (§5.1a, §10.1a); `None`, jesli slovo nje jest klitika
/// gruppy vtorogo mjestogo.
///
/// Gruppa imit tvjerdyj porjadok: **`li` · `by` · datjeljnyj · vinitjeljnyj ·
/// vozvratnyj**. Sostav klitikov mjestoimjenijev jest toczno tablica §5.1a i §5.2;
/// polnyje formy (`jej`, `nam`, `vam`) i inyje formy (`im`, `ih`, `je`) tu nje
/// vhodjat. Czasticy `zze` (usiljenije) i `vot` (ukazanije) nje imjat ranga v
/// toj gruppi.
///
/// | Rang | Klitiki |
/// |---|---|
/// | 0 | `li` (vopros, §10.4) |
/// | 1 | `by` (uslovnoje naklonjenije, §7.10) |
/// | 2 | datjeljnyj (§5.1a, §5.2): `mi`, `ti`, `si`, `mu`, `ji`, `ni`, `vi`, `jim` |
/// | 3 | vinitjeljnyj (§5.1a): `mja`, `tja`, `go`, `ju`, `ny`, `vy`, `jih` |
/// | 4 | vozvratnyj (§5.2): `sja` |
///
/// Czasticy (§9.4): `li` (vopros), `li…li` (vybor), `by` (uslovnoje
/// naklonjenije), `zze` (usiljenije), `nje` (otricanije, proklitika pri glagoli),
/// `ni` (usiljennoje otricanije), `-to` (oprjedjeljennostj, `dom-to`), `vot`
/// (ukazanije).
fn rank(word: &str) -> Option<u8> {
    Some(match word {
        "li" => 0,
        "by" => 1,
        "mi" | "ti" | "si" | "mu" | "ji" | "ni" | "vi" | "jim" => 2,
        "mja" | "tja" | "go" | "ju" | "ny" | "vy" | "jih" => 3,
        "sja" => 4,
        _ => return None,
    })
}

/// Vozvraszczajet `true` dlja formy czislitjeljnogo `dva` ili `oba`. Takoje
/// slovo trjebujet dvojstvjennogo czislogo (§6.1).
fn dual(w: &str) -> bool {
    matches!(
        w,
        "dva" | "dvje" | "dvu" | "dvoma" | "oba" | "obje" | "obu" | "oboma"
    )
}
/// Vozvraszczajet `true` dlja formy ukazatjeljnogo mjestoimjenijego `tot` ili
/// `sjej` (§5.4), vyvedjennoj iz `analyze_form`.
fn demonstrative(w: &str) -> bool {
    analyze_form(w, None)
        .iter()
        .any(|m| m.pos == Pos::Pronoun && matches!(m.lemma.as_str(), "tot" | "sjej" | "t" | "sj"))
}

// An open vocabulary licenses e.g. a hypothetical neuter nominative `domogo`.
// Prefer the documented lexemes over invented homographs, never one case
// over another within a lexeme.
/// Vozvraszczajet `true` dlja rozborogo s izvjestnym suszczestvitjeljnym.
///
/// Otkrytyj slovarj dopuskajet vymyszljenny omografy, na primjer srjednij rod
/// `domogo` v imjenitjeljnom padjezzi. Potomu kod stavit izvjestnyje ljeksjemy
/// pjerjed vymyszljennymi omografami. On nikogda nje stavit odinogo padjezzogo
/// pjerjed drugim v odinoj ljeksjemi.
///
/// Spisok: `dom`, `drug`, `kniga`, `zzena`, `stol`, `okno`, `polje`, `konj`,
/// `gorod`, `brat`, `czelovjek`, `ivan`, `syn`, `zjemlja`, `noczj'`, `sad`,
/// `ljes`, `voda`, `slovo`.
fn known_noun(m: &MorphAnalysis) -> bool {
    m.pos == Pos::Noun
        && matches!(
            m.lemma.to_ascii_lowercase().as_str(),
            "dom"
                | "drug"
                | "kniga"
                | "zzena"
                | "stol"
                | "okno"
                | "polje"
                | "konj"
                | "gorod"
                | "brat"
                | "czelovjek"
                | "ivan"
                | "syn"
                | "zjemlja"
                | "noczj'"
                | "sad"
                | "ljes"
                | "voda"
                | "slovo"
        )
}
/// Vozvraszczajet `true` dlja rozborogo s izvjestnym prilagatjeljnym. Spisok
/// osnovov: `dobr`, `nov`, `star`, `krasn`, `velik`, `vjelik`, `mal`, `bjel`,
/// `czjern`.
fn known_adj(m: &MorphAnalysis) -> bool {
    m.pos == Pos::Adjective
        && matches!(
            m.lemma.as_str(),
            "dobr" | "nov" | "star" | "krasn" | "velik" | "vjelik" | "mal" | "bjel" | "czjern"
        )
}
/// Czi rozbor jest priczastije.
fn participle(m: &MorphAnalysis) -> bool {
    m.pos == Pos::Verb
        && matches!(
            m.form.as_str(),
            "present_active" | "past_active" | "present_passive" | "past_passive"
        )
}
/// Odino slovo prjedlozzenijego i kazzdyj jego vozmozznyj rozbor.
struct Word<'a> {
    /// Slovo malymi bukvami.
    text: &'a str,
    /// Rozbory formy. Jesli jest mjezzdu jimi izvjestnoje suszczestvitjeljnoje,
    /// ostavajut toljko takyje rozbory; inako to zze pravilo djejstvujet dlja
    /// izvjestnogo prilagatjeljnogo.
    forms: Vec<MorphAnalysis>,
}
impl<'a> Word<'a> {
    /// Rozbirajet slovo funkcijej [`analyze_form`] i ostavljajet izvjestnyje
    /// ljeksjemy, jesli oni jesut. Ot slova s czasticoj `-to` (`dom-to`, §9.4,
    /// §10.3) kod snaczala otdjeljajet `-to`.
    fn new(text: &'a str) -> Self {
        let base = text
            .strip_suffix("-to")
            .filter(|b| !b.is_empty())
            .unwrap_or(text);
        let mut forms = analyze_form(base, None);
        if forms.iter().any(known_noun) {
            forms.retain(known_noun)
        } else if forms.iter().any(known_adj) {
            forms.retain(known_adj)
        }
        // Zakrytoje mjestoimjenije jest pjerjed vymyszljennym glagolom: `vsjim`
        // jest `vsj`, a nje priczastije ot `vsjitj`.
        if forms.iter().any(|m| m.pos == Pos::Pronoun) {
            forms.retain(|m| !participle(m))
        }
        Self { text, forms }
    }
    /// Lico i czislo kazzdoj licznoj formy: svjazka, buduszczeje `budu`,
    /// nastojaszczeje vrjemja.
    fn finite(&self) -> impl Iterator<Item = (r::Person, r::Number)> + '_ {
        self.forms.iter().filter_map(|m| {
            if matches!(
                m.form.as_str(),
                "copula"
                    | "future"
                    | "present"
                    | "present_sti_d"
                    | "present_sti_t"
                    | "irregular_present"
            ) {
                Some((m.person?, m.number?))
            } else {
                None
            }
        })
    }
    /// Vozvraszczajet `true`, jesli slovo mogit oprjedjeljatj suszczestvitjeljnoje:
    /// czislitjeljnoje `dva` ili `oba`, ukazatjeljnoje ili pritjazzatjeljnoje
    /// mjestoimjenije, prilagatjeljnoje. Polnoje prilagatjeljnoje s njeizvjestnoj
    /// osnovoj kod uznajet po okonczaniju: `yj`, `ij`, `aja`, `oje`, `yje`, `uju`.
    fn modifier(&self) -> bool {
        dual(self.text)
            || demonstrative(self.text)
            || matches!(
                self.text,
                "moja" | "moj" | "moje" | "tvoja" | "tvoj" | "nasz" | "vasz"
            )
            || self.forms.iter().any(|m| {
                known_adj(m)
                    || (m.pos == Pos::Adjective
                        && m.form == "long"
                        && ["yj", "ij", "aja", "oje", "yje", "uju"]
                            .into_iter()
                            .any(|s| self.text.ends_with(s)))
                    || participle(m)
            })
    }
}

/// Mjesto po pjervoj udarnoj gruppi prjedlozzenijego; tam jest mjesto gruppy
/// klitikov (§10.1a).
///
/// Prjedlog ili `nje` v naczali nje jest obpora: kod jego propuskajet. Potom on
/// propuskajet kazzdyj oprjedjelitjelj pjerjed suszczestvitjeljnym. Tak obpora
/// mogit imjetj ljubuju dlinu: `Ta moja dobraja kniga mi sja nravit`.
///
/// `verbal` nazyvajet slova, ktoryje vyzyvajuszczij znajet jako glagoly: `bij`
/// i `pij` imjut okonczanije prilagatjeljnogo, no nje oprjedjeljajut nicz.
fn host(words: &[Word<'_>], verbal: &[usize]) -> usize {
    let mut i = usize::from(
        words
            .first()
            .is_some_and(|w| !governed_cases(w.text).is_empty() || w.text == "nje"),
    );
    while !verbal.contains(&i)
        && words.get(i).is_some_and(Word::modifier)
        && words.get(i + 1).is_some_and(|w| {
            rank(w.text).is_none() && (w.modifier() || w.forms.iter().any(|m| m.pos == Pos::Noun))
        })
    {
        i += 1;
    }
    (i + 1).min(words.len())
}

/// Stavit klitiki na vtoroje mjesto (§10.1a).
///
/// Porjadok slov jest svobodn dlja polnyh slovov. **Klitiki nje jesut
/// svobodny**: klitiki mjestoimjenijev (§5.1a), vozvratnoje `sja` i
/// voprositjeljnaja czastica `li` stojajut prjamo po pjervoj udarnoj gruppi
/// prjedlozzenijego. To jest zakon `Wackernagel`, unasljedovan iz
/// praindojevropjejska jazyka i sistjematiczesk v starocjerkovnoslavjanskom
/// jazyci.
///
/// ```text
/// Ivan mi ju dal.              Ivan gave it to me.
/// Vczera mi ju Ivan dal.       Yesterday Ivan gave it to me.
/// Dal li mi ju Ivan?           Did Ivan give it to me?
/// On sja myjet.                He washes himself.
/// ```
///
/// Gruppa imit tvjerdyj porjadok — **`li` · `by` · datjeljnyj · vinitjeljnyj ·
/// vozvratnyj** — i jest odina jedinica. Mjezzdu jeje klitikami niczto nje
/// mogit stojatj. Opora pjerjed jeju mogit imjetj ljubuju dlinu (`Ta moja
/// dobraja kniga mi sja nravit`).
///
/// Klitika nje mogit naczinatj prjedlozzenijego. Ona nje mogit imjetj
/// udarjenijego ili fokusogo. Ona nje mogit stojatj odina jako otvjet. Ona nje
/// mogit stojatj po prjedlozi. V kazzdom iz tjem sluczajem nado pisatj polnuju
/// formu (§5.1a).
///
/// > `Wackernagel, J., "Über ein Gesetz der indogermanischen Wortstellung",`
/// > `Indogermanische Forschungen 1, 1892.` `Radanović-Kocić, V., The Grammar of`
/// > `Serbo-Croatian Clitics, 1988`, dlja sovrjemjennogo slavjanskogo opisanijego.
/// > Po litjeraturi; nje izmjerjeno.
///
/// Vhod jest prjedlozzenije bjez gruppy klitikov i otdjeljnyj spisok klitikov.
/// Funkcija nahodit obporu (`host`), stavit klitiki v porjadok (`rank`) i
/// vstavljajet jih po obpori. Njevjerjenyj vhod sja nje tjerjajet: funkcija o jem
/// soobszczajet. Oszibka `host` znaczit, czto prjedlozzenije jest pusto ili
/// imit toljko prjedlog ili `nje`. Oszibka `clitic` znaczit njeizvjestnuju
/// klitiku; ona idjet v konjec gruppy.
pub fn place_clitics(clause_tokens: &[&str], clitics: &[&str]) -> CliticPlacement {
    place_clitics_in(clause_tokens, &[], clitics)
}

/// To zze, czto [`place_clitics`], kogda drjevo uzze znajet svoji glagoly: `verbal`
/// jest spisok jih mjest. `Pij sja mojemu bratu`, a nje `Pij mojemu sja bratu`.
pub fn place_clitics_in(
    clause_tokens: &[&str],
    verbal: &[usize],
    clitics: &[&str],
) -> CliticPlacement {
    let lower: Vec<_> = clause_tokens
        .iter()
        .map(|s| s.to_ascii_lowercase())
        .collect();
    let words: Vec<_> = lower.iter().map(|s| Word::new(s)).collect();
    let position = host(&words, verbal);
    let mut issues = vec![];
    if !clitics.is_empty()
        && words.first().is_none_or(|w| {
            words.len() == 1 && (!governed_cases(w.text).is_empty() || w.text == "nje")
        })
    {
        issues.push(issue(0, "host", "A clitic needs a stressed host"));
    }
    let mut cluster: Vec<String> = clitics.iter().map(|c| c.to_ascii_lowercase()).collect();
    cluster.sort_by_key(|c| rank(c).unwrap_or(u8::MAX));
    for (i, c) in cluster.iter().enumerate() {
        if rank(c).is_none() {
            issues.push(issue(position + i, "clitic", "Unknown clitic"));
        }
    }
    let mut tokens: Vec<String> = clause_tokens.iter().map(|s| s.to_string()).collect();
    tokens.splice(position..position, cluster.iter().cloned());
    CliticPlacement {
        tokens,
        position,
        cluster,
        issues,
    }
}

/// Provjerjajet, soglasujet li sja oprjedjelitjelj `w` s glavnym slovom `head`
/// (§10.2).
///
/// | Slovo | Soglasovanije s glavnym slovom |
/// |---|---|
/// | prilagatjeljnyje, priczastija, porjadkovyje czislitjeljnyje, `odin` | rod, czislo, padjezz **i oprjedjeljennostj** |
/// | glagol, nastojaszczeje i buduszczeje vrjemja | lico, czislo |
/// | glagol, proszedszeje vrjemja (`l`-priczastije) | rod, czislo |
/// | svjazka | lico, czislo |
///
/// Soglasovanije po oprjedjeljennosti jest czerta, jejezze russkij jazyk nje
/// imit. Oprjedjeljennaja imjennaja gruppa imit toljko polnyje formy
/// oprjedjelitjeljev: `ta dobraja kniga`, a nje `*ta dobra kniga`.
///
/// **Soglasovanije v dvojstvjennom czisli jest objazatjeljno.** Dva prjedmjeta
/// trjebujetje dvojstvjennyh oprjedjelitjeljev i dvojstvjennogo glagologo trjetogo
/// licogo (§7.4, §7.9): `ta dobraja knizi jestje` (`those two good books are`),
/// `dva Druga idjetje`. Formy na `-ta` (`jesta`, `idjeta`) jesut vtoroje lico
/// dvojstvjennogo czislogo (`va jesta`).
///
/// Ta funkcija provjerjajet pjervuju stroku tablicy; glagol i svjazku
/// provjerjajet `check_clause`. `long` vybirajet polnuju ili kratkuju formu
/// dlja cjeloj gruppy.
///
/// - `dva`, `oba`: glavnoje slovo jest v dvojstvjennom czisli. `dvu` i `obu`
///   stojajetje pri roditjeljnom i mjestnom padjezzi; `dvoma` i `oboma` pri
///   datjeljnom, tvoritjeljnom i otlozznom; `dva`, `dvje`, `oba`, `obje` pri
///   imjenitjeljnom, vinitjeljnom (takzze oduszevljennom po §3.1, §3.7) i
///   zvatjeljnom. `dvje` i `obje` stojajetje toljko pri zzenskom rodi.
/// - Ukazatjeljnoje mjestoimjenije: forma jest ravna `that` ili `this` iz
///   `ruthenian_core`, i gruppa jest polna. Ukazatjeljnoje mjestoimjenije
///   trjebujet polnyh prilagatjeljnyh.
/// - Pritjazzatjeljnyje `moj`, `moja`, `moje`, `tvoj`, `tvoja`, `nasz`, `vasz`:
///   kod jih nje provjerjajet i vsjegda vozvraszczajet `true`.
/// - Prilagatjeljnoje: padjezz, czislo, rod i oduszevljennostj jesut ravny.
///   Forma jest polnaja (takzze stjepjeni sravnjenijego) ili kratkaja, po
///   `long`.
fn agrees(w: &Word<'_>, head: &MorphAnalysis, long: bool) -> bool {
    let (Some(c), Some(n), Some(g)) = (head.case, head.number, head.gender) else {
        return false;
    };
    let a = head.animacy.unwrap_or(Animacy::Inanimate);
    if dual(w.text) {
        return n == Dual
            && match w.text {
                "dvu" | "obu" => matches!(c, Genitive | Locative),
                "dvoma" | "oboma" => matches!(c, Dative | Instrumental | Ablative),
                _ => {
                    matches!(c, Nominative | Accusative | Vocative)
                        && (g == Gender::Feminine) == matches!(w.text, "dvje" | "obje")
                }
            };
    }
    if demonstrative(w.text) {
        return long && (r::that(c, n, g, a) == w.text || r::this(c, n, g, a) == w.text);
    }
    if matches!(
        w.text,
        "moja" | "moj" | "moje" | "tvoja" | "tvoj" | "nasz" | "vasz"
    ) {
        return true;
    }
    w.forms.iter().any(|m| {
        m.case == Some(c)
            && m.number == Some(n)
            && m.gender == Some(g)
            && m.animacy.is_none_or(|v| v == a)
            && ((m.pos == Pos::Adjective
                && if long {
                    matches!(m.form.as_str(), "long" | "comparative" | "superlative")
                } else {
                    m.form == "short"
                })
                || (long && participle(m)))
    })
}

// Check only local complements. In particular an oblique numeral agrees
// with its head instead of imposing the direct-case counting rule (§6.1).
/// Provjerjajet blizznije dopolnjenija: otricanije (§9.5), mjestoimjenije po
/// prjedlozi (§5.1), czislitjeljnoje i suszczestvitjeljnoje (§6.1).
///
/// # Otricanije (§9.5)
///
/// `nje` jest prjamo pjerjed glagolom. **Otricanije trjebujet roditjeljnogo
/// padjezzogo** dlja prjamogo dopolnjenijego: `nje vidzzu domogo`
/// (`I do not see the house`). To jest roditjeljnyj padjezz otricanijego. Jego imit
/// starocjerkovnoslavjanskij jazyk, i poljskij jazyk jego trjebujet vsjegda. On
/// jest obszczeslavjanskij, a nje russkaja slozznostj.
///
/// Otricatjeljnyje mjestoimjenija trjebujut dvojnogo otricanijego (§5.6): `nikto
/// nje czitajet`.
///
/// Kod soobszczajet `negation`, jesli prjedlozzenije imit `nikto` ili `niczto`
/// i licznyj glagol, no nje imit `nje`. On takzze soobszczajet `negation`,
/// jesli po `nje` i licznom glagoli jest izvjestnoje suszczestvitjeljnoje, izze
/// imit rozbor v vinitjeljnom padjezzi i nje imit rozborogo v roditjeljnom.
/// Forma `knigu` jest takzze roditjeljnyj padjezz dvojstvjennogo czislogo. Bjez
/// znakogo pary kod takogo rozborogo nje prinimajet.
///
/// # Mjestoimjenije po prjedlozi (§5.1)
///
/// Po prjedlozi mjestoimjenije nje imit `n-`: `u jego`, a nje `*u njego`. Kod
/// soobszczajet `pronoun`.
///
/// # Czislitjeljnoje (§6.1)
///
/// `tri` i `czetyrje` trjebujetje imjenitjeljnogo padjezzogo mnozzestvjennogo
/// czislogo: `tri domy`. `pjatj` i kazzdoje czislitjeljnoje po jem trjebujetje
/// roditjeljnogo padjezzogo mnozzestvjennogo czislogo: `pjatj domov`. Kod
/// provjerjajet to toljko pri czislitjeljnom v imjenitjeljnom padjezzi i pri
/// izvjestnom suszczestvitjeljnom. V kosvjennom padjezzi sja czislitjeljnoje
/// prosto soglasujet s glavnym slovom; pravilo sczetogo tam nje djejstvujet.
/// Slovo `dva` provjerjajet `check_clause`.
fn check_complements(
    words: &[Word<'_>],
    base: usize,
    issues: &mut Vec<SyntaxIssue>,
    mut fix: Option<&mut FixPass<'_>>,
) {
    let negated = words.iter().any(|w| w.text == "nje");
    for (i, w) in words.iter().enumerate() {
        if !negated
            && w.forms
                .iter()
                .any(|m| matches!(m.form.as_str(), "who" | "what") && m.lemma.starts_with("ni"))
            && words.iter().any(|v| v.finite().next().is_some())
        {
            issues.push(issue(
                base + i,
                "negation",
                "Negative pronouns require nje before the verb",
            ));
        }
        let Some(head) = words.get(i + 1) else {
            continue;
        };
        if !governed_cases(w.text).is_empty()
            && head.text.strip_prefix('n').is_some_and(|plain| {
                plain.starts_with('j')
                    && analyze_form(plain, None)
                        .iter()
                        .any(|m| m.form == "personal" && m.person == Some(Third))
            })
        {
            issues.push(issue(
                base + i + 1,
                "pronoun",
                "Remove post-prepositional n-",
            ));
        }
        if !head.forms.iter().any(known_noun) {
            continue;
        }
        if let Some(value) = w
            .forms
            .iter()
            .filter(|m| m.form == "cardinal" && m.case == Some(Nominative))
            .find_map(|m| m.value)
            .filter(|&n| n >= 3)
        {
            let case = if value <= 4 { Nominative } else { Genitive };
            if !head
                .forms
                .iter()
                .any(|m| m.number == Some(Plural) && m.case == Some(case))
            {
                issues.push(issue(
                    base + i + 1,
                    "numeral",
                    &format!("Expected {case:?} plural after {}", w.text),
                ));
                if let Some(pass) = fix.as_deref_mut() {
                    pass.nominal(i + 1, head, case, Some(Plural), "numeral");
                }
            }
        }
        if i > 0
            && words.get(i - 1).is_some_and(|p| p.text == "nje")
            && w.finite().next().is_some()
            && head.forms.iter().any(|m| m.case == Some(Accusative))
            // A bare singular accusative like knigu is also genitive
            // dual. Do not posit a pair without a dual cue.
            && !head.forms.iter().any(|m| m.case == Some(Genitive) && m.number != Some(Dual))
        {
            issues.push(issue(
                base + i + 1,
                "negation",
                "A negated verb takes a genitive object",
            ));
        }
    }
}

/// Provjerjajet odino prostoje prjedlozzenije. `base` jest nomjer jego pjervogo
/// slovogo v cjelom potoci.
///
/// - **Dopolnjenija.** Snaczala kod vyzyvajet `check_complements`.
/// - **Klitiki (§10.1a, §9.4).** Gruppa jest po pjervoj udarnoj gruppi (`host`),
///   nje v naczali i nje po prjedlozi (`position`). Klitiki stojajut rjadom
///   (`position`) i v porjadoci `li`, `by`, datjeljnyj, vinitjeljnyj, `sja`
///   (`order`). Polnoje mjestoimjenije mogit sovpadatj so slaboj formoj (§5.1a):
///   `vy`, `ju`, `jih`, `jim` v naczali ili po prjedlozi jesut polnyje formy.
///   Slovo `ni` v naczali, pjerjed prjedlogom, v pari `ni…ni` (§9.3) ili pri
///   otricaniji vnje mjesta klitikov jest czastica ili sojuz (§9.4). Vtoroje `li`
///   po inoj udarnoj gruppi jest para `li…li` (§9.4).
/// - **Glagol i podljezzaszczeje (§10.2).** Licznyj glagol sja soglasujet s
///   podljezzaszczim v lici i czisli (`verb`). Podljezzaszczeje jest pjervaja
///   imjennaja gruppa bjez prjedlogogo v imjenitjeljnom padjezzi: licznoje
///   mjestoimjenije ili izvjestnoje suszczestvitjeljnoje. Trjetoje lico
///   dvojstvjennogo czislogo jest `-jetje`/`-itje`/`jestje` (§7.4, §7.9).
/// - **Sravnjenije (§4.3).** Sravnitjeljnaja stjepjenj trjebujet otlozznogo
///   padjezzogo: `dobrjejszij brata`. Takoje prilagatjeljnoje nje jest
///   oprjedjelitjelj sljedujuszczogo slovogo.
/// - **Upravljenije (§9.2).** Po prjedlozi glavnoje slovo gruppy jest v odinom
///   iz padjezzom, jihzze trjebujet prjedlog (`government`). Prjedlog bjez
///   gruppy dajet `Missing prepositional object`.
/// - **Dvojstvjennoje czislo (§6.1).** `dva` i `oba` trjebujetje
///   dvojstvjennogo suszczestvitjeljnogo (`dual`).
/// - **Soglasovanije v gruppi (§10.2).** Kazzdyj oprjedjelitjelj sja soglasujet
///   s glavnym slovom (`agrees`). Oszibka jest `definiteness`, jesli gruppa
///   imit ukazatjeljnoje mjestoimjenije, inako `agreement`.
fn check_clause(
    words: &[Word<'_>],
    base: usize,
    issues: &mut Vec<SyntaxIssue>,
    mut fix: Option<&mut FixPass<'_>>,
) {
    let first_issue = issues.len();
    check_complements(words, base, issues, fix.as_deref_mut());
    let mut clitics = vec![];
    let mut subjects = Vec::new();
    let mut coord_count = 0usize;
    let mut coord_all_sg = true;
    let mut expect_conj = false;
    let mut saw_conj = false;
    // Po `ili`, `a`, `no` glagol sja soglasujet s blizzajszim podljezzaszczim.
    let mut nearest = false;
    let mut previous = None;
    let mut start = 0;
    let mut cases: &[Case] = &[];
    let mut mods = vec![];
    for (i, w) in words.iter().enumerate() {
        let index = base + i;
        let prep = governed_cases(w.text);
        if !prep.is_empty() {
            cases = prep;
            mods.clear();
            expect_conj = false;
            saw_conj = false;
            start = i + 1;
            continue;
        }
        if expect_conj
            && cases.is_empty()
            && mods.is_empty()
            && matches!(w.text, "i" | "ili" | "a" | "no")
        {
            nearest = w.text != "i";
            expect_conj = false;
            saw_conj = true;
            start = i + 1;
            continue;
        }
        // Full pronouns can coincide with weak ones (§5.1a); `ni` is also the
        // negative particle/conjunction (§9.3, §9.4); `sja` is also fem. nom. sg. of `sjej` (§5.4).
        let strong = (matches!(w.text, "vy" | "ju" | "jih" | "jim")
            && (i == 0 || !cases.is_empty()))
            || (w.text == "sja"
                && (i == 0 || i != host(words, &[]))
                && words.get(i + 1).is_some_and(|n| {
                    n.modifier()
                        || n.forms.iter().any(|m| {
                            m.pos == Pos::Noun
                                && m.case == Some(Case::Nominative)
                                && m.number == Some(Singular)
                                && m.gender == Some(Gender::Feminine)
                        })
                }))
            || (w.text == "ni"
                && (i == 0
                    || words.iter().filter(|x| x.text == "ni").count() >= 2
                    || words
                        .get(i + 1)
                        .is_some_and(|n| !governed_cases(n.text).is_empty())
                    || (words.iter().any(|x| x.text == "nje") && i != host(words, &[]))));
        if let Some(r) = rank(w.text).filter(|_| !strong) {
            // Alternative `li…li` (§9.4): a second `li` after a new stressed constituent.
            let alt_li =
                w.text == "li" && cases.is_empty() && matches!(previous, Some((j, 0)) if i > j + 1);
            match previous {
                None if i == 0 || i != host(words, &[]) || !cases.is_empty() => issues.push(issue(
                    index,
                    "position",
                    "Place the clitic cluster after the first stressed constituent",
                )),
                Some((j, _)) if i != j + 1 && !alt_li => {
                    issues.push(issue(index, "position", "Keep clitics together"))
                }
                Some((_, p)) if p > r && !alt_li => {
                    issues.push(issue(index, "order", "Use li, by, dative, accusative, sja"))
                }
                _ => {}
            }
            if fix.is_some() && !alt_li {
                clitics.push(i);
            }
            previous = Some((i, r));
            continue;
        }
        if !subjects.is_empty() && w.finite().next().is_some() {
            if !w.finite().any(|features| subjects.contains(&features)) {
                issues.push(issue(
                    index,
                    "verb",
                    "Agree with the subject in person and number",
                ));
                if let (Some(pass), Some(&(person, number))) =
                    (fix.as_deref_mut(), subjects.first())
                {
                    let form = ["copula", "future", "irregular_present", "present"]
                        .into_iter()
                        .find_map(|kind| {
                            w.forms.iter().filter(|m| m.form == kind).find_map(|m| {
                                MorphAnalysis {
                                    person: Some(person),
                                    number: Some(number),
                                    ..m.clone()
                                }
                                .inflect()
                            })
                        });
                    pass.inflected(i, form, "verb");
                }
            }
            subjects.clear();
            expect_conj = false;
            saw_conj = false;
        }
        let standard = w.forms.iter().any(|m| m.form == "comparative")
            && words.get(i + 1).is_some_and(|head| {
                head.forms
                    .iter()
                    .any(|m| m.pos == Pos::Noun && m.case == Some(Ablative))
            });
        if w.modifier() && !standard && words.get(i + 1).is_some() {
            mods.push((i, w));
            continue;
        }
        let compatible = |h: &MorphAnalysis| {
            [false, true]
                .into_iter()
                .any(|long| mods.iter().all(|(_, m)| agrees(m, h, long)))
        };
        let sub_offset = usize::from(words.first().is_some_and(|w| {
            matches!(
                w.text,
                "czto" | "cztoby" | "da" | "kogda" | "jesli" | "ibo" | "hotja" | "poka" | "jako"
            )
        }));
        if cases.is_empty() && (i == sub_offset + mods.len() || saw_conj) {
            let found: Vec<_> = w
                .forms
                .iter()
                .filter(|m| {
                    m.case == Some(Nominative)
                        && (m.form == "personal"
                            || m.form == "relative"
                            || known_noun(m)
                            || (saw_conj
                                && m.pos == Pos::Noun
                                && m.lemma.eq_ignore_ascii_case(w.text)))
                        && compatible(m)
                })
                .filter_map(|m| Some((m.person.unwrap_or(Third), m.number?)))
                .collect();
            if saw_conj {
                saw_conj = false;
                if !found.is_empty() && nearest {
                    coord_count = 1;
                    coord_all_sg = found.iter().all(|&(_, n)| n == Singular);
                    subjects = found;
                    expect_conj = true;
                } else if !found.is_empty() {
                    coord_count += 1;
                    let rhs_sg = found.iter().all(|&(_, n)| n == Singular);
                    coord_all_sg = coord_all_sg && rhs_sg;
                    let resolved_num = if coord_count == 2 && coord_all_sg {
                        Dual
                    } else {
                        Plural
                    };
                    let mut combined = Vec::new();
                    for &(p1, _) in &subjects {
                        for &(p2, _) in &found {
                            let p = if p1 == r::Person::First || p2 == r::Person::First {
                                r::Person::First
                            } else if p1 == r::Person::Second || p2 == r::Person::Second {
                                r::Person::Second
                            } else {
                                Third
                            };
                            if !combined.contains(&(p, resolved_num)) {
                                combined.push((p, resolved_num));
                            }
                        }
                    }
                    subjects = combined;
                    expect_conj = true;
                }
            } else if !found.is_empty() {
                coord_count = 1;
                coord_all_sg = found.iter().all(|&(_, n)| n == Singular);
                subjects.extend(found);
                expect_conj = true;
            }
        } else {
            expect_conj = false;
        }
        if !cases.is_empty() || !mods.is_empty() {
            let heads: Vec<_> = w
                .forms
                .iter()
                .filter(|m| matches!(m.pos, Pos::Noun | Pos::Pronoun))
                .filter(|m| cases.is_empty() || m.case.is_some_and(|c| cases.contains(&c)))
                .collect();
            let two = mods.iter().find(|(_, m)| dual(m.text));
            if heads.is_empty() && !cases.is_empty() {
                issues.push(issue(
                    index,
                    "government",
                    &format!("Expected {cases:?} after the preposition"),
                ));
                if let (Some(pass), Some(&case)) = (fix.as_deref_mut(), cases.first()) {
                    pass.nominal(i, w, case, None, "government");
                }
            } else if let Some((_, numeral)) =
                two.filter(|_| !heads.iter().any(|h| h.number == Some(Dual)))
            {
                issues.push(issue(
                    index,
                    "dual",
                    "Two requires a dual noun and modifiers",
                ));
                if let Some(pass) = fix.as_deref_mut() {
                    let case = cases.first().copied().unwrap_or(match numeral.text {
                        "dvu" | "obu" => Genitive,
                        "dvoma" | "oboma" => Dative,
                        _ => Nominative,
                    });
                    pass.nominal(i, w, case, Some(Dual), "dual");
                }
            } else if !heads.iter().any(|h| compatible(h)) {
                let definite = mods.iter().any(|(_, m)| demonstrative(m.text));
                let code = if definite {
                    "definiteness"
                } else {
                    "agreement"
                };
                issues.push(issue(index, code,"Agree in gender, number, case and definiteness; demonstratives require long adjectives"));
                if let Some(pass) = fix.as_deref_mut() {
                    pass.adjectives(&mods, &heads, definite, code);
                }
            }
        }
        cases = &[];
        mods.clear();
        start = i + 1;
    }
    if !cases.is_empty() {
        issues.push(issue(
            base + start.saturating_sub(1),
            "government",
            "Missing prepositional object",
        ));
    }
    if let Some(pass) = fix.filter(|_| !clitics.is_empty()) {
        if let Some(problem) = issues
            .iter()
            .skip(first_issue)
            .find(|issue| matches!(issue.code.as_str(), "order" | "position"))
        {
            pass.reorder(&clitics, &problem.code);
        }
    }
}

/// Provjerjajet tjekst i vozvraszczajet [`SyntaxReport`]. Znaki `.`, `,`, `!`,
/// `?`, `:`, `;` rozdjeljajut tjekst na prostyje prjedlozzenija; kazzdoje
/// provjerjajet `check_clause` otdjeljno. Kod nje rozliczajet vjelikih i malyh
/// bukvov.
pub fn check_sentence(sentence: &str) -> SyntaxReport {
    inspect(sentence, None)
}

/// Znaki granicy prostogo prjedlozzenijego.
const BOUNDARIES: [char; 6] = ['.', ',', '!', '?', ':', ';'];

/// Odina provjerka; pri `edits` kod mjenjajet slova, no rozbirajet ishodnyj tjekst.
fn inspect(sentence: &str, mut edits: Option<&mut Vec<SyntaxEdit>>) -> SyntaxReport {
    let mut report = SyntaxReport {
        tokens: vec![],
        issues: vec![],
    };
    for clause in sentence.split(BOUNDARIES) {
        let lower = clause.to_ascii_lowercase();
        let words: Vec<_> = lower.split_whitespace().map(Word::new).collect();
        let base = report.tokens.len();
        report
            .tokens
            .extend(clause.split_whitespace().map(String::from));
        let mut pass = edits.as_deref_mut().map(|edits| FixPass {
            base,
            tokens: report.tokens.split_at_mut(base).1,
            edits,
        });
        check_clause(&words, base, &mut report.issues, pass.as_mut());
    }
    report
}

/// Zamjeny v odinom prostom prjedlozzeniji.
struct FixPass<'a> {
    /// Nomjer pjervogo slovogo v cjelom tjeksti.
    base: usize,
    /// Slova v nynjesznjem porjadoci.
    tokens: &'a mut [String],
    /// Spisok vsjeh zamjen v tjeksti.
    edits: &'a mut Vec<SyntaxEdit>,
}

impl FixPass<'_> {
    /// Zamjenjajet slovo i zapisivajet toljko djejstvitjeljnuju izmjenu.
    fn replace(&mut self, i: usize, after: String, code: &str) {
        if let Some(token) = self.tokens.get_mut(i).filter(|token| **token != after) {
            self.edits.push(SyntaxEdit {
                index: self.base + i,
                before: std::mem::replace(token, after.clone()),
                after,
                code: code.into(),
            });
        }
    }

    /// Sohranjajet pjervuju vjelikuju bukvu i czasticu `-to`.
    fn inflected(&mut self, i: usize, form: Option<String>, code: &str) {
        if let (Some(token), Some(mut after)) = (self.tokens.get(i), form) {
            if let Some(first) = after
                .get_mut(..1)
                .filter(|_| token.starts_with(char::is_uppercase))
            {
                first.make_ascii_uppercase();
            }
            if token.to_ascii_lowercase().ends_with("-to") {
                after.push_str("-to");
            }
            self.replace(i, after, code);
        }
    }

    /// Mjenjajet padjezz i, pri czislitjeljnom, czislo. Polnoje mjestoimjenije
    /// imit pjerjednesjenije pjerjed vymyszljennym suszczestvitjeljnym.
    fn nominal(
        &mut self,
        i: usize,
        head: &Word<'_>,
        case: Case,
        number: Option<r::Number>,
        code: &str,
    ) {
        let form = [Pos::Pronoun, Pos::Noun].into_iter().find_map(|pos| {
            head.forms
                .iter()
                .filter(|m| m.pos == pos && !m.form.starts_with("clitic"))
                .find_map(|m| {
                    MorphAnalysis {
                        case: Some(case),
                        number: number.or(m.number),
                        ..m.clone()
                    }
                    .inflect()
                })
        });
        self.inflected(i, form, code);
    }

    /// Vybirajet rozbor glavnoj formy po ukazatjeljnom mjestoimjeniji i
    /// czislitjeljnom; s nim soglasujet vsje prilagatjeljnyje gruppy.
    fn adjectives(
        &mut self,
        mods: &[(usize, &Word<'_>)],
        heads: &[&MorphAnalysis],
        definite: bool,
        code: &str,
    ) {
        let Some(head) = heads.iter().find(|h| {
            mods.iter()
                .all(|(_, m)| !(dual(m.text) || demonstrative(m.text)) || agrees(m, h, true))
        }) else {
            return;
        };
        for &(i, word) in mods {
            if dual(word.text) || demonstrative(word.text) {
                continue;
            }
            if let Some(adj) = word
                .forms
                .iter()
                .find(|m| m.pos == Pos::Adjective && matches!(m.form.as_str(), "short" | "long"))
            {
                let mut form = adj.clone();
                if definite {
                    form.form = "long".into();
                }
                form.case = head.case;
                form.number = head.number;
                form.gender = head.gender;
                form.animacy = Some(head.animacy.unwrap_or(Animacy::Inanimate));
                self.inflected(i, form.inflect(), code);
            }
        }
    }

    /// Stavit toljko slabyje formy po obpori; polnyje ostavajut na mjesti.
    fn reorder(&mut self, indices: &[usize], code: &str) {
        let mut clause = vec![];
        let mut cluster = vec![];
        let mut positions = indices.iter().copied().peekable();
        for (i, token) in self.tokens.iter().enumerate() {
            if positions.next_if_eq(&i).is_some() {
                cluster.push(token.as_str());
            } else {
                clause.push(token.as_str());
            }
        }
        let placed = place_clitics(&clause, &cluster);
        if placed.issues.is_empty() {
            let capital = self
                .tokens
                .first()
                .is_some_and(|s| s.starts_with(char::is_uppercase));
            for (i, mut token) in placed.tokens.into_iter().enumerate() {
                if let Some(first) = token.get_mut(..1).filter(|_| i == 0 && capital) {
                    first.make_ascii_uppercase();
                }
                self.replace(i, token, code);
            }
        }
    }
}

/// Ispravljajet upravljenije, soglasovanije i porjadok klitikov. Tri provjerki
/// dopuskajut izmjenu suszczestvitjeljnogo, potom prilagatjeljnogo i glagologo.
/// Prjobily i znaki prjepinanijego ostavajut bjez izmjeny.
pub fn fix_sentence(sentence: &str) -> SyntaxFixReport {
    let mut fixed = sentence.to_owned();
    let mut edits = vec![];
    let mut remaining_issues = check_sentence(sentence).issues;
    for _ in 0..3 {
        if remaining_issues.is_empty() {
            break;
        }
        let count = edits.len();
        let pass = inspect(&fixed, Some(&mut edits));
        if edits.len() == count {
            break;
        }
        let mut tokens = pass.tokens.iter();
        let mut next = String::with_capacity(fixed.len());
        let mut in_word = false;
        for c in fixed.chars() {
            if c.is_whitespace() || BOUNDARIES.contains(&c) {
                next.push(c);
                in_word = false;
            } else if !in_word {
                if let Some(token) = tokens.next() {
                    next.push_str(token);
                }
                in_word = true;
            }
        }
        fixed = next;
        remaining_issues = check_sentence(&fixed).issues;
    }
    SyntaxFixReport {
        original: sentence.into(),
        changed: fixed != sentence,
        fixed,
        edits,
        remaining_issues,
    }
}

/// Vybor imjennoj gruppy v fokusi i skazujemogo. Kazzdoje polje bjez
/// znaczenijego sja mjenjajet njezavisimo po `seed`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct SentenceSpec {
    /// Padjezz gruppy v fokusi: polnoje anglijskoje nazvanije ili `nom`, `voc`,
    /// `acc`, `gen`, `abl`, `dat`, `ins`, `loc`.
    pub case: Option<String>,
    /// Czislo gruppy v fokusi: polnoje anglijskoje nazvanije ili `sg`, `du`, `pl`.
    pub number: Option<String>,
    /// Vrjemja ili naklonjenije: `present`, `past` (pjerfjekt; takzze `perfect`),
    /// `pluperfect`, `future`, `conditional`.
    pub tense: Option<String>,
    /// Oprjedjeljennostj bjez artikljego (§10.3). Polnaja ili kratkaja forma
    /// prilagatjeljnogo (§4) jest jedinstvjennyj znak oprjedjeljennosti:
    ///
    /// ```text
    /// dobr czelovjek jest zdjesj.     A good man is here.
    /// dobryj czelovjek jest zdjesj.   The good man is here.
    /// ```
    ///
    /// Jesli imjennaja gruppa nje imit prilagatjeljnogo, oprjedjeljennostj nje jest
    /// vyrazzena, jako v kazzdom slavjanskom jazyci kromje bolgarskogo i
    /// makjedonskogo. Czastica `-to` mogit djelatj goloje suszczestvitjeljnoje
    /// oprjedjeljennym (`dom-to`); to jest rozgovornaja rjeczj, a nje grammatika.
    ///
    /// `true` dajet polnuju formu, `false` kratkuju.
    pub definite: Option<bool>,
    /// Vopros (§10.4). Jazyk imit tri sposoby; kazzdyj sljedujuszczij jest boljeje
    /// knizzn:
    ///
    /// 1. **Toljko intonacija** — `ty czitajesz?`
    /// 2. **Klitika `li`** na vtorom mjesti — `czitajesz li ty?` To jest
    ///    njejtraljnyj pisjmjennyj vopros. `li` jest klitika. Ona jest v odinoj
    ///    gruppi s klitikami mjestoimjenijev i stojajet v jej pjervaja (§10.1a).
    /// 3. **Voprositjeljnoje slovo** v naczali — `czto ty czitajesz?`
    ///
    /// `true` dobavljajet `li` v gruppu klitikov. Ostaljnyh sposobov
    /// [`generate_sentence`] nje strojit.
    pub question: Option<bool>,
}

/// Prjedlozzenije s pomorfjemnym pojasnjenijem.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GlossedSentence {
    /// Slova prjedlozzenijego.
    pub tokens: Vec<String>,
    /// Tje zze slova; divis rozdjeljajet osnovu i okonczanije.
    pub morphemes: Vec<String>,
    /// Pojasnjenija v tom zze porjadoci i s tjem zze czislom divisov.
    pub glosses: Vec<String>,
    /// Anglijskij pjerjevod.
    pub english: String,
    /// Djerjevo sostavljajuszczih v skobkah: `(S (NP-SBJ …) (CL …) (VP …) …)`.
    pub syntax_tree: String,
}

/// Stroka pojasnjenijego. Kazzdaja para jest morfjemnaja zapisj slovogo i jego
/// pojasnjenije.
#[derive(Default)]
struct Line(Vec<(String, String)>);
impl Line {
    /// Dobavljajet slovo. Jesli sja forma naczinajet osnovoj `stem`, kod
    /// otdjeljajet okonczanije divisom i stavit priznaki po divisi. Inako
    /// priznaki stojajut po toczci, jako v suppljetivnoj formi.
    fn add(&mut self, form: &str, stem: &str, meaning: &str, features: &str) {
        let suffix = form.strip_prefix(stem).filter(|s| !s.is_empty());
        self.0.push(match suffix {
            Some(end) => (format!("{stem}-{end}"), format!("{meaning}-{features}")),
            None if features.is_empty() => (form.into(), meaning.into()),
            None => (form.into(), format!("{meaning}.{features}")),
        });
    }
    /// Dobavljajet njeizmjenjajemoje slovo bjez priznakov.
    fn word(&mut self, form: &str, meaning: &str) {
        self.add(form, form, meaning, "");
    }
    /// Uzl djerjevogo: mjetka i slova bjez divisov.
    fn tree(&self, label: &str) -> String {
        let words = self
            .0
            .iter()
            .map(|(m, _)| m.replace('-', ""))
            .collect::<Vec<_>>()
            .join(" ");
        format!("({label} {words})")
    }
}

/// Strojit prjedlozzenije s pojasnjenijem po `seed` i `spec`.
///
/// Iz `seed` kod poluczajet pjatj njezavisimyh vyborov: padjezz (`seed % 8`),
/// czislo (`seed / 8 % 3`), vrjemja (`seed / 24 % 5`), oprjedjeljennostj
/// (`seed / 120 % 2`), vopros (`seed / 240 % 2`). Potomu `0..480` dajet kazzdoje
/// soczetanije. Polje v `spec` zamjenjajet vybor iz `seed`.
///
/// # Porjadok slov (§10.1)
///
/// Prjedlozzenije imit njejtraljnyj porjadok: podljezzaszczeje, gruppa klitikov,
/// glagol, potom imjennaja gruppa v fokusi. Gruppa klitikov jest po
/// podljezzaszczom, to jest na vtorom mjesti (§10.1a): `li` pri voprosi, `by`
/// pri uslovnom naklonjeniji, potom `mi` (ili `go`, jesli fokus jest v
/// datjeljnom padjezzi).
///
/// # Padjezzi v upotrjebljeniji (§10.6)
///
/// | Padjezz | Bjez prjedlogogo | S prjedlogom |
/// |---|---|---|
/// | imjenitjeljnyj | podljezzaszczeje; imjennoje skazujemoje pri svjazci | — |
/// | zvatjeljnyj | obraszczenije | — |
/// | vinitjeljnyj | prjamoje dopolnjenije; dlitjeljnostj | dvizzenije vnutrj (§9.2) |
/// | roditjeljnyj | prinadljezznostj; dopolnjenije pri otricaniji; po `pjatj` i dalje | otsutstvije, otnoszenije |
/// | **otlozznyj** | mjera sravnjenijego; priczina | **istocznik, dvizzenije proczj** |
/// | datjeljnyj | kosvjennoje dopolnjenije; logiczeskoje podljezzaszczeje bjezlicznogo glagologo | cjelj |
/// | tvoritjeljnyj | sjerjedstvo; skazujemoje pri `bytj` v proszedszom | soprovozzdjenije |
/// | mjestnyj | — (nikogda bjez prjedlogogo) | mjesto, tjema |
///
/// Mjestnyj padjezz jest jedinstvjennyj, izze **nje mogit** stojatj bjez
/// prjedlogogo. To jest unasljedovano i vjerjeno dlja kazzdogo slavjanskogo
/// jazykogo.
///
/// O tvoritjeljnom padjezzi v skazujemom: `on jest vracz` (imjenitjeljnyj,
/// postojanno) protiv `on byl vraczom` (tvoritjeljnyj, vrjemjenno ili v
/// proszedszom).
///
/// Kod vybirajet tak. Imjenitjeljnyj padjezz jest podljezzaszczeje.
/// Vinitjeljnyj jest prjamoje dopolnjenije. Datjeljnyj i zvatjeljnyj
/// stojajetje bjez prjedlogogo. Roditjeljnyj imit prjedlog `bjez`, otlozznyj
/// `iz`, tvoritjeljnyj `s`, mjestnyj `o`. Jesli fokus nje jest v imjenitjeljnom
/// padjezzi, podljezzaszczeje jest `on`.
///
/// Slova: `dom` dlja otlozznogo padjezzogo, `kniga` dlja vinitjeljnogo i
/// roditjeljnogo, `Drug` (oduszevljenno) dlja ostaljnyh padjezzov.
/// Prilagatjeljnoje jest `dobr`, glagol jest `czitatj`. Pri dvojstvjennom
/// czisli gruppa poluczajet `dva`.
///
/// # Vrjemja (§7.7, §7.8, §7.10)
///
/// Pjerfjekt jest svjazka i `l`-priczastije. Pljuskvampjerfjekt dobavljajet
/// `byl`. Buduszczeje vrjemja jest `budu` i infinitiv. Uslovnoje naklonjenije
/// jest `l`-priczastije i `by` bjez svjazki.
///
/// # Osnovy v pojasnjeniji
///
/// Palatalizacija mjenjajet osnovu (§2.4), potomu pojasnjenije imit `druzz-` v
/// zvatjeljnom padjezzi, `druz-` v mjestnom i `kniz-` v dvojstvjennom czisli.
pub fn generate_sentence(seed: u64, spec: SentenceSpec) -> GlossedSentence {
    let cases = [
        ("nom", "nominative", Nominative),
        ("voc", "vocative", Vocative),
        ("acc", "accusative", Accusative),
        ("gen", "genitive", Genitive),
        ("abl", "ablative", Ablative),
        ("dat", "dative", Dative),
        ("ins", "instrumental", Instrumental),
        ("loc", "locative", Locative),
    ];
    let numbers = [
        ("sg", "singular", Singular),
        ("du", "dual", Dual),
        ("pl", "plural", Plural),
    ];
    let tenses = ["present", "past", "pluperfect", "future", "conditional"];
    let (case, _, c) = cases
        .into_iter()
        .find(|(short, full, _)| {
            spec.case
                .as_deref()
                .is_some_and(|s| s == *short || s == *full)
        })
        .or_else(|| cases.get((seed % 8) as usize).copied())
        .unwrap_or(("nom", "nominative", Nominative));
    let (num, _, n) = numbers
        .into_iter()
        .find(|(short, full, _)| {
            spec.number
                .as_deref()
                .is_some_and(|s| s == *short || s == *full)
        })
        .or_else(|| numbers.get(((seed / 8) % 3) as usize).copied())
        .unwrap_or(("sg", "singular", Singular));
    let tense = spec.tense.as_deref().unwrap_or_else(|| {
        tenses
            .get(((seed / 24) % 5) as usize)
            .copied()
            .unwrap_or("present")
    });
    let definite = spec.definite.unwrap_or((seed / 120) % 2 == 1);
    let question = spec.question.unwrap_or((seed / 240) % 2 == 1);
    let (lemma, stem, en, g, a) = match c {
        Ablative => ("dom", "dom", "house", Gender::Masculine, Animacy::Inanimate),
        Accusative | Genitive => (
            "kniga",
            "knig",
            "book",
            Gender::Feminine,
            Animacy::Inanimate,
        ),
        _ => (
            "Drug",
            "drug",
            "friend",
            Gender::Masculine,
            Animacy::Animate,
        ),
    };
    let mut np = Line::default();
    let features = format!(
        "{}.{}.{}",
        if g == Gender::Masculine { "M" } else { "F" },
        num.to_ascii_uppercase(),
        case.to_ascii_uppercase()
    );
    if n == Dual {
        np.add(&r::numeral(2, c, g, a), "dv", "two", &features);
    }
    let adj = if definite {
        r::adjective
    } else {
        r::short_adjective
    };
    np.add(
        &adj("dobr", c, n, g, a),
        "dobr",
        "good",
        &format!("{}.{features}", if definite { "DEF" } else { "INDF" }),
    );
    np.add(
        &r::noun(lemma, c, n),
        if c == Vocative && n == Singular {
            "druzz"
        } else if c == Locative && n == Singular {
            "druz"
        } else if c == Accusative && n == Dual {
            "kniz"
        } else {
            stem
        },
        en,
        &features,
    );
    let article = if c == Vocative {
        ""
    } else if definite {
        "the "
    } else if n == Singular {
        "a "
    } else {
        ""
    };
    let phrase = format!(
        "{article}{}good {en}{}",
        if n == Dual { "two " } else { "" },
        if n == Singular { "" } else { "s" }
    );
    let mut subject = Line::default();
    let (subject_en, sn) = if c == Nominative {
        std::mem::swap(&mut subject, &mut np);
        (phrase.as_str(), n)
    } else {
        subject.word("on", "3SG.M.NOM");
        ("he", Singular)
    };
    let mut cluster = Line::default();
    if question {
        cluster.word("li", "Q");
    }
    if tense == "conditional" {
        cluster.word("by", "COND");
    }
    if c != Dative {
        cluster.word("mi", "1SG.DAT");
    } else {
        cluster.word("go", "3SG.M.ACC");
    }
    let mut vp = Line::default();
    let agr = match sn {
        Singular => "3SG",
        Dual => "3DU",
        Plural => "3PL",
    };
    let sg = sn == Singular;
    let mut aux = "";
    let mut main = "read";
    match tense {
        "past" | "perfect" | "pluperfect" | "conditional" => {
            aux = if tense == "conditional" {
                "would"
            } else if tense == "pluperfect" {
                "had"
            } else if sg {
                "has"
            } else {
                "have"
            };
            if tense != "conditional" {
                vp.add(&r::bytj(Third, sn), "jes", "be", &format!("PRS.{agr}"));
            }
            let ptcp = match sn {
                Singular => "LPTCP.M.SG",
                Dual => "LPTCP.DU",
                Plural => "LPTCP.PL",
            };
            if tense == "pluperfect" {
                vp.add(
                    &r::l_participle("bytj", Gender::Masculine, sn),
                    "by",
                    "be",
                    ptcp,
                );
            }
            vp.add(
                &r::l_participle("czitatj", Gender::Masculine, sn),
                "czita",
                "read",
                ptcp,
            );
        }
        "future" => {
            aux = "will";
            vp.add(
                &r::future_auxiliary(Third, sn),
                "bud",
                "be",
                &format!("FUT.{agr}"),
            );
            vp.add("czitatj", "czita", "read", "INF");
        }
        _ => {
            if question {
                aux = if sg { "does" } else { "do" };
            } else if sg {
                main = "reads";
            }
            vp.add(
                &r::verb("czitatj", Third, sn),
                "czita",
                "read",
                &format!("PRS.{agr}"),
            );
        }
    }
    let mut english = if question {
        format!("{aux} {subject_en} {main}")
    } else if aux.is_empty() {
        format!("{subject_en} {main}")
    } else {
        format!("{subject_en} {aux} {main}")
    };
    if c == Accusative {
        english.push_str(&format!(" {phrase}"));
    }
    english.push_str(if c == Dative { " it" } else { " to me" });
    let mut tree = format!(
        "(S {} {} {}",
        subject.tree("NP-SBJ"),
        cluster.tree("CL"),
        vp.tree("VP")
    );
    let mut line = subject;
    line.0.extend(cluster.0);
    line.0.extend(vp.0);
    let prep = match c {
        Genitive => Some(("bjez", "without")),
        Ablative => Some(("iz", "from")),
        Instrumental => Some(("s", "with")),
        Locative => Some(("o", "about")),
        _ => None,
    };
    if let Some((p, sense)) = prep {
        line.word(p, sense);
        tree.push_str(&format!(" (PP (P {p}) {})", np.tree("NP")));
        english.push_str(&format!(" {sense} {phrase}"));
    } else if c != Nominative {
        tree.push_str(&format!(" {}", np.tree(&format!("NP-{case}"))));
        if c == Vocative {
            english.push_str(&format!(", {phrase}"));
        } else if c == Dative {
            english.push_str(&format!(" to {phrase}"));
        }
    }
    line.0.extend(np.0);
    tree.push(')');
    english.push(if question { '?' } else { '.' });
    if let Some(first) = english.get_mut(..1) {
        first.make_ascii_uppercase();
    }
    let (morphemes, glosses): (Vec<_>, Vec<_>) = line.0.into_iter().unzip();
    let tokens = morphemes.iter().map(|m| m.replace('-', "")).collect();
    GlossedSentence {
        tokens,
        morphemes,
        glosses,
        english,
        syntax_tree: tree,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fixes_inflection_and_clitic_placement() {
        for (before, after, index, code) in [
            ("iz domogo", "iz doma", 1, "government"),
            ("ta dobra kniga", "ta dobraja kniga", 1, "definiteness"),
            ("dobryj kniga", "dobraja kniga", 0, "agreement"),
            ("dva doma jesut", "dva doma jestje", 2, "verb"),
            ("dva domy jesut", "dva doma jestje", 1, "dual"),
            ("tri doma", "tri domy", 1, "numeral"),
            ("pjatj domy", "pjatj domov", 1, "numeral"),
            ("ja czitajet", "ja czitaju", 1, "verb"),
            ("Ivan ju mi dal", "Ivan mi ju dal", 1, "order"),
            ("mi Ivan dal", "Ivan mi dal", 0, "position"),
            (
                "Ta dobraja kniga, iz\tDomogo!",
                "Ta dobraja kniga, iz\tDoma!",
                4,
                "government",
            ),
        ] {
            let report = fix_sentence(before);
            assert_eq!(report.original, before);
            assert_eq!(report.fixed, after, "{report:?}");
            assert!(report.changed);
            assert_eq!(report.edits[0].index, index);
            assert_eq!(report.edits[0].code, code);
            assert!(report.remaining_issues.is_empty(), "{report:?}");
            assert_eq!(report, fix_sentence(before));
        }
    }

    #[test]
    fn leaves_valid_and_unrepairable_text_intact() {
        for text in ["ta dobraja kniga", "", "iz!", "nikto czitajet"] {
            let report = fix_sentence(text);
            assert!(!report.changed);
            assert_eq!(report.fixed, text);
            assert!(report.edits.is_empty());
            assert_eq!(report.remaining_issues, check_sentence(text).issues);
        }
        let partial = fix_sentence("iz domogo; iz!");
        assert_eq!(partial.fixed, "iz doma; iz!");
        assert!(!partial.remaining_issues.is_empty());
        assert_eq!(
            partial.remaining_issues,
            check_sentence(&partial.fixed).issues
        );
    }

    #[test]
    fn constraints() {
        for s in [
            "iz doma",
            "v domi",
            "s domom",
            "u domogo",
            "dva doma",
            "ta dobraja kniga",
            "Ivan mi ju dal",
        ] {
            assert!(check_sentence(s).issues.is_empty(), "{s}");
        }
        for s in [
            "iz domogo",
            "ot domogo",
            "dva domy",
            "oba dom",
            "ta dobra kniga",
            "Ivan ju mi dal",
            "mi Ivan dal",
        ] {
            assert!(!check_sentence(s).issues.is_empty(), "{s}");
        }
    }
    #[test]
    fn cluster() {
        let p = place_clitics(
            &["Ta", "moja", "dobraja", "kniga", "jest"],
            &["sja", "ju", "by", "mi", "li"],
        );
        assert_eq!(p.position, 4);
        assert_eq!(p.cluster, ["li", "by", "mi", "ju", "sja"]);
    }
    #[test]
    fn generated_agreement() {
        for seed in 0..480 {
            let s = generate_sentence(seed, SentenceSpec::default())
                .tokens
                .join(" ");
            let report = check_sentence(&s);
            assert!(report.issues.is_empty(), "{s} {:?}", report.issues);
        }
    }
    #[test]
    fn aligned() {
        for seed in 0..480 {
            let s = generate_sentence(seed, SentenceSpec::default());
            assert_eq!(s.tokens.len(), s.glosses.len());
            assert_eq!(s.tokens.len(), s.morphemes.len());
            for (m, g) in s.morphemes.iter().zip(s.glosses) {
                assert_eq!(m.split('-').count(), g.split('-').count());
            }
        }
    }

    #[test]
    fn constraints_distinguish_minimal_pairs() {
        for (good, bad) in [
            ("dva doma jestje", "dva doma jesut"),
            ("dva doma jestje", "dva doma jesta"),
            ("dva Druga idjetje", "dva Druga idjeta"),
            ("va jesta", "va jestje"),
            ("ta dobraja knizi jestje", "ta dobraja knizi jesta"),
            ("ta dobraja knizi jestje", "ta dobraja knizi jest"),
            ("ja czitaju", "ja czitajet"),
            ("oni czitajut", "oni czitajet"),
            ("vje jesvje", "vje jesmy"),
            ("tri domy", "tri doma"),
            ("pjatj domov", "pjatj domy"),
            ("pjatj domov", "pjatj doma"),
            ("nikto nje czitajet", "nikto czitajet"),
            ("nje vidzzu domogo", "nje vidzzu dom"),
            ("nje czitaju knigi", "nje czitaju knigu"),
            ("u jego", "u njego"),
            ("s jim", "s njim"),
            ("k jej", "k njej"),
            ("o jih", "o njih"),
            ("v jem", "v njem"),
        ] {
            let issues = check_sentence(good).issues;
            assert!(issues.is_empty(), "{good}: {issues:?}");
            assert!(!check_sentence(bad).issues.is_empty(), "{bad}");
        }
    }
    #[test]
    fn clitic_inventory_and_closed_particles() {
        for bad_clitic in ["im", "ih", "jej", "nam", "vam", "je", "zze", "vot"] {
            let p = place_clitics(&["Ivan", "dal"], &[bad_clitic]);
            assert!(
                p.issues.iter().any(|i| i.code == "clitic"),
                "expected unknown clitic for {bad_clitic}"
            );
        }
        for good_clitic in [
            "li", "by", "mi", "ti", "si", "mu", "ji", "ni", "vi", "jim", "mja", "tja", "go", "ju",
            "ny", "vy", "jih", "sja",
        ] {
            let p = place_clitics(&["Ivan", "dal"], &[good_clitic]);
            assert!(p.issues.is_empty(), "{good_clitic}: {:?}", p.issues);
        }
        for good in [
            "vot dom",
            "dom-to jest dobr",
            "v domi-to",
            "dom li sad li",
            "ni Ivan ni Pjetr nje czitajut",
            "ni u kogo",
            "s dvoma domoma",
            "v ljesi",
        ] {
            let issues = check_sentence(good).issues;
            assert!(issues.is_empty(), "{good}: {issues:?}");
        }
        assert!(!dual("dvuma"));
        assert!(dual("dvoma"));
        assert!(!demonstrative("sjeg"));
        assert!(demonstrative("sjej"));
        assert!(known_noun(&MorphAnalysis {
            lemma: "ljes".into(),
            pos: Pos::Noun,
            form: "noun".into(),
            case: Some(Nominative),
            number: Some(Singular),
            gender: Some(Gender::Masculine),
            animacy: Some(Animacy::Inanimate),
            person: None,
            value: None,
        }));
        assert!(!known_noun(&MorphAnalysis {
            lemma: "les".into(),
            pos: Pos::Noun,
            form: "noun".into(),
            case: Some(Nominative),
            number: Some(Singular),
            gender: Some(Gender::Masculine),
            animacy: Some(Animacy::Inanimate),
            person: None,
            value: None,
        }));
        for bad in ["iz ljesogo", "dva domy", "dvoma domy"] {
            assert!(
                !check_sentence(bad).issues.is_empty(),
                "expected issue for {bad}"
            );
        }
    }
    #[test]
    fn comparison_standard_is_not_an_agreement_target() {
        for s in [
            "dobrjejszij brata",
            "on jest dobrjejszij brata",
            "najdobrjejszij gorod",
        ] {
            assert!(check_sentence(s).issues.is_empty(), "{s}");
        }
    }
    #[test]
    fn case_insensitive_government() {
        for p in ["iz", "s", "pjerjed", "u", "k", "po", "v", "pri"] {
            assert_eq!(governed_cases(&p.to_uppercase()), governed_cases(p));
        }
    }
    #[test]
    fn a_choice_agrees_with_its_nearest_member() {
        for good in [
            "dom ili kniga jest",
            "knigi ili dom jest",
            "dom ili knigi jesut",
            "dom i kniga jestje",
        ] {
            assert_eq!(check_sentence(good).issues, vec![], "{good}");
        }
        for bad in ["dom ili kniga jestje", "knigi ili dom jesut"] {
            assert!(!check_sentence(bad).issues.is_empty(), "{bad}");
        }
    }
    #[test]
    fn feature_aliases_are_equivalent() {
        let generate = |c: &str, n: &str, t: &str| {
            generate_sentence(
                0,
                SentenceSpec {
                    case: Some(c.into()),
                    number: Some(n.into()),
                    tense: Some(t.into()),
                    ..Default::default()
                },
            )
        };
        for (short, long) in [
            ("nom", "nominative"),
            ("voc", "vocative"),
            ("acc", "accusative"),
            ("gen", "genitive"),
            ("abl", "ablative"),
            ("dat", "dative"),
            ("ins", "instrumental"),
            ("loc", "locative"),
        ] {
            for (n, number) in [("sg", "singular"), ("du", "dual"), ("pl", "plural")] {
                assert_eq!(
                    generate(short, n, "past"),
                    generate(long, number, "perfect")
                );
            }
        }
    }
}
