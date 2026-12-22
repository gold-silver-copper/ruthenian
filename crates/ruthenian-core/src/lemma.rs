//! Cztjenije citatnoj formy: to, czto citatnaja forma nosit po §3.2, §3.7 i
//! §2.1.
//!
//! Zakon 3: **vyvodi sostojanije; nikogda jego nje hrani.** Sjej modulj djelajet
//! tot zakon ljgokim: rozbor sja vyczisljajet zanovo pri kazzdom vyzovi iz
//! odnoj citatnoj formy i nikogda sja nje hranit v strukturi. Potomu nje
//! suszczestvujet polje, kotoroje by otstalo ot slova.
//!
//! Niczto tu nje jest otkryto. Vhodnyje funkcijy pakjeta prinimajut citatnuju
//! formu kak `&str`, i vyzyvajuszczij nikogda nje vidit ni `Declension`, ni
//! `Option`. Potomu provjerka 4 (`no_option_no_result`) jest istinna dlja
//! otkrytogo `API` po postrojeniju.
//!
//! # Tri sklonjenija (§3.2)
//!
//! Rusinskij jazyk imjejet tri sklonjenija, a nje osmj, kak russkij. Russkije
//! klasy osnov — na zadnjejazycznyj soglasnyj, na szipjaszczij, na `c` i na
//! glasnyj — **nje jesut otdjeljnyje sklonjenija**. To jesut tje zze
//! okonczanija s avtomaticzeskimi pravilami pisjmogo (§3.8).
//!
//! | Sklonjenije | Sostav | Primjer |
//! |---|---|---|
//! | **I** | suszczestvitjeljnyje na `-a`, ljubogo rodogo | `zzena`, `zjemlja`, `sluga'` (muzzskoj rod) |
//! | **II** | muzzskoj i srjednij rod | `dom`, `konj`, `okno`, `polje` |
//! | **III** | zzenskij rod na soglasnyj | `notczj'`, `kostj'` |
//!
//! Kazzdoje sklonjenije imjejet **tvjerdyj** i **mjagkij** variant, i mjagkij nje
//! jest vtoroj nabor okonczanijev. On jest **`j` + tvjerdoje okonczanije, i `o`
//! sja piszet `e` po `j`**:
//!
//! ```text
//! ""      -> j        ogo -> jego     oj -> jej      y -> jy
//! a       -> ja       om  -> jem      i  -> ji       ov -> jev
//! u       -> ju       oma -> jema     o  -> je       am -> jam
//! ```
//!
//! To jest odno djejstvije dlja kazzdoj jaczejki kazzdogo sklonjenijego,
//! kotoroje imjejet mjagkij variant. Zvatjeljnyj padjezz jedinstvjennogo czislogo
//! jest jedinstvjennoje iskljuczenije, i §3.1 jega nazyvajet: `konju` i
//! `zjemljo`; pravilo jih nje davajet.
//!
//! Czastj pro `o` i `e` nje jest novoje pravilo, a pravilo §2.2: `jo` sja
//! piszet `je` vsjudu, kdje za jim nje stojit tvjerdyj soglasnyj, kotoryj
//! trjebujet `o`; ni odno okonczanije takogo soglasnogo nje imjejet.
//!
//! Pravilo nje trogajet `-jy`. `jy` i `ji` sja proiznosjat odinakovo:
//! slavjanskije jazyki nje imjejut mjagkogo soglasnogo pjerjed zadnym glasnym,
//! i potomu russkij jazyk piszet `и` po mjagkom soglasnom. Roditjeljnyj padjezz
//! `zjemljy` i datjeljnyj `zjemlji` sja rozliczajetje na pisjmi, a nje v
//! rjeczi. **Tak jest zadumano.** Rusinskij jazyk piszet morfologiju i
//! ostavljajet slijanija czitatjelju. Tot zze vybor djelajet §2.5 dlja
//! konczenogo ogluszenijego i §3.9 dlja njeizmjennyh osnovov. Mjagkoje
//! sklonjenije, kotoroje by pisalo to, czto sja govorit, by utratilo
//! rozliczije padjezzov, kotoroje tvjerdoje sklonjenije hranit.
//!
//! Okonczanija i jih mjagkij rjad primjenjajet `noun.rs`; sjej modulj toljko
//! czitajet, kotoroje sklonjenije i kotoryj variant slovo imjejet.
//!
//! # Oduszevljennostj i boljszaja bukva (§3.7)
//!
//! **Oduszevljennyje** suszczestvitjeljnyje prinimajut v vinitjeljnom padjezzi
//! kosvjennuju formu; njeoduszevljennyje prinimajut imjenitjeljnuju. To jest
//! unasljedovano, obszczeslavjanskoje, nosit smysl, i sohranjeno v
//! unasljedovanom objemi, kotoryj zavisit ot czisla.
//!
//! V **mnozzestvjennom** czisli to pravilo ohvatyvajet kazzdoje
//! oduszevljennoje suszczestvitjeljnoje kazzdogo rodogo. V **jedinstvjennom**
//! czisli ono prinadljezzajet toljko muzzskomu rodu sklonjenijego II.
//! Sklonjenije I hranit svoj vinitjeljnyj padjezz (`vizzu slugu`, §3.5).
//! Sklonjenije III sljedujet drugim slovam zzenskogo rodogo (`vizzu myszj`, kak
//! russkoje `вижу мышь`). Srjednij rod hranit svoj imjenitjeljnyj padjezz
//! (`vizzu czudoviszcze`). Ni odin slavjanskij jazyk nje govorit inacze.
//! Prilagatjeljnoje imjejet odin stolbjec mnozzestvjennogo czislogo i odin
//! srjednij rod jedinstvjennogo, potomu nje bylo by vozmozzno soglasovatj jego
//! s suszczestvitjeljnym, kotoroje by otstupilo.
//!
//! Oduszevljennostj sja nje vyvodit iz vida slova: `dom` i `drug` jestje
//! odinakova po formi i sja rozliczajetje toljko tjem, czto ona oznaczajetje.
//! Potomu citatnaja forma **ju oznaczajet boljszoj pjervoj bukvoj** (§2.1):
//! `Drug` jest oduszevljen, `drug` nje jest. Vyvod sklonjenijego jest vsjegda
//! napisan malymi bukvami: `Drug` v imjenitjeljnom padjezzi jest `drug`, i
//! tekst, kotoryj trjebujet boljszoj bukvy, stavit ju potom.
//!
//! Kotoraja kosvjennaja forma? Na tot vopros rusinskij jazyk dolzzen
//! otvjetitj, a drugije slavjanskije jazyki nje dolzzny, potomu czto rusinskij
//! jazyk jest rozdjelil roditjeljnyj padjezz i otlozznyj (§3.1):
//!
//! | | jedinstvjennoje czislo | mnozzestvjennoje czislo |
//! |---|---|---|
//! | vinitjeljnyj padjezz oduszevljennogo slova = | **otlozznyj** | **roditjeljnyj** |
//!
//! ```text
//! dom   → vizzu dom       njeoduszevljennoje, jed. czislo: vin = imjen
//! Konj  → vizzu konja     oduszevljennoje, jed. czislo:    vin = OTL, konjego jest roditjeljnyj
//! dom   → vizzu domy      njeoduszevljennoje, mn. czislo:  vin = imjen
//! Drug  → vizzu drugov    oduszevljennoje, mn. czislo:     vin = rod
//! ```
//!
//! **Poczemu jedinstvjennoje czislo prinimajet otlozznyj padjezz.**
//! Konstrukcija jest unasljedovana: starocjerkovnoslavjanskij jazyk ju stroit s
//! `raba`, i kazzdyj slavjanskij jazyk poljzujet sja toj formoj na `-a`. No
//! `-a` prodolzzajet praindojevropjejskoje `*-ōd`, a to jest **otlozznyj**
//! padjezz — v tom jest cjelyj dovod §3.1. Kogda rusinskij jazyk vozvraszczajet
//! dvoma okonczanijema jih pjervyje nazvanija, vinitjeljnyj padjezz
//! oduszevljennogo slova sljedujet *formi*, na kotoroj on jest postrojen, a nje
//! nazvaniju, kotoroje jej tradicija jest dala potom. `konjego` by byla forma,
//! kotoroj ni odin slavjanskij jazyk tu nikogda nje jest imjel.
//!
//! Mnozzestvjennoje czislo togo voprosogo nje stavit: otlozznyj padjezz i
//! datjeljnyj tam sovpadajetje (§3.1), potomu svobodnaja kosvjennaja forma jest
//! roditjeljnaja, i `drugov` jest to, czto davajet paradigma.

