//! # §12 Slovarj: istoczniki i zaimstvovanije
//!
//! Sjej modulj prinimajet slovo iz latinskoga jazyka, iz grjeczeskoga jazyka, iz sanskrita ili iz
//! nova jazyka i vozvraszczajet rusinskoje slovo v bukvah `ASCII`. On takzze davajet rod,
//! sklonjenije i vyvod po szagom; kazzdyj szag jest odino pravilo pakjetogo `sound-law`.
//!
//! Pravila zaimstvovanijego (§12.3) stojat u tjeh funkcijev i u tjeh naborov pravilov, kotoryje
//! jih ispolnjajut. Zdjesj stojat §12.1, §12.2 i §12.4: oni opisyvajut slovarj kak cjeloje.
//!
//! Mjezzdunarodnyje slova sja prisposobljajut po pravilu, a nje ot sluczaja k sluczaju. Potomu
//! `nacija` sljedujet iz `natio` po pravilu; pomnitj russkoje slovo nje nado.
//!
//! ## §12.1 Poczemu slovarj imjejet mnogo istocznikov
//!
//! Rusinskije slova prihodjat iz russkoga, ukrainska i bjelorusska jazyka, a takzze iz poljska,
//! czeszska, sjerbohorvatska i starocjerkovnoslavjanska jazyka. K sjemu sja dobavljajet sistema
//! zaimstvovanijego po pravilom. Sje nje jest eklektika: **odin russkij jazyk nje dajet togo
//! jazykogo, kotoryj opisyvajet grammatika.**
//!
//! | Czto trjebujet grammatika | V russkom jazyci | Otkuda sje vosstanovitj |
//! |---|---|---|
//! | jatj (okonczanija na `-i`, `chlib`) | slit s `e` | ukrainskoje `i`, poljskoje `ie`/`ia`, starocjerkovnoslavjanskoje `ě` |
//! | vtoraja palatalizacija | ustranjena do **0 %** | ukrainskij **99 %**, starocjerkovnoslavjanskij 66 % |
//! | zvatjeljnyj padjezz | 40 ostatocznyh formov | ukrainskij 25 180, starocjerkovnoslavjanskij 6 186 |
//! | dvojstvjennoje czislo | potjerjano | starocjerkovnoslavjanskij 77 714 formov |
//! | nosovyje glasnyje (etimologija) | potjerjany | **toljko poljskij** (`ą`, `ę`) |
//!
//! Czisla citatnyh formov jesut izmjerjeny. Kazzdoje czislo jest poluczeno polnym czitanijem
//! zakrjepljenyh vygruzkov `Kaikki` iz `Wiktionary`. Nastojaszczije citatnyje formy sja
//! sczitajut otdjeljno ot zapisjev `form-of`, kotoryje jesut formy slovoizmjenjenijego. Prjezznaja
//! rjedakcija sjej tablicy jest sczitala stroki `form-of` i jest davala dlja russkogo jazykogo
//! 419 283; 85,9 % sjego czislogo jesut formy slovoizmjenjenijego.
//!
//! | Jazyk | Rozrjad | Zapisi | Toljko `form-of` | Rozlicznyje citatnyje formy | Citatnyje formy v odino slovo |
//! |---|---|---:|---:|---:|---:|
//! | russkij | pjervyj | 443 260 | 380 661 | 60 154 | 56 138 |
//! | ukrainskij | pjervyj | 60 297 | 28 634 | 30 129 | 28 940 |
//! | bjelorusskij | pjervyj | 11 053 | 2 325 | 8 372 | 8 168 |
//! | poljskij | vtoryj | 200 176 | 86 064 | 98 150 | 88 909 |
//! | starocjerkovnoslavjanskij | vtoryj | 4 635 | 476 | 4 105 | 4 075 |
//! | czeszskij | vtoryj | 72 441 | 23 654 | 47 949 | 44 341 |
//! | sjerbohorvatskij | vtoryj | 70 466 | 9 977 | 58 100 | 56 903 |
//!
//! Czeszskij jazyk i sjerbohorvatskij jazyk davajetje **szirotu slovarjego**, a nje grammaticzeskij
//! priznak. Prjezznyje dovody sja uzze nje primjenjajut: czeszskaja dolgota glasnyh,
//! sjerbohorvatskoje tonovoje udarjenije i zzivoj aorist. Rusinskij jazyk nje otmjeczajet ni
//! dolgoty, ni tonogo (§2.1), i aoristogo v jem nje jest (§7.1). Oba jazyka davajetje
//! zasvjedjetjeljstvovanyje rodstvjennyje slova tam, gdje vostocznoslavjanskije jazyki imjejut
//! probjel, i niczego drugogo nje davajetje.
//!
//! Okolo 4 010 russkih zapisjev `form-of` jesut slovoobrazovatjeljnyje citatnyje formy
//! (naprimjer `царица` kak zzenskoje sootvjetstvije slovogo `царь`) i imjejut kategorijy
//! citatnoj formy. Potomu sostavitjelj slovarjego otbrasyvajet toljko zapisi slovoizmjenjenijego,
//! a nje kazzduju zapisj s mjetkoj `form_of`.
//!
//! ## §12.2 Kak sja vybirajet rusinskoje slovo
//!
//! Rusinskaja citatnaja forma nje jest russkoje slovo v latinici. Ona jest to, czto
//! **praslavjanskij etimon** dajet po rusinskim zvukovym zakonom; zasvjedjetjeljstvovanyje
//! rodstvjennyje slova jesut svjedjetjeljstvo.
//!
//! **Mjetod sja opirajet na russkij jazyk.** Slovarj jest vostocznoslavjanskij s russkim centrom
//! (§1). Rusinskij jazyk nje jest srjednjeje sjedmi jazykov: on jest russkij jazyk, izmjenjen
//! tam, gdje russkij jazyk jest rozruszil to, czto trjebujet grammatika.
//!
//! 1. **Russkaja citatnaja forma jest hrjebjet.** Ni odin vostocznoslavjanskij jazyk nje imjejet
//!    stoljko citatnyh formov: 60 154 rozlicznyje formy, v tom czisli 56 138 v odino slovo. Tak
//!    trjebujet i zadanije o slovarji.
//! 2. **Drugije szestj jazykov sja spraszivajut toljko v izvjestnyh probjelah.** Slijanija
//!    russkogo jazykogo jesut korotkij zakrytyj spisok, i kazzdoje slijanije imjejet svoj
//!    naznaczenyj istocznik:
//!
//!    | Russkij jazyk jest potjerjal | sprositj |
//!    |---|---|
//!    | jatj | ukrainskij, poljskij, starocjerkovnoslavjanskij |
//!    | nosovyje glasnyje (toljko etimologija) | poljskij |
//!    | vtoruju palatalizaciju | ukrainskij, starocjerkovnoslavjanskij |
//!    | dvojstvjennoje czislo, proszedszeje vrjemja | starocjerkovnoslavjanskij |
//!    | zvatjeljnyj padjezz | ukrainskij, starocjerkovnoslavjanskij |
//!
//! 3. **Primjenitj sootvjetstvija §2.6** i tak poluczitj rusinskuju formu.
//! 4. **Zapisatj svjedjetjeljstvo**: kotoryje jazyki jesut zasvjedjetjeljstvovali slovo i kak
//!    uvjerjeno sljedujet vyvod.
//!
//! Tak gruppirovka po mnogim jazykom sja stanovit poisk po zakrytomu spisoku. Toljko potomu
//! slovarj mozzno postroitj. **Gdje russkij jazyk nje imjejet citatnoj formy**, zapisj sja stroit
//! gruppirovkoj po ostaljnym szesti jazykom, i `Provenance` sje zapisyvajet.
//!
//! **Czestnyj prjedjel, izmjerjen.** Ssylki `{{inh}}` vvjerh, k praslavjanskomu jazyku, jesut
//! rjedki v vygruzkah po jazykom. No **djerjeva potomokov** vniz jesut gorazdo bogatjejsza.
//! Syraja vygruzka `Wiktionary` imjejet 5 473 praslavjanskije (`sla-pro`) zapisi. 4 078 takih
//! zapisjev imjejut zasvjedjetjeljstvovanyh potomokov hotja by v dvu jazyku trojki «russkij,
//! ukrainskij, poljskij», a 3 004 zapisi (3 001 s njepustoj strokoj slovogo) v kazzdom jazyci
//! trojki. Poljskij jazyk imjejet jeszcze 47 316 zagolovokov `Etymology tree`; 39 183 takije
//! zagolovoki nazyvajut praslavjanskij etimon. V sobranom slovarji (`qru`; sje jest kod
//! czastnogo poljzovanijego, ibo `rue` jest rusinskij jazyk) objedinjenije stoit na mjesti
//! rozruszitjeljnogo vyborogo: kazzdaja citatnaja forma istocznikogo i kazzdoje jeje znaczenije
//! pjerjehodit po polnoj funkciji v rusinskoje zaglavnoje slovo, rodstvjennyje slova sja slivajut
//! v odinu zapisj, a §12.4 stavit sinonimy v porjadok i proigravszih nje udaljajet.
//!
//! Gdje vosstanovljenije jest njenadjezzno, zapisj sje soobszczajet. Forma, poluczena po odinomu
//! jazyku, nje jest to zze utvjerzzdjenije, czto forma, zasvjedjetjeljstvovana v czetyrjeh
//! jazykah; `Provenance` jih rozliczajet.
//!
//! ## §12.4 Sloji imjejut porjadok
//!
//! Kogda slovo jest v dvu istoczniku, pobjezzdajet tot sloj, kotoryj stoit vyszeje v spisoci:
//!
//! 1. unasljedovano slavjanskoje slovo, zasvjedjetjeljstvovano hotja by v dvu jazyku istocznikov
//! 2. unasljedovano slavjanskoje slovo, zasvjedjetjeljstvovano v odinom jazyci
//! 3. starocjerkovnoslavjanskoje slovo, dlja knizznogo i otvljeczenogo slovarjego
//! 4. svoje novoobrazovanije na rusinskih korjenjah
//! 5. grjeko-latinskoje zaimstvovanije
//! 6. novoje zaimstvovanije
//!
//! V slojah 1 i 2 rjeszajet **rozrjad**: svjedjetjeljstvo pjervogo rozrjadogo (russkij,
//! ukrainskij, bjelorusskij) stoit vyszeje svjedjetjeljstva vtorogo rozrjadogo (poljskij,
//! starocjerkovnoslavjanskij, czeszskij, sjerbohorvatskij). Tak slovarj, kotoryj imjejet sjedmj
//! istocznikov, ostavajet vostocznoslavjanskij, a nje obszczeslavjanskij.
//!
//! Sloj 3 jest *slovarnyj* sloj: starocjerkovnoslavjanskij jazyk dajet slovo, kotorogo
//! vostocznoslavjanskije jazyki nikogda nje jesut imjeli. On nje jest produktivnyj knizznyj
//! dubljet §2.6a: dubljet jest stilevoj variant slovogo, kotoroje rusinskij jazyk uzze imjejet.
//!
//! Tak rusinskij jazyk jest **purist po umolczaniju, no nje dogmatik**: svoje slovo sja
//! prjedpoczitajet tam, gdje ono jest, a mjezzdunarodnoje slovo sja prinimajet tam, gdje svojego
//! slovogo nje jest, i po pravilu, a nje po vkusu.
//!
//! # Granicy moduljego i jeszcze nje v kodi
//!
//! - **Vybor slovogo, porjadok slojev i stolknjenije s sanskritom (§12.2, §12.3, §12.4).**
//!   Sjej modulj prisposobljajet odino slovo bjez slovarjego. Porjadok slojev (§12.4), zapisj
//!   svjedjetjeljstvogo (§12.2) i pravilo stolknjenijego sanskritskogo zaimstvovanijego s
//!   unasljedovanym slavjanskim slovom (`dāna-` rjadom s unasljedovanym `dan-`, §12.3) ispolnjajet
//!   kompiljator slovarjego `slovnik-compile` (funkcija `upsert_entry` i `rank_key`): unasljedovanyj
//!   slavjanskij sloj (`Layer1ProtoSlavic`, `Layer2*`) stoit vyszeje sloja `Layer3LearnedLoan` i
//!   hranit svoj etimon i svoje svjedjetjeljstvo.
//! - **Udarjenije v zaimstvovanijah (§12.3, jeszcze nje v kodi).** Zaimstvovanije imjejet postojannoje
//!   udarjenije na tom slozi, kotoryj jest udarjen v istocznici, i hranit jega v kazzdoj jaczejci
//!   paradigmy. Podvizznyh shemov nje jest nikogda. Sjej modulj udarjenijego nje czitajet i nje
//!   hranit.

use ruthenian_orthography::before_front_jer;
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};
use sound_law::{Program, RuleSet, sound_laws};

use crate::psl::{DerivationStep, sanitize_ruthenian_ascii};

/// Rod, kotoryj zaimstvovanije poluczajet v rusinskom jazyci (§3.2, §12.3).
///
/// Rod sljedujet iz okonczanija rusinskoj formy, a nje iz istocznika.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LoanGender {
    /// Muzzskoj rod.
    Masculine,
    /// Zzenskij rod.
    Feminine,
    /// Srjednij rod.
    Neuter,
}

