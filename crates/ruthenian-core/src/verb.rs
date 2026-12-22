//! Glagoly (§7): szestj klasov, dva sprjazzeniji, odino sintjeticzeskoje vrjemja.
//!
//! **Klas nje trjebujet niczego, kromje citatnoj formy.** Klas sja vyczisljajet
//! iz citatnoj formy (§7.3): kazzdoje okonczanije samo oprjedjeljajet klas, a
//! `-atj`, jedinstvjennoje dvuznacznoje okonczanije, jest rozliczeno znakom citaty
//! `'` v konjeci slovogo; tot znak oboznaczajet szestyj klas. Slovo `pisatj'`
//! nosit svoj klas v pisjmi. Skrytyj soglasnyj pjerjed `-ti` mozzno ukazatj
//! osobno ([`VerbLemma`]).
//!
//! Vid takozze nje jest paramjetr. On mjenjajet smysl formy, no nikogda nje
//! mjenjajet samoj formy: okonczanija oboju vidu jesut odinakova, i vid rjeszajet
//! toliko to, jest li `NonPast` nastojaszczeje vrjemja ili buduszczeje (§7.8).
//!
//! # §7.1 Katjegorii
//!
//! | Katjegorija | Znaczenija |
//! |---|---|
//! | vid | njesovjerszennyj, sovjerszennyj — **vyczisljen, nje pjerjeczisljen** |
//! | vrjemja | nastojaszczeje, pjerfjekt, pljuskvampjerfjekt, buduszczeje |
//! | naklonjenije | izjavitjeljnoje, povjelitjeljnoje, uslovnoje |
//! | zalog | djejstvitjeljnyj, stradatjeljnyj |
//! | lico | 1, 2, 3 |
//! | czislo | jedinstvjennoje, **dvojstvjennoje**, mnozzestvjennoje |
//!
//! **Vsjakoje proszedszeje vrjemja jest sostavno.** Sintjeticzeskogo proszedszego
//! jazyk nje imjejet sovsjem:
//!
//! | Vrjemja | Smysl | Postrojenije |
//! |---|---|---|
//! | **pjerfjekt** | proszedszeje | svjazka + priczastije na `-l` — `jesm czital` |
//! | **pljuskvampjerfjekt** | proszedszeje pjerjed proszedszim | svjazka + `byl` + priczastije na `-l` |
//!
//! Starocjerkovnoslavjanskij jazyk jest imjel tri sintjeticzeskije proszedszije
//! formy, i prjezznjaja rjedakcija jest vosstanovila dvje iz jim. Dovod jest byl
//! tot, czto protivopostavljenije aoristogo i impjerfjektogo djelajet
//! konsjervativnyj slavjanskij standart konsjervativnym. Oba jestje ustranjena, i
//! iz odinoj i toj zze pricziny: ni odin nje jest nosil rozliczijego, kotoroje
//! njeljzja vyrazitj inym sposobom.
//!
//! Pjervym jest byl ustranjen aorist. Jego jedinstvjennaja diagnosticzeskaja forma
//! jest golaja osnova v vtorom i trjetjem lici jedinstvjennogo czislogo, i ta forma
//! **sovpadajet**: `dvinutj` davajet `dvinu` i v pjervom lici jedinstvjennogo
//! czislogo nastojaszczego vrjemjy, i v vtorom i trjetjem lici jedinstvjennogo
//! czislogo aoristogo — v kazzdom glagoli trjetjego klasogo.
//!
//! Za jim jest sljedoval impjerfjekt. Bjez aoristogo on juzze nje jest byl
//! *impjerfjekt*, a toliko «sintjeticzeskoje proszedszeje», kotoroje sja niczemu
//! nje protivopostavljajet. A vid juzze oboznaczajet zakonczenostj djejstvijego na
//! kazzdom glagoli: imjenno vidom slavjanskije jazyki jesut zamjenili staruju
//! sistemu vrjemjev. Cjena impjerfjektogo jest byla vidna v paradigmah: dvje
//! proszedszaja formi odinogo glagologo jestje byla postrojeni na raznyh osnovah.
//! Tak `dvinutj` jest imjel `dvinjah` rjadom s `dvinul`, a `govoritj` — `govorjah`
//! rjadom s `govoril`; tjematiczeskij glasnyj jest byl viden v odinoj formi i nje
//! jest byl viden v inoj.
//!
//! Niczto ot jega nje jest ostalo, dazze dlja svjazki. `bjah` jest bylo
//! proszedszeje samogo glagologo `bytj` i jest isczeznulo s ostaljnym;
//! pljuskvampjerfjekt sja strojit iz priczastija `byl`, kotoroje davajet obycznyj
//! mjehanizm (§7.9). Tak jazyk imjejet **odino** sintjeticzeskoje vrjemja —
//! njeproszedszeje — a vsje ostaljnoje jest slozzeno.
//!
//! Vid i proszedszeje vrjemja jestje dvje **njezavisimi** osi, jako v
//! starocjerkovnoslavjanskom jazyci: glagol sovjerszennogo vidogo imjejet pjerfjekt,
//! i glagol njesovjerszennogo vidogo takozze.
//!
//! *V §7.5 i §7.6 jestje byla aorist i impjerfjekt. Tje nomjera jesut sohranjeny
//! pustymi, a nje ustranjeny, cztoby vsjakaja ssylka na §7.7 i dalje — tu, v
//! `ruthenian_core::design` i v cjelom kodi — pokazyvala tuda zze, kuda i
//! prjezzdje.*
//!
//! # §7.3 Klasy sprjazzenijego
//!
//! Szestj. Oni otviczajut klasam 1–6 slovarjego `Зализняк`; jego klasy 7–16
//! jesut rozpredjeljeny po tjem szesti.
//!
//! **Klas jest oprjedjeljen tjem, czto on djelajet s osnovoj, a nje okonczanijem
//! infinitivogo.** Dva klasa imjejetje `-atj` i rozliczajetje sja toliko
//! opjeracijej; tak okonczanije nikogda nje jest bylo oprjedjeljenije. Tablica
//! klasov jest pri `Class`; vyczisljenije klasogo iz citatnoj formy i pravilo
//! odnoslozznyh osnovov jestje pri `Verb::read`.
//!
//! # §7.11 Mutacija nastojaszczoj osnovy
//!
//! Mutaciju djelajet `mutate_present_stem` iz modulja `spelling`. Tu jest jeje
//! pravilo, jako jega trjebujut `Verb::join_present` i `present`.
//!
//! Mutacija sja primjenjajet **po klasu**, nikogda po formi osnovy: glagol
//! pjervogo klasogo s gubnym soglasnym v konjeci osnovy nje poluczajet nikakoj
//! mutacijy. To jest provjerjeno na 1 977 russkih glagolah bjez iskljuczenijego.
//!
//! **Vzryvnyj soglasnyj sohranjajet svoje mjesto pjerjed svojim rjefljeksom;
//! szczeljevyj soglasnyj sja slivajet s svojim.**
//!
//! | | | | |
//! |---|---|---|---|
//! | `t` → `tcz` | `d` → `dzz` | `k` → `cz` | `g` → `zz` |
//! | `p` → `plj` | `b` → `blj` | `v` → `vlj` | `m` → `mlj` |
//! | `s` → `sz` | `z` → `zz` | `h` → `sz` | |
//!
//! Pjervaja dvje stroci jestje **additivni**: soglasnyj jest sohranjen, i rjefljeks
//! sljedujet za jim. Trjetjaja stroka jest **zamjenjajuszczaja**.
//!
//! ```text
//! vidjetj'  → vidzz-    vidzzu     (korjenj vid- jest jeszcze viden)
//! voditj   → vodzz-    vodzzu
//! vozitj   → vozz-     vozzu
//! letjetj'  → letcz-    letczu
//! leczitj  → lecz-     leczu      (bjez mutacijy: cz jest juzze palatalen)
//! pisatj'  → pisz-     piszu
//! mahatj'  → masz-     maszu
//! ljubitj  → ljublj-   ljublju
//! ```
//!
//! **Priczina toj granicy.** Vzryvnyj soglasnyj jest slyszim pjerjed svojim
//! rjefljeksom. Poetomu jego pisjmo niczego nje stoit i davajet vidimyj korjenj:
//! `vidzzu` `[vidʒu]` pokazyvajet `vid-`, a russkoje `вижу` jego nje pokazyvajet.
//! I `dzz` `[dʒ]` jest zvonkaja para k `cz` `[tʃ]`, kotoryj juzze imjejet v sjebje
//! svoj vzryvnyj soglasnyj. Dva szczeljevaja soglasnaja podrjad nje vyzzivajetje:
//! `s` + `sz` by bylo `[sʃ]`, a to nje jest slavjanskij zvuk i padajet v `[ʃː]`;
//! poetomu sja piszet toliko rjefljeks.
//!
//! Gubnyje pravila jesut vsjegda byli additivna — `p` → `plj` sohranjajet `p`.
//! Tak vzryvnyje soglasnyje sljedujut pravilu, kotoroje ta tablica juzze jest
//! imjela, a szczeljevym to nikogda nje jest bylo vozmozzno.
//!
//! Dva omografa tak isczezajetje, i priczina jest mjesto toj granicy. `voditj` i
//! `vozitj` jestje oba davala `vozzu`, kogda `d` jest bylo zamjenjajuszczeje; `d`
//! jest vzryvnyj, a `z` szczeljevyj, i nynje ona davajetje `vodzzu` i `vozzu`. Tak
//! zze `letjetj'` jest sovpadalo s `leczitj` v `leczu`, a nynje davajet `letczu`.
//!
//! Gruppy `st`, `sk` i `zd` jesut dala `*šč` i `*ždž` uzze v praslavjanskom jazyci, i jih
//! pravila stojat pjervy: `krjestitj` → `krjeszcz-`, `iskatj'` → `iszcz-`, `jezditj` → `jezzdzz-`.
//!
//! Ni odin rjezuljtat nje trjebujet rozdjelitjeljego `'`: `tcz` i `dzz` jesut odnoznaczny pri
//! zzadnom cztjeniji. Zadnjejazycznyje jesut inoje: `*kj` i `*gj` jesut dala `*č` i `*ž` uzze v
//! praslavjanskom jazyci, i `plakatj'` dajet `placzu`, kak suszczestvitjeljnoje `placz`.
//!
//! `ov` → `u` **nje** jest v tablici. To jest postrojenije osnovy vtorogo klasogo
//! (§7.3, `njegodovatj` → `njegoduj-`), a nje jotacija, i ono zamjenjajet.
//!
//! **Additivnostj sja otnosit toliko k jotaciji — nikogda k palatalizacijam
//! §2.4.** Tje jesut pozicionnyje izmjenjenija pjerjed pjerjednim glasnym, i oni
//! *zamjenjajut*: `drug` → zvatjeljnyj padjezz `druzze`, a nje `*drugzze`. Dva
//! processa imjejetje pohozzije rjezuljtaty i nje jestje odino pravilo.
//!
//! # §7.12 Priczastija i djejepriczastija
//!
//! | | Suffiks | Primjer | Funkcija |
//! |---|---|---|---|
//! | djejstvitjeljnoje priczastije nastojaszczego vrjemjy | `-uszczij` / `-jaszczij` | `czitajuszczij` | [`present_active_participle`] |
//! | djejstvitjeljnoje priczastije proszedszego vrjemjy | `-vszij` | `czitavszij` | [`past_active_participle`] |
//! | stradatjeljnoje priczastije nastojaszczego vrjemjy | `-jemyj` / `-imyj` | `czitajemyj` | [`present_passive_participle`] |
//! | stradatjeljnoje priczastije proszedszego vrjemjy | `-nyj` / `-jenyj` / `-tyj` | `poczitanyj` | [`past_passive_participle`] |
//! | djejepriczastije nastojaszczego vrjemjy | `-ja` | `czitaja` | [`present_gerund`] |
//! | djejepriczastije proszedszego vrjemjy | `-v` | `czitav` | [`past_gerund`] |
//!
//! Priczastija sja sklonjajut jako prilagatjeljnyje i imjejut **i polnuju, i kratkuju
//! formu**, jako vsjakoje prilagatjeljnoje. Kratkoje stradatjeljnoje priczastije
//! strojit stradatjeljnyj zalog: `dom jest poczitan`.
//!
//! Svjazka `bytj` nje imjejet ni priczastijev i djejepriczastijego nastojaszczego
//! vrjemjy, ni stradatjeljnogo priczastijego proszedszego vrjemjy. Funkcijy
//! vozvraszczajut [`crate::fallback::ABSENT`], a nje formu ot `*byj-`.
//!
//! # Jeszcze nje v kodi
//!
//! Citatnaja forma nje pokazyvajet ni vidovoj pary, ni pjerjehodnosti.
//! Sljedujuszczije pravila jazykogo jesut tu toliko opisany.
//!
//! ## §7.2 Vid: vyczisljen, s dvoma zapisanyma klasoma
//!
//! Vid sja czitajet iz formy glagologo, kogda to jest vozmozzno, i jest zapisan v
//! slovarji, kogda to nje jest vozmozzno. Obszczije pravila pokryvajut boljszuju
//! czastj glagolov:
//!
//! | Forma | Vid | Primjer |
//! |---|---|---|
//! | golaja osnova | **njesovjerszennyj** | `czitatj` |
//! | ljubaja pristavka | **sovjerszennyj** | `napisatj`, `poczitatj` |
//! | pristavka + `-yva-`/`-iva-` | snova **njesovjerszennyj** | `napisyvatj` |
//!
//! Suffiks `-yva-` jest siljnjejszij pristavki: vtoricznyj njesovjerszennyj glagol
//! ispolnjajet oba usloviji, i rjeszajet suffiks.
//!
//! ### Czto nje jest vyczislimo
//!
//! Prjezznjaja rjedakcija jest govorila, czto vid jest *polno* vyczislim i czto
//! `po-` jest pusta pristavka, kotoraja strojit kazzduju paru. Ni odino iz toga nje
//! jest vydjerzzalo vstrjeczi s dannymi.
//!
//! **1. Zamknutyj klas prostyh glagolov jest sovjerszennyj sam po sjebje.**
//! `datj`, `statj`, `sisti`, `pasti` (`pad-`) jesut sovjerszenny bjez pristavki v kazzdom
//! slavjanskom jazyci, i starocjerkovnoslavjanskij jazyk juzze imjejet `dati`
//! (sovjerszennyj) protiv `dajati` (njesovjerszennyj). V tot klas vhodjat i inyje
//! glagoly: mnogije glagoly czetvjertogo klasogo jesut takovy zze — `kupitj`,
//! `brositj`, `rjeszitj`, `konczitj`; jih njesovjerszennyje pary jesut v pjervom
//! klasi.
//!
//! Ni odin vidimyj priznak jih nje oboznaczajet. Oczevidnyj kritjerij — korjenj
//! bjez tjematiczeskogo glasnogo — nje rabotajet: `datj` jest sovjerszennyj, a
//! `pitj`, `mytj`, `bitj` i `bytj` imjejut tu zze formu i jesut njesovjerszenny.
//! Klas takozze nje pomogajet: `kupitj` i `govoritj` jestje oba v czetvjertom
//! klasi. Poetomu kazzdyj slavjanskij slovarj zapisyvajet vid. **Rusinskij jazyk
//! takozze jega zapisyvajet, no toliko dlja togo klasogo.**
//!
//! **2. `po-` jest ograniczitjeljnaja pristavka, a nje pustaja.** `poczitatj`
//! znaczit «czitatj njekotoroje vrjemja», i iz jega sja strojit njesovjerszennyj
//! glagol `poczityvatj` «czitatj inogda». Ta forma by byla bjez smyslogo, jesli by
//! `po-` nje davalo niczego: tak by snova byl prosto glagol `czitatj`. Jako `po-`
//! nosit znaczenije, ono nje jest prigodno jako obszczaja pristavka dlja vsjakoj
//! pary.
//!
//! **3. Poetomu vidovaja para jest zapisana.** Njeljzja prjedskazatj, kakaja
//! pristavka tjerjajet svoje znaczenije pri dannom glagoli, i to jest svoje v
//! kazzdom jazyci: `czitatj` → `proczitatj`, `pisatj` → `napisatj`, `djelatj` →
//! `sdjelatj`. Kazzdyj njesovjerszennyj glagol zapisyvajet svoju sovjerszennuju
//! paru, jako to djelajut starocjerkovnoslavjanskij i kazzdyj sovrjemjennyj
//! slavjanskij jazyk.
//!
//! Dvuvidovyh glagolov nje jest. Rusinskij jazyk ustranjajet nje ljeksiczeskij
//! vid, a ljeksiczeskuju *njepraviljnostj* okolo jego: nje jest suppletivnyh
//! vidovyh parov i nje jest glagologo, czijej pary njeljzja zapisatj v slovarji
//! jako prostuju ssylku na inuju zapisj.
//!
//! ## §7.2a Oprjedjeljenoje i njeoprjedjeljenoje dvizzenije
//!
//! Trjetjaja osj, kotoraja pjerjesjekajet vid; ona jest unasljedovana iz
//! starocjerkovnoslavjanskoga jazyka. Oba czljena jestje **njesovjerszenna**; ona
//! sja rozliczajetje napravljenijem.
//!
//! | oprjedjeljenyj — odin raz, odino napravljenije | njeoprjedjeljenyj — obycznoje ili raznonapravljenoje dvizzenije |
//! |---|---|
//! | `idti` | `hoditj` |
//! | `njesti` | `nositj` |
//! | `vjesti` | `voditj` |
//! | `bjezzatj` | `bjegatj` |
//!
//! Okolo czetyrnadjesjat parov; spisok jest zamknut i zapisan. Oni jesut
//! suppletivny — `idti` i `hoditj` nje imjejetje obszczego korjenjego — i to jest
//! jedinstvjennoje mjesto, kuda ustranjenije suppletivizmogo iz §1 nje dohodit.
//! Ono jest sohranjeno, jako to rozliczije jest obszczeslavjanskoje, jest v
//! starocjerkovnoslavjanskom jazyci i nosit smysl, kotoryj niczto inoje nje
//! vyrazzajet.
//!
//! ## §7.10 Trjetjeje lico povjelitjeljnogo naklonjenijego
//!
//! **Trjetjeje lico: czastica + izjavitjeljnoje naklonjenije nastojaszczego
//! vrjemjy.** Ni odin slavjanskij jazyk nje strojit sintjeticzeskogo trjetjego
//! licogo povjelitjeljnogo naklonjenijego, i rusinskij takozze. Tri czasticy jesut
//! rozrjeszeny, i jih mozzno zamjenjatj odinu inoj — to jest djelo stiljego i
//! vkusogo, a nje grammatiki:
//!
//! ```text
//! da idjet         (starocjerkovnoslavjanskij; obycznaja)
//! nehaj idjet      (ukrainskij, poljskij, mjezzduslavjanskij)
//! pustj idjet      (russkij)
//! ```
//!
//! `da` jest v spisoci pjervaja, i jeje davajet gjenjerator, kogda niczto inoje
//! nje jest trjebovano. Kogda `da` juzze sluzzit sojuzom cjeli (§10.5), smysl
//! rjeszajet kontjekst, toczno jako v starocjerkovnoslavjanskom jazyci.
//! [`imperative`] vozvraszczajet toliko formu glagologo; czasticu stavit
//! vyzyvajuszczij kod.
//!
//! ## §7.12 Suszczestvovanije priczastijev
//!
//! Suszczestvovanije priczastijev jest strukturno: sovjerszennyj glagol nje imjejet
//! priczastijev nastojaszczego vrjemjy i djejepriczastijego nastojaszczego vrjemjy;
//! njepjerjehodnyj glagol nje imjejet stradatjeljnogo priczastijego. Kromje svjazki
//! `bytj`, funkcijy strojat formu bjez provjerki: citatnaja forma sama nje
//! davajet ni vidogo, ni pjerjehodnosti.