use crate::grammar::{Animacy, Gender};

/// Prostyje glasnyje (§2.3). Jotovanyj rjad `ja je jo ju` jest `j` + glasnyj,
/// potomu jih glasnyj jest vtoroj znak, i sjej spisok jest poln.
const VOWELS: [char; 6] = ['a', 'e', 'i', 'o', 'u', 'y'];

/// Jest li to rusinskoje *slovo*, a nje toljko stroka, kotoruju alfavit
/// tjerpit?
///
/// `Ruthenian::parse` ohranjajet alfavit i namjerjenno propuskajet znaki,
/// kotoryje nje imjejut znaczenijego v svjaznom teksti — punktuaciju, probjely,
/// cifry. Citatnaja forma nje jest svjaznyj tekst, i dlja jej pravilo jest
/// strozze: toljko bukvy i rozdjelitjelj, i **hotja by odin glasnyj**, potomu
/// czto kazzdyj rusinskij slog imjejet glasnyj (§2.5).
///
/// Bjez provjerki glasnogo `noun("!", ..)` vozvraszczajet `"!"` — otvjet,
/// pohozzij na pravdu, na vopros, kotoryj nikogda nje jest byl slovo. Zakon 4
/// trjebujet, cztoby kazzdaja funkcija byla polna, a nje cztoby ona djelala
/// vid, czto stroka bjez slova sja sklonjajet.
fn is_word(bare: &str) -> bool {
    !bare.is_empty()
        && bare.chars().all(|c| c.is_ascii_alphabetic() || c == '\'')
        && bare
            .chars()
            .any(|c| VOWELS.contains(&c.to_ascii_lowercase()))
}