/// Sklonjenije, kotoroje zaimstvovanije poluczajet v rusinskom jazyci (§3.2, §12.3).
///
/// V rusinskom jazyci nje jest njesklonjajemyh suszczestvitjeljnyh: kazzdoje zaimstvovanije sja
/// sklonjajet, i **strogo**, kak svoje slovo togo zze klasogo. Primjer: `nacija`, roditjeljnyj
/// `nacijy`, datjeljnyj `naciji`, tvoritjeljnyj `nacijej`. Sje jest mjagkoje sklonjenije I na
/// osnovi `naci-`, kotoraja sja konczajet glasnym (§3.5). Russkij podtip na `-ия` sja nje
/// zaimstvujet: okonczanija jesut tje zze, czto u slovogo `zjemlja`.
///
/// Russkij jazyk ostavljajet 1 193 zaimstvovanija bjez sklonjenijego; rusinskij jazyk sklonjajet
/// kazzdoje. Sje jest uporjadoczenije *dobavljenijem*: zaimstvovanije sja stanovit svoje slovo, a
/// nje stoit v karantini (§3.9).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LoanDeclension {
    /// Sklonjenije I: slova na `-a` (`nacija`, `forma`, `Sjenjeka'`).
    I,
    /// Sklonjenije II: muzzskije slova na soglasnyj i srjednije slova (`univjersitjet`, `mjetro`).
    II,
    /// Sklonjenije III: zzenskije slova na soglasnyj s znakom citaty (`-ostj'`, `-j'`).
    III,
}

/// Rjezuljtat prisposobljenijego odinogo inojazycznogo slovogo k rusinskomu jazyku (§12.3).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LoanAdaptation {
    /// Slovo istocznikogo v tom vidi, v kotorom ono jest poluczeno.
    pub source: String,
    /// Kod jazykogo istocznikogo: `la`, `el`, `sa` ili `modern`.
    pub source_lang: String,
    /// Rusinskaja citatnaja forma v bukvah `ASCII`. Stroka jest pusta, jesli slovo nje imjejet ni
    /// odinoj prigodnoj bukvy.
    pub ruthenian: String,
    /// Rod po okonczaniju; `None`, jesli slovo nje jest suszczestvitjeljnoje.
    pub gender: Option<LoanGender>,
    /// Sklonjenije po okonczaniju; `None`, jesli slovo nje jest suszczestvitjeljnoje.
    pub declension: Option<LoanDeclension>,
    /// Opisanije togo pravilogo, kotoroje jest rjeszilo okonczanije.
    pub rule_applied: String,
    /// Vyvod po szagom: kazzdyj szag jest odino pravilo, kotoroje jest izmjenilo stroku.
    pub steps: Vec<DerivationStep>,
}

impl LoanAdaptation {
    /// Pustoje prisposobljenije dlja vhodogo bjez prigodnyh bukvov.
    fn unadaptable(source: &str, source_lang: &str, rule: &str) -> Self {
        Self {
            source: source.to_owned(),
            source_lang: source_lang.to_owned(),
            ruthenian: String::new(),
            gender: None,
            declension: None,
            rule_applied: rule.to_owned(),
            steps: Vec::new(),
        }
    }
}

/// Kompilirujet nabor zvukovyh pravilov ili vozvraszczajet pustuju programmu pri oszibci.
pub(crate) fn compile_or_empty(laws: &RuleSet<'static>) -> Program<'static> {
    laws.compile().unwrap_or_else(|_| Program::from_rules(&[]))
}

/// Ubirajet znaki dolgoty i udarjenijego nad latinskimi glasnymi i ligaturami `æ`, `œ`.
///
/// Glasnyj s dvoma znakami (`ḗ`, `ắ`) stoit v cjelom rjadi Unicode dlja svojej bukvy, potomu tut
/// stojat rjady, a nje pojediny bukvy.
fn fold_latin_vowel(c: char) -> Option<char> {
    Some(match c {
        'ā'
        | 'ă'
        | 'á'
        | 'à'
        | 'â'
        | 'ä'
        | 'Ā'
        | 'Ă'
        | 'Á'
        | 'À'
        | 'Â'
        | 'Ä'
        | 'ã'
        | 'Ã'
        | 'Ạ'..='ặ' => 'a',
        'ē'
        | 'ĕ'
        | 'é'
        | 'è'
        | 'ê'
        | 'ë'
        | 'Ē'
        | 'Ĕ'
        | 'É'
        | 'È'
        | 'Ê'
        | 'Ë'
        | 'æ'
        | 'Æ'
        | 'œ'
        | 'Œ'
        | 'Ḕ'..='ḝ'
        | 'Ẹ'..='ệ' => 'e',
        'ī'
        | 'ĭ'
        | 'í'
        | 'ì'
        | 'î'
        | 'ï'
        | 'Ī'
        | 'Ĭ'
        | 'Í'
        | 'Ì'
        | 'Î'
        | 'Ï'
        | 'ĩ'
        | 'Ĩ'
        | 'Ḭ'..='ḯ'
        | 'Ỉ'..='ị' => 'i',
        'ō'
        | 'ŏ'
        | 'ó'
        | 'ò'
        | 'ô'
        | 'ö'
        | 'Ō'
        | 'Ŏ'
        | 'Ó'
        | 'Ò'
        | 'Ô'
        | 'Ö'
        | 'õ'
        | 'Õ'
        | 'Ṍ'..='ṓ'
        | 'Ọ'..='ợ' => 'o',
        'ū'
        | 'ŭ'
        | 'ú'
        | 'ù'
        | 'û'
        | 'ü'
        | 'Ū'
        | 'Ŭ'
        | 'Ú'
        | 'Ù'
        | 'Û'
        | 'Ü'
        | 'ũ'
        | 'Ũ'
        | 'Ṳ'..='ṻ'
        | 'Ụ'..='ự' => 'u',
        'ȳ' | 'ý' | 'Ȳ' | 'Ý' | 'Ỳ'..='ỹ' => 'y',
        _ => return None,
    })
}

/// Primjenjajet pravila programmy po odinomu i zapisyvajet kazzdoje pravilo, kotoroje jest
/// izmjenilo stroku. Vozvraszczajet konczenuju stroku i spisok szagov.
///
/// Pravilo, kotoroje stroki nje mjenjajet, v vyvod nje popadajet: tak vyvod pokazyvajet toljko
/// nastojaszczije szagi.
pub(crate) fn step_program(
    program: &'static Program<'static>,
    input: &str,
) -> (String, Vec<DerivationStep>) {
    let mut current = input.to_owned();
    let mut steps = Vec::new();
    for rule in program.rules() {
        let single = Program::from_rules(std::slice::from_ref(rule));
        let after = single.apply(&current);
        if after != current {
            steps.push(DerivationStep {
                rule: rule.name.to_string(),
                before: current,
                after: after.clone(),
            });
            current = after;
        }
    }
    (current, steps)
}

/// Priznaki czasti rjeczi, pologo i oduszevljennosti, kotoryje vyzyvajuszczij pjerjedajet v
/// stroci `pos` dlja ljubogo iz czetyrjeh prisposobitjeljev zaimstvovanijego.
struct PosHints {
    /// Istina, jesli slovo jest suszczestvitjeljnoje (ili `pos` jest pusta stroka).
    is_noun: bool,
    /// Istina, jesli `pos` prjamo nazyvajet muzzskoj pol (`masc`, `masculine`, `m`).
    explicit_masc: bool,
    /// Istina, jesli `pos` prjamo nazyvajet zzenskij pol (`fem`, `feminine`, `f`).
    explicit_fem: bool,
    /// Istina, jesli `pos` prjamo nazyvajet oduszevljennostj (`anim`, `animate`).
    explicit_anim: bool,
    /// Istina, jesli `pos` prjamo nazyvajet njeoduszevljennostj (`inan`, `inanimate`).
    explicit_inan: bool,
}

/// Rozbirajet stroku `pos` na otdjeljnyje slova i izvljekajet priznaki suszczestvitjeljnogo,
/// pologo i oduszevljennosti. Rozbijenije po slovam iskljuczajet lozznyje sovpadjenija (naprimjer
/// `inanimate` nje jest `animate`, a `pronoun` nje jest `noun`).
fn parse_pos_hints(pos: &str) -> PosHints {
    let tokens: Vec<String> = pos
        .split(|c: char| !c.is_ascii_alphabetic())
        .filter(|t| !t.is_empty())
        .map(str::to_ascii_lowercase)
        .collect();
    let is_noun = tokens.is_empty()
        || tokens
            .iter()
            .any(|t| matches!(t.as_str(), "noun" | "n" | "name"));
    let explicit_masc = tokens
        .iter()
        .any(|t| matches!(t.as_str(), "masc" | "masculine" | "m"));
    let explicit_fem = tokens
        .iter()
        .any(|t| matches!(t.as_str(), "fem" | "feminine" | "f"));
    let explicit_anim = tokens
        .iter()
        .any(|t| matches!(t.as_str(), "anim" | "animate"));
    let explicit_inan = tokens
        .iter()
        .any(|t| matches!(t.as_str(), "inan" | "inanimate"));
    PosHints {
        is_noun,
        explicit_masc,
        explicit_fem,
        explicit_anim,
        explicit_inan,
    }
}

/// Obszczij konjec vsjeh zajmanijev: rusinskije bukvy, mjagkoje `je` i znaky citatnoj formy.
fn finish(stem: &str, pos: &str, steps: &mut Vec<DerivationStep>) -> String {
    let hard = sanitize_ruthenian_ascii(stem).replace("jj", "j");
    let soft = soft_e(&hard);
    if soft != hard {
        steps.push(DerivationStep {
            rule: "loan_soft_e".to_owned(),
            before: hard,
            after: soft.clone(),
        });
    }
    apply_citation_marks(&soft, pos)
}

/// `e` po soglasnom jest `je` v kazzdom zajmaniji, kak v nasljedovanom slovi; po szipjaszczih i
/// po glasnom ono ostavajet `e`: `centrum` → `cjentr`, `poeta` → `poeta`.
fn soft_e(stem: &str) -> String {
    let mut out = String::with_capacity(stem.len() + 4);
    for c in stem.chars() {
        let consonant = out.ends_with(|p: char| p.is_ascii_alphabetic() && !"aeiouyj".contains(p));
        let hushing = ["cz", "sz", "zz"].iter().any(|h| out.ends_with(h));
        if c == 'e' && consonant && !hushing {
            out.push('j');
        }
        out.push(c);
    }
    out
}

/// Padjezznoje okonczanije nje jest czastj osnovy: `centrum`, `circus`, `ὄργανον` dajut osnovu
/// drugih padjezzov. Osnova na `i` ili `e` sja zakryvajet zvukom `j`: `aluminium` → `aluminij`,
/// `museum` → `muzjej`, `Γεώργιος` → `gjeorgij`. Osnova bjez glasnogo ili na inom glasnom
/// ostavajet cjelaja: `plus`, `vakuum`.
fn case_stem(form: &str, endings: &[&str]) -> Option<String> {
    let stem = endings.iter().find_map(|end| form.strip_suffix(end))?;
    // Po glasnom `i` samo jest `j`: `Μάϊος` → `maj`.
    if let Some(open) = stem.strip_suffix('i')
        && open.ends_with(['a', 'e', 'o', 'u'])
    {
        return Some(format!("{open}j"));
    }
    match stem.chars().last()? {
        _ if !stem.contains(['a', 'e', 'i', 'o', 'u']) => None,
        'i' | 'e' => Some(format!("{stem}j")),
        'a' | 'o' | 'u' => None,
        _ => Some(stem.to_owned()),
    }
}

/// Stavit na prisposobljenoje zaimstvovanije polnuju citatnuju formu po §2.1, §3.2 i §3.7.
/// Sje pravilo jest odino dlja vsjeh czetyrjeh prisposobitjeljev: `adapt_latin`, `adapt_greek`,
/// `adapt_sanskrit` i `adapt_modern_ipa`.
///
/// Kazzdoje prisposoblenoje suszczestvitjeljnoje vyhodit v takoj citatnoj formi, po kotoroj
/// `ruthenian-core` czitajet jego rod, sklonjenije i oduszevljennostj bjez dopolnitjeljnyh
/// poljev:
/// - **Znak citaty `'` (§3.2)**:
///   - muzzskoje slovo s polom (`masc`) na `-a`/`-ja` poluczajet `'` (`Sjenjeka'`, `Nauta'`,
///     `Radzza'`, `Pasza'` — muzzskoj, sklonjenije I);
///   - zzenskoje slovo na soglasnyj (`fem`, a takzze sanskritskij suffiks `-tā` → `-ostj'`)
///     poluczajet `-j'` (jesli uzze konczajet sja na `j`, dobavljajet sja `'`; inaczeje `j'`:
///     `szunjostj'`, `Artjemisj'`, `Madamj'` — zzenskij, sklonjenije III);
/// - **Zaglavnaja pjervaja bukva oduszevljennosti (§2.1, §3.7)**:
///   - jesli `pos` nazyvajet `anim` ili pol (`masc`/`fem`) bjez `inan`, pjervaja bukva sja
///     stanovit zaglavnoj (`Doktor`, `Pojet`, `Dev`, `Hakjer`, `Sjenjeka'`, `Madamj'`).
///   - bjez mjetki v `pos` oduszevljennostj sja nje ugadyvajet iz okonczanija (`doktor` i `motor`
///     imjejetje odinakovoje okonczanije `-or`), potomu suszczestvitjeljnoje bjez mjetki jest
///     njeoduszevljennoje.
/// - **`-ia` → `-ija`**, iz kazzdogo istocznikogo: latinskoje `historia` → `historija`,
///   anglijskoje `utopia` → `utopija`. Tak vsje slova na `-ija` imjut odin zapis i odno
///   sklonjenije so slovami na `-cija` i `-sija`.
/// - Dlja njekotoryh czastjev rjeczi (nje suszczestvitjeljnyh) znaki suszczestvitjeljnogo sja nje
///   stavjat.
fn apply_citation_marks(word: &str, pos: &str) -> String {
    let hints = parse_pos_hints(pos);
    let trimmed = word.trim();
    // `i` pjerjed `-a` na konjeci imjet `j`, kak v svojih slovah: `historija`, `historijy`.
    let glided = trimmed.strip_suffix("ia").map(|stem| format!("{stem}ija"));
    let trimmed = glided.as_deref().unwrap_or(trimmed);
    if !hints.is_noun || !trimmed.chars().any(|c| c.is_ascii_alphabetic()) {
        return trimmed.trim_end_matches('\'').to_owned();
    }

    let bare = trimmed.trim_end_matches('\'');
    let lower = bare.to_ascii_lowercase();
    let ends_vowel = matches!(
        lower.as_bytes().last(),
        Some(b'a' | b'e' | b'i' | b'o' | b'u' | b'y')
    );

    let mut form = if hints.explicit_masc && lower.ends_with('a') {
        format!("{bare}'")
    } else if hints.explicit_fem && !ends_vowel {
        if lower.ends_with('j') {
            format!("{bare}'")
        } else if lower.ends_with(['k', 'g', 'h']) {
            format!("{bare}a")
        } else {
            format!("{bare}j'")
        }
    } else if lower.ends_with("ostj") || trimmed.ends_with("j'") || trimmed.ends_with("a'") {
        format!("{bare}'")
    } else {
        bare.to_owned()
    };

    let is_animate =
        !hints.explicit_inan && (hints.explicit_anim || hints.explicit_masc || hints.explicit_fem);
    if is_animate {
        let mut out = String::with_capacity(form.len());
        let mut capitalized = false;
        for c in form.chars() {
            if !capitalized && c.is_ascii_alphabetic() {
                out.push(c.to_ascii_uppercase());
                capitalized = true;
            } else {
                out.push(c);
            }
        }
        form = out;
    }

    form
}

/// Opredjeljajet rod i sklonjenije iskljuczitjeljno po gotovoj rusinskoj citatnoj formi (§3.2,
/// §12.3), kotoruju uzze jest postroila funkcija [`apply_citation_marks`].
///
/// | Citatnaja forma | Rod | Sklonjenije |
/// |---|---|---|
/// | czastj rjeczi nje jest suszczestvitjeljnoje, ili slovo nje imjejet bukvov | `None` | `None` |
/// | konjec `a'` (`-a'`, `-ja'`) | muzzskoj | I |
/// | konjec `j'` (`-ostj'`, `-j'`) | zzenskij | III |
/// | `-a` | zzenskij | I |
/// | `-o`, `-u`, `-i`, `-e` | srjednij | II |
/// | drugoj soglasnyj | muzzskoj | II |
///
/// **Forma rjeszajet klas, potomu rod sljedujet iz okonczanija, a nje iz istocznika.**
/// `univjersitjet` sja konczajet prostym soglasnym; po §3.2 sje jest muzzskoj rod i sklonjenije
/// II, hotja `universitas` imjejet zzenskij rod. `museum` imjejet muzzskoj rod i sklonjenije II po toj
/// zze priczini, hotja latinskoje `museum` imjejet srjednij rod. Sje i znaczit «zaimstvovanije
/// po prisposobljeniji sja sklonjajet kak svoje slovo svojego klasogo». Latinskij rod by trjeboval
/// konczenogo `j` i znakogo citaty (`universitetj'`). Sje jest slavjanskij znak na formi, cjelj
/// kotoroj jest stojatj blizko k istoczniku.
///
/// **Odino iskljuczenije jest prjedmjet, kotoryj imjejet pol.** Slovo dlja muzzcziny, samec
/// zzivotnogo, slovo dlja zzenszcziny: tam rod jest svojstvo prjedmjetogo, a nje okonczanijego, i
/// soglasovanije sljedujet za prjedmjetom. Novogo ustrojstvogo sje nje trjebujet: dva znaka §2.1
/// uzze govoritje imjenno sje. Zaglavnaja pjervaja bukva znaczit oduszevljennostj (§3.7);
/// konczenyj `'` stoit tam, gdje okonczanije prjedskazyvajet njevjernyj rod (§3.2). Potomu
/// zaimstvovano muzzskoje slovo s polom na `-a` jest `Sjenjeka'`, toczno kak svoje `sluga'`: po formi
/// sklonjenije I, po soglasovaniju muzzskoj rod i oduszevljennostj; zzenskoje slovo s polom na
/// soglasnyj jest `Madamj'` ili `Artjemisj'` (sklonjenije III); a sanskritskoje `-tā` dajet
/// `szunjostj'` (sklonjenije III s znakom `'`). Kazzdoje slovo bjez pologo (a sje jest poczti cjelyj
/// knizznyj sloj) poluczajet rod iz okonczanija i nje nosit znakogo.
fn infer_gender_declension(word: &str, pos: &str) -> (Option<LoanGender>, Option<LoanDeclension>) {
    if !parse_pos_hints(pos).is_noun {
        return (None, None);
    }
    let clean = word.trim().trim_end_matches('\'').to_ascii_lowercase();
    if !clean.chars().any(|c| c.is_ascii_alphabetic()) {
        return (None, None);
    }
    if word.ends_with("a'") {
        (Some(LoanGender::Masculine), Some(LoanDeclension::I))
    } else if word.ends_with("j'") {
        (Some(LoanGender::Feminine), Some(LoanDeclension::III))
    } else if clean.ends_with('a') {
        (Some(LoanGender::Feminine), Some(LoanDeclension::I))
    } else if clean.ends_with('o')
        || clean.ends_with('u')
        || clean.ends_with('i')
        || clean.ends_with('e')
    {
        (Some(LoanGender::Neuter), Some(LoanDeclension::II))
    } else {
        (Some(LoanGender::Masculine), Some(LoanDeclension::II))
    }
}

// ---------------------------------------------------------------------------
// Latin (§12.3)
// ---------------------------------------------------------------------------

/// Ubirajet znaki dolgoty i udarjenijego nad latinskimi glasnymi, pjerjevodit bukvy v strocznyje,
/// a `æ` i `œ` zamjenjajet na `e`. Ostavljajet toljko bukvy `ASCII`, djefis i probjel.
fn strip_latin_diacritics(s: &str) -> String {
    let composed = crate::compose_nfd(s.trim());
    let mut out = String::with_capacity(composed.len());
    for c in composed.chars() {
        // `poēta`, `Phaëthon`: dolgoje ili otdjeljnoje `e` nje jest czastj dvuglasnogo.
        if matches!(c, 'ē' | 'ë') && out.ends_with(['a', 'o']) {
            out.push('ë');
        } else if let Some(v) = fold_latin_vowel(c) {
            out.push(v);
        } else if c.is_ascii_alphabetic() {
            out.push(c.to_ascii_lowercase());
        } else if c == '-' || c == ' ' {
            out.push(c);
        }
    }
    out
}

/// Zvukovyje pravila dlja latinskogo slovogo (§12.3): latinskoje pisjmo sja stanovit rusinskije
/// bukvy.
///
/// `ae`, `oe` → `e`; `qu` → `kv`; `ph` → `f`; `th` → `t`; `rh` → `r`; `ch` → `h`; `x` → `ks`;
/// `w` → `v`; `y` → `i`; `ti` pjerjed `a`, `o`, `u` → `ci`; `c` pjerjed `e`, `i`, `y` ostavajet
/// `c`, inaczeje `k`; odinokoje `s` mjezzdu glasnymi → `z` (`visio` → `vizija`, `rosa` → `roza`);
/// udvojenyj soglasnyj sja piszet odin raz.
///
/// Zvonkoje `z` jest zakon, a nje obyczaj odinogo jazyka: iz slavjanskih slov, ktoryje istocznik
/// vjedet ot latinskogo `s` mjezzdu glasnymi, `z` imjet 491, a `s` toljko 111.
///
/// `e` po soglasnom jest `je` v kazzdom sloju: sje djelajet obszczij konjec [`finish`].
const LATIN_PHONO_LAWS: RuleSet<'static> = sound_laws! {
    classes {
        V_FRONT = ["e", "i", "y"];
        V = ["a", "e", "i", "o", "u"];
        C_DBL = ["b", "d", "f", "g", "k", "l", "m", "n", "p", "r", "s", "t"];
    }
    rules {
        lat_ae_oe: "{[ae|oe]}" => "e";
        lat_e_apart: "ë" => "e";
        lat_j_initial: "i" => "j" / "^" _ "{V}";
        lat_j_medial: "i" => "j" / "{V}" _ "{V}";
        lat_qu: "qu" => "kv";
        lat_ph: "ph" => "f";
        lat_th: "th" => "t";
        lat_rh: "rh" => "r";
        lat_ch: "ch" => "h";
        lat_x: "x" => "ks";
        lat_w: "w" => "v";
        lat_y: "y" => "i";
        lat_ti_v: "ti" => "ci" / "" _ "{[a|o|u]}";
        lat_c_front: "c" => "c" / "" _ "{V_FRONT}";
        lat_c_hard: "c" => "k" unless "" _ "{V_FRONT}";
        lat_s_voiced: "s" => "z" / "{V}" _ "{V}";
        lat_double: "{c:C_DBL}{=c}" => "{c}";
    }
};