use crate::fallback::{ABSENT, UNREADABLE};
use crate::grammar::{Gender, Number, Person};
use crate::spelling::{Palatal, ends_with_hushing, join, mutate_present_stem, palatalize};

/// Szestj klasov §7.3, nazvany po tomu, czto oni djelajut s osnovoj.
///
/// | Klas | Nastojaszczaja osnova | Infinitivy | Sprjazzenije | Primjer |
/// |---|---|---|---|---|
/// | 1 | osnova jest sohranjena, po glasnom prisojedinjajet sja `-j-` | `-ti`, `-atj`, `-jetj`, `-ytj`, odnoslozznyje `-itj` | pjervoje | `czitatj` → `czitaj-`, `mytj` → `myj-`, `pitj` → `pij-`, `pjekti` → `pjek-`, `mogti` → `mog-` |
/// | 2 | `ova` → `uj` | `-ovatj` | pjervoje | `njegodovatj` → `njegoduj-` |
/// | 3 | tjematiczeskij glasnyj otpadajet | `-nutj`; `-jerjetj` s znakom citaty | pjervoje | `dvinutj` → `dvin-`, `tjerjetj'` → `tjer-` |
/// | 4 | tjematiczeskij glasnyj otpadajet, pjervoje lico jedinstvjennogo czislogo mutirujet | mnogoslozznyje `-itj` | vtoroje | `govoritj` → `govor-` |
/// | 5 | tjematiczeskij glasnyj otpadajet | `-jetj` s znakom citaty; `-atj` s znakom citaty po szipjaszczom i po `oj` | vtoroje | `vidjetj'` → `vid-`, `djerzzatj'` → `djerzz-` |
/// | 6 | tjematiczeskij glasnyj otpadajet, osnova mutirujet | `-atj` s znakom citaty | pjervoje | `pisatj'` → `pisz-` |
///
/// Klas jest oprjedjeljen opjeracijej nad osnovoj, a nje okonczanijem
/// infinitivogo: klasy 1, 5 i 6 imjejut `-atj`. Znak citaty govorit, czto glasnyj otpadajet, a osnova
/// govorit, kotoryj to jest glasnyj: po szipjaszczom i po `j` staroje `*ě` jest `a`, i `*dьržěti`,
/// `*stojěti` jesut togo zze klasogo, czto `*viděti`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Class {
    /// Osnova jest sohranjena: `njesti` → `njes-`; po glasnom prisojedinjajet sja
    /// `-j-`: `czitatj` → `czitaj-`, `pitj` → `pij-`.
    One,
    /// `ova` → `uj`: `njegodovatj` → `njegoduj-`.
    Two,
    /// Tjematiczeskij glasnyj otpadajet: `dvinutj` → `dvin-`, `tjerjetj'` → `tjer-`.
    Three,
    /// Tjematiczeskij glasnyj otpadajet, pjervoje lico jedinstvjennogo czislogo
    /// mutirujet: `govoritj` → `govor-`.
    Four,
    /// Tjematiczeskij glasnyj otpadajet: `vidjetj'` → `vid-`, `djerzzatj'` → `djerzz-`.
    Five,
    /// Tjematiczeskij glasnyj otpadajet, osnova mutirujet v kazzdoj formi:
    /// `pisatj'` → `pisz-`.
    Six,
}