/// Tri sklonjenija §3.2. Oni sja vyvodjat iz citatnoj formy i nikogda sja nje
/// zadavajut.
///
/// Oni jesut nazvany tak, kak jih nazyvajet §3.2, rimskimi ciframi. To stoit
/// odnogo iskljuczenijego iz provjerki `clippy`: jesli by `III` stalo `Three`,
/// kazzdaja ssylka tu by nje sovpadala s kazzdoj ssylkoj v §3.2–§3.6.
#[allow(clippy::upper_case_acronyms)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Declension {
    /// Suszczestvitjeljnyje na `-a`, ljubogo rodogo: `zzena`, `zjemlja`, `sluga'`.
    I,
    /// Muzzskoj i srjednij rod: `dom`, `konj`, `okno`, `polje`.
    II,
    /// Zzenskij rod na soglasnyj: `notczj'`, `kostj'`.
    III,
}

/// Citatnaja forma, proczitana.
///
/// Ona suszczestvujet toljko v odnom vyzovi. Kazzdoje polje jest *funkcija* ot
/// [`Nominal::stem`] i ot pjervonaczaljnoga napisanija. Struktura suszczestvujet,
/// cztoby jih nje vyczisljatj czetyrje razy v odnoj jaczejci paradigmy, a nje
/// cztoby jih pomnitj.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Nominal {
    /// Osnova: citatnaja forma bjez okonczanijego imjenitjeljnogo padjezzogo,
    /// malymi bukvami.
    ///
    /// §2.5 djelajet ju njeizmjennoj v cjeloj paradigmi — bjeglyj glasnyj nje
    /// suszczestvujet — potomu ona sja vyczisljajet odin raz i boljsze sja nje
    /// pjerjesmatrivajet.
    ///
    /// **Bjeglyj glasnyj jest ustranjen cjelikom** (§3.9), nje toljko v roditjeljnom
    /// padjezzi mnozzestvjennogo czislogo. Dva fakta jestje sdjelala polnoje
    /// ustranjenije ljgokim. Pjervyj: roditjeljnyj padjezz mnozzestvjennogo
    /// czislogo jest vsjudu `-ov`, potomu okruzzenije s nuljevym okonczanijem,
    /// kotoroje jest davalo `okno` → `okon`, v paradigmi boljsze nje suszczestvujet.
    /// Vtoryj: czeredovanije, kotoroje sja ostavajet v drugih mjestah (`son`/`sna`,
    /// `otjec`/`otca`), nje jest prjedskazujemo po vidu slova. `son` czeredujet, a
    /// `nos` nje czeredujet, i bjez etimologijy jih niczto nje rozliczajet; slovarj
    /// takoj etimologijy dlja boljszinstvogo slovov nje imjejet (§12.2).
    ///
    /// Potomu rusinskij jazyk imjejet njeizmjennyje osnovy: `son`, `sona`, `sonu`,
    /// `sonom`; `otjec`, `otjeca`, `otjecu`. To jest uporjadoczenije czerjez
    /// ustranjenije, kak otkaz ot podvizznoga udarjenija i ot raznosklonjajemym
    /// slovam. Osnova sja czitajet prjamo iz citatnoj formy kazzdogo
    /// suszczestvitjeljnogo: niczego nje jest nudzzno vosstanavlivatj iz kosvjennoj
    /// formy, i ni odna statja slovarjego nje trjebujet pomjetki o bjeglom glasnom.
    pub stem: String,
    /// Rod, po kotoromu sja s slovom soglasujut drugije slova.
    ///
    /// Rod nje vsjegda sljedujet sklonjeniju. `sluga'`, `vojevoda'`, `junosza'`
    /// jesut slova muzzskogo rodogo na `-a` (§3.5): **forma sljedujet sklonjeniju,
    /// soglasovanije sljedujet rodu** — `moj sluga'`, no `vizzu slugu`, `o sluzi`.
    pub gender: Gender,
    /// Sklonjenije, to jest nabor okonczanijev (§3.2).
    pub declension: Declension,
    /// Mjagkij variant: citatnaja forma sja konczajet na `j`, `ja`, `je`, na
    /// `-e` poslje szipjaszczogo (`czudoviszcze`, gdje pravilo 2 iz §3.8
    /// zaprjeszczajet pisatj `j`), ili na glasnyj zaimstvovanijego `-i`, `-u`,
    /// `-e` (§12.3: `taksi`, `kenguru`, `kafe`). Sklonjenije III togo
    /// rozliczijego nje imjejet, i tam polje jest `false`.
    pub soft: bool,
    /// Golaja osnova v imjenitjeljnom, zvatjeljnom i vinitjeljnom padjezzi
    /// jedinstvjennogo czislogo.
    ///
    /// To polje jest `true` toljko dlja zaimstvovanijev srjednogo rodogo na
    /// `-i`, `-u` i inoje `-e` (§12.3: `taksi`, `kenguru`, `kafe`), kotoryje
    /// hranjat svoj konczenyj glasnyj v citatnoj formi, a v ostaljnyh jaczejkah
    /// prinimajut mjagkije okonczanija vtorogo sklonjenijego (`taksijego`,
    /// `taksija`, `taksiju`).
    pub bare_nom: bool,
    /// Slovo muzzskogo rodogo na `-o` ili `-je` so znakom: `Batko'`. Ono sja sklonjajet kak `dom`,
    /// no hranit svoj glasnyj v imjenitjeljnom padjezzi jedinstvjennogo czislogo.
    pub vowel_nom: bool,
    /// Slovo jest oduszevljeno togda i toljko togda, kogda pjervaja bukva citatnoj
    /// formy jest boljszaja (§3.7).
    pub animacy: Animacy,
}