/// Sobrana programma latinskih pravilov; ona sja sobirajet odin raz.
static LATIN_PROGRAM: OnceLock<Program<'static>> = OnceLock::new();

/// Vozvraszczajet sobranuju programmu latinskih pravilov.
///
/// Jesli nabor sja nje sobirajet, funkcija vozvraszczajet pustuju programmu: togda slovo prohodit
/// bjez izmjenjenijego, i rabota sja nje ostanavlivajet.
fn latin_program() -> &'static Program<'static> {
    LATIN_PROGRAM.get_or_init(|| compile_or_empty(&LATIN_PHONO_LAWS))
}

/// Prisposobljajet latinskuju citatnuju formu k rusinskomu jazyku po §12.3. Roditjeljnyj padjezz
/// jedinstvjennogo czislogo jest njeobjazatjeljnyj; on pomogajet najti kosvjennuju osnovu.
///
/// | Okonczanije istocznikogo | Rusinskoje | Rod, sklonjenije | Primjer |
/// |---|---|---|---|
/// | `-tiō, -tiōnem` | `-cija` | zzenskij, I | `natio` → `nacija` |
/// | `-tās, -tātem` | `-tet` | muzzskoj, II | `universitas` → `univjersitjet` |
/// | `-or, -ōrem` | `-or` | muzzskoj, II | `doctor` → `doktor` |
/// | `-us`, `-um` po soglasnom | `-∅` | muzzskoj, II | `circus` → `cirk`, `centrum` → `cjentr` |
/// | `-ius`, `-ium`, `-eus`, `-eum` | `-ij`, `-jej` | muzzskoj, II | `aluminium` → `aluminij`, `museum` → `muzjej` |
/// | `-a` (pjervoje sklonjenije) | `-a` | zzenskij, I | `forma` → `forma` |
/// | `-ia` | `-ija` | zzenskij, I | `historia` → `historija` |
///
/// Kod znajet jeszcze tri sluczaja: `-sio`, `-xio` → `-sija`, `-ksija` (zzenskij, I); drugoje
/// slovo trjetjego sklonjenijego dajet kosvjennuju osnovu iz roditjeljnoga padjezza na `-is`;
/// kazzdoje drugoje slovo ostavajet prjamaja osnova.
///
/// Osnova jest latinskaja **kosvjennaja** osnova, a nje imjenitjeljnyj padjezz: `natio` sja
/// zaimstvujet ot `natiōn-`, a nje ot `natio`, toczno kak slavjanskije jazyki jesut djelali
/// vsjegda. Citatnaja forma jest `nacija`. Po prisposobljeniji zaimstvovanije sja sklonjajet kak
/// svoje slovo svojego klasogo, i strogo ([`LoanDeclension`]).
///
/// Znaki citatnoj formy (§2.1, §3.2, §3.7) stavit obszczeje pravilo [`apply_citation_marks`]:
/// `Seneca` ili `nauta` pri `pos = "noun masc"` → `Sjenjeka'`, `Nauta'`; `doctor` pri
/// `pos = "noun anim"` → `Doktor` (a bjez mjetki oduszevljennosti → `doktor`); `Ceres` pri
/// `pos = "noun fem"` → `Cjerjesj'`.
///
/// Zvukovyje pravila sja primjenjajut prjezzdje, czem `-us` sja otbrasyvajet: tak `c` pjerjed
/// `u` uzze jest `k` (`circus` → `cirk`). Jesli slovo nje imjejet ni odinoj prigodnoj bukvy,
/// rusinskaja stroka jest pusta, a rod i sklonjenije jestje `None`.
pub fn adapt_latin(lemma: &str, genitive: Option<&str>, pos: &str) -> LoanAdaptation {
    let trimmed = lemma.trim();

    let mut norm = strip_latin_diacritics(trimmed);
    // Latinskij glagol stojit v infinitivi ili v pjervom lici: `gubernare`, `guberno` → `gubjernovatj`.
    let mut verb = false;
    if pos.split_whitespace().next() == Some("verb") {
        let endings = ["are", "ere", "ire", "ari", "eri", "iri", "eo", "io", "o"];
        if let Some(stem) = endings
            .iter()
            .find_map(|end| norm.strip_suffix(end).filter(|s| s.len() > 2))
        {
            norm = stem.to_owned();
            verb = true;
        }
    }
    if !norm.chars().any(|c| c.is_ascii_alphabetic()) {
        return LoanAdaptation::unadaptable(
            lemma,
            "la",
            "Latin: unadaptable input (no supported letters)",
        );
    }
    let gen_norm = genitive.map(strip_latin_diacritics);

    // Apply phonological mapping BEFORE stripping `-us` so `c` before `u` becomes `k` (`circus` -> `cirk`).
    let (phono, mut steps) = step_program(latin_program(), &norm);

    let (adapted_stem, rule_applied) = if verb {
        let infinitive = format!("{phono}ovatj");
        steps.push(DerivationStep {
            rule: "latin_verb_ovatj".to_owned(),
            before: phono.clone(),
            after: infinitive.clone(),
        });
        (infinitive, "Latin verb -> -ovatj")
    } else if norm.ends_with("tionem")
        || norm.ends_with("tio")
        || gen_norm.as_deref().is_some_and(|g| g.ends_with("tionis"))
    {
        let stem = norm
            .strip_suffix("tionem")
            .or_else(|| norm.strip_suffix("tio"))
            .unwrap_or(&norm);
        let (stem_p, _) = step_program(latin_program(), stem);
        let res = format!("{stem_p}cija");
        steps.push(DerivationStep {
            rule: "latin_tio_to_cija".to_owned(),
            before: phono.clone(),
            after: res.clone(),
        });
        (res, "Latin -tio/-tionem -> -cija (fem., I)")
    } else if norm.ends_with("sionem")
        || norm.ends_with("xionem")
        || norm.ends_with("sio")
        || norm.ends_with("xio")
    {
        let stem = norm
            .strip_suffix("onem")
            .or_else(|| norm.strip_suffix('o'))
            .unwrap_or(&norm);
        let (stem_p, _) = step_program(latin_program(), stem);
        let res = format!("{stem_p}ja");
        steps.push(DerivationStep {
            rule: "latin_io_to_ija".to_owned(),
            before: phono.clone(),
            after: res.clone(),
        });
        (res, "Latin -sio/-xio -> -sija/-ksija (fem., I)")
    } else if norm.ends_with("tatem")
        || norm.ends_with("tas")
        || gen_norm.as_deref().is_some_and(|g| g.ends_with("tatis"))
    {
        let stem = norm
            .strip_suffix("tatem")
            .or_else(|| norm.strip_suffix("tas"))
            .unwrap_or(&norm);
        let (stem_p, _) = step_program(latin_program(), stem);
        let res = format!("{stem_p}tet");
        steps.push(DerivationStep {
            rule: "latin_tas_to_tet".to_owned(),
            before: phono.clone(),
            after: res.clone(),
        });
        (res, "Latin -tas/-tatem -> -tet (masc., II)")
    } else if norm.ends_with("orem") && norm.len() > 4 {
        let stem = norm.strip_suffix("em").unwrap_or(&norm);
        let (res, _) = step_program(latin_program(), stem);
        steps.push(DerivationStep {
            rule: "latin_orem_to_or".to_owned(),
            before: phono.clone(),
            after: res.clone(),
        });
        (res, "Latin -or/-orem -> -or (masc., II)")
    } else if norm.ends_with("or") || gen_norm.as_deref().is_some_and(|g| g.ends_with("oris")) {
        (phono.clone(), "Latin -or/-orem -> -or (masc., II)")
    } else if let Some(stem) = case_stem(&phono, &["us", "um"]) {
        steps.push(DerivationStep {
            rule: "latin_case_ending".to_owned(),
            before: phono.clone(),
            after: stem.clone(),
        });
        (stem, "Latin -us/-um -> -0 (masc., II)")
    } else if norm.ends_with('e') && gen_norm.as_deref().is_some_and(|g| g.ends_with("es")) {
        let stem = format!("{}a", phono.strip_suffix('e').unwrap_or(&phono));
        steps.push(DerivationStep {
            rule: "greek_e_to_a".to_owned(),
            before: phono.clone(),
            after: stem.clone(),
        });
        (stem, "Greek -e -> -a (fem., I)")
    } else if norm.ends_with('a') {
        (phono.clone(), "Latin -a -> -a (fem., I)")
    } else if let Some(ref g) = gen_norm {
        if let Some(oblique) = g.strip_suffix("is") {
            let (ob_p, _) = step_program(latin_program(), oblique);
            steps.push(DerivationStep {
                rule: "latin_oblique_stem".to_owned(),
                before: phono.clone(),
                after: ob_p.clone(),
            });
            (ob_p, "Latin 3rd-declension oblique stem")
        } else {
            (phono.clone(), "Latin direct stem")
        }
    } else if let Some(stem) = phono
        .strip_suffix("is")
        .filter(|s| pos.starts_with("adj") && s.contains(['a', 'e', 'i', 'o', 'u']))
    {
        steps.push(DerivationStep {
            rule: "latin_is_drop".to_owned(),
            before: phono.clone(),
            after: stem.to_owned(),
        });
        (stem.to_owned(), "Latin adjective -is -> -0")
    } else {
        (phono.clone(), "Latin direct stem")
    };

    let ruthenian = finish(&adapted_stem, pos, &mut steps);
    let (gender, declension) = infer_gender_declension(&ruthenian, pos);

    LoanAdaptation {
        source: lemma.to_owned(),
        source_lang: "la".to_owned(),
        ruthenian,
        gender,
        declension,
        rule_applied: rule_applied.to_owned(),
        steps,
    }
}