impl Class {
    /// Vsje klasy sprjazzenijego v porjadoci tablicy §7.3.
    #[allow(dead_code)]
    pub(crate) const ALL: [Class; 6] = [
        Self::One,
        Self::Two,
        Self::Three,
        Self::Four,
        Self::Five,
        Self::Six,
    ];

    /// Pjervoje ili vtoroje sprjazzenije (czetvjertyj stolbjec tablicy §7.3).
    /// Vozvraszczajet `true` dlja vtorogo.
    fn second_conjugation(self) -> bool {
        matches!(self, Class::Four | Class::Five)
    }

    /// Poluczajet li pjervoje lico jedinstvjennogo czislogo mutirovanuju osnovu?
    /// Klasy 4 i 5 mutirujetje tam; klas 6 mutirujet v kazzdoj formi i poetomu jest
    /// to juzze sdjelal.
    fn mutates_in_1sg(self) -> bool {
        matches!(self, Class::Four | Class::Five)
    }
}

/// Posljednyj soglasnyj osnovy pjerjed `-ti` v infinitivi na `-sti` (§7.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sti {
    /// `pas-` → `pasti stado`.
    S,
    /// `pad-` → `pasti` (`padatj`).
    D,
    /// `mjet-` → `mjesti`.
    T,
    /// `rost-` → `rosti`: `t` otpadajet pjerjed `-ti`, i `s` jest svoj.
    St,
}

impl TryFrom<char> for Sti {
    /// Bukva, kotoraja nje jest soglasnyj skrytoj osnovy.
    type Error = char;

    /// Czitajet posljednij soglasnyj osnovy iz zapisi slovarjego (§7.3).
    fn try_from(c: char) -> Result<Self, Self::Error> {
        match c {
            's' => Ok(Self::S),
            'd' => Ok(Self::D),
            't' => Ok(Self::T),
            _ => Err(c),
        }
    }
}

/// §7.3. Citatnaja forma glagologo, sama ili so skrytym soglasnym.
///
/// `-sti` jest jedinstvjennoje mjesto, gdje odina citatnaja forma davajet dvje
/// paradigmi: pjerjed `-ti` i `s`, i `d`, i `t` davajut `s`. U `pasti` jestje
/// dvje osnovi: `pas-` (`pasti stado`) i `pad-` (`padatj`). Iz samoj citatnoj
/// formy njeljzja uznatj, kotoraja osnova nuzzna. Bjez ukazanija soglasnogo
/// kod davajet `pas-`. Pri inom okonczaniji `Sti` davajet `UNREADABLE`.
///
/// ```
/// use ruthenian_core::{VerbLemma, Sti, verb, l_participle, Person::First, Gender::Masculine, Number::Singular};
/// let fall = VerbLemma::Sti("pasti", Sti::D);
/// assert_eq!(verb("pasti", First, Singular), "pasu");
/// assert_eq!(verb(fall, First, Singular), "padu");
/// assert_eq!(l_participle(fall, Masculine, Singular), "pal");
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VerbLemma<'a> {
    /// Citatnaja forma bjez ukazanija soglasnogo.
    Citation(&'a str),
    /// Citatnaja forma na `-sti` i posljednyj soglasnyj osnovy.
    Sti(&'a str, Sti),
}

impl<'a, T: AsRef<str> + ?Sized> From<&'a T> for VerbLemma<'a> {
    /// Citatnaja forma bjez ukazanija soglasnogo.
    fn from(word: &'a T) -> Self {
        Self::Citation(word.as_ref())
    }
}

/// Proczitanaja citatnaja forma glagologo.
struct Verb {
    /// Citatnaja forma bjez znakogo klasogo.
    citation: String,
    /// Nastojaszczaja osnova, s skrytym soglasnym, jesli on jest.
    present: String,
    /// Imjejet li osnova bjez pristavok odin slog?
    mono: bool,
    /// Infinitivnaja osnova. Na jej jest postrojeno
    /// priczastije na `-l` (§7.7); na jej jestje byla postrojena i aorist i
    /// impjerfjekt (§7.5–§7.6), poka nje jestje byla ustranjena.
    infinitive: String,
    /// Klas sprjazzenijego (§7.3), vyczisljen iz citatnoj formy.
    class: Class,
}

/// Sczitajet prostyje glasnyje (§2.3) v stroci; jotovanyj rjad jest `j` + odin iz
/// jim.
fn vowels(s: &str) -> usize {
    s.chars().filter(|c| "aeiouy".contains(*c)).count()
}

/// Glagoljnyje pristavki §8.5. Dlinna pristavka stojit pjerjed korotkoj: `pod-` pjerjed `po-`.
const PREFIXES: &[&str] = &[
    "pjerje", "pod", "nad", "pri", "roz", "pro", "voz", "po", "na", "za", "vy", "do", "ot", "ob",
    "iz", "vz", "u", "s", "v",
];

/// Osnova bjez pristavok. Posljednyj glasnyj prinadljezzit osnovi, nje pristavci.
/// `s` i `v` pjerjed glasnym ili `j` mogut sami naczatj korjenj (`vjesti`).
/// Toljko `idti` hranit `d` pjerjed `-ti`. Potomu konjec `-idti` sam pokazujet
/// granicu osnovy, i spisok pristavok dlja njego nje nuzzen (`proizoidti`).
fn unprefixed(mut stem: &str) -> &str {
    if stem.ends_with("id") {
        return "id";
    }
    let mut count = vowels(stem);
    while let Some(prefix) = PREFIXES.iter().find(|&&prefix| {
        stem.strip_prefix(prefix).is_some_and(|rest| {
            count > vowels(prefix)
                && match prefix {
                    // `sz` jest odna bukva: `szitj` nje jest `s-` + `zitj`.
                    "s" if rest.starts_with('z') => false,
                    "s" | "v" => !rest.starts_with(['a', 'e', 'i', 'o', 'u', 'y', 'j']),
                    _ => true,
                }
        })
    }) {
        count -= vowels(prefix);
        stem = &stem[prefix.len()..];
    }
    stem
}

/// §7.3. Skrytyje soglasnyje: citatnaja forma bjez pristavki, infinitivnaja
/// osnova i nastojaszczaja osnova. Pristavka ostajet sja pri oboju osnovu.
///
/// `zzitj` i `plytj` nje pokazyvajut `v` nastojaszczoj osnovy (`zzivu`, `plyvu`), a `statj` jeje
/// `n` (`stanu`, iz `*stanǫ`); tak i `djetj` (`djenu`, iz `*děnǫ`).
/// `idti` pokazyvajet svoju osnovu `id-` v citatnoj formi i v tablici nje
/// stojit. Zadnjejazycznyje glagoly hranjat svoju osnovu pjerjed `-ti`
/// (`pjekti` → `pjek-`, `mogti` → `mog-`, `tjekti` → `tjek-`, `bjerjegti` → `bjerjeg-`),
/// poetomu oni nje imjejut skrytogo soglasnogo i v tablici nje stojat.
/// V inyh glagolah pjerjed `-ti` i `d` i `t` davajetje `s`. Poetomu v `njesti`
/// ostajet sja `s`, no v `vjesti`, `jesti`, `sjesti`, `klasti` i `krasti` za `s`
/// stojit `d`, a v `mjesti` i `pljesti` stojit `t`.
/// `jesti` (`jed-`, iz `*ěsti` po zakonu `*ě → je` v korjenjah) i `idti` (`id-`)
/// sja rozliczajetje v kazzdoj formi.
const HIDDEN_STEMS: &[(&str, &str, &str)] = &[
    ("zzitj", "zzi", "zziv"),
    ("plytj", "ply", "plyv"),
    ("statj", "sta", "stan"),
    ("djetj", "dje", "djen"),
];

/// Korni na samo `-i`, pervyj klas (§7.3): `bitj` → `biju`. To jest zakrytyj
/// unasljedovanyj klas. Vsjakij drugij glagol na `-itj` jest czetvjertogo
/// klasogo, daze jesli jego naczalo jest podobno pristavci (`prositj` → `proszu`,
/// `uczitj` → `uczu`) ili osnova nje imjejet drugogo glasnogo (`mstitj`).
const I_ROOTS: &[&str] = &["bi", "vi", "pi", "li", "szi", "bri", "gni", "zzi"];

/// Soglasnyj osnovy, kogda [`VerbLemma`] davajet toliko citatnuju formu.
/// V inyh infinitivah na `-sti` ostajet sja `s`.
const STI_DEFAULTS: &[(&str, Sti)] = &[
    ("vjesti", Sti::D),
    ("jesti", Sti::D),
    ("sjesti", Sti::D),
    ("mjesti", Sti::T),
    ("klasti", Sti::D),
    ("pljesti", Sti::T),
    ("krasti", Sti::D),
    ("rosti", Sti::St),
];

/// Citatnyje formy glagolov so skrytym soglasnym osnovy (§7.3), bjez pristavok.
///
/// Iz liczna okonczanija njeljzja vosstanovitj jih infinitiv (`jedu` → `jesti`,
/// `zzivu` → `zzitj`), potomu obratnyj analiz iszczet jih po tomu spisku.
/// Zadnjejazycznyje glagoly na `-kti`/`-gti` (`pjekti`, `mogti`, `tjekti`)
/// hranjat soglasnyj v infinitivi i nje vhodjat v tot spisok.
///
/// ```
/// use ruthenian_core::verb::hidden_stem_verbs;
/// assert!(hidden_stem_verbs().contains(&"zzitj"));
/// assert!(!hidden_stem_verbs().contains(&"mogti"));
/// assert!(!hidden_stem_verbs().contains(&"njesti"));
/// ```
pub fn hidden_stem_verbs() -> Vec<&'static str> {
    HIDDEN_STEMS
        .iter()
        .map(|&(lemma, ..)| lemma)
        .chain(STI_DEFAULTS.iter().map(|&(lemma, _)| lemma))
        .collect()
}

/// Jest li vsjo pjerjed korjenjem `root` rjad pristavok? `o-` i `u-` stojat toljko pri samom
/// korjenji: `ozzitj`, no `odobritj` nje jest `o-`, `do-` i `britj`. `s-` i `v-` nje stojat
/// pjerjed glasnym: `supitj` nje jest `s-`, `u-` i `pitj`. Pjerjed dvumja soglasnymi mozzet
/// stojatj `-o-`: `sobratj'`, `sostatj`.
fn is_prefixed(before: &str, root: &str) -> bool {
    fn prefixes(before: &str) -> bool {
        before.is_empty()
            || PREFIXES.iter().any(|&prefix| {
                // `do-` i `u-` nje stojat po inoj pristavci: `zadobritj`, `naduszitj`.
                before.strip_prefix(prefix).is_some_and(|rest| {
                    let barred: &[char] = match prefix {
                        "s" | "v" => &['a', 'e', 'i', 'o', 'u', 'y', 'j', 'z'],
                        "u" => return rest.is_empty(),
                        _ => &[],
                    };
                    !rest.starts_with(barred)
                        && !rest.starts_with("do")
                        && rest != "u"
                        && prefixes(rest)
                })
            })
    }
    // `nje-` stojit pjerjed `do-` (`njedostatj`), a znak pjerjed `j` nje jest czastj pristavki.
    let before = before
        .strip_prefix("nje")
        .filter(|rest| rest.starts_with("do"))
        .unwrap_or(before);
    let before = before.strip_suffix('\'').unwrap_or(before);
    let cluster = !root.chars().nth(1).is_some_and(|c| "aeiouyj".contains(c));
    match before.strip_suffix('o') {
        Some("") => true,
        Some(rest) if cluster && prefixes(rest) => true,
        _ => prefixes(before),
    }
}