impl Nominal {
    /// Czitajet citatnuju formu suszczestvitjeljnogo ili vozvraszczajet `None`,
    /// jesli stroka nje jest citatnaja forma.
    ///
    /// `None` znaczit, czto stroka sovsjem nje jest citatnaja forma: alfavit jeje
    /// nje czitajet, ona jest pusta, ili ona jest toljko okonczanije. `None`
    /// nikogda nje znaczit *citatnaja forma, klasa kotoroj nje jest bylo vozmozzno
    /// rjeszitj*, potomu czto tablica §3.2 jest polna dlja praviljno postrojenyh
    /// citatnyh formov: kazzdoje okonczanije rjeszajet svoju stroku, i konczenyj
    /// `'` davajet odin bit, kotoryj dvje stroki ostavljajetje otkrytym.
    ///
    /// # Sklonjenije, tvjerdostj i rod sja czitajut iz citatnoj formy
    ///
    /// Niczego o klasi suszczestvitjeljnogo nje jest nudzzno soobszczatj otdjeljno:
    ///
    /// | Citatnaja forma sja konczajet na | Rod | Sklonjenije | Tvjerdostj |
    /// |---|---|---|---|
    /// | `-a` | zzenskij | I | tvjerdoje |
    /// | `-ja` | zzenskij | I | mjagkoje |
    /// | `-o` | srjednij | II | tvjerdoje |
    /// | `-je`, ili `-e` poslje `cz sz zz szcz` | srjednij | II | mjagkoje |
    /// | `-i`, `-u`, ili inoje `-e` (§12.3) | srjednij | II | mjagkoje (golaja osnova v im./zv./vin. jed. cz.) |
    /// | `-j` | **muzzskoj** | II | mjagkoje |
    /// | `-j` **+ `'`** | **zzenskij** | III | — |
    /// | `-a` **+ `'`** | **muzzskoj** | I | tvjerdoje |
    /// | `-ja` **+ `'`** | **muzzskoj** | I | mjagkoje |
    /// | `-o`, `-e`, `-i`, `-u` **+ `'`** | **muzzskoj** | II | kak bjez znakogo |
    /// | ljuboj drugoj soglasnyj | muzzskoj | II | tvjerdoje |
    ///
    /// `konj` i `notczj'` jestje para, kotoraja djelajet znak citaty nudzznym: oba
    /// slova sja konczajetje na `j`, i niczto drugoje nje rozliczajet mjagkogo
    /// slovogo muzzskogo rodogo iz sklonjenija II ot slova zzenskogo rodogo iz
    /// sklonjenija III. V drugih mjestah rjeszajet okonczanije: mjagkoje sklonjenije
    /// imjejut formy na `j`, `ja`, `je`, formy srjednogo rodogo na `-e` poslje
    /// szipjaszczogo (`czudoviszcze`, `lozze`, `pljetcze`, gdje pravilo 2 iz §3.8
    /// zaprjeszczajet pisatj `j`) i zaimstvovanija na `-i`, `-u`, `-e`.
    ///
    /// Odin znak jest dostatoczen, potomu czto kazzdaja dvusmysljennostj jest
    /// **dvoiczna** (§2.1). Slovo na `-j` jest muzzskogo ili zzenskogo rodogo,
    /// potomu czto ni odno slovo srjednogo rodogo sja nje konczajet na `j`. Slovo
    /// na glasnyj jest togo rodogo, kotoryj prjedskazyvajet okonczanije, ili
    /// muzzskogo: `sluga'`, `Batko'`, `Guru'`. Znak vsjegda govorit odno i to zze:
    /// **okonczanije prjedskazyvajet njevjernyj rod**. Po soglasnom kromje `j` on
    /// nje imjejet zakonnogo upotrjebljenijego: tam rod jest vsjegda muzzskoj.
    ///
    /// **Zaimstvovanija na glasnyj (§12.3).** Slovo na `-o` (`mjetro`, `kino`)
    /// sja sklonjajet kak `okno` (`mjetrogo`, `mjetru`). Slovo na `-i`, `-u` ili
    /// na `-e` nje poslje `j` i nje poslje szipjaszczogo (`taksi`, `kenguru`,
    /// `kafe`) jest **srjednogo rodogo, vtorogo sklonjenijego**, i sja sklonjajet
    /// kak mjagkaja osnova na glasnyj (sravni `nacija` v §3.5): citatnaja forma
    /// jest cjela osnova i ostavajet sja golaja v imjenitjeljnom, zvatjeljnom i
    /// vinitjeljnom padjezzi jedinstvjennogo czislogo (`taksi`, `kenguru`,
    /// `kafe`), a v ostaljnyh jaczejkah prinimajet mjagkije okonczanija s `j`
    /// (`taksijego`, `taksija`, `taksiju`, `taksijem`, `taksiji`, `taksijev`;
    /// `kengurujego`, `kenguruju`, `kengurujev`). Tak `j` rozdjeljajet dva
    /// glasnaja i nje davajet formov tipa `*kenguruu` ili `*taksii`.
    ///
    /// **Odina osnova (§3.9).** Imjenitjeljnyj padjezz, jegozze okonczanije prjedskazyvajet
    /// njevjernyj rod, sja strojit snova iz osnovy roditjeljnogo padjezzogo: `*imę`, `*imene`
    /// davajet `imjeno`; `*telę`, `*telęte` `tjeljato`; `*mati`, `*matere` `matjerj'`;
    /// `*pustyni`, `*pustyňę` `pustynja`; `*kory`, `*korene` `korjenj`. Potomu osnova jest odina v
    /// cjeloj paradigmi i v kazzdom proizvodnom slovi: `imjeno`, `imjena`, `imjenovatj`. Slovo,
    /// jegozze rod okonczanije uzze pokazyvajet, sja nje mjenjajet: `slovo`, `njebo`.
    pub(crate) fn read(word: &str) -> Option<Self> {
        let parsed = ruthenian_orthography::Ruthenian::parse(word).ok()?;
        let marked = parsed.is_marked();
        let bare = parsed.word();
        if !is_word(bare) {
            return None;
        }

        // §3.7: a capital first letter marks an animate noun. Read before
        // folding, because the fold is what makes the output lowercase.
        let animacy = match bare.chars().next()?.is_uppercase() {
            true => Animacy::Animate,
            false => Animacy::Inanimate,
        };
        let lower = bare.to_lowercase();

        // §3.2's table, in its own order. Each arm names the ending it matches,
        // and the `marked` arms come first because the mark is what overrides
        // the prediction the ending would otherwise make.
        let (cut, gender, declension, soft, bare_nom) = if marked && lower.ends_with("ja") {
            // A marked `-ja`: masculine of declension I, soft (e.g. `djadja'`, `sudja'`).
            (2, Gender::Masculine, Declension::I, true, false)
        } else if marked && lower.ends_with('a') {
            // `sluga'`, `junosza'` — masculine in agreement, declension I in form (§3.5).
            (1, Gender::Masculine, Declension::I, false, false)
        } else if marked && lower.ends_with('j') {
            // `notczj'` — feminine, declension III. The pair with `konj` is what
            // makes the mark necessary: both end in `j` and nothing else tells
            // a soft masculine II from a feminine III.
            (1, Gender::Feminine, Declension::III, false, false)
        } else if marked && lower.ends_with(['o', 'e', 'i', 'u']) {
            // `Batko'`, `Guru'`: the vowel says neuter, the mark says masculine.
            // The noun declines as a masculine and keeps its cited vowel.
            let plain = Self::read(bare)?;
            return Some(Self {
                gender: Gender::Masculine,
                vowel_nom: !plain.bare_nom,
                ..plain
            });
        } else if lower.ends_with("ja") {
            (2, Gender::Feminine, Declension::I, true, false)
        } else if lower.ends_with('a') {
            (1, Gender::Feminine, Declension::I, false, false)
        } else if lower.ends_with("je") {
            (2, Gender::Neuter, Declension::II, true, false)
        } else if lower
            .strip_suffix('e')
            .is_some_and(crate::spelling::ends_with_hushing)
        {
            // Soft neuter of declension II on a hushing stem (`czudoviszcze`,
            // `pljetcze`, `lozze`): §3.8 rule 2 forbids writing `j` after
            // `zz sz cz szcz` before a vowel, so the citation form ends in `-e`.
            (1, Gender::Neuter, Declension::II, true, false)
        } else if lower.ends_with('o') {
            (1, Gender::Neuter, Declension::II, false, false)
        } else if lower.ends_with('i') || lower.ends_with('u') || lower.ends_with('e') {
            // §12.3: vowel-final loans in `-i`, `-u`, or bare `-e` (`taksi`,
            // `kenguru`, `kafe`) are neuter of declension II and declined with
            // soft endings (the `j` separates the stem vowel from the ending
            // vowel), keeping the bare stem in nom/voc/acc singular.
            if lower.len() <= 1 {
                return None;
            }
            (0, Gender::Neuter, Declension::II, true, true)
        } else if lower.ends_with('j') {
            (1, Gender::Masculine, Declension::II, true, false)
        } else {
            // Any other consonant: masculine, II, hard.
            (0, Gender::Masculine, Declension::II, false, false)
        };

        let stem = lower[..lower.len() - cut].to_string();
        if stem.is_empty() {
            return None;
        }
        Some(Self {
            stem,
            gender,
            declension,
            soft,
            bare_nom,
            vowel_nom: false,
            animacy,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(w: &str) -> Nominal {
        Nominal::read(w).expect("a well-formed lemma")
    }

    #[test]
    fn declension_and_gender_come_from_the_ending() {
        // §3.2's table, row by row.
        let dom = read("dom");
        assert_eq!(dom.stem, "dom");
        assert_eq!(dom.gender, Gender::Masculine);
        assert_eq!(dom.declension, Declension::II);
        assert!(!dom.soft);

        let konj = read("konj");
        assert_eq!(konj.stem, "kon");
        assert_eq!(konj.gender, Gender::Masculine);
        assert!(konj.soft, "a citation form in `j` is soft");

        let okno = read("okno");
        assert_eq!(okno.stem, "okn");
        assert_eq!(okno.gender, Gender::Neuter);

        let polje = read("polje");
        assert_eq!(polje.stem, "pol", "§3.4 gives the stem as pol-");
        assert!(polje.soft);

        let zzena = read("zzena");
        assert_eq!(zzena.stem, "zzen");
        assert_eq!(zzena.gender, Gender::Feminine);
        assert_eq!(zzena.declension, Declension::I);

        let zjemlja = read("zjemlja");
        assert_eq!(zjemlja.stem, "zjeml", "§3.5 gives the stem as zjeml-");
        assert!(zjemlja.soft);

        // §3.5's vowel-final stem.
        let nacija = read("nacija");
        assert_eq!(nacija.stem, "naci");
        assert_eq!(nacija.declension, Declension::I);
        assert!(nacija.soft);
    }

    #[test]
    fn the_mark_overrides_what_the_ending_predicts() {
        // `konj` against `notczj'` — the pair the mark exists for.
        let notcz = read("notczj'");
        assert_eq!(notcz.stem, "notcz");
        assert_eq!(notcz.gender, Gender::Feminine);
        assert_eq!(notcz.declension, Declension::III);

        // `sluga'` — masculine in agreement, declension I in form.
        let sluga = read("sluga'");
        assert_eq!(sluga.stem, "slug");
        assert_eq!(sluga.gender, Gender::Masculine);
        assert_eq!(sluga.declension, Declension::I);

        // Without the mark, each is what its ending predicts.
        assert_eq!(read("konj").gender, Gender::Masculine);
        assert_eq!(read("zzena").gender, Gender::Feminine);
    }

    #[test]
    fn a_capital_marks_animacy_and_never_survives_into_the_stem() {
        let animate = read("Drug");
        assert_eq!(animate.animacy, Animacy::Animate);
        assert_eq!(animate.stem, "drug", "the stem is lowercase");

        assert_eq!(read("drug").animacy, Animacy::Inanimate);

        // Both marks at once (§3.5): an animate masculine in `-a`.
        let sluga = read("Sluga'");
        assert_eq!(sluga.animacy, Animacy::Animate);
        assert_eq!(sluga.gender, Gender::Masculine);
        assert_eq!(sluga.stem, "slug");
    }

    #[test]
    fn hushing_neuters_in_e_are_soft_declension_ii() {
        for (lemma, expected_stem, animacy) in [
            ("czudoviszcze", "czudoviszcz", Animacy::Inanimate),
            ("Czudoviszcze", "czudoviszcz", Animacy::Animate),
            ("pljetcze", "pljetcz", Animacy::Inanimate),
            ("lozze", "lozz", Animacy::Inanimate),
            ("klisze", "klisz", Animacy::Inanimate),
        ] {
            let n = read(lemma);
            assert_eq!(n.stem, expected_stem, "{lemma}");
            assert_eq!(n.gender, Gender::Neuter, "{lemma}");
            assert_eq!(n.declension, Declension::II, "{lemma}");
            assert!(n.soft, "{lemma} is soft neuter");
            assert!(!n.bare_nom, "{lemma} takes -je (spelled -e)");
            assert_eq!(n.animacy, animacy, "{lemma}");
        }
    }

    #[test]
    fn vowel_final_loans_are_neuter_declension_ii() {
        for (lemma, animacy) in [
            ("taksi", Animacy::Inanimate),
            ("kenguru", Animacy::Inanimate),
            ("Kjenguru", Animacy::Animate),
            ("kafe", Animacy::Inanimate),
            ("kofe", Animacy::Inanimate),
            ("mjenju", Animacy::Inanimate),
        ] {
            let n = read(lemma);
            assert_eq!(n.stem, lemma.to_lowercase(), "{lemma}");
            assert_eq!(n.gender, Gender::Neuter, "{lemma}");
            assert_eq!(n.declension, Declension::II, "{lemma}");
            assert!(n.soft, "{lemma} takes soft endings to separate vowels");
            assert!(n.bare_nom, "{lemma} preserves its citation vowel in nom sg");
            assert_eq!(n.animacy, animacy, "{lemma}");
        }

        // `-je` vowel-stem neuters (`zdanije`) are distinct from `-i` loans (`taksi`).
        let zdanije = read("zdanije");
        assert_eq!(zdanije.stem, "zdani");
        assert_eq!(zdanije.gender, Gender::Neuter);
        assert!(zdanije.soft);
        assert!(!zdanije.bare_nom);

        // `-o` loans decline like `okno`.
        let mjetro = read("mjetro");
        assert_eq!(mjetro.stem, "mjetr");
        assert_eq!(mjetro.gender, Gender::Neuter);
        assert!(!mjetro.soft);
        assert!(!mjetro.bare_nom);
    }

    #[test]
    fn a_neuter_shows_its_full_stem() {
        for (lemma, stem) in [
            ("vrjemjeno", "vrjemjen"),
            ("imjeno", "imjen"),
            ("Djetjato", "djetjat"),
        ] {
            let n = read(lemma);
            assert_eq!((n.stem.as_str(), n.gender), (stem, Gender::Neuter));
            assert!(!n.soft);
        }
    }

    #[test]
    fn the_mark_on_a_vowel_is_masculine() {
        for lemma in ["Batko'", "Guru'", "atasze'"] {
            let n = read(lemma);
            assert_eq!(
                (n.gender, n.declension),
                (Gender::Masculine, Declension::II)
            );
        }
    }

    #[test]
    fn marked_a_and_ja_masculines() {
        let djadja = read("djadja'");
        assert_eq!(djadja.stem, "djad");
        assert_eq!(djadja.gender, Gender::Masculine);
        assert_eq!(djadja.declension, Declension::I);
        assert!(djadja.soft);

        let junosza = read("junosza'");
        assert_eq!(junosza.stem, "junosz");
        assert_eq!(junosza.gender, Gender::Masculine);
        assert_eq!(junosza.declension, Declension::I);
        assert!(!junosza.soft);
    }

    #[test]
    fn a_non_lemma_is_refused_rather_than_guessed() {
        for bad in [
            "", "'", "''", "дом", "quiz", "a", "ja", "o", "je", "e", "i", "u",
        ] {
            assert!(
                Nominal::read(bad).is_none(),
                "{bad:?} is not a well-formed citation form"
            );
        }
    }
}