// ---------------------------------------------------------------------------
// Greek (§12.3)
// ---------------------------------------------------------------------------

/// Osnovnaja bukva grjeczeskogo znakogo iz bloka `Greek Extended`: kazzdyj rjad togo bloka jest
/// dlja odinoj bukvy, i ni odin znak sja nje gubit. Drugije znaki ostajut kak jesut.
fn polytonic_base(c: char) -> char {
    match c {
        '\u{1F00}'..='\u{1F0F}'
        | '\u{1F70}'..='\u{1F71}'
        | '\u{1F80}'..='\u{1F8F}'
        | '\u{1FB0}'..='\u{1FBC}' => 'α',
        '\u{1F10}'..='\u{1F1F}' | '\u{1F72}'..='\u{1F73}' | '\u{1FC8}'..='\u{1FC9}' => 'ε',
        '\u{1F20}'..='\u{1F2F}'
        | '\u{1F74}'..='\u{1F75}'
        | '\u{1F90}'..='\u{1F9F}'
        | '\u{1FC2}'..='\u{1FC7}'
        | '\u{1FCA}'..='\u{1FCC}' => 'η',
        '\u{1F30}'..='\u{1F3F}' | '\u{1F76}'..='\u{1F77}' | '\u{1FD0}'..='\u{1FDB}' => 'ι',
        '\u{1F40}'..='\u{1F4F}' | '\u{1F78}'..='\u{1F79}' | '\u{1FF8}'..='\u{1FF9}' => 'ο',
        '\u{1FE4}'..='\u{1FE5}' | '\u{1FEC}' => 'ρ',
        '\u{1F50}'..='\u{1F5F}'
        | '\u{1F7A}'..='\u{1F7B}'
        | '\u{1FE0}'..='\u{1FE3}'
        | '\u{1FE6}'..='\u{1FEB}' => 'υ',
        '\u{1F60}'..='\u{1F6F}'
        | '\u{1F7C}'..='\u{1F7D}'
        | '\u{1FA0}'..='\u{1FAF}'
        | '\u{1FF2}'..='\u{1FF7}'
        | '\u{1FFA}'..='\u{1FFC}' => 'ω',
        other => other,
    }
}

/// Grjeczeskoje slovo v latinskoj zapisi: bukvy iz [`greek_letters`] i `h` iz gustogo pridyhanijego.
fn greek_to_roman_base(s: &str) -> String {
    let letters = greek_letters(s);
    if breathes(s) {
        format!("h{letters}")
    } else {
        letters
    }
}

/// Naczinajet li sja slovo gustym pridyhanijem (`ὕδρα`, `αἵρεσις`)? Znak stoit nad pjervym glasnym
/// ili nad vtoroj czastiju dvuglasnogo. V tablicy znakov jego znaki imjejut njeczetnyj nomjer.
fn breathes(s: &str) -> bool {
    let mut vowels = 0;
    for c in s.trim().chars() {
        match c {
            '\u{0314}' => return vowels > 0,
            '\u{1F00}'..='\u{1F6F}' | '\u{1F80}'..='\u{1FAF}' => return u32::from(c) % 2 == 1,
            // Drugije znaki nad bukvoj; pridyhanije mozzet stojatj po nim.
            '\u{0300}'..='\u{036F}' => {}
            _ if vowels < 2 && fold_greek_vowel(c) => vowels += 1,
            _ => return false,
        }
    }
    false
}

/// Jest li `c` grjeczeskij glasnyj bjez pridyhanijego?
fn fold_greek_vowel(c: char) -> bool {
    "αεηιουωΑΕΗΙΟΥΩ".contains(polytonic_base(c))
}

/// Pjerjevodit grjeczeskoje pisjmo, s kazzdym znakom pridyhanijego i udarjenijego, v prostyje
/// latinskije bukvy. Prinimajet i grjeczeskoje slovo, kotoroje uzze jest zapisano latinicoj.
///
/// `γ` pjerjed `γ`, `κ`, `ξ`, `χ` → `n`; `ου` → `ou`; `υ` → `y`, a po `α`, `ε`, `η`, `ω` → `u`; `η`, `ε` → `e`; `ω` → `o`;
/// `θ` → `t`; `φ` → `f`; `χ` → `kh`; `ξ` → `ks`; `ψ` → `ps`. Ostatocznyje sostavnyje znaki sja
/// ubirajut, cztoby bukvy digrafa (`ο` + `υ`) stojali rjadom.
fn greek_letters(s: &str) -> String {
    // `ϊ` stoit otdjeljno: `Μάϊος` nje imjet dvuglasnogo.
    let apart = s.trim().replace("i\u{0308}", "ï").replace("ι\u{0308}", "ϊ");
    let composed = crate::compose_nfd(&apart);
    // Filter out residual combining marks (e.g., Greek NFD breathing/accent marks)
    // so adjacent digraphs such as `ο` + `υ` -> `u` remain contiguous.
    let chars: Vec<char> = composed
        .chars()
        .filter(|&c| !matches!(c as u32, 0x0300..=0x036F))
        .collect();
    let mut out = String::with_capacity(composed.len());
    let mut i = 0;

    while let Some(&ch) = chars.get(i) {
        // Normalize Greek polytonic/monotonic vowels & consonants.
        let base = match polytonic_base(ch) {
            'α' | 'Α' | 'ά' | 'Ά' => Some("a"),
            'β' | 'Β' => Some("b"),
            'γ' | 'Γ' => {
                let next = chars.get(i + 1).copied();
                if matches!(next, Some('γ' | 'Γ' | 'κ' | 'Κ' | 'ξ' | 'Ξ' | 'χ' | 'Χ')) {
                    Some("n")
                } else {
                    Some("g")
                }
            }
            'δ' | 'Δ' => Some("d"),
            'ε' | 'Ε' | 'έ' | 'Έ' => Some("e"),
            'ζ' | 'Ζ' => Some("z"),
            'η' | 'Η' | 'ή' | 'Ή' => Some("e"),
            'θ' | 'Θ' => Some("t"),
            'ι' | 'Ι' | 'ί' | 'Ί' => Some("i"),
            'ϊ' | 'ΐ' | 'ï' | 'ḯ' => Some("ï"),
            'κ' | 'Κ' => Some("k"),
            'λ' | 'Λ' => Some("l"),
            'μ' | 'Μ' => Some("m"),
            'ν' | 'Ν' => Some("n"),
            'ξ' | 'Ξ' => Some("ks"),
            'ο' | 'Ο' | 'ό' | 'Ό' => {
                if matches!(
                    chars.get(i + 1).map(|&c| polytonic_base(c)),
                    Some('υ' | 'ύ')
                ) {
                    i += 1;
                    Some("ou")
                } else {
                    Some("o")
                }
            }
            'π' | 'Π' => Some("p"),
            'ρ' | 'Ρ' => Some("r"),
            'σ' | 'ς' | 'Σ' => Some("s"),
            'τ' | 'Τ' => Some("t"),
            'ϋ' | 'ΰ' => Some("y"),
            'υ' | 'Υ' | 'ύ' | 'Ύ' => {
                // Vtoraja czastj dvuglasnogo: `αυ`, `ευ`, `ηυ`.
                let before = i.checked_sub(1).and_then(|k| chars.get(k));
                match before.map(|&c| polytonic_base(c)) {
                    Some('α' | 'Α' | 'ε' | 'Ε' | 'η' | 'Η' | 'ω' | 'Ω') => Some("u"),
                    _ => Some("y"),
                }
            }
            'φ' | 'Φ' => Some("f"),
            'χ' | 'Χ' => Some("kh"),
            'ψ' | 'Ψ' => Some("ps"),
            'ω' | 'Ω' | 'ώ' | 'Ώ' => Some("o"),
            _ => None,
        };
        if let Some(rep) = base {
            out.push_str(rep);
        } else if let Some(v) = fold_latin_vowel(ch) {
            out.push(v);
            // `ᾳ ῃ ῳ`: njemoje `i` po dolgom glasnom (`Hāidēs`).
            if matches!(ch, 'ā' | 'Ā' | 'ē' | 'Ē' | 'ō' | 'Ō')
                && matches!(chars.get(i + 1), Some('i' | 'í' | 'î'))
            {
                i += 1;
            }
        } else if ch.is_ascii_alphabetic() {
            out.push(ch.to_ascii_lowercase());
        } else if ch == '-' || ch == ' ' {
            out.push(ch);
        }
        i += 1;
    }
    out
}