/// Korjenj na glasnyj, jesli vsjo pjerjed jim jesut pristavki.
fn vocalic_root(stem: &str) -> Option<&'static str> {
    let hidden = HIDDEN_STEMS.iter().map(|row| row.1);
    I_ROOTS.iter().copied().chain(hidden).find(|root| {
        stem.strip_suffix(root)
            .is_some_and(|before| is_prefixed(before, root))
    })
}

/// Nastojaszczaja osnova glagologo, czij korjenj nje imjejet glasnogo pjerjed `-atj'` (§7.3), i
/// jego klas. Pristavka nje jest korjenj: `sobratj'` jest `so-` i `br-`.
///
/// | Korjenj | Zakon | Primjer |
/// |---|---|---|
/// | szumnyj i sonornyj | mjezzdu jimi sja vozvraszczajet glasnyj: `o` pjerjed `v`, inacze `je` | `bratj'`, `bjeru`; `gnatj'`, `zzenu`; `zvatj'`, `zovu` |
/// | inyj rjad soglasnyh | niczto sja nje vozvraszczajet | `rvatj'`, `rvu`; `vratj'`, `vru`; `lgatj'`, `lgu` |
/// | odin szipjaszczij, ili `j` po soglasnom: staryj nosovoj glasnyj | vozvraszczajet sja `n` | `naczatj'`, `nacznu`; `mjatj'`, `mnu` |
/// | `j`, `nj` | toj zze nosovoj, no korjenj jest `im-` | `podnjatj'`, `podnimu` |
fn bare_root(stem: &str) -> Option<(String, Class)> {
    let onset = stem.strip_suffix('a')?;
    let present = |root: &str| -> Option<(String, Class)> {
        match root {
            "j" => return Some(("im".to_string(), Class::Three)),
            "nj" => return Some(("nim".to_string(), Class::Three)),
            "klj" => return Some(("kljn".to_string(), Class::Three)),
            "cz" | "zz" => return Some((format!("{root}n"), Class::Three)),
            _ => {}
        }
        if let Some(bare) = root.strip_suffix('j') {
            let nasal = ["m", "p", "t"].contains(&bare);
            return nasal.then(|| (format!("{bare}n"), Class::Three));
        }
        if vowels(root) > 0 || root.contains('j') || ends_with_hushing(root) {
            return None;
        }
        let (last, _) = root.char_indices().last()?;
        let (before, sonorant) = root.split_at(last);
        if before.is_empty() || ends_with_hushing(&format!("{before}{sonorant}")) {
            return None;
        }
        let rises = "rlnv".contains(sonorant) && !before.ends_with(['r', 'l', 'n', 'v', 'm']);
        let present = match sonorant {
            _ if !rises => root.to_string(),
            "v" => format!("{before}ov"),
            "l" => format!("{}jelj", palatalize(before, Palatal::First)),
            _ => join(
                &palatalize(before, Palatal::First),
                &format!("je{sonorant}"),
            ),
        };
        Some((present, Class::Six))
    };
    onset.char_indices().rev().find_map(|(at, _)| {
        let (before, root) = onset.split_at(at);
        let (own, class) = present(root).filter(|_| is_prefixed(before, root))?;
        Some((
            format!("{}{own}", before.strip_suffix('\'').unwrap_or(before)),
            class,
        ))
    })
}

/// Nje imjejet li korjenj glagologo na `-atj` svojego glasnogo (§7.3)? Takij glagol tjerjajet
/// `a` v nastojaszczem vrjemji, jesli jego citatnaja forma nosit znak: `bratj'`, `bjeru`.
///
/// ```
/// use ruthenian_core::verb::has_bare_root;
/// assert!(has_bare_root("sobratj"));
/// assert!(!has_bare_root("pisatj"));
/// ```
pub fn has_bare_root(word: &str) -> bool {
    word.trim_end_matches('\'')
        .strip_suffix("tj")
        .is_some_and(|stem| bare_root(stem).is_some())
}

impl Verb {
    /// Czitajet citatnuju formu: nahodit infinitivnuju osnovu i klas.
    ///
    /// Vozvraszczajet `None`, jesli slovo nje jest rusinskoje pisjmo, nje imjejet
    /// okonczanijego infinitivogo ili jego osnova nje imjejet glasnogo. Nikakij inoj paramjetr
    /// nje jest nuzzen: citatnaja forma sama oprjedjeljajet klas.
    ///
    /// # Klas iz citatnoj formy (§7.3)
    ///
    /// Po opjeraciji kazzdoje okonczanije samo oprjedjeljajet svoj klas:
    ///
    /// | Okonczanije | Klas |
    /// |---|---|
    /// | `-ti` po soglasnom (`-sti`, `-kti`, `-gti`, `idti`) | 1 |
    /// | `-ovatj` | 2 |
    /// | `-nutj` | 3 |
    /// | `-itj` | 1, jesli osnova jest odnoslozzna, inacze 4 |
    /// | `-jetj` | 1, **ili 5, jesli citatnaja forma nosit `'` v konjeci** |
    /// | `-ytj` | 1 |
    /// | `-atj` | 1, **ili 6, jesli citatnaja forma nosit `'` v konjeci** |
    ///
    /// Glasnyj pjerjed `-tj` ostavajet v nastojaszczem vrjemjeni: `czitatj` → `czitaj-`,
    /// `krasnjetj` → `krasnjej-`. Jesli on otpadajet, citatnaja forma nosit znak (§2.1): `pisatj'`
    /// → `pisz-`, `vidjetj'` → `vid-`. Odin zakon sluzzit obojim okonczanijam, i **sama citatnaja
    /// forma oprjedjeljajet klas**: funkcijam sprjazzenijego niczego nje nado govoritj.
    ///
    /// ```text
    /// czitatj   → czitaj-   czitaju, czitajesz, czitajet …
    /// pisatj'   → pisz-     piszu, piszesz, piszet …
    /// ```
    ///
    /// Znak jest czastj citatnoj formy, a nje argumjent; poetomu on idjet s slovom v
    /// kazzdoje mjesto — v slovarj, v slovarnuju zapisj, v citatu. Jego cjena jest ta,
    /// czto pisjmo glagologo szestogo klasogo *bjez znakogo* jest praviljnaja
    /// citatnaja forma inogo glagologo: `pisatj` by sja sprjagal po pjervomu klasu i
    /// daval `pisaju`. Citatnaja forma sja piszet s svojim znakom, ili ona jest inoje
    /// slovo.
    ///
    /// # Odnoslozznyje osnovy sohranjajut svoj glasnyj (§7.3)
    ///
    /// Glagol, czija osnova jest **odin slog**, nje imjejet tjematiczeskogo glasnogo,
    /// kotoryj by otpadal — tot glasnyj *jest* korjenj. Poetomu on poluczajet
    /// opjeraciju pjervogo klasogo pri vsjakom glasnom:
    ///
    /// ```text
    /// mytj   → myj-    myju, myjesz, myjet …      (myti, myjǫ)
    /// pitj   → pij-    piju, pijesz, pijet …      (piti, pijǫ)
    /// bitj   → bij-    biju, bijesz, bijet …      (biti, bijǫ)
    /// krytj  → kryj-   kryju …                     (kryti, kryjǫ)
    /// grjetj → grjej-  grjeju …                    (grěti, grějǫ)
    /// ```
    ///
    /// V skobkah jesut starocjerkovnoslavjanskije formy. Bjez togo pravilogo glagoly
    /// na `-ytj` by nje byli ni v odinom klasi, a `pitj` by byl czitan jako
    /// czetvjertyj klas i daval `*p-` — osnovu iz odina soglasnoga.
    ///
    /// Glasnyje sczitajut sja bjez pristavok §8.5: `napitj` jest `na-` i `pitj`,
    /// poetomu `napiju`, `napijesz`. Granica pristavki nje jest zapisana;
    /// esli naczalo korjenjego sovpadajet s pristavkoj, czitajem jega jako pristavku.
    ///
    /// # Osnova na soglasnyj
    ///
    /// Po glasnom infinitiv imjejet `-tj`, po soglasnom `-ti` (`njesti`, `idti`,
    /// `pjekti`, `mogti`, `tjekti`, `bjerjegti`). Toliko pri cztjeniji prinimajet
    /// sja i `-tj` po soglasnom. Osnova na soglasnyj nje poluczajet `j`:
    /// `idti` → `idu`, `idjesz`, `idi`; `njesti` → `njesu`; `pjekti` → `pjeku`,
    /// `pjeczesz`; `mogti` → `mogu`, `mozzesz`. `-dti` i `-tti` nje jesut
    /// rusinskije okonczanija, kromje odinogo glagola: `idti` (i s pristavkoj:
    /// `poidti`, `priidti`, `voidti`, `otoidti`) hranit `d` osnovy v citatnoj
    /// formi, cztoby osnova `id-` byla vidna i glagol nje sovpadal s `jesti`.
    /// `-jti` nje jest rusinskoje okonczanije.
    fn read<'a>(word: impl Into<VerbLemma<'a>>) -> Option<Self> {
        let (word, consonant) = match word.into() {
            VerbLemma::Citation(word) => (word, None),
            VerbLemma::Sti(word, c) => (word, Some(c)),
        };
        let parsed = ruthenian_orthography::Ruthenian::parse(word).ok()?;
        let marked = parsed.is_marked();
        let lower = parsed.word().to_lowercase();
        if !lower.chars().all(|c| c.is_ascii_alphabetic() || c == '\'') {
            return None;
        }
        let stem = lower
            .strip_suffix("tj")
            .or_else(|| lower.strip_suffix("ti"))?;
        let vocalic = stem.ends_with(['a', 'e', 'i', 'o', 'u', 'y']);
        if vocalic && lower.ends_with("ti") {
            return None;
        }
        let ending = if vocalic { "tj" } else { "ti" };
        if vowels(stem) == 0 {
            return None;
        }
        let root = vocalic_root(stem).unwrap_or_else(|| unprefixed(stem));
        let prefix = &stem[..stem.len() - root.len()];
        // `prosi-` i `uczi-` nje jesut `pro-` + `si-` i `u-` + `czi-`: takih
        // korjenjev njet, i `-i-` tu jest okonczanije osnovy.
        let mono = vowels(root) == 1 && (!root.ends_with('i') || vocalic_root(stem).is_some());
        if ending == "ti" && (stem.ends_with(['j', 't']) || (stem.ends_with('d') && root != "id")) {
            return None;
        }
        let citation = format!("{stem}{ending}");
        let bare = &citation[prefix.len()..];
        if let Some(base) = citation.strip_suffix("sti") {
            let c = consonant
                .or_else(|| {
                    STI_DEFAULTS
                        .iter()
                        .find(|row| row.0 == bare)
                        .map(|row| row.1)
                })
                .unwrap_or(Sti::S);
            let last = match c {
                Sti::S => "s",
                Sti::D => "d",
                Sti::T => "t",
                Sti::St => "st",
            };
            let infinitive = format!("{base}{last}");
            return Some(Self {
                citation,
                present: infinitive.clone(),
                infinitive,
                mono,
                class: Class::One,
            });
        }
        if consonant.is_some() {
            return None;
        }
        if let Some(&(_, past, present)) = HIDDEN_STEMS.iter().find(|row| row.0 == bare) {
            return Some(Self {
                citation,
                infinitive: format!("{prefix}{past}"),
                present: format!("{prefix}{present}"),
                mono,
                class: Class::One,
            });
        }
        let infinitive = stem.to_string();
        if let Some((present, class)) = bare_root(stem).filter(|_| marked) {
            return Some(Self {
                citation,
                infinitive,
                present,
                mono,
                class,
            });
        }
        let class = if infinitive.ends_with("ova") {
            Class::Two
        } else if infinitive.ends_with("nu") {
            Class::Three
        } else if infinitive.ends_with('i') {
            if mono { Class::One } else { Class::Four }
        } else if infinitive.ends_with(['e']) {
            // `-jetj` as `-atj`: the vowel stays, and the mark says that it drops. In `*ter-ti` it
            // is the vowel of pleophony, and the root keeps its own: `tjerjetj'`, `tjeru`.
            match marked {
                false => Class::One,
                true if infinitive.ends_with("erje") => Class::Three,
                true => Class::Five,
            }
        } else if infinitive.ends_with('y') {
            Class::One
        } else if infinitive.ends_with('a') {
            // The one ending that cannot decide for itself; the mark decides.
            let bare = &infinitive[..infinitive.len() - 1];
            match marked {
                false => Class::One,
                true if ends_with_hushing(bare) || bare.ends_with("oj") => Class::Five,
                true => Class::Six,
            }
        } else {
            Class::One
        };
        let present = match class {
            Class::One if ending == "ti" => infinitive.clone(),
            Class::One => format!("{stem}j"),
            Class::Two => format!("{}uj", stem.strip_suffix("ova").unwrap_or(stem)),
            Class::Five => stem
                .trim_end_matches('a')
                .strip_suffix("je")
                .unwrap_or(&stem[..stem.len() - 1])
                .to_string(),
            Class::Three | Class::Four => stem
                .strip_suffix("je")
                .unwrap_or(&stem[..stem.len() - 1])
                .to_string(),
            Class::Six => mutate_present_stem(&stem[..stem.len() - 1]),
        };
        Some(Self {
            citation,
            infinitive,
            present,
            mono,
            class,
        })
    }

    /// Pjerjed `j` i pjerjednim glasnym zadnjejazycznyj soglasnyj pjervogo
    /// klasogo poluczajet pjervuju palatalizaciju (§2.4): `mogu`, `mozzesz`.
    fn join_present(&self, ending: &str) -> String {
        if !self.class.second_conjugation()
            && self.present.ends_with(['k', 'g', 'h'])
            && ending.starts_with(['j', 'i', 'e'])
        {
            join(&palatalize(&self.present, Palatal::First), ending)
        } else {
            join(&self.present, ending)
        }
    }
}

