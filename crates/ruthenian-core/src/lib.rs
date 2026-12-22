//! Morfologija slovoizminjenijego rusinskogo jazykogo: **daj jej slovo i
//! grammatiku; ona davajet formu.**
//!
//! ```
//! use ruthenian_core::*;
//!
//! assert_eq!(noun("dom", Case::Genitive, Number::Singular), "domogo"); // OF the house
//! assert_eq!(noun("dom", Case::Ablative, Number::Singular), "doma");   // FROM the house
//! assert_eq!(noun("dom", Case::Nominative, Number::Dual), "doma");     // two houses
//! ```
//!
//! To, czego vid slova nje prjedskazyvajet, stojit v samoj citatnoj formi
//! (§2.1):
//!
//! ```
//! use ruthenian_core::*;
//!
//! // A capital first letter marks an animate noun.
//! assert_eq!(noun("Drug", Case::Accusative, Number::Singular), "druga");
//! assert_eq!(noun("drug", Case::Accusative, Number::Singular), "drug");
//!
//! // Output is always lowercase; sentence capitalisation is the caller's business.
//! assert_eq!(noun("Drug", Case::Nominative, Number::Singular), "drug");
//!
//! // A word-final `'` marks a lemma that is not what its ending predicts.
//! assert_eq!(noun("notczj'", Case::Genitive, Number::Singular), "notczi");
//! ```
//!
//! # Czto jest sjej pakjet
//!
//! Kazzdaja forma sja vyczisljajet po pravilam. Tu nje suszczestvujet ni
//! slovarj, ni fajly, ni tablicy poiska, ni sjetj, ni kakoj-libo vvod i vyvod.
//! Slovo, kotorogo pakjet nikogda nje jest vidjel, sja sklonjajet toczno tak
//! zze horoszo, kak slovo, kotoroje on jest vidjel.
//!
//! **Kod jest jedinstvjennyj avtoritet o rusinskom jazyci, i jego kommentarijy
//! jesut grammatika.** Rusinskij jazyk jest zadan, a nje zasvjedjetjeljstvovan:
//! jego korpus nje suszczestvujet i nikogda nje budjet suszczestvovatj.
//! Otdjeljnoje opisanije jazykogo tozze nje suszczestvujet. To, czto govorit
//! kommentarij pri objavljeniji, jest pravilo, i to, czto djelajet kod, jest
//! jazyk. Znak `§` s numjerom jest postojannoje nazvanije tjemy, a nje ssylka
//! na dokument.
//!
//! # Polnota
//!
//! **Kazzdaja funkcija jest polna.** Ni `Option`, ni `Result`, ni `panic`:
//! ljuboje soczetanije argumentov, kotoroje dopuskajut tipy, vozvraszczajet
//! stroku. Kdje jazyk nje imjejet formy dlja jaczejki, funkcija vozvraszczajet
//! *objavljenuju* zamjenu — smotri [`fallback`], kdje stojit polnyj spisok; to
//! jest jedinstvjennoje mjesto, kdje jest vozmozzno vvesti zamjenu.
//!
//! # Czto jest rusinskij jazyk
//!
//! Rusinskij jazyk jest vostocznoslavjanskij litjeraturnyj jazyk s latinskim
//! pisjmom. On jest **konsjervativnjejszij i praviljnjejszij russka jazyka i
//! ukrainska jazyka**.
//!
//! Rusinskij jazyk vosstanavlivajet tri kategorijy, kotoryje sovrjemjennyje
//! vostocznoslavjanskije jazyki jesut utratili — **otlozznyj padjezz**,
//! **zvatjeljnyj padjezz** i **dvojstvjennoje czislo** — i ustranjajet
//! njepraviljnosti, kotoryje djelajut russkij jazyk trudnym, no nje ustranjajet
//! strojego, kotoryj jega djelajet slavjanskim.
//!
//! Kazzdaja vosstanovljenaja czerta jest zasvjedjetjeljstvovana v sjemji
//! jazykov, i kazzdoje uporjadoczenije imjejet obrazjec v rodstvjennom jazyci ili
//! v mjezzduslavjanskom jazyci. Niczto tu nje jest pridumano; novo jest toljko
//! soczetanije. Svjedjetjeljstva stojat v [`design`]; oni jesut
//! izmjerjeny na polnyh korpusah praindojevropjejskogo jazykogo, sanskritogo,
//! starocjerkovnoslavjanskogo, russkogo, ukrainskogo i bjelorusskogo jazykogo.
//! To, czto jeszcze nje jest napisano, stojit nizze pod `Jeszcze nje v kodi`.
//!
//! Kazzdaja forma jest napisana rusinskim latinskim alfavitom (§2.1).
//!
//! ## Stroj v odnoj tablici (§1)
//!
//! | | rusinskij | russkij | ukrainskij | starocjerkovnoslavjanskij | sanskrit |
//! |---|---|---|---|---|---|
//! | padjezzi | **8** | 6 (+4 pobocznyje) | 7 | 7 | 8 |
//! | czisla | **3** | 2 | 2 | 3 | 3 |
//! | rody | 3 | 3 | 3 | 3 | 3 |
//! | sklonjenija suszczestvitjeljnyh | **3** | 8 | 4 | 8 | ~8 |
//! | klasy glagolov | **6** | 16 | 13 | 5 | 10 |
//! | udarjenije | postojannoje, **njepisanoje** | 10 obrazjecov | podvizznoje | podvizznoje | tonovoje |
//! | polnoje i kratkoje prilagatjeljnoje | **obje formi** | obje | obje | obje | — |
//! | proszedszije formy glagologo | **2**, obje opisatjeljni | 1 | 1 | 3 | 4 |
//! | svjazka | **polnaja, s dvojstvjennym czislom** | njeizmjennaja, sja opuskajet | polnaja | polnaja | polnaja |
//! | mjestoimjennyje klitiki | **sohranjeny** | utratjeny | ostatki | polnyj rjad | polnyj rjad |
//! | vid | slovarnyj + proizvodnyj | slovarnyj | slovarnyj | voznikajet | — |
//! | vtoraja palatalizacija | **sohranjena** | utratjena (0 %) | sohranjena (99 %) | sohranjena (66 %) | — |
//! | rozliczije jatja | **sohranjeno v okonczanijah** (kak `-i`; v korjenji `je`) | utratjeno | sohranjeno (kak `i`) | sohranjeno (kak `ě`) | — |
//!
//! **Vosstanovljeno:** otlozznyj padjezz, zvatjeljnyj padjezz, dvojstvjennoje
//! czislo, mjestoimjenija dvojstvjennogo czislogo, soglasovanije glagologo v
//! dvojstvjennom czisli, starocjerkovnoslavjanskoje polnoje i kratkoje
//! prilagatjeljnoje, polnaja svjazka, i **protivopostavljenije polnyh
//! mjestoimjenijev i klitikov** s vtorym mjestom v prjedlozzeniji.
//!
//! **Ustranjeno:** podvizznoje udarjenije, raznosklonjajemyje slova,
//! pobocznyje padjezzi, mjagkije osnovy prilagatjeljnyh, njesklonjajemyje
//! slova, **bjeglyj glasnyj cjelikom**, njepraviljnoje upravljenije
//! czislitjeljnyh, klasy glagolov 7–16, i udvojenoje `n` proszedszego
//! stradatjeljnogo priczastijego.
//!
//! **Sohranjeno:** vid, oduszevljennostj, vozvratnyje glagoly, jotacija,
//! priczastija, pary glagolov dvizzenijego (oprjedjeljenoje i
//! njeoprjedjeljenoje dvizzenije), **tri palatalizacijy** (ukrainskij 99 %,
//! russkij 0 %), i rozliczije jatja v okonczanijah czerjez
//! ukrainskij refleks `-i` (`domi` protiv `domje`). V korjenji jatj sljedujet russkomu
//! jazyku i davajet `je` (`ljes`, `svjet`, `vjera`).
//!
//! **Nje prinjato:** pristavka `n-` po prjedlozi (§5.1), kotoruju imjejet kazzdyj
//! slavjanskij jazyk i kotoroj nje imjejet ni praindojevropjejskij jazyk, ni
//! sanskrit.
//!
//! ## Tri osi
//!
//! **Tri osi, skazany odin raz.** Rusinskij jazyk nje jest ravnomjerno
//! konsjervativen i nje jest ravnomjerno praviljen. On jest konsjervativen v
//! odnom izmjerjeniji i russkij v drugom, i kazzdoje rjeszenije iz toga
//! sljedujet:
//!
//! | | sljedujet | potomu czto |
//! |---|---|---|
//! | **grammatika** | starocjerkovnoslavjanskomu jazyku | konsjervativnostj sja tratit na kategorijy: padjezzi, czisla, vrjemjy, sistemu klitikov |
//! | **fonologija** | russkomu jazyku | vjetvj jazykogo jest slyszima v jego refleksah — `golova`, a nje `glava` |
//! | **slovarj** | vostocznoslavjanskim jazykam (s russkim v sjerjedini) i knizznomu starocjerkovnoslavjanskomu sloju | §12 |
//!
//! Dva iskljuczeniji iz pravila *fonologija sljedujet russkomu jazyku* jestje
//! **jatj v okonczanijah** i **vtoraja palatalizacija**. Russkij jazyk jest slil oba, a
//! grammatika starocjerkovnoslavjanskogo vida jeju trjebujet, cztoby osmj
//! padjezzov sja ostalo rozliczimo (§2.4, §3.1).
//!
//! ## Czto jest ustranjeno, i poczemu (§3.9)
//!
//! | Ustranjeno | Bylo | Obosnovanije |
//! |---|---|---|
//! | podvizznoje udarjenije | 6 obrazjecov + 4 s sztrihom | udarjenije jest postojanno, slovarno i njepisano |
//! | **bjeglyj glasnyj, cjelikom** | `okno` → `okon`, `son` → `sna` | osnova jest njeizmjenna; smotri nizze |
//! | raznosklonjajemyje slova | `vremja/vremeni` | okolo 15 slovov, kotoryje kazzdyj slavjanskij jazyk uczit otdjeljno |
//! | czasticznyj padjezz, vtoroj mjestnyj padjezz, sczetnaja forma | 436 russkih slovov | jih smyslovuju robotu djelajet otlozznyj padjezz |
//! | njesklonjajemyje slova | 1 193 russkih suszczestvitjeljnyh | uporjadoczeny **pribavljenijem**: `mjetro`, `mjetrogo`, `mjetru` |
//! | slova toljko mnozzestvjennogo ili toljko jedinstvjennogo czislogo | 2 003 suszczestvitjeljnyh | kazzdoje suszczestvitjeljnoje imjejet tri czisla |
//!
//! Bjeglyj glasnyj jest ustranjen nje toljko v roditjeljnom padjezzi
//! mnozzestvjennogo czislogo. Osnova jest njeizmjenna v cjeloj paradigmi: `son`,
//! `sona`, `sonu`, `sonom`; `otjec`, `otjeca`, `otjecu`. Polnyj dovod stojit v
//! `lemma.rs` pri poli `stem`, kotoroje to pravilo hranit.
//!
//! ## Vjeliczina paradigm (§11)
//!
//! Rozlicznyje **formy na pisjmi**, otdjeljno v kazzdom czisli — 24 imjennyje jaczejki
//! (8 padjezzov × 3 czisla) nikogda nje davajut 24 formy:
//!
//! Summa po czislam sczitajet `doma` dvazzdy. Bjez povtorjenijev mjezzdu
//! czislami smotri [`design::PARADIGMS`].
//!
//! | Klas slov | Jedinstvjennoje | Dvojstvjennoje | Mnozzestvjennoje | Itogo |
//! |---|---:|---:|---:|---:|
//! | suszczestvitjeljnoje, sklonjenije II, muzzskoj rod (`dom`) | 7 | 3 | 5 | **15** |
//! | suszczestvitjeljnoje, sklonjenije II, srjednij rod (`okno`) | 6 | 3 | 5 | **14** |
//! | suszczestvitjeljnoje, sklonjenije I, zzenskij rod (`zzena`) | 6 | 3 | 5 | **14** |
//! | suszczestvitjeljnoje, sklonjenije III (`notczj'`) | 3 | 3 | 5 | **11** |
//! | prilagatjeljnoje, polnoje (`dobryj`) | — | — | — | **15** dlja trjeh rodov |
//! | prilagatjeljnoje, kratkoje (`dobr`) | — | — | — | **16** dlja trjeh rodov |
//! | glagol, odin vid (`czitatj`) | — | — | — | **8** njeproszedszih formov + **5** povjelitjeljnyh + **4** formy priczastija na `-l`; szestj osnovov priczastijev i djejepriczastijev; kazzdaja proszedszaja forma jest opisatjeljna |
//!
//! Sravni russkij jazyk: on imjejet 12 imjennyh jaczejkov i obyczno 9–11
//! rozlicznyh formov. Rusinskij jazyk udvaivajet kategorijy i pribavljajet 4–6
//! formov, potomu czto pribavljenyje kategorijy jesut po zamyslu siljno
//! sinkreticzny: dvojstvjennoje czislo davajet tri formy pri ljubom czisli
//! padjezzov, a otlozznyj padjezz davajet odnu, v dvu paradigmu iz czetyrjem.
//!
//! V tom jest cjelyj zamysl: **konsjervativnostj v sostavi, praviljnostj v
//! vyrazzeniji.** Rusinskoje suszczestvitjeljnoje vyrazzajet boljsze
//! rozliczijev i jest jedva boljsze russka, potomu czto ustranjenoje —
//! podvizznoje udarjenije, bjeglyje glasnyje, raznosklonjajemyje osnovy, osmj
//! sklonjenijev — jest stojilo boljsze pribavljena.
//!
//! ## Rjeszeno i zakryto (§13)
//!
//! **Rjeszeno.** Aorist i imperfekt, ustranjeny (§7.1). Czto znaczit
//! *konsjervativnyj* (§1: grammatika iz starocjerkovnoslavjanskoga jazyka,
//! fonologija iz russkoga, slovarj vostocznoslavjanskij s knizznym
//! starocjerkovnoslavjanskim slojem); zvukovyje sootvjetstvija (§2.6) i
//! produktivnyj knizznyj sloj (§2.6a); bjeglyj glasnyj, ustranjen (§3.9);
//! vinitjeljnyj padjezz oduszevljennyh slovov (§3.7); prilagatjeljnoje v
//! skazujemom (§4); rjad mjestoimjennyh klitikov i jih vtoroje mjesto (§5.1a,
//! §10.1a); vozvratnoje `sja` kak svobodnaja klitika (§5.2); vid, s dvoma
//! hranimymi klasoma (§7.2, §7.2a); opisatjeljnyje proszedszije formy (§7.1);
//! jedinstvjennyj pluskvamperfekt (§7.7); povjelitjeljnoje naklonjenije
//! trjetjego licogo (§7.10); sjedmj slovarnyh istocznikov s urovnjami (§12.1);
//! i sposob vosstanovljenijego s oporoj na russkij jazyk (§12.2).
//!
//! **Zakryto dlja vosstanovljenijego.** Srjednij zalog: on jest utratjen v
//! kazzdom slavjanskom jazyci, jego robotu djelajet vozvratnaja klitika, i jego
//! vosstanovljenije by primjerno udvoilo paradigmu glagologo radi kategorijy,
//! kotoroj ni odin slavjanskij jazyk nje imjejet. Dolgota glasnyh: russkij jazyk
//! jeje nje imjejet, alfavit `ASCII` jeje nje piszet, i rusinskij jazyk imjejet odnu
//! orfografiju, a nje vtoruju zapisj s diakritikami, v kotoroj by ju bylo
//! vozmozzno skrytj. Otdjeljnyj otlozznyj padjezz mnozzestvjennogo czislogo:
//! praindojevropjejskij jazyk jego tozze nje imjejet (otlozznyj i datjeljnyj
//! padjezz tam vsjudu sovpadajetje), potomu nje jest czego vosstanavlivatj.
//!
//! **Supin.** Starocjerkovnoslavjanskij jazyk jest rozliczal `idǫ lovitъ`
//! (idu, cztoby lovitj) ot infinitiva `idǫ loviti`; supin jest upravljal
//! roditjeljnym padjezzom. Rusinskij jazyk jego nje hranit. To jest
//! jedinstvjennaja kategorija, kotoruju starocjerkovnoslavjanskij jazyk jest
//! imjel i kotoruju by zamysl inacze trjeboval, potomu priczina stojit tu.
//! Cjelj po glagoli dvizzenijego jest uzze vozmozzno vyrazitj dvoma sposoboma
//! (§10.5). Togo rozliczijego nje hranit ni odin zzivoj slavjanskij jazyk. I
//! vtoraja forma, pohozzaja na infinitiv i otlicznaja ot jega odnoj bukvoj, by
//! dala protivopostavljenije, kotorogo by v rjeczi nje bylo slyszno.
//!
//! **Niczto nje jest otkryto.** Posljednyj otkrytyj vopros jest bylo pravilo 2
//! iz §3.8; jego rjeszenije stojit v [`spelling`].
//!
//! **Napisano.** Slovoobrazovanije (§8), polnaja sistema czislitjeljnyh (§6),
//! polnaja sistema mjestoimjenijev s pritjazzatjeljnymi, ukazatjeljnymi,
//! otnositjeljnymi i s otricatjeljnym i njeoprjedjeljenym rjadom (§5), tablica
//! upravljenijego prjedlogov (§9.2) i sintaksis (§10). V sjem pakjeti iz toga
//! stojit §6 ([`numeral`]) i §5 ([`pronoun`]).
//!
//! # Jeszcze nje v kodi
//!
//! To, czto stojit nizze, jest skazano o jazyci, no kod sjego pakjeta togo
//! jeszcze nje djelajet.
//!
//! - **Slovoobrazovanije (§8), upravljenije prjedlogov (§9.2) i sintaksis
//!   (§10).** Sjej pakjet davajet toljko formy slov. On davajet formy klitikov
//!   ([`clitic_pronoun`], [`clitic_reflexive`]), no nje stavit jih na vtoroje
//!   mjesto v prjedlozzeniji.
//!
//! - **Uslovija palatalizacij.** §2.4 davajet vyvody, no nje davajet uslovijev,
//!   otnositjeljnoj hronologijy i pricziny, po kotoroj vtoraja i trjetjaja
//!   palatalizacija davajetje tje zze soglasnyje.
//!   `Lunt, OCS Grammar, §3. Shevelov, A Prehistory of Slavic, chs. 20–22.`
//!
//! - **Zakon otkrytyh slogov.** Odin abzac v §2 by pokazal polnoglasije, jery
//!   i `*dl`/`*tl` kak odno rozvitije, a oni jesut odno rozvitije.
//!   `Schenker, The Dawn of Slavic, Yale, 1995, ch. 2. Meillet, Le slave commun, 2nd ed., 1934.`
//!
//! - **Primjery svjaznyh tekstov.** Grammatika imjejet paradigmy i nje imjejet
//!   svjaznogo tekstogo, a niczto nje ispytyvajet grammatiki tak, kak pjerjevod
//!   stranicy. Prjedlozzeno: starocjerkovnoslavjanskoje `Otcze nasz`,
//!   zasvjedjetjeljstvovanoje v kazzdom jazyci-istoczniku, cztoby stolbjecy
//!   stojali rjadom; povjestvovatjeljnyj otryvok dlja proszedszih formov; i
//!   tjehniczeskij abzac dlja slovoobrazovanijego i zaimstvovanijego. **To
//!   pokazzet probjely, kotoryh nje pokazzet ni odna tablica paradigm** — to
//!   jest najcinnjejszij punkt tu.
//!
//! - **Osnovnyj slovarj po czastoti** — spisok `Swadesh` ili
//!   `Leipzig–Jakarta` na rusinskom jazyci, kak najmjenjszeje dokazatjeljstvo,
//!   czto sootvjetstvija §2.6 davajut prigodnyje slova.
//!
//! Tri zakrytyje spiski, kotoryh trjebujet grammatika; kazzdyj jest vozmozzno
//! pjerjeczislitj iz russkih dannyh:
//!
//! - **Glagoly, sovjerszennyje po prirodi** (§7.2) — okolo 100–200; jih
//!   pokazyvajut dannyje o vidi.
//! - **Vidovyje pary** (§7.2) — kotoraja pristavka tjerjajet znaczenije pri
//!   kazzdom njesovjerszennom glagoli: `czitatj` → `proczitatj`, `pisatj` →
//!   `napisatj`.
//! - **Glagoly s skrytym soglasnym** (§7.3) — `zzitj` → `zziv-`, `plytj` →
//!   `plyv-`; oni prinimajut nastojaszczuju osnovu iz spisoka.

#![forbid(unsafe_code)]
#![cfg_attr(not(test), deny(missing_docs, clippy::missing_docs_in_private_items))]

pub mod adjective;
pub mod design;
pub(crate) mod dsl;
pub mod fallback;
pub mod grammar;
mod lemma;
pub mod noun;
pub mod numeral;
pub mod pronoun;
pub mod spelling;
pub mod verb;

pub use adjective::{Adjective, adjective, comparative, short_adjective, superlative};
pub use grammar::{Animacy, Case, Gender, Number, Person};
pub use noun::{Noun, Reading, noun};
pub use numeral::{is_ordinal, numeral, ordinal};
pub use pronoun::{
    clitic_pronoun, clitic_reflexive, possessive, pronominal, pronoun, pronoun_paradigm, reflexive,
    reflexive_possessive, relative, short_possessive, short_reflexive_possessive, that, this, what,
    what_kind, which, who, whose,
};
pub use verb::{
    Sti, VerbLemma, bytj, conditional, future, future_auxiliary, imperative, infinitive,
    infinitive_stem, l_participle, past_active_participle, past_gerund, past_passive_participle,
    perfect, pluperfect, present_active_participle, present_gerund, present_passive_participle,
    verb, verb_paradigm,
};