/// Zvukovyje pravila i pravila okonczanijego dlja grjeczeskogo slovogo v latinskoj zapisi (§12.3).
///
/// | Okonczanije istocznikogo | Rusinskoje | Rod, sklonjenije | Primjer |
/// |---|---|---|---|
/// | `-ισμός` | `-izm` | muzzskoj, II | `organismos` → `organizm` |
/// | `-ία` | `-ija` | zzenskij, I | `philosophia` → `filosofija` |
/// | `-της` | `-t` | muzzskoj, II | `poiētēs` → `pojet` |
///
/// Kod znajet jeszcze odino okonczanije: `-os` po soglasnom sja otbrasyvajet (muzzskoj, II).
///
/// Latinskaja zapisj istocznika djerzzit `υ` kak `u`. Bjez `a`, `e`, `o` pjerjed soboj ono jest
/// `y`, to jest `i`: `súmbolon` → `simbol`, no `Eurṓpē` → `europa`, `mousikḗ` → `musika`.
///
/// Bukvy: `ph` → `f`; `th` → `t`; `rh` → `r`; `kh`, `ch` → `h`; `x` → `ks`; `ou` → `u`;
/// `oie` → `oje`; `ei` → `i` (`ἀπάθεια` → `apatija`), a v konjeci `-ειος`, `-ειον` → `ej` (`σπονδεῖος`); `ai` → `e` (`χίμαιρα` → `himjera`), no nje na konjeci i nje pjerjed `a` (`Μαῖα`); `y` → `i`; `c` → `k`. Kak i latinskij nabor, sjej nabor hranit `e` istocznikogo
/// i nje smjagczajet soglasnogo: knizznyj sloj stoit blizko k istoczniku.
const GREEK_PHONO_LAWS: RuleSet<'static> = sound_laws! {
    classes {
        V = ["a", "e", "i", "o", "u"];
        C_DBL = ["b", "d", "f", "g", "k", "l", "m", "n", "p", "r", "s", "t"];
        NOT_A = [
            "b", "d", "e", "f", "g", "h", "i", "k", "l", "m", "n", "o", "p", "r", "s", "t", "u",
            "y", "z",
        ];
    }
    rules {
        gk_upsilon: "u" => "y" unless "{[a|e|o]}" _ "";
        gk_ph: "ph" => "f";
        gk_th: "th" => "t";
        gk_rh: "rh" => "r";
        gk_kh: "{[kh|ch]}" => "h";
        gk_x: "x" => "ks";
        gk_ou: "ou" => "u";
        gk_oi_e: "oie" => "oje";
        gk_ai: "ai" => "e" / "" _ "{NOT_A}";
        gk_ei_ending: "ei" => "ej" / "" _ "o{[s|n]}$";
        gk_ei: "ei" => "i";
        gk_i: "ï" => "i";
        gk_y: "y" => "i";
        gk_c: "c" => "k";
        gk_double: "{c:C_DBL}{=c}" => "{c}";
        gk_ismos: "ismos" => "izm" / "" _ "$";
        gk_tes: "tes" => "t" / "" _ "$";
    }
};

/// Sobrana programma grjeczeskih pravilov; ona sja sobirajet odin raz.
static GREEK_PROGRAM: OnceLock<Program<'static>> = OnceLock::new();

/// Vozvraszczajet sobranuju programmu grjeczeskih pravilov; jesli nabor sja nje sobirajet,
/// vozvraszczajet pustuju programmu.
fn greek_program() -> &'static Program<'static> {
    GREEK_PROGRAM.get_or_init(|| compile_or_empty(&GREEK_PHONO_LAWS))
}

/// Jest li posljednij glasnyj pjerjed konczenym soglasnym dolgoje `ω`, v ljubom zapisi: `ών`,
/// `ōn`, `o` s otdjeljnym znakom dolgoty?
fn ends_in_long_o(lemma: &str) -> bool {
    let mut tail = lemma.chars().rev().skip(1);
    let mut long = false;
    for c in tail.by_ref() {
        match c {
            '\u{0304}' => long = true,
            '\u{0300}'..='\u{036F}' => {}
            'o' | 'O' => return long,
            _ => {
                return matches!(
                    c,
                    'ω' | 'ώ' | 'ὠ'..='ὧ' | 'ὼ' | '\u{1F7D}' | 'ᾠ'..='ᾧ' | 'ῲ'..='ῷ' | 'ō' | 'ṓ' | 'ṑ'
                );
            }
        }
    }
    false
}

/// Prisposobljajet grjeczeskuju citatnuju formu (grjeczeskimi bukvami ili latinicoj) k
/// rusinskomu jazyku po §12.3.
///
/// Primjery:
/// - `organismos` / `ὀργανισμός` → `organizm` (muzzskoj, II)
/// - `philosophia` / `φιλοσοφία` → `filosofija` (zzenskij, I)
/// - `poiētēs` / `ποιητής` → `pojet` (muzzskoj, II)
///
/// Citatnuju formu stavit obszczeje pravilo [`apply_citation_marks`] (`poiētēs` pri
/// `pos = "noun anim"` → `Pojet`; `Artemis` pri `pos = "noun fem"` → `Artjemisj'`). Rod i
/// sklonjenije sljedujut iz gotovoj citatnoj formy. Jesli slovo nje imjejet ni odinoj prigodnoj
/// bukvy, rusinskaja stroka jest pusta.
pub fn adapt_greek(lemma: &str, pos: &str) -> LoanAdaptation {
    let roman = greek_to_roman_base(lemma);
    if !roman.chars().any(|c| c.is_ascii_alphabetic()) {
        return LoanAdaptation::unadaptable(
            lemma,
            "el",
            "Greek: unadaptable input (no supported letters)",
        );
    }
    let (mut adapted, mut steps) = step_program(greek_program(), &roman);
    // `-ων`, `-ως` belong to the stem (`ἄρχων`), `-ον`, `-ος`, `-εύς` are case endings.
    let long_o = ends_in_long_o(lemma.trim());
    let ending = if adapted.ends_with("eus") {
        Some(("greek_case_ending", case_stem(&adapted, &["us"])))
    } else if adapted.ends_with('e') && parse_pos_hints(pos).is_noun {
        let stem = adapted.strip_suffix('e').unwrap_or(&adapted);
        Some(("greek_e_to_a", Some(format!("{stem}a"))))
    } else if long_o {
        None
    } else {
        Some(("greek_case_ending", case_stem(&adapted, &["os", "on"])))
    };
    if let Some((rule, Some(stem))) = ending {
        steps.push(DerivationStep {
            rule: rule.to_owned(),
            before: adapted,
            after: stem.clone(),
        });
        adapted = stem;
    }
    let ruthenian = finish(&adapted, pos, &mut steps);

    let rule_applied = if roman.ends_with("ismos") {
        "Greek -ismos -> -izm (masc., II)"
    } else if roman.ends_with("ia") {
        "Greek -ia -> -ija (fem., I)"
    } else if roman.ends_with("tes") {
        "Greek -tes -> -t (masc., II)"
    } else if roman.ends_with("os") {
        "Greek -os -> -0 (masc., II)"
    } else if roman.ends_with("on") && !long_o {
        "Greek -on -> -0 (masc., II)"
    } else {
        "Greek direct stem"
    };

    let (gender, declension) = infer_gender_declension(&ruthenian, pos);

    LoanAdaptation {
        source: lemma.to_owned(),
        source_lang: "el".to_owned(),
        ruthenian,
        gender,
        declension,
        rule_applied: rule_applied.to_owned(),
        steps,
    }
}

// ---------------------------------------------------------------------------
// Sanskrit (§12.3)
// ---------------------------------------------------------------------------

/// Privodit sanskritskuju osnovu v zapisi `IAST` k prostym bukvam.
///
/// Dolgoje `ā` sja hranit kak `Ā`, cztoby `-ā` (zzenskij rod) i `-tā` nje sovpadali s `-a`
/// (muzzskoj rod). Drugije dolgije glasnyje sja stanovjat kratkije. `ṛ` → `ri`; `ḷ` → `li`;
/// `ṃ` → `m`; `ḥ` → `h`; kazzdyj nosovoj soglasnyj → `n`; `ṭ`, `ḍ` → `t`, `d`; `ś` i `ṣ` →
/// vrjemjennyj znak `Š`. Konczenyj djefis osnovy sja ubirajet.
fn normalize_sanskrit_iast(s: &str) -> String {
    let composed = crate::compose_nfd(s.trim().trim_end_matches('-'));
    let mut out = String::with_capacity(composed.len());
    for c in composed.chars() {
        match c {
            // Preserve long ā as `Ā` so `-ā` (fem) and `-tā` stay distinct from `-a` (masc).
            'ā' | 'Ā' => out.push('Ā'),
            'í' | 'ì' | 'Í' | 'ī' | 'Ī' => out.push('i'),
            'ú' | 'ù' | 'Ú' | 'ū' | 'Ū' => out.push('u'),
            'é' | 'è' | 'É' | 'ē' | 'Ē' => out.push('e'),
            'ó' | 'ò' | 'Ó' | 'ō' | 'Ō' => out.push('o'),
            // Udarjenije vedijskogo slovogo nje mjenjajet zvuka.
            'á' | 'à' | 'Á' => out.push('a'),
            'ṛ' | 'ṝ' | 'Ṛ' | 'Ṝ' => out.push_str("ri"),
            'ḷ' | 'ḹ' | 'Ḷ' | 'Ḹ' => out.push_str("li"),
            'ṃ' | 'ṁ' | 'Ṃ' | 'Ṁ' => out.push('m'),
            'ḥ' | 'Ḥ' => out.push('h'),
            'ṅ' | 'ñ' | 'ṇ' | 'Ṅ' | 'Ñ' | 'Ṇ' => out.push('n'),
            'ṭ' | 'Ṭ' => out.push('t'),
            'ḍ' | 'Ḍ' => out.push('d'),
            'ś' | 'ṣ' | 'Ś' | 'Ṣ' => out.push('Š'),
            other if other.is_ascii_alphabetic() => out.push(other.to_ascii_lowercase()),
            other if other == '-' || other == ' ' => out.push(other),
            _ => {}
        }
    }
    out
}

/// Pravila dlja sanskritskogo slovogo: puristskij sloj (§12.3).
///
/// Sjej sloj sluzzit novoobrazovaniju tam, gdje svoja ili grjeko-latinskaja forma jest
/// njezzelatjeljna. Sanskrit nje jest *istocznik* povsjednjevnogo slovarjego; on dajet knizznyje
/// obrazovanija po tjem zze pravilnym sootvjetstvijem:
///
/// | Sanskrit | Rusinskoje | Rod |
/// |---|---|---|
/// | `-a`, `-ā` | `-a` | zzenskij, I (`a'` dlja muzzskogo, §3.2) |
/// | `-am` | `-o` | srjednij, II |
/// | `-tva` | `-stvo` | srjednij, II |
/// | `-tā` | `-ostj'` | zzenskij, III (znak citaty `'` po §3.2) |
///
/// Pravila okonczanijego stojat pjervymi. Suffiks `-tā` dajet `-ostj'` s znakom
/// citaty `'`, cztoby forma czitala sja kak zzenskij rod sklonjenijego III (§3.2),
/// a nje kak muzzskoj rod sklonjenijego II. Kratkoje `-a` i dolgoje `-ā` oba
/// hranjat `-a` (`dharma` → `darma`, `yoga` → `joga`, `deva` pri `masc` → `Djeva'`,
/// `rājā` pri `masc` → `Radzza'`). Potom sljedujut soglasnyje: `ch`, `c` → `cz`;
/// `jh`, `j` → `dzz`; pridyhatjeljnyje soglasnyje tjerjajut pridyhanije (`kh` →
/// `h`, `gh` → `g`, `th` → `t`, `dh` → `d`, `ph` → `p`, `bh` → `b`); `Š` → `sz`;
/// `y` → `j`. Posljednoje pravilo ubirajet `j` mjezzdu szipjaszczim i glasnym
/// (§3.8, pravilo 2).
const SANSKRIT_LAWS: RuleSet<'static> = sound_laws! {
    classes {
        V = ["a", "e", "i", "o", "u", "Ā"];
    }
    rules {
        // §12.3 suffix rules first (short -a and long -Ā both keep -a)
        skt_tvam: "tvam" => "stvo" / "" _ "$";
        skt_tva: "tva" => "stvo" / "" _ "$";
        skt_ataa: "atĀ" => "ostj'" / "" _ "$";
        skt_taa: "tĀ" => "ostj'" / "" _ "$";
        skt_am: "am" => "o" / "" _ "$";
        skt_aa_final: "Ā" => "a" / "" _ "$";
        // Remaining internal long ā
        skt_aa_internal: "Ā" => "a";
        // Consonants
        skt_ch: "ch" => "cz";
        skt_c: "c" => "cz" unless "" _ "z";
        skt_jh: "jh" => "dzz";
        skt_j_pal: "j" => "dzz" unless "t" _ "";
        skt_kh: "kh" => "h";
        skt_gh: "gh" => "g";
        skt_th: "th" => "t";
        skt_dh: "dh" => "d";
        skt_ph: "ph" => "p";
        skt_bh: "bh" => "b";
        skt_sh: "Š" => "sz";
        skt_y: "y" => "j";
        // Cleanup
        skt_hush_jv: "j" => "" / "{[szcz|cz|sz|zz]}" _ "{[a|e|i|o|u|y]}";
    }
};