/// Sprjagajet glagol v **njeproszedszom vrjemji**, jedinstvjennom sintjeticzeskom
/// vrjemji jazykogo (§7.1).
///
/// To jest nastojaszczeje vrjemja njesovjerszennogo glagologo i buduszczeje vrjemja
/// sovjerszennogo: morfologija jest ta zze, i rozliczen toliko smysl (§7.8).
/// Poetomu nje jest ni `Present`, ni `Future`, i vrjemja nje jest paramjetr.
///
/// **Vsjakoje proszedszeje vrjemja jest sostavno.** Pjerfjekt jest [`bytj`] i
/// [`l_participle`], pljuskvampjerfjekt — to zze s `byl` mjezzdu jimi, a
/// buduszczeje vrjemja njesovjerszennogo vidogo — [`future_auxiliary`] i
/// [`infinitive`]. Tje formy slagajut [`perfect`], [`pluperfect`] i [`future`].
///
/// Jesli slovo njeljzja proczitatj jako glagol, funkcija vozvraszczajet
/// `UNREADABLE`.
///
/// ```
/// use ruthenian_core::{verb, Number::*, Person::*};
///
/// // §7.4, class 1: the theme vowel stays and `-j-` is added.
/// assert_eq!(verb("czitatj", First, Singular), "czitaju");
/// assert_eq!(verb("czitatj", Second, Singular), "czitajesz");
/// assert_eq!(verb("czitatj", Third, Singular), "czitajet");
/// assert_eq!(verb("czitatj", First, Dual), "czitajevje");
/// assert_eq!(verb("czitatj", Third, Plural), "czitajut");
///
/// // `pro-` in `prositj` and `u-` in `uczitj` belong to the root: class 4.
/// assert_eq!(verb("prositj", First, Singular), "proszu");
/// assert_eq!(verb("sprositj", Third, Singular), "sprosit");
/// assert_eq!(verb("uczitj", First, Singular), "uczu");
/// assert_eq!(verb("mstitj", Third, Plural), "mstjat");
/// // A root that ends in its own `-i` keeps it: class 1.
/// assert_eq!(verb("prolitj", First, Singular), "proliju");
/// assert_eq!(verb("naszitj", First, Singular), "nasziju");
/// assert_eq!(verb("obvitj", First, Singular), "obviju");
///
/// // Class 6, which the word-final mark selects.
/// assert_eq!(verb("pisatj'", First, Singular), "piszu");
/// assert_eq!(verb("pisatj'", Second, Singular), "piszesz");
/// // A root with no vowel of its own shows it in the present.
/// assert_eq!(verb("sobratj'", First, Singular), "sobjeru");
/// assert_eq!(verb("gnatj'", First, Singular), "zzenu");
/// assert_eq!(verb("zvatj'", Third, Singular), "zovjet");
/// assert_eq!(verb("lgatj'", Second, Singular), "lzzesz");
/// assert_eq!(verb("vratj'", First, Singular), "vru");
/// assert_eq!(verb("naczatj'", Third, Singular), "nacznjet");
/// assert_eq!(verb("podnjatj'", First, Singular), "podnimu");
/// // `s-` and `u-` in `supitj` and `o-`, `do-` in `odobritj` are no prefixes.
/// assert_eq!(verb("supitj", First, Singular), "suplju");
/// assert_eq!(verb("odobritj", Third, Singular), "odobrit");
/// assert_eq!(verb("naduszitj", Third, Singular), "naduszit");
/// assert_eq!(verb("ob'jatj'", First, Singular), "obimu");
/// assert_eq!(verb("odjetj", First, Singular), "odjenu");
/// // Without the mark it is class 1 and a different verb.
/// assert_eq!(verb("pisatj", First, Singular), "pisaju");
/// ```
pub fn verb<'a>(word: impl Into<VerbLemma<'a>>, person: Person, number: Number) -> String {
    match Verb::read(word) {
        Some(v) => present(&v, person, number),
        None => UNREADABLE.to_string(),
    }
}

/// Sprjagajet proczitanyj glagol v njeproszedszom vrjemji (§7.4): nastojaszczaja
/// osnova i okonczanije iz [`NON_PAST`].
///
/// Pjervoje lico jedinstvjennogo czislogo jest `-u` v pjervom sprjazzeniji i `-ju`
/// v vtorom. Kogda osnova mutirujet (§7.3 i §7.11, klasy 4 i 5), mutacija juzze
/// davajet palataljnyj eljemjent, i okonczanije jest goloje `-u`: `ljublju`,
/// `vidzzu`; `govorju` jest toliko potomu, czto `govor-` nje imjejet niczego, czto by
/// mutirovalo.
fn present(v: &Verb, person: Person, number: Number) -> String {
    use Number::*;
    use Person::*;
    let stem = &v.present;

    // §7.4's 1sg is `-u` in the 1st conjugation and `-ju` in the 2nd. Where the
    // stem mutates (§7.3, classes 4 and 5), the mutation already supplies the
    // palatal element, so the ending is the bare `-u`: `ljublju`, `vidzzu`, and
    // `govorju` only because `govor-` has nothing to mutate.
    if person == First && number == Singular {
        if !v.class.second_conjugation() {
            return join(stem, "u");
        }
        if v.class.mutates_in_1sg() {
            let mutated = mutate_present_stem(stem);
            if mutated != *stem {
                return join(&mutated, "u");
            }
        }
        return join(stem, "ju");
    }

    let col = usize::from(v.class.second_conjugation());
    let Some((ending, _)) = crate::dsl::lookup(NON_PAST, (person, number), col) else {
        // The 1sg row is deliberately absent — handled above — so this is
        // unreachable for every real query; UNREADABLE is the declared
        // fallback, and the corpus walks all nine cells of both conjugations.
        return UNREADABLE.to_string();
    };
    v.join_present(ending)
}

crate::dsl::table! {
    /// §7.3/§7.4 — okonczanija njeproszedszego vrjemjy, odin stolbjec na
    /// sprjazzenije.
    ///
    /// | | Jedinstvjennoje | **Dvojstvjennoje** | Mnozzestvjennoje |
    /// |---|---|---|---|
    /// | **pjervoje sprjazzenije** | | | |
    /// | 1 | `-u` | `-jevje` | `-jemy` |
    /// | 2 | `-jesz` | `-jeta` | `-jetje` |
    /// | 3 | `-jet` | `-jetje` | `-ut` |
    /// | **vtoroje sprjazzenije** | | | |
    /// | 1 | `-ju` | `-ivje` | `-imy` |
    /// | 2 | `-isz` | `-ita` | `-itje` |
    /// | 3 | `-it` | `-itje` | `-jat` |
    ///
    /// `czitatj`: `czitaju, czitajesz, czitajet` · `czitajevje, czitajeta, czitajetje`
    /// · `czitajemy, czitajetje, czitajut`.
    ///
    /// Cjelaja raznica jest tjematiczeskij glasnyj: `-je-` protiv `-i-`, i trjetjeje
    /// lico mnozzestvjennogo czislogo `-ut` protiv `-jat`. Stroki pjervogo licogo
    /// jedinstvjennogo czislogo **namjerjeno nje jest**: to jest `-u`/`-ju`, i rjeszajet
    /// mutacija samoj osnovy (§7.4). To jest logika o osnovi, a nje jaczejka toj
    /// tablicy.
    pub const NON_PAST: [(Person, Number); 2] = [
        //                                        1st        2nd
        (Person::Second, Number::Singular) =>  "jesz",   "isz";
        (Person::Third,  Number::Singular) =>  "jet",     "it";
        (Person::First,  Number::Dual)     =>  "jevje",   "ivje";
        (Person::Second, Number::Dual)     =>  "jeta",    "ita";
        (Person::Third,  Number::Dual)     =>  "jetje",   "itje";
        (Person::First,  Number::Plural)   =>  "jemy",    "imy";
        (Person::Second, Number::Plural)   =>  "jetje",   "itje";
        (Person::Third,  Number::Plural)   =>  "ut",      "jat";
    ];
}