/// Sobrana programma sanskritskih pravilov; ona sja sobirajet odin raz.
static SANSKRIT_PROGRAM: OnceLock<Program<'static>> = OnceLock::new();

/// Vozvraszczajet sobranuju programmu sanskritskih pravilov; jesli nabor sja nje sobirajet,
/// vozvraszczajet pustuju programmu.
fn sanskrit_program() -> &'static Program<'static> {
    SANSKRIT_PROGRAM.get_or_init(|| compile_or_empty(&SANSKRIT_LAWS))
}

/// Prisposobljajet sanskritskuju osnovu v zapisi `IAST` k rusinskomu jazyku po §12.3:
/// `-tva` → `-stvo`, `-tā` → `-ostj'`, `-am` → `-o`, `-a`/`-ā` → `-a`, i stavit znaki
/// citatnoj formy po obszczemu pravilu [`apply_citation_marks`] (`śūnyatā` → `szunjostj'`,
/// `dharma` → `darma`, `deva` pri `pos = "noun masc"` → `Djeva'`, `rājā` pri `pos = "noun masc"` → `Radzza'`).
///
/// **Stolknjenije s unasljedovanym slovom (§12.3).** Sanskrit i slavjanskije jazyki jesut
/// rodstvjenny (`dāna-` «dar» rjadom s unasljedovanym `dan-`). Sja funkcija vidit toljko odinu
/// osnovu i nje znajet slovarjego, potomu sama takoj provjerki nje djelajet. Pravilo ispolnjajet
/// kompiljator slovarjego `slovnik-compile` (funkcija `upsert_entry` v `compiler.rs`): kogda
/// sanskritskoje zaimstvovanije sloja `Layer3LearnedLoan` sovpadajet s unasljedovanym slavjanskim
/// slovom sloja `Layer1ProtoSlavic` ili `Layer2*`, kompiljator hranit unasljedovanyj sloj, jego
/// etimon i jego svjedjetjeljstvo.
pub fn adapt_sanskrit(lemma: &str, pos: &str) -> LoanAdaptation {
    let norm = normalize_sanskrit_iast(lemma);
    if !norm.chars().any(char::is_alphabetic) {
        return LoanAdaptation::unadaptable(
            lemma,
            "sa",
            "Sanskrit: unadaptable input (no supported letters)",
        );
    }
    let (adapted, mut steps) = step_program(sanskrit_program(), &norm);
    let ruthenian = finish(&adapted, pos, &mut steps);

    let rule_applied = if norm.ends_with("tva") || norm.ends_with("tvam") {
        "Sanskrit -tva -> -stvo (neut., II)"
    } else if norm.ends_with("tĀ") {
        "Sanskrit -tā -> -ostj' (fem., III)"
    } else if norm.ends_with("am") {
        "Sanskrit -am -> -o (neut., II)"
    } else if norm.ends_with('Ā') || norm.ends_with('a') {
        "Sanskrit -a/-ā -> -a (decl. I)"
    } else {
        "Sanskrit direct stem"
    };

    let (gender, declension) = infer_gender_declension(&ruthenian, pos);

    LoanAdaptation {
        source: lemma.to_owned(),
        source_lang: "sa".to_owned(),
        ruthenian,
        gender,
        declension,
        rule_applied: rule_applied.to_owned(),
        steps,
    }
}

// ---------------------------------------------------------------------------
// Modern / English / French / German IPA + orthographic adaptation (§12.3)
// ---------------------------------------------------------------------------

/// Ubirajet iz foneticzeskoj zapisi skobki i znaki, kotoryje nje jesut zvuki: udarjenije,
/// dolgotu, granicu slogogo, svjazku affrikaty, pridyhanije i znak mjagkosti.
fn strip_ipa_suprasegmentals(ipa: &str) -> String {
    let mut out = String::with_capacity(ipa.len());
    for c in ipa.trim().chars() {
        if matches!(
            c,
            '/' | '[' | ']' | 'ˈ' | 'ˌ' | 'ː' | 'ˑ' | '.' | '\u{0361}' | '\u{035C}' | 'ʰ' | 'ʲ'
        ) {
            continue;
        }
        out.push(c);
    }
    out
}

/// Pravila dlja novogo slojego (anglijskij, francuzskij, njemjeckij jazyk) po foneticzeskoj
/// zapisi istocznikogo (§12.3). Znaki v pravilah jesut znaki foneticzeskoj zapisi, a nje
/// rusinskije bukvy.
///
/// 1. affrikaty i soczetanija znakov;
/// 2. diftongi i glasnyje s `r`;
/// 3. soglasnyje;
/// 4. glasnyje;
/// 5. `e` po soglasnom, kotoryj imjejet mjagkuju paru, sja stanovit `je` (`mjetro`, `kompjutjer`);
/// 6. vnutrjennije mjetki sja stanovjat rusinskije bukvy;
/// 7. czistka pisjmogo: `j` mjezzdu szipjaszczim i glasnym sja ubirajet (§3.8, pravilo 2),
///    udvojenyj soglasnyj sja piszet odin raz.
///
/// Novyj sloj, v otliczije ot knizznoga sloja, piszet `je`.
const MODERN_IPA_LAWS: RuleSet<'static> = sound_laws! {
    classes {
        C_DBL = ["p", "b", "t", "d", "k", "g", "f", "v", "s", "z", "m", "n", "l", "r"];
    }
    rules {
        // 1. Affricates and multi-character IPA clusters
        ipa_tsh: "{[tʃ|ʧ]}" => "Č";
        ipa_dzh: "{[dʒ|ʤ]}" => "Đ";
        ipa_ts: "{[ts|ʦ]}" => "c";
        ipa_dz: "{[dz|ʣ]}" => "z";

        // 2. Diphthongs and rhotic vowels
        ipa_ju: "ju" => "J_u";
        ipa_je: "je" => "J_e";
        ipa_ja: "ja" => "J_a";
        ipa_ei: "{[eɪ|ɛɪ|ej]}" => "ej";
        ipa_ai: "{[aɪ|ɑɪ]}" => "aj";
        ipa_oi: "{[ɔɪ|oɪ]}" => "oj";
        ipa_au: "{[aʊ|ɑʊ]}" => "au";
        ipa_ou: "{[oʊ|əʊ|ow]}" => "o";
        ipa_rhotic_schwa: "{[ɚ|ɜr|ɜɹ|ər|əɹ]}" => "er";

        // 3. Consonants
        ipa_sh: "ʃ" => "Š";
        ipa_zh: "ʒ" => "Ž";
        ipa_theta: "θ" => "t";
        ipa_eth: "ð" => "d";
        ipa_velar_x: "{[x|χ|ç]}" => "h";
        ipa_ng: "ŋ" => "ng";
        ipa_ny: "ɲ" => "nj";
        ipa_r: "{[ɹ|ɾ|ɽ|ʁ|ʀ]}" => "r";
        ipa_l: "{[ɫ|ʎ]}" => "l";
        ipa_w: "w" => "v";
        ipa_g: "ɡ" => "g";

        // 4. Vowels
        ipa_a: "{[ɑ|ɒ|æ|ʌ|ɐ]}" => "a";
        ipa_e: "{[ɛ|ɜ]}" => "e";
        ipa_i: "{[ɪ|ʏ]}" => "i";
        ipa_o: "{[ɔ|ø|œ]}" => "o";
        ipa_u: "{[ʊ|y]}" => "u";
        ipa_schwa_final: "ə" => "a" / "" _ "$";
        ipa_schwa_medial: "ə" => "e";


        // One consonant stays of two, while each sound is still one sign: `zz` is `ʒ` later.
        ipa_double_c: "{c:C_DBL}{=c}" => "{c}";

        // 6. Render internal markers to Ruthenian ASCII
        ipa_render_ju: "J_u" => "ju";
        ipa_render_je: "J_e" => "je";
        ipa_render_ja: "J_a" => "ja";
        ipa_render_ch: "Č" => "cz";
        ipa_render_dz: "Đ" => "dzz";
        ipa_render_sh: "Š" => "sz";
        ipa_render_zh: "Ž" => "zz";

        // 7. Orthographic cleanup
        ipa_clean_hush_jv: "j" => "" / "{[szcz|cz|sz|zz]}" _ "{[a|e|i|o|u|y]}";
    }
};

/// Sobrana programma pravilov foneticzeskoj zapisi; ona sja sobirajet odin raz.
static MODERN_IPA_PROGRAM: OnceLock<Program<'static>> = OnceLock::new();

/// Vozvraszczajet sobranuju programmu pravilov foneticzeskoj zapisi; jesli nabor sja nje
/// sobirajet, vozvraszczajet pustuju programmu.
fn modern_ipa_program() -> &'static Program<'static> {
    MODERN_IPA_PROGRAM.get_or_init(|| compile_or_empty(&MODERN_IPA_LAWS))
}

/// Pravila dlja novogo slojego po napisaniju istocznikogo (§12.3). Oni sja primjenjajut, kogda
/// foneticzeskoj zapisi nje jest.
///
/// Italjanskoje `zz` → `c` (`pizza` → `pica`); `tsch`, `ch` → `cz`; `sch`, `sh` → `sz`;
/// `zh` → `zz`; `ph` → `f`; `qu` → `kv`; `th` → `t`; `x` → `ks`; `w` → `v`; `ck` → `k`;
/// `c` pjerjed `e`, `i`, `y` ostavajet `c`, inaczeje `k`; `pu` pjerjed `t` → `pju`; `e` po
/// soglasnom, kotoryj imjejet mjagkuju paru, → `je`; `y` → `i`; udvojenyj soglasnyj sja piszet odin
/// raz; `j` mjezzdu szipjaszczim i glasnym sja ubirajet (§3.8, pravilo 2).
const MODERN_ORTHO_LAWS: RuleSet<'static> = sound_laws! {
    classes {
        C_DBL = ["p", "b", "t", "d", "k", "g", "f", "v", "s", "z", "m", "n", "l", "r"];
        V_FRONT = ["e", "i", "y"];
    }
    rules {
        mo_zz_it: "zz" => "Ć";
        mo_tsch: "tsch" => "cz";
        mo_sch: "sch" => "sz";
        mo_ch: "ch" => "cz";
        mo_sh: "sh" => "sz";
        mo_zh: "zh" => "Ž";
        mo_ph: "ph" => "f";
        mo_qu: "qu" => "kv";
        mo_th: "th" => "t";
        mo_x: "x" => "ks";
        mo_w: "w" => "v";
        mo_ck: "ck" => "k";
        mo_c_front: "c" => "c" / "" _ "{V_FRONT}";
        mo_c_hard: "c" => "k" unless "" _ "{V_FRONT}";
        mo_render_ts: "Ć" => "c";
        mo_u_after_p: "pu" => "pju" / "" _ "t";
        mo_y_to_i: "y" => "i";
        mo_double: "{c:C_DBL}{=c}" => "{c}";
        mo_render_zh: "Ž" => "zz";
        mo_clean_hush_jv: "j" => "" / "{[szcz|cz|sz|zz]}" _ "{[a|e|i|o|u|y]}";
    }
};

/// Sobrana programma pravilov napisanijego; ona sja sobirajet odin raz.
static MODERN_ORTHO_PROGRAM: OnceLock<Program<'static>> = OnceLock::new();

/// Vozvraszczajet sobranuju programmu pravilov napisanijego; jesli nabor sja nje sobirajet,
/// vozvraszczajet pustuju programmu.
fn modern_ortho_program() -> &'static Program<'static> {
    MODERN_ORTHO_PROGRAM.get_or_init(|| compile_or_empty(&MODERN_ORTHO_LAWS))
}

/// Njemeckije zakony po napisaniju: `z` jest `c`, `s` pjerjed glasnym jest `z`, `ei` jest `aj`,
/// `eu` jest `oj`, `v` jest `f`, `sp-` i `st-` jesut `szp-` i `szt-`, a `h` po glasnom toljko
/// oznaczajet dolgotu. Glasnyje sovpadajut s zakonami foneticzeskoj zapisi.
const GERMAN_LAWS: RuleSet<'static> = sound_laws! {
    classes {
        V = ["a", "e", "i", "o", "u", "y", "ä", "ö", "ü"];
        CONS = ["b", "c", "d", "f", "g", "k", "l", "m", "n", "p", "r", "s", "t", "v", "w", "z"];
        PAIRED = ["b", "p", "t", "d", "k", "g", "f", "v", "s", "z", "m", "n", "l", "r"];
    }
    rules {
        de_tion: "tion" => "cion";
        de_ismus: "ismus" => "ism" / "" _ "$";
        de_tsch: "tsch" => "Č";
        de_sch: "sch" => "Š";
        de_chs: "chs" => "ks";
        de_ch: "ch" => "X";
        de_ph: "ph" => "f";
        de_th: "th" => "t";
        de_sharp_s: "{[ß|ss]}" => "S";
        de_st: "s" => "Š" / "^" _ "{[t|p]}";
        de_voiced_s: "s" => "Z" / "^" _ "{V}";
        de_voiced_s_medial: "s" => "Z" / "{V}" _ "{V}";
        de_z: "{[tz|zz|z]}" => "C";
        de_ck: "ck" => "k";
        de_qu: "qu" => "kw";
        de_c: "c" => "k";
        de_x: "x" => "ks";
        de_long_h: "h" => "" / "{V}" _ "{CONS}";
        de_long_h_final: "h" => "" / "{V}" _ "$";
        de_long_h_schwa: "h" => "" / "{V}" _ "e";
        de_ie_final: "ie" => "ija" / "{CONS}" _ "$";
        de_ie: "ie" => "i";
        de_ei: "{[ei|ai|ey|ay]}" => "aj";
        de_eu: "{[eu|äu]}" => "oj";
        de_double_vowel: "{v:V}{=v}" => "{v}";
        de_a_umlaut: "ä" => "e";
        de_o_umlaut: "ö" => "o";
        de_u_umlaut: "ü" => "u";
        de_y: "y" => "i";
        de_v: "v" => "f";
        de_w: "w" => "v";
        de_schwa_final: "e" => "a" / "" _ "$";
        de_double: "{c:PAIRED}{=c}" => "{c}";
        de_render_x: "X" => "h";
        de_render_s: "S" => "s";
        de_render_z: "Z" => "z";
        de_render_c: "C" => "c";
        de_render_ch: "Č" => "cz";
        de_render_sh: "Š" => "sz";
    }
};

/// Prisposobljajet njemeckoje slovo po napisaniju. Glagol tjerjajet `-en` i poluczajet `-ovatj`
/// (`-ieren` → `-irovatj`), prilagatjeljnoje poluczajet dolgu formu (`-isch` → `-iknyj`).
///
/// ```
/// use slovnik_phonology::adapt_german;
/// for (german, pos, ruthenian) in [
///     ("Zeitgeist", "noun", "cajtgajst"),
///     ("Straße", "noun", "sztrasa"),
///     ("Philosophie", "noun", "filozofija"),
///     ("studieren", "verb", "sztudirovatj"),
///     ("logisch", "adj", "logiknyj"),
/// ] {
///     assert_eq!(adapt_german(german, pos).ruthenian, ruthenian);
/// }
/// ```
pub fn adapt_german(lemma: &str, pos: &str) -> LoanAdaptation {
    static PROGRAM: OnceLock<Program<'static>> = OnceLock::new();
    let spelling = crate::compose_nfd(lemma.trim()).to_lowercase();
    let verb = pos == "verb";
    let adjective = matches!(pos, "adj" | "adjective");
    let (stem, suffix) = if verb {
        match spelling.strip_suffix("ieren") {
            Some(stem) => (stem, "irovatj"),
            None => {
                let stem = spelling.strip_suffix("en").or(spelling.strip_suffix('n'));
                (stem.unwrap_or(&spelling), "ovatj")
            }
        }
    } else if adjective {
        match spelling.strip_suffix("isch") {
            Some(stem) => (stem, "iknyj"),
            None if spelling.ends_with('n') => (spelling.as_str(), "yj"),
            None => (spelling.as_str(), "nyj"),
        }
    } else {
        (spelling.as_str(), "")
    };
    let program = PROGRAM.get_or_init(|| compile_or_empty(&GERMAN_LAWS));
    let (stem, mut steps) = step_program(program, stem);
    let sanitized = sanitize_ruthenian_ascii(&stem);
    if !sanitized.chars().any(|c| c.is_ascii_alphabetic()) {
        return LoanAdaptation::unadaptable(lemma, "de", "German: unadaptable input");
    }
    let ruthenian = finish(
        &format!("{}{suffix}", before_front_jer(&sanitized, suffix)),
        pos,
        &mut steps,
    );
    if !suffix.is_empty() {
        steps.push(DerivationStep {
            rule: format!("de_{pos}_to_{suffix}"),
            before: stem,
            after: ruthenian.clone(),
        });
    }
    let (gender, declension) = infer_gender_declension(&ruthenian, pos);
    LoanAdaptation {
        source: lemma.to_owned(),
        source_lang: "de".to_owned(),
        ruthenian,
        gender,
        declension,
        rule_applied: "German spelling".to_owned(),
        steps,
    }
}

/// Anglijskoje njemoje `-e` po glasnom i odinom soglasnom toljko mjenjajet cztjenije: `database` →
/// `databas`, `interface` → `interfas`. `-ge` ostavajet, bo tam `e` oznaczajet zvuk `g`.
fn drop_silent_e(word: &str) -> Option<String> {
    let stem = word.strip_suffix('e')?;
    let mut end = stem.chars().rev();
    let (last, before) = (end.next()?, end.next()?);
    if !"aeiou".contains(before) || "aeioug".contains(last) {
        return None;
    }
    Some(match stem.strip_suffix('c') {
        Some(stem) => format!("{stem}s"),
        None => stem.to_owned(),
    })
}

/// Odin vhod dlja slova iz ljubogo jazyka: kod jazyka vybirajet jego zakony.
///
/// Slavjanskije jazyki prohodjat czerjez [`crate::slavic`], praslavjanskij czerjez
/// [`crate::derive_psl`], klasiczeskije jazyki i njemeckij czerjez svoji zakony, a inyje jazyki
/// czerjez [`adapt_modern_ipa`]. `None` znaczit, czto pisjmo slova nje imjejet zakonov.
pub fn adopt(
    lang: &str,
    word: &str,
    genitive: Option<&str>,
    ipa: Option<&str>,
    pos: &str,
) -> Option<LoanAdaptation> {
    let base = pos.split_whitespace().next().unwrap_or("noun");
    let native = |ruthenian: String, steps: Vec<DerivationStep>| {
        let ruthenian = apply_citation_marks(&ruthenian, pos);
        let (gender, declension) = infer_gender_declension(&ruthenian, pos);
        LoanAdaptation {
            source: word.to_owned(),
            source_lang: lang.to_owned(),
            ruthenian,
            gender,
            declension,
            rule_applied: "Slavic sound correspondences".to_owned(),
            steps,
        }
    };
    let adapted = match lang {
        "la" => adapt_latin(word, genitive, pos),
        "grc" | "el" => adapt_greek(word, pos),
        "sa" => adapt_sanskrit(word, pos),
        "de" => adapt_german(word, pos),
        "sla-pro" => {
            let trace = crate::derive_psl(&format!("*{}", word.trim_start_matches('*')));
            native(trace.output, trace.steps)
        }
        _ if crate::slavic::LANGUAGES.contains(&lang) => native(
            crate::slavic::lemma_ortho(lang, word, base),
            crate::slavic::steps(lang, word),
        ),
        _ if ipa.is_none() && word.chars().any(|c| c > '\u{024F}') => return None,
        _ => {
            match drop_silent_e(word).filter(|_| lang == "en" && ipa.is_none() && base != "verb") {
                Some(spoken) => {
                    let mut loan = adapt_modern_ipa("", &spoken, pos);
                    word.clone_into(&mut loan.source);
                    let step = DerivationStep {
                        rule: "en_silent_e".to_owned(),
                        before: word.to_owned(),
                        after: spoken,
                    };
                    loan.steps.insert(0, step);
                    loan
                }
                None => adapt_modern_ipa(ipa.unwrap_or_default(), word, pos),
            }
        }
    };
    (!adapted.ruthenian.is_empty()).then_some(adapted)
}

/// Ubirajet diakriticzeskije znaki nad bukvami novogo slovogo i pjerjevodit bukvy v strocznyje.
/// `ç` → `s`; `ß` → `ss`. Ostavljajet toljko bukvy `ASCII`, djefis i probjel.
fn strip_modern_spelling(spelling: &str) -> String {
    let composed = crate::compose_nfd(spelling.trim());
    let mut out = String::with_capacity(composed.len());
    for c in composed.chars() {
        if let Some(v) = fold_latin_vowel(c) {
            out.push(v);
        } else {
            match c {
                'ç' | 'Ç' => out.push('s'),
                'ß' => out.push_str("ss"),
                other if other.is_ascii_alphabetic() => out.push(other.to_ascii_lowercase()),
                other if other == '-' || other == ' ' => out.push(other),
                _ => {}
            }
        }
    }
    out
}

/// Soglasujet bjezudarnyj `ə` i slabyj `ɪ` foneticzeskoj zapisi s latinskim napisanijem tam,
/// gdje slavjanskije mjezzdunarodnyje slova hranjat pisjmjennyj glasnyj (naprimjer anglijskoje
/// `/kəmˈpjuːtər/` + `"computer"` → `kompjutjer`, `/ˈmɑːrkɪtɪŋ/` + `"marketing"` →
/// `markjeting`).
///
/// Naczaljnoje `kəm` pri napisaniji `com-` sja stanovit `kom`, a `kən` pri `con-` sja stanovit
/// `kon`. Konczenoje `ɪtɪŋ` pri napisaniji `-eting` sja stanovit `etɪŋ`.
fn refine_ipa_with_spelling(ipa_clean: &str, sp: &str) -> String {
    let mut s = ipa_clean.to_owned();
    // Initial /kəm-/ spelled `com-` -> `kom-` (internationalism prefix `com-`).
    if sp.starts_with("com") && s.starts_with("kəm") {
        s.replace_range(0.."kəm".len(), "kom");
    } else if sp.starts_with("con") && s.starts_with("kən") {
        s.replace_range(0.."kən".len(), "kon");
    }
    // Medial unstressed `/ɪtɪŋ/` spelled `-eting` -> `-eting` (`marketing` -> `markjeting`).
    if sp.ends_with("eting") && s.ends_with("ɪtɪŋ") {
        let start = s.len() - "ɪtɪŋ".len();
        s.replace_range(start.., "etɪŋ");
    }
    s
}

/// Proverjajet, okanczivajetsja li osnova soglasnoj bukvoj.
fn ends_in_consonant(stem: &str) -> bool {
    stem.ends_with(|c: char| c.is_ascii_alphabetic() && !"aeiouy".contains(c))
}

/// Rozpoznajet mjezzdunarodnyje glagoljnyje okonczanija (`-ize`, `-ify`, `-ate`).
fn international_verb(sp: &str) -> Option<(&str, &'static str)> {
    if sp.len() <= 4 {
        return None;
    }
    if let Some(stem) = sp.strip_suffix("ize").or_else(|| sp.strip_suffix("ise")) {
        Some((stem, "izovatj"))
    } else if let Some(stem) = sp.strip_suffix("ify") {
        Some((stem, "ifikovatj"))
    } else {
        sp.strip_suffix("ate")
            .filter(|stem| ends_in_consonant(stem))
            .map(|stem| (stem, "ovatj"))
    }
}

/// Rozpoznajet mjezzdunarodnyje okonczanija prilagatjeljnyh (`-ic`, `-al`, `-ous`, `-able`, `-ible`).
fn international_adjective(sp: &str) -> Option<(&str, &'static str)> {
    // Match -ical before -al and -ious before -ous.
    [
        ("ical", "iknyj", 5),
        ("ic", "iknyj", 4),
        ("al", "aljnyj", 4),
        ("ious", "oznyj", 5),
        ("ous", "oznyj", 5),
        ("able", "abiljnyj", 5),
        ("ible", "ibiljnyj", 5),
    ]
    .into_iter()
    .find_map(|(ending, suffix, min)| {
        sp.strip_suffix(ending)
            .filter(|_| sp.len() > min)
            .map(|stem| (stem, suffix))
    })
}