/// Povjelitjeljnoje naklonjenije (§7.10): nastojaszczaja osnova i `-i`, ili golaja
/// osnova po `j`.
///
/// | | Jedinstvjennoje | Dvojstvjennoje | Mnozzestvjennoje |
/// |---|---|---|---|
/// | 2 | `czitaj` | `czitajta` | `czitajtje` |
/// | 1 (pobuditjeljnoje) | — | `czitajvje` | `czitajmy` |
///
/// **Sintjeticzeskogo trjetjego licogo i pjervogo licogo jedinstvjennogo czislogo
/// nje jest.** Ni odin slavjanskij jazyk jih nje strojit, i §7.10 trjebujet
/// czasticu i izjavitjeljnoje naklonjenije nastojaszczego vrjemjy — `da idjet`,
/// `nehaj idjet`, `pustj idjet`. Dlja tjeh jaczejkov funkcija vozvraszczajet imjenno
/// tu formu nastojaszczego vrjemjy, k kotoroj sja czastica prisojedinjajet;
/// czasticu davajet vyzyvajuszczij kod. To jest ukazanaja zamjena iz spisoka v
/// [`crate::fallback`].
///
/// Glagol `bytj` imjejet tu svoj korjenj `bud-` (§7.9): `budj`, `budjta`, `budjtje`,
/// `budjvje`, `budjmy`.
///
/// ```
/// use ruthenian_core::{imperative, verb, Number::*, Person::*};
///
/// assert_eq!(imperative("czitatj", Second, Singular), "czitaj");
/// assert_eq!(imperative("czitatj", Second, Dual), "czitajta");
/// assert_eq!(imperative("czitatj", Second, Plural), "czitajtje");
/// assert_eq!(imperative("czitatj", First, Dual), "czitajvje");
/// assert_eq!(imperative("czitatj", First, Plural), "czitajmy");
///
/// // A stem that does not end in `j` takes the `-i`.
/// assert_eq!(imperative("govoritj", Second, Singular), "govori");
/// assert_eq!(imperative("pisatj'", Second, Singular), "piszi");
///
/// // The two cells the language builds with a particle instead.
/// assert_eq!(imperative("czitatj", Third, Singular), verb("czitatj", Third, Singular));
/// ```
pub fn imperative<'a>(word: impl Into<VerbLemma<'a>>, person: Person, number: Number) -> String {
    use Number::*;
    use Person::*;
    let Some(v) = Verb::read(word) else {
        return UNREADABLE.to_string();
    };
    // §7.9's imperative is `bud-`, a root the present stem `byj-` cannot reach:
    // `bytj` is suppletive, and this is the one cell of it the general path
    // would otherwise get wrong (`byj` for `budj`).
    if v.infinitive == "by" {
        return match (person, number) {
            (Second, Singular) => "budj".to_string(),
            (Second, Dual) => "budjta".to_string(),
            (Second, Plural) => "budjtje".to_string(),
            (First, Dual) => "budjvje".to_string(),
            (First, Plural) => "budjmy".to_string(),
            _ => bytj(person, number),
        };
    }
    // §7.10 gives no synthetic form here; the present indicative is what the
    // particle attaches to.
    if matches!((person, number), (Third, _) | (First, Singular)) {
        return present(&v, person, number);
    }
    let base = match v.present.ends_with('j') {
        true => v.present,
        false => v.join_present("i"),
    };
    let Some((ending, _)) = crate::dsl::lookup(IMPERATIVE, (person, number), 0) else {
        // Third persons and the 1sg returned above as the present indicative.
        return UNREADABLE.to_string();
    };
    format!("{base}{ending}")
}

crate::dsl::table! {
    /// §7.10 — pjatj sintjeticzeskih jaczejkov povjelitjeljnogo naklonjenijego, na
    /// povjelitjeljnoj osnovi.
    ///
    /// Ta osnova jest nastojaszczaja osnova i `-i`, ili golaja osnova po `j`.
    /// Trjetjeje lico i pjervoje lico jedinstvjennogo czislogo nje imjejut stroki: ni
    /// odin slavjanskij jazyk jih nje strojit, i ukazanaja zamjena jest forma
    /// nastojaszczego vrjemjy, k kotoroj sja czastica prisojedinjajet (`da idjet`).
    pub const IMPERATIVE: [(Person, Number); 1] = [
        (Person::Second, Number::Singular) =>  "";
        (Person::Second, Number::Dual)     =>  "ta";
        (Person::Second, Number::Plural)   =>  "tje";
        (Person::First,  Number::Dual)     =>  "vje";
        (Person::First,  Number::Plural)   =>  "my";
    ];
}

/// Infinitiv: sama citatnaja forma, bjez znakogo klasogo.
///
/// Tot znak jest morfologija, a nje zvuk (§2.1), i poetomu nje jest czastj
/// slovogo: `pisatj'` jest citatnaja forma, a `pisatj` jest jeje infinitiv.
/// Po glasnom stojit `-tj`, po soglasnom `-ti` (`njesti`, `idti`, `pjekti`,
/// `mogti`, `tjekti`, §7.3). `njestj` jest dopuszczeno toliko na vhodi;
/// citatnaja forma jest `njesti`. Glagol `idti` hranit `d` osnovy.
///
/// ```
/// use ruthenian_core::infinitive;
/// assert_eq!(infinitive("czitatj"), "czitatj");
/// assert_eq!(infinitive("pisatj'"), "pisatj");
/// assert_eq!(infinitive("Govoritj"), "govoritj");
/// ```
pub fn infinitive<'a>(word: impl Into<VerbLemma<'a>>) -> String {
    match Verb::read(word) {
        Some(v) => v.citation,
        None => UNREADABLE.to_string(),
    }
}

/// Priczastije na `-l` (§7.7), kotoroje sja soglasujet v rodi i czisli.
///
/// | | Muzzskoj | Zzenskij | Srjednij | Dvojstvjennoje | Mnozzestvjennoje |
/// |---|---|---|---|---|---|
/// | | `czital` | `czitala` | `czitalo` | `czitala` | `czitali` |
///
/// Pjerjed `l` soglasnyje `d` i `t` otpadajut (`vjesti` → `vjel`, `vjela`).
/// Inyje soglasnyje ostajut sja: `njesti` → `njesl`, `mogti` → `mogl`, `pjekti` → `pjekl`.
///
/// To jest polovina pjerfjektogo i pljuskvampjerfjektogo:
///
/// - **pjerfjekt**: `jesm czital`
/// - **pljuskvampjerfjekt**: `jesm byl czital`
///
/// Nje jako v russkom jazyci, svjazka **nje** otpadajet: `jesm czital`, a nje
/// `*czital`.
///
/// Pljuskvampjerfjekt primjenjajet to zze srjedstvo dva raza: `byl` jest
/// priczastije na `-l` glagologo `bytj`. Prjezznjaja rjedakcija jest imjela
/// `byh czital` rjadom s `bjah czital` — vspomogatjeljnyj glagol v aoristi protiv
/// vspomogatjeljnogo glagologo v impjerfjekti. Oba jestje isczeznula s
/// sintjeticzeskimi proszedszimi formami, kotoryje jih jesut nosili (§7.1); a to,
/// czto jih zamjenjajet, nje trjebujet formy, kotoroj jazyk juzze nje jest imjel.
///
/// Stolbjec dvojstvjennogo czislogo jest odina forma dlja trjeh rodov, i stolbjec
/// mnozzestvjennogo czislogo takozze.
///
/// ```
/// use ruthenian_core::{l_participle, Gender::*, Number::*};
///
/// assert_eq!(l_participle("czitatj", Masculine, Singular), "czital");
/// assert_eq!(l_participle("czitatj", Feminine, Singular), "czitala");
/// assert_eq!(l_participle("czitatj", Neuter, Singular), "czitalo");
/// assert_eq!(l_participle("czitatj", Masculine, Dual), "czitala");
/// assert_eq!(l_participle("czitatj", Masculine, Plural), "czitali");
/// ```
pub fn l_participle<'a>(word: impl Into<VerbLemma<'a>>, gender: Gender, number: Number) -> String {
    let Some(v) = Verb::read(word) else {
        return UNREADABLE.to_string();
    };
    let ending = match number {
        // §7.7's dual column is one form for all three genders.
        Number::Dual => "la",
        Number::Plural => "li",
        Number::Singular => match gender {
            Gender::Masculine => "l",
            Gender::Feminine => "la",
            Gender::Neuter => "lo",
        },
    };
    join(
        v.infinitive
            .strip_suffix(['d', 't'])
            .unwrap_or(&v.infinitive),
        ending,
    )
}

/// Infinitivnaja osnova glagola (§7.3): osnova bjez `-tj` ili `-ti`, s jeje
/// nastojaszczim posljednim soglasnym.
///
/// Slovoobrazovanije (§8) strojit na toj osnovi, a nje na zapisi infinitivogo:
/// `vjesti` skryvajet `d`, i odin zapis jego nje pokazyvajet.
///
/// Jesli slovo njeljzja proczitatj jako glagol, funkcija vozvraszczajet
/// `UNREADABLE`.
///
/// ```
/// use ruthenian_core::infinitive_stem;
/// assert_eq!(infinitive_stem("czitatj"), "czita");
/// assert_eq!(infinitive_stem("pjekti"), "pjek");
/// assert_eq!(infinitive_stem("vjesti"), "vjed");
/// assert_eq!(infinitive_stem("idti"), "id");
/// assert_eq!(infinitive_stem("dom"), "?");
/// ```
pub fn infinitive_stem<'a>(word: impl Into<VerbLemma<'a>>) -> String {
    match Verb::read(word) {
        Some(v) => v.infinitive,
        None => UNREADABLE.to_string(),
    }
}