/// Prisposobljajet novoje zaimstvovanije (anglijskoje, francuzskoje, njemjeckoje, italjanskoje)
/// k rusinskomu jazyku v bukvah `ASCII`: zvukovyje pravila `sound-law` po foneticzeskoj zapisi
/// i pravila okonczanijego §12.3.
///
/// | Vid slovogo | Rusinskoje | Primjer |
/// |---|---|---|
/// | sja konczajet soglasnym | muzzskoj, II, bjez izmjenjenijego | `computer` → `kompjutjer` |
/// | sja konczajet na `-a` | zzenskij, I | `pizza` → `pica` |
/// | sja konczajet na `-o`, `-u`, `-i`, `-e` | srjednij, II, **sja sklonjajet** | `metro` → `mjetro`, `mjetrogo`, `mjetru` |
/// | `-tion` (francuzskoje, anglijskoje) | `-cija` | `station` → `stacija`, `nation` → `nacija` |
/// | `-ing` | `-ing`, muzzskoj | `marketing` → `markjeting` |
///
/// Trjetjaja stroka jest glavnaja: v rusinskom jazyci **nje jest njesklonjajemyh slovov**. Russkij
/// jazyk ostavljajet 1 193 zaimstvovanija bjez sklonjenijego; rusinskij jazyk sklonjajet
/// kazzdoje. Sje jest uporjadoczenije *dobavljenijem*: zaimstvovanije sja stanovit svoje slovo,
/// a nje stoit v karantini.
///
/// Jesli foneticzeskaja zapisj jest, sja primjenjajut pravila `MODERN_IPA_LAWS`. Jesli jeje nje
/// jest ili ona nje dajet ni odinoj bukvy, sja primjenjajut pravila napisanijego
/// `MODERN_ORTHO_LAWS`. Vybor jest odnoznacznyj.
///
/// Dlja `-tion` osnova prohodit latinskije pravila i poluczajet `-cija` bjez iskljuczenijev
/// (`station` → `stacija`, `nation` → `nacija`, `action` → `akcija`). Znaki citatnoj formy stavit
/// obszczeje pravilo [`apply_citation_marks`] (`hacker` pri `pos = "noun anim"` → `Hakjer`,
/// `pasha` pri `pos = "noun masc"` → `Pasza'`, `madam` pri `pos = "noun fem"` → `Madamj'`).
pub fn adapt_modern_ipa(ipa: &str, spelling: &str, pos: &str) -> LoanAdaptation {
    let sp = strip_modern_spelling(spelling);
    let ipa_clean = strip_ipa_suprasegmentals(ipa);

    let single_word = !spelling.trim().contains(char::is_whitespace)
        && (!sp.is_empty() || !ipa.trim().contains(char::is_whitespace));
    let verb = single_word && pos.trim().eq_ignore_ascii_case("verb");
    let adjective = single_word
        && (pos.trim().eq_ignore_ascii_case("adj") || pos.trim().eq_ignore_ascii_case("adjective"));
    let international = if verb {
        international_verb(&sp)
    } else if adjective {
        international_adjective(&sp)
    } else {
        sp.strip_suffix("tion")
            .filter(|stem| !stem.is_empty())
            .map(|stem| (stem, "cija"))
    };
    if let Some((stem, suffix)) = international {
        let (stem_p, _) = step_program(latin_program(), stem);
        let base = format!("{stem_p}{suffix}");
        let ruthenian = finish(&base, pos, &mut Vec::new());
        let steps = vec![DerivationStep {
            rule: if verb {
                format!("modern_verb_to_{suffix}")
            } else if adjective {
                format!("modern_adjective_to_{suffix}")
            } else {
                "modern_tion_to_cija".to_owned()
            },
            before: if ipa_clean.is_empty() {
                sp.clone()
            } else {
                ipa_clean
            },
            after: ruthenian.clone(),
        }];
        let (gender, declension) = infer_gender_declension(&ruthenian, pos);
        return LoanAdaptation {
            source: if spelling.is_empty() {
                ipa.to_owned()
            } else {
                spelling.to_owned()
            },
            source_lang: "modern".to_owned(),
            ruthenian,
            gender,
            declension,
            rule_applied: if verb {
                format!("Modern international verb -> -{suffix}")
            } else if adjective {
                format!("Modern international adjective -> -{suffix}")
            } else {
                "Modern -tion -> -cija (fem., I)".to_owned()
            },
            steps,
        };
    }

    let (raw_out, mut steps, via_ipa) = if !ipa_clean.is_empty() {
        let refined = refine_ipa_with_spelling(&ipa_clean, &sp);
        let (out, st) = step_program(modern_ipa_program(), &refined);
        let sanitized_ipa = sanitize_ruthenian_ascii(&out);
        if sanitized_ipa.chars().any(|c| c.is_ascii_alphabetic()) {
            (out, st, true)
        } else if sp.chars().any(|c| c.is_ascii_alphabetic()) {
            let (o_out, o_st) = step_program(modern_ortho_program(), &sp);
            (o_out, o_st, false)
        } else {
            (String::new(), Vec::new(), true)
        }
    } else {
        let (out, st) = step_program(modern_ortho_program(), &sp);
        (out, st, false)
    };

    let mut sanitized = sanitize_ruthenian_ascii(&raw_out);
    let source = if spelling.is_empty() { ipa } else { spelling };
    if !sanitized.chars().any(|c| c.is_ascii_alphabetic()) {
        return LoanAdaptation::unadaptable(
            source,
            "modern",
            "Modern: unadaptable input (no supported letters)",
        );
    }
    if verb && !sanitized.contains(' ') && !sanitized.ends_with("tj") && !sanitized.ends_with("ti")
    {
        let stem = sanitized
            .strip_suffix('e')
            .filter(|s| ends_in_consonant(s))
            .unwrap_or(&sanitized);
        let stem = stem.strip_suffix("ov").unwrap_or(stem);
        let after = format!("{stem}ovatj");
        steps.push(DerivationStep {
            rule: "modern_verb_to_ovatj".to_owned(),
            before: sanitized,
            after: after.clone(),
        });
        sanitized = after;
    } else if adjective
        && !sanitized.contains(' ')
        && !sanitized.ends_with("yj")
        && !sanitized.ends_with("ij")
    {
        let suffix = if sanitized.ends_with('n') {
            "yj"
        } else {
            "nyj"
        };
        let after = format!("{}{suffix}", before_front_jer(&sanitized, suffix));
        steps.push(DerivationStep {
            rule: format!("modern_adjective_to_{suffix}"),
            before: sanitized,
            after: after.clone(),
        });
        sanitized = after;
    }
    let ruthenian = finish(&sanitized, pos, &mut steps);
    let (gender, declension) = infer_gender_declension(&ruthenian, pos);
    let bare_lower = ruthenian.trim_end_matches('\'').to_ascii_lowercase();

    let mode = if via_ipa {
        "Modern IPA"
    } else {
        "Modern orthographic"
    };
    let rule_applied = if verb {
        "Modern verb -> infinitive".to_owned()
    } else if adjective {
        "Modern adjective -> long form".to_owned()
    } else if sp.ends_with("ing") || bare_lower.ends_with("ing") {
        format!("{mode} + -ing -> -ing (masc., II)")
    } else if ruthenian.ends_with("a'") {
        format!("{mode} + -a' -> masc., I")
    } else if ruthenian.ends_with("j'") {
        format!("{mode} + -j' -> fem., III")
    } else if bare_lower.ends_with('a') {
        format!("{mode} + -a -> fem., I")
    } else if matches!(
        bare_lower.as_bytes().last(),
        Some(b'o' | b'u' | b'i' | b'e')
    ) {
        format!("{mode} + -o/-u/-i/-e -> neut., II (declined)")
    } else {
        format!("{mode} -> consonant-final (masc., II)")
    };

    LoanAdaptation {
        source: source.to_owned(),
        source_lang: "modern".to_owned(),
        ruthenian,
        gender,
        declension,
        rule_applied,
        steps,
    }
}

#[cfg(test)]
mod tests {
    use super::{adapt_greek, adapt_latin, adapt_modern_ipa, adopt};

    #[test]
    fn a_case_ending_is_no_part_of_a_loan() {
        for (lang, word, expected) in [
            ("la", "centrum", "cjentr"),
            ("la", "aluminium", "aluminij"),
            ("la", "plebeius", "pljebjej"),
            ("la", "Iulius", "julij"),
            ("la", "vacuum", "vakuum"),
            ("la", "plus", "plus"),
            ("grc", "μέτρον", "mjetr"),
            ("grc", "Γεώργιος", "gjeorgij"),
            ("grc", "Ὀρφεύς", "orfjej"),
            // `-ων` is the stem, not an ending.
            ("grc", "ἄρχων", "arhon"),
            ("grc", "κολοφών", "kolofon"),
            ("grc", "Ζήνων", "zjenon"),
            ("grc", "κολοφ\u{1F7D}ν", "kolofon"),
            ("grc", "árkhōn", "arhon"),
            ("grc", "a\u{301}rkho\u{304}n", "arhon"),
            ("grc", "kolopho\u{304}\u{301}n", "kolofon"),
            ("grc", "métron", "mjetr"),
            ("grc", "Ἄρῑον", "arij"),
        ] {
            let loan = adopt(lang, word, None, None, "noun").unwrap();
            assert_eq!(loan.ruthenian, expected, "{word}");
        }
    }

    #[test]
    fn citation_endings_do_not_enter_the_stem() {
        for (lang, word, pos, expected) in [
            ("la", "fortis", "adj", "fort"),
            ("la", "verus", "adj", "vjer"),
            ("la", "bis", "adj", "bis"),
            ("la", "basis", "noun", "bazis"),
            ("en", "database", "noun", "databas"),
            ("en", "interface", "noun", "intjerfas"),
            ("en", "table", "noun", "tablje"),
            ("it", "base", "noun", "basje"),
        ] {
            let loan = adopt(lang, word, None, None, pos).unwrap();
            assert_eq!(
                (loan.ruthenian.as_str(), loan.source.as_str()),
                (expected, word)
            );
        }
    }

    /// `rh` jest odna bukva `ῥ`; `r` pjerjed `χ` jest drugoje, i jego `h` ostavajet.
    #[test]
    fn no_greek_letter_is_lost() {
        for (source, expected) in [
            ("μοναρχία", "monarhija"),
            ("monarkhia", "monarhija"),
            ("ἱεραρχία", "hierarhija"),
            ("ἀρχή", "arha"),
            ("ῥυθμός", "ritm"),
            ("rhythmos", "ritm"),
            ("χαρακτήρ", "haraktjer"),
            // Kazzdyj glasnyj ostajet, s kazzdym znakom v obojih pisjmjenah.
            ("Ἀρχιμήδης", "arhimjedjes"),
            ("Arkhimḗdēs", "arhimjedjes"),
            ("ὀλῐγᾰ́ρχης", "oligarhjes"),
            ("oligắrkhēs", "oligarhjes"),
            ("πολυφωνίᾱ", "polifonija"),
            ("polŭphōnĭ́ā", "polifonija"),
            ("σύμβολον", "simbol"),
            ("súmbolon", "simbol"),
            ("Εὐρώπη", "europa"),
            ("μουσική", "musika"),
            ("mousĭkḗ", "musika"),
            ("ἀπάθεια", "apatija"),
            ("εἴδωλον", "idol"),
            ("σπονδεῖος", "spondjej"),
            ("σημειωτικός", "sjemiotik"),
            // Gustoje pridyhanije jest `h`, v ljubom zapisi.
            ("ὕδρα", "hidra"),
            ("αἵρεσις", "hjerjesis"),
            ("ῠ̔ποκρῐτής", "hipokrit"),
            ("ἀρχή", "arha"),
            // `αι` jest `e`; `ϊ` i njemoje `ι` nje jesut jego czastj.
            ("χίμαιρα", "himjera"),
            ("ἔλαιον", "eljej"),
            ("Μαῖα", "maija"),
            ("Μάϊος", "maj"),
            ("ἀρχαϊκός", "arhaik"),
            ("ᾍδης", "hadjes"),
            ("Hāídēs", "hadjes"),
        ] {
            assert_eq!(adapt_greek(source, "noun").ruthenian, expected, "{source}");
        }
        assert_eq!(
            adapt_latin("monarchia", None, "noun").ruthenian,
            "monarhija"
        );
        assert_eq!(
            adapt_latin("rhetorica", None, "noun").ruthenian,
            "rjetorika"
        );
    }

    #[test]
    fn modern_verbs_take_productive_infinitives() {
        for (ipa, spelling, expected) in [
            ("ɒksɪdʒəneɪt", "oxygenate", "oksigjenovatj"),
            ("", "axiologize", "aksiologizovatj"),
            ("", "axiomatise", "aksiomatizovatj"),
            ("", "simplify", "simplifikovatj"),
            ("", "test", "tjestovatj"),
            ("tɛst", "test", "tjestovatj"),
            ("", "move", "movatj"),
            ("", "pisatj", "pisatj"),
            ("", "go out", "go out"),
        ] {
            let loan = adapt_modern_ipa(ipa, spelling, " Verb ");
            assert_eq!(loan.ruthenian, expected, "{spelling}");
            assert_eq!((loan.gender, loan.declension), (None, None));
        }
        assert_eq!(adapt_modern_ipa("", "test", "noun").ruthenian, "tjest");
    }

    #[test]
    fn modern_adjectives_take_long_endings_once() {
        for (ipa, spelling, expected) in [
            ("lɒdʒɪkəl", "Logical", "logiknyj"),
            ("", "atomic", "atomiknyj"),
            ("", "global", "globaljnyj"),
            ("", "curious", "kuroznyj"),
            ("", "famous", "famoznyj"),
            ("", "portable", "portabiljnyj"),
            ("", "visible", "visibiljnyj"),
            ("", "modern", "modjernyj"),
            ("", "valid", "validnyj"),
            ("fit", "", "fitnyj"),
            ("", "novij", "novij"),
            ("", "not valid", "not valid"),
            ("", "", ""),
        ] {
            for pos in ["adj", " Adjective "] {
                let loan = adapt_modern_ipa(ipa, spelling, pos);
                assert_eq!(loan.ruthenian, expected, "{spelling}");
                assert_eq!((loan.gender, loan.declension), (None, None));
            }
        }
    }
}