/// `bytj`, svjazka (§7.9) — **jedinstvjennyj** suppletivnyj glagol jazykogo, v
/// nastojaszczom vrjemji.
///
/// On jest njepraviljnyj i samyj czastyj glagol jazykogo. To jest polnaja
/// starocjerkovnoslavjanskaja paradigma, s dvojstvjennym czislom, i svjazka
/// **nikogda nje otpadajet**.
///
/// | | Jedinstvjennoje | Dvojstvjennoje | Mnozzestvjennoje |
/// |---|---|---|---|
/// | **nastojaszczeje** | `jesm`, `jesi`, `jest` | `jesvje`, `jesta`, `jestje` | `jesmy`, `jestje`, `jesut` |
/// | **buduszczeje** | `budu`, `budjesz`, `budjet` | `budjevje`, `budjeta`, `budjetje` | `budjemy`, `budjetje`, `budut` |
///
/// Svjazka imjejet osobyje funkcijy, a nje osobyj hod v obszczom putji: inacze by
/// jeje njepraviljnostj byla rozbrosana po kazzdoj stupjeni togo putjego, i niczto
/// by nje govorilo czitatjelju, czto nado najti pjatj mjestov.
///
/// **Dva korjenja, dvje funkciji.** `jes-` jest nastojaszczeje vrjemja, a `bud-`
/// buduszczeje ([`future_auxiliary`]). Ona jestje sojedinjena suppletivno, a nje
/// jestje odina osnova s dvoma sprjazzenijema. Poetomu rozdjeljnyje imjena
/// govorjat o jih pravdu — i bjez sintjeticzeskogo proszedszego (§7.1) ona nje
/// imjejetje obszczego paramjetrogo dlja vrjemjy.
///
/// **Stroki proszedszego nje jest.** `bjah` jest isczeznulo s ostaljnym
/// sintjeticzeskim proszedszim (§7.1), i svjazka nje jest svobodna ot pravila,
/// kotoroje hranit ostaljnyj jazyk. Pljuskvampjerfjekt, kotoryj sja jest na jem
/// strojil, nynje sja slagajet iz `byl`, priczastija na `-l` togo zze glagologo
/// (primjer nizze).
///
/// Priczastije `byl/byla/bylo/byli`; infinitiv `bytj`; povjelitjeljnoje
/// naklonjenije `budj`.
///
/// Infinitiv jest `bytj`, a nje `byti`: klasy §7.3 djelajut `-tj` okonczanijem
/// rusinskogo infinitivogo po glasnom, i §7.2 juzze piszet `bytj` v spisoci glagolov
/// s formoj `pitj` i `mytj`. `byti` jest byla starocjerkovnoslavjanskaja citatnaja
/// forma, sohranjena bjez pricziny.
///
/// **Odina iz tjem formam jest praviljna i nje jest zapisana ni v odinom mjesti.**
/// Priczastije jest pravilo §7.7 na osnovi `by-`, i jega davajet obycznyj
/// mjehanizm iz citatnoj formy `bytj`. Suppletivny jesut nastojaszczeje vrjemja,
/// buduszczeje vrjemja i povjelitjeljnoje naklonjenije — dva korjenja i trjetjaja
/// osnova; a jako v jazyci juzze nje jest paramjetrogo dlja vrjemjy, kazzdoje imjejet
/// svoju funkciju: [`bytj`], [`future_auxiliary`] i [`imperative`].
///
/// Nuljevaja svjazka russkogo jazykogo (`он врач`) jest vostocznoslavjanskaja
/// novacija. Rusinskij jazyk sljedujet starocjerkovnoslavjanskomu, poljskomu i
/// ukrainskomu: `on jest vracz`.
///
/// # `bytj` jest jedinstvjennyj suppletivnyj glagol, i to namjerjeno
///
/// §1 ustranjajet suppletivizm v vsjakom inom mjesti. `bytj` jega sohranjajet, jako
/// to jest samyj czastyj glagol jazykogo i kazzdyj indojevropjejskij jazyk tjerpit
/// suppletivizm imjenno v tom slovi — latinskoje `sum`/`fui`, anglijskoje
/// `is`/`was`/`been`, starocjerkovnoslavjanskoje `jesmь`/`byxъ`/`bǫdǫ`.
///
/// Osnovy i jih istoczniki. Nastojaszczeje vrjemja jest `jes-` v kazzdoj jaczejci
/// i nosit **atjematiczeskije** okonczanija — `-m`, `-si`, `-t`, potom obszczije
/// `-vje`, `-ta`, `-tje`, `-my`, `-tje`, `-ut`. Poczti kazzdaja forma jest
/// zasvjedjetjeljstvovana forma v rusinskom pisjmi: `jesmь` i `estь` tjerjajut jery
/// i davajut `jesm` i `jest`, `esvě` piszet svoj jatj i davajet `jesvje`, a
/// cjerkovnoslavjanskij jazyk prjamo zasvjedjetjeljstvujet `есмы` dlja `jesmy`.
/// `jesi` jest `jes` + `-si`, i `ss` sja piszet odin raz. To slijanije nje jest
/// iskljuczenije, a samoje staroje pravilo paradigmy: praindojevropjejskoje
/// `*h₁és-si` sja jest juzze uprostilo v `*h₁ési`. Tak `jesi` jest rjezuljtat toj
/// djerivacijy bjez izmjenjenijego, ot praindojevropjejskoga jazyka czerjez
/// starocjerkovnoslavjanskij (`ѥси`) do starorusska (`еси`).
///
/// Toliko dvje jaczejci jestje sobstvjenno rusinski. Trjetjeje lico
/// mnozzestvjennogo czislogo jest bylo `sǫtъ` — praindojevropjejskaja **nuljevaja
/// stupjenj** `*h₁s-énti`, ablaut togo rodogo, kotoryj §2.5 i §3.9 ustranjajut v
/// vsjakom inom mjesti. Ono jest vyrovnjano v `jes-` + `-ut`: `jesut`, jako
/// sjerbohorvatskij jazyk jest vyrovnjal svoje v `jesu`. A
/// starocjerkovnoslavjanskoje pjervoje lico mnozzestvjennogo czislogo `ѥсмъ` by
/// sovpadalo s pjervym licom jedinstvjennogo czislogo, kogda jery otpadajut
/// (`jesmь` i `jesmъ` sja niczem inym nje rozliczajetje); to juzze ispravljajet
/// zasvjedjetjeljstvovanoje srjednjevjekovoje `есмы`:
///
/// | mjesto | osnova | iz | praviljno? |
/// |---|---|---|---|
/// | nastojaszczeje vrjemja | `jes-`, v kazzdoj jaczejci | praindojevropjejskoje `*h₁es-` «bytj, suszczestvovatj» | **da** — atjematiczeskije okonczanija na odinoj osnovi |
/// | priczastije na `-l` | `by-` | `*bʰuH-` | **da** — pravilo §7.7 na toj zze osnovi |
/// | buduszczeje vrjemja | `bud-` | `*bʰuH-`, nosovoje nastojaszczeje | nje |
/// | povjelitjeljnoje naklonjenije | `bud-` | `*bʰuH-` | nje |
///
/// **Rozdjeljenije na dva glagola jest bylo rozsmotrjeno i otklonjeno.** `*h₁es-`
/// davajet toliko nastojaszczeje vrjemja, i paradigmu by mozzno bylo czitatj jako
/// stativnuju svjazku `jesm` (toliko nastojaszczeje vrjemja) rjadom s
/// dinamiczeskim glagolom `bytj` «bytj, stanovitj sja». To jest nastojaszczeje
/// tipologiczeskoje rozliczije (irlandskoje `is`/`tá`, ispanskoje `ser`/`estar`),
/// i ono by dalo priczinu dvoma vspomogatjeljnyma glagoloma §7.7: pjerfjekt by
/// bral stativnuju svjazku, a pljuskvampjerfjekt dinamiczeskij glagol.
///
/// To jest otklonjeno, jako rozdjeljenije nje ustranjajet suppletivizmogo: glagol
/// ot `*bʰuH-` sam imjejet `by-` protiv `bud-`. Cjena by byla vyravnivanije na odinu
/// iz tjem osnovam. Na `bud-` — potirja `bytj`, `byl` i proszedszego, s formoj
/// `budjel`; na `by-` — potirja `budu`, samogo uznavajemogo znakogo buduszczego
/// vrjemjy v slavjanskih jazykah. V oboju sluczaju sja tjerjajet obszczeslavjanskij
/// matjerial, kotoryj kazzdyj slavjanin uznavajet s pjerva vzgljada. Odin
/// suppletivnyj glagol jest maljejszaja cjena.
///
/// ```
/// use ruthenian_core::{bytj, Number::*, Person::*};
///
/// assert_eq!(bytj(First, Singular), "jesm");
/// assert_eq!(bytj(Second, Singular), "jesi");
/// assert_eq!(bytj(Third, Singular), "jest");
/// assert_eq!(bytj(First, Dual), "jesvje");
/// assert_eq!(bytj(Third, Plural), "jesut");
/// ```
pub fn bytj(person: Person, number: Number) -> String {
    use Number::*;
    use Person::*;
    match (person, number) {
        (First, Singular) => "jesm",
        (Second, Singular) => "jesi",
        (Third, Singular) => "jest",
        (First, Dual) => "jesvje",
        (Second, Dual) => "jesta",
        (Third, Dual) => "jestje",
        (First, Plural) => "jesmy",
        (Second, Plural) => "jestje",
        (Third, Plural) => "jesut",
    }
    .to_string()
}

/// `budu` (§7.8) — vspomogatjeljnyj glagol, kotoryj strojit buduszczeje vrjemja
/// njesovjerszennogo vidogo.
///
/// | | Sovjerszennyj vid | Njesovjerszennyj vid |
/// |---|---|---|
/// | | okonczanija nastojaszczego vrjemjy, smysl buduszczego — `poczitaju` | `budu` + infinitiv — `budu czitatj` |
///
/// `budu, budjesz, budjet` · `budjevje, budjeta, budjetje` · `budjemy, budjetje,
/// budut`.
///
/// On imjejet svoju funkciju, a nje jest vtoroje vrjemja funkcijy [`bytj`], jako
/// `bud-` jest inoj korjenj, nje `jes-`: ona jestje sojedinjena suppletivno, a nje
/// jestje odina osnova s dvoma sprjazzenijema. Vrjemjy `Future` nje jest, jako
/// buduszczeje vrjemja praviljnogo glagologo jest ili to zze, czto jego `NonPast`
/// (sovjerszennyj vid), ili dva slovi (njesovjerszennyj vid), i ni odino nje
/// trjebujet osobogo mjestogo.
///
/// ```
/// use ruthenian_core::{future_auxiliary, Number::*, Person::*};
///
/// assert_eq!(future_auxiliary(First, Singular), "budu");
/// assert_eq!(future_auxiliary(Second, Singular), "budjesz");
/// assert_eq!(future_auxiliary(Third, Plural), "budut");
/// ```
pub fn future_auxiliary(person: Person, number: Number) -> String {
    use Number::*;
    use Person::*;
    match (person, number) {
        (First, Singular) => "budu",
        (Second, Singular) => "budjesz",
        (Third, Singular) => "budjet",
        (First, Dual) => "budjevje",
        (Second, Dual) => "budjeta",
        (Third, Dual) => "budjetje",
        (First, Plural) => "budjemy",
        (Second, Plural) => "budjetje",
        (Third, Plural) => "budut",
    }
    .to_string()
}

/// §7.7. Pjerfjekt: svjazka i priczastije na `-l`. Svjazka nje otpadajet.
///
/// ```
/// use ruthenian_core::{perfect, Gender::Masculine, Number::Singular, Person::First};
/// assert_eq!(perfect("czitatj", First, Singular, Masculine), "jesm czital");
/// ```
pub fn perfect<'a>(
    word: impl Into<VerbLemma<'a>>,
    person: Person,
    number: Number,
    gender: Gender,
) -> String {
    let past = l_participle(word, gender, number);
    if past == UNREADABLE {
        return past;
    }
    format!("{} {past}", bytj(person, number))
}

/// §7.7. Pljuskvampjerfjekt: mjezzdu svjazkoj i priczastijem stojit priczastije
/// glagologo `bytj`. Oba priczastija sja soglasujetje v rodi i czisli.
///
/// ```
/// use ruthenian_core::{pluperfect, Gender::Feminine, Number::Singular, Person::First};
/// assert_eq!(pluperfect("czitatj", First, Singular, Feminine), "jesm byla czitala");
/// ```
pub fn pluperfect<'a>(
    word: impl Into<VerbLemma<'a>>,
    person: Person,
    number: Number,
    gender: Gender,
) -> String {
    let past = l_participle(word, gender, number);
    if past == UNREADABLE {
        return past;
    }
    format!(
        "{} {} {past}",
        bytj(person, number),
        l_participle("bytj", gender, number)
    )
}

/// §7.8. Buduszczeje vrjemja njesovjerszennogo vidogo: `budu` i infinitiv.
/// Pri `bytj` infinitiv otpadajet (§7.9). Dlja sovjerszennogo vidogo sluzzit [`verb`].
///
/// ```
/// use ruthenian_core::{future, Number::Singular, Person::First};
/// assert_eq!(future("czitatj", First, Singular), "budu czitatj");
/// assert_eq!(future("bytj", First, Singular), "budu");
/// ```
pub fn future<'a>(word: impl Into<VerbLemma<'a>>, person: Person, number: Number) -> String {
    let inf = infinitive(word);
    match inf.as_str() {
        UNREADABLE => inf,
        "bytj" => future_auxiliary(person, number),
        _ => format!("{} {inf}", future_auxiliary(person, number)),
    }
}

/// §7.10. Uslovnoje naklonjenije: priczastije na `-l` i njeizmjenjajemaja
/// czastica `by`, bjez svjazki. V prjedlozzeniji `by` stojit na vtorom mjesti,
/// po `li` i pjerjed mjestoimjenijami (§10.1a).
///
/// ```
/// use ruthenian_core::{conditional, Gender::Masculine, Number::Singular};
/// assert_eq!(conditional("czitatj", Masculine, Singular), "czital by");
/// ```
pub fn conditional<'a>(word: impl Into<VerbLemma<'a>>, gender: Gender, number: Number) -> String {
    let past = l_participle(word, gender, number);
    if past == UNREADABLE {
        return past;
    }
    format!("{past} by")
}

/// Vsjakaja sintjeticzeskaja jaczejka odinogo glagologo: 3 lica × 3 czisla.
///
/// Zakon 2 — ta funkcija vyzyvajet [`verb`] i sama niczego nje vyczisljajet.
///
/// ```
/// use ruthenian_core::verb_paradigm;
/// assert_eq!(verb_paradigm("czitatj").len(), 9);
/// ```
pub fn verb_paradigm<'a>(word: impl Into<VerbLemma<'a>>) -> Vec<(Person, Number, String)> {
    let word = word.into();
    let mut out = Vec::with_capacity(9);
    for number in Number::ALL {
        for person in Person::ALL {
            out.push((person, number, verb(word, person, number)));
        }
    }
    out
}

// --- §7.12 participles and gerunds ------------------------------------------

/// Svjazka nje imjejet praviljnoj nastojaszczoj osnovy (§7.9) i nje imjejet
/// stradatjeljnogo zalogogo. Dlja tjeh formov zamjena jest [`ABSENT`].
/// Dlja inyh glagolov citatnaja forma nje pokazyvajet ni pjerjehodnosti,
/// ni vidogo; funkcija strojit formu, no nje provjerjajet jeje suszczestvovanijego.
fn present_or_passive<'a>(
    word: impl Into<VerbLemma<'a>>,
    derive: impl FnOnce(Verb) -> String,
) -> String {
    match Verb::read(word) {
        Some(v) if v.citation == "bytj" => ABSENT.to_string(),
        Some(v) => derive(v),
        None => UNREADABLE.to_string(),
    }
}

/// Osnova **djejstvitjeljnogo priczastijego nastojaszczego vrjemjy** (§7.12):
/// `-uszcz-` v pjervom sprjazzeniji, `-jaszcz-` v vtorom, na nastojaszczoj osnovi.
///
/// Priczastije jest djerivacija, a nje jaczejka: funkcija vozvraszczajet **osnovu**
/// prilagatjeljnogo, kotoraja sja sklonjajet czerjez [`crate::adjective`] i
/// [`crate::short_adjective`] jako vsjakaja inaja, i v polnoj, i v kratkoj formi.
/// Poetomu prilagatjeljnoje imjejet toliko dva vhoda.
///
/// ```
/// use ruthenian_core::{present_active_participle as pap, adjective};
/// use ruthenian_core::{Case, Number, Gender, Animacy::Inanimate};
///
/// assert_eq!(pap("czitatj"), "czitajuszcz");
/// assert_eq!(pap("govoritj"), "govorjaszcz");
///
/// // and it declines
/// let long = adjective(&pap("czitatj"), Case::Nominative, Number::Singular,
///                      Gender::Masculine, Inanimate);
/// assert_eq!(long, "czitajuszczij");
/// ```
pub fn present_active_participle<'a>(word: impl Into<VerbLemma<'a>>) -> String {
    present_or_passive(word, |v| {
        v.join_present(if v.class.second_conjugation() {
            "jaszcz"
        } else {
            "uszcz"
        })
    })
}

/// Osnova **djejstvitjeljnogo priczastijego proszedszego vrjemjy** (§7.12):
/// `-vsz-` na infinitivnoj osnovi.
///
/// ```
/// use ruthenian_core::{past_active_participle as pap, adjective};
/// use ruthenian_core::{Case, Number, Gender, Animacy::Inanimate};
///
/// assert_eq!(pap("czitatj"), "czitavsz");
/// let long = adjective(&pap("czitatj"), Case::Nominative, Number::Singular,
///                      Gender::Masculine, Inanimate);
/// assert_eq!(long, "czitavszij");
/// ```
pub fn past_active_participle<'a>(word: impl Into<VerbLemma<'a>>) -> String {
    match Verb::read(word) {
        Some(v) => join(&v.infinitive, "vsz"),
        None => UNREADABLE.to_string(),
    }
}

/// Osnova **stradatjeljnogo priczastijego nastojaszczego vrjemjy** (§7.12):
/// `-jem-` v pjervom sprjazzeniji, `-im-` v vtorom, na nastojaszczoj osnovi.
///
/// ```
/// use ruthenian_core::{present_passive_participle as ppp, adjective};
/// use ruthenian_core::{Case, Number, Gender, Animacy::Inanimate};
///
/// assert_eq!(ppp("czitatj"), "czitajem");
/// assert_eq!(ppp("ljubitj"), "ljubim");
///
/// let long = adjective(&ppp("czitatj"), Case::Nominative, Number::Singular,
///                      Gender::Masculine, Inanimate);
/// assert_eq!(long, "czitajemyj");
/// ```
pub fn present_passive_participle<'a>(word: impl Into<VerbLemma<'a>>) -> String {
    present_or_passive(word, |v| {
        v.join_present(if v.class.second_conjugation() {
            "im"
        } else {
            "jem"
        })
    })
}

/// Osnova **stradatjeljnogo priczastijego proszedszego vrjemjy** (§7.12): `-n-`,
/// `-jen-` ili `-t-`; rjeszajet klas, i suffiks nje jest zapisan.
///
/// §7.12 govorit, czto rjeszajet klas, no nje govorit, jako. Djeljenije jest to
/// zze, czto v russkom jazyci, i ono sljedujet iz toga, czto kazzdyj klas djelajet
/// s osnovoj:
///
/// | | suffiks | na | priczina |
/// |---|---|---|---|
/// | klasy 4 i 5, osnova na soglasnyj v pjervom klasi | `-jen` | **nastojaszczaja** osnova | tjematiczeskij glasnyj jest ustranjen, i suffiks vstrjeczajet goluju osnovu |
/// | klas 3 i odnoslozznyj klas 1 na glasnyj | `-t` | infinitivnaja osnova | nje jest tjematiczeskogo glasnogo, kotoryj by nosil `-n` |
/// | inacze | `-n` | infinitivnaja osnova | tjematiczeskij glasnyj jest tam i nosit jega |
///
/// V klasah 4 i 5 gubnyj soglasnyj pjerjed `-jen` poluczajet `lj` (§7.11):
/// `ljubljen`, `objavljen`. V klasi 4 mutirujet kazzdyj soglasnyj, kak v imjeni djejstvija
/// (`propuszczenije`): `propuszczen`, `zamorozzen`. V klasi 5 `je` jest staryj jat: `vidjen`.
/// Pristavka nje davajet korjenju tjematiczeskogo glasnogo: `otkryt`, `prinjat`.
///
/// **`n` jest odino, nje udvojeno.** Russkij jazyk piszet `-nnyj` v polnoj formi
/// protiv `-n` v kratkoj (`прочитанный` / `прочитан`), i tak polnaja i kratkaja
/// forma imjejetje *razni* osnovi. Rusinskij jazyk piszet odino `n` v kazzdoj formi;
/// poetomu osnova jest odina, i priczastije jest prostaja osnova prilagatjeljnogo:
///
/// | glagol | osnova | polnaja forma | kratkaja forma |
/// |---|---|---|---|
/// | `poczitatj` | `poczitan` | `poczitanyj` | `poczitan` |
/// | `rjeszitj` | `rjeszen` | `rjeszenyj` | `rjeszen` |
/// | `bitj` | `bit` | `bityj` | `bit` |
///
/// Udvojenije v russkom jazyci jest pravilo pisjma, a nje rozliczije, kotoroje
/// jazyk trjebujet — ono niczego nje rozliczajet. Poetomu jego ustranjenije nje
/// stoit ni odinogo protivopostavljenijego i davajet priczastije, kotoroje jest
/// prostaja osnova prilagatjeljnogo.
///
/// ```
/// use ruthenian_core::{past_passive_participle as ppp, adjective, short_adjective};
/// use ruthenian_core::{Case, Number, Gender, Animacy::Inanimate};
///
/// // §7.12's own three examples.
/// assert_eq!(ppp("poczitatj"), "poczitan");
/// assert_eq!(ppp("rjeszitj"), "rjeszen");
/// assert_eq!(ppp("bitj"), "bit");
///
/// // -t also for the -nutj class, which has no theme vowel to carry an -n.
/// assert_eq!(ppp("dvinutj"), "dvinut");
/// assert_eq!(ppp("vidjetj'"), "vidjen");
///
/// // One stem, so the long and short forms are the same adjective.
/// let s = ppp("poczitatj");
/// let long = adjective(&s, Case::Nominative, Number::Singular, Gender::Masculine, Inanimate);
/// let short = short_adjective(&s, Case::Nominative, Number::Singular, Gender::Masculine, Inanimate);
/// assert_eq!((long.as_str(), short.as_str()), ("poczitanyj", "poczitan"));
/// ```
pub fn past_passive_participle<'a>(word: impl Into<VerbLemma<'a>>) -> String {
    present_or_passive(word, |v| match v.class {
        Class::Five if v.infinitive.ends_with('a') => join(&v.infinitive, "n"),
        Class::Four => join(&mutate_present_stem(&v.present), "jen"),
        Class::Five if v.present.ends_with(['p', 'b', 'm', 'v']) => {
            join(&mutate_present_stem(&v.present), "jen")
        }
        Class::Five => v.join_present("jen"),
        Class::One if !v.infinitive.ends_with(['a', 'e', 'i', 'o', 'u', 'y']) => {
            v.join_present("jen")
        }
        Class::Three => join(&v.infinitive, "t"),
        Class::One if v.mono => join(&v.infinitive, "t"),
        _ => join(&v.infinitive, "n"),
    })
}

/// **Djejepriczastije nastojaszczego vrjemjy** (§7.12): `-ja` na nastojaszczoj
/// osnovi.
///
/// Djejepriczastija sja nje sklonjajut; poetomu funkcija vozvraszczajet gotovuju
/// formu, a nje osnovu.
///
/// ```
/// use ruthenian_core::present_gerund;
/// assert_eq!(present_gerund("czitatj"), "czitaja");
/// assert_eq!(present_gerund("govoritj"), "govorja");
/// ```
pub fn present_gerund<'a>(word: impl Into<VerbLemma<'a>>) -> String {
    present_or_passive(word, |v| v.join_present("ja"))
}

/// **Djejepriczastije proszedszego vrjemjy** (§7.12): `-v` na infinitivnoj
/// osnovi.
///
/// ```
/// use ruthenian_core::past_gerund;
/// assert_eq!(past_gerund("czitatj"), "czitav");
/// assert_eq!(past_gerund("govoritj"), "govoriv");
/// ```
pub fn past_gerund<'a>(word: impl Into<VerbLemma<'a>>) -> String {
    match Verb::read(word) {
        Some(v) => join(&v.infinitive, "v"),
        None => UNREADABLE.to_string(),
    }
}
