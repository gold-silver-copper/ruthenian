//! Avtomaticzeskije pravila pisjmogo §3.8 i tri palatalizacijy §2.4.
//!
//! **Odin modulj dlja kazzdoj czasti rjeczi.** Vtoraja kopija pravilogo
//! szovogo znaczit, czto pravilo stojit nje na svojem misti.
//!
//! Sji pravila pozvoljajut rusinskomu jazyku imjetj tri sklonjenija tam, kdje
//! russkij imit osmj: klassy osnov na zadnjejazycznyj soglasnyj, na
//! szipjaszczij, na `c` i na glasnyj nje jesut otdjeljnyje paradigmy, a tje
//! zze okonczanija pod pravilami nizze (§3.2, §3.8).
//!
//! Pravila jesut objavljena v zapisi `SPE` iz `dsl.rs`, i jih primjenjajut
//! interprjetatory nizze ([`spell_ending`] dlja szovogo, [`palatalize`] i
//! [`mutate_present_stem`] dlja krajego osnovy). Objavljenija jesut normativnoje
//! izlozzenije pravilov; interprjetatory nje sodjerzzajut lingvistiki.
//!
//! Niczto tu nje czitajet i nje stavit udarjenijego. §2.1 dilajet udarjenije
//! nastojaszczim, slovarnym i **njepisanym**, potomu ni odnomu pravilu nje
//! jest pozvoljeno ot jego zavisjetj — smotri pri [`spell_ending`], poczemu
//! pravilo 2 jest utratilo uslovije udarjenijego.
//!
//! # Pravila (§3.8)
//!
//! To nje jesut sklonjenija, a odin nabor pravilov, kotoryj sja primjenjajet k
//! kazzdomu okonczaniju:
//!
//! 1. po `k g h` i po `zz sz cz szcz` bukva `y` sja piszet `i` (`knigi`, a nje
//!    `*knigy`) — to pravilo sja primjenjajet **po** pravili 2, potomu czto
//!    pravilo 2 inogda otkryvajet `y`, kotorym pravilo 1 upravljajet;
//! 2. **`j` sja nikogda nje piszet po `cz szcz zz sz`** — §2.2 nje davajet ni
//!    odnomu iz tjem czetyrjem soglasnym protivopostavljenijego tvjerdogo i
//!    mjagkogo, potomu skoljzjaszczij `j` nje imit czego oznaczatj. To jest
//!    fakt o alfaviti, a nje o okonczanijah, i on jest istinen v korjenji tak
//!    zze, kak na szovi: `zzena`, `czelovjek`, `szestj`, i `otjecz` + `-je` →
//!    `otjecze`, `pisz` + `-jesz` → `piszesz`;
//! 3. mjagkij znak v konjeci osnovy prinadljezzajet okonczaniju, a nje osnovi
//!    (`kon` + `j`);
//! 4. **pjervaja palatalizacija** pjerjed zvatjeljnym `-je`: `k`→`cz`,
//!    `g`→`zz`, `h`→`sz`, `c`→`cz` (`drug` → `druzze`, `otjec` → `otjecze`);
//! 5. **vtoraja palatalizacija** pjerjed kazzdym `-i` iz jatja — mistnyj padjezz
//!    jedinstvjennogo czislogo, datjeljnyj padjezz jedinstvjennogo czislogo
//!    zzenskogo rodogo, dvojstvjennoje czislo srjednogo i zzenskogo rodogo:
//!    `k`→`c`, `g`→`z`, `h`→`s` (`drug` → `druzi`, `kniga` → `knizi`).
//!
//! Pravilo 4 jest morfonologiczeskoje, a nje orfograficzeskoje, i pravilo 5
//! tozze: ono minjajet soglasnyj, a nje toljko jego napisanije. No oba jestje
//! polnostjju avtomaticzeskaja i prinadljezzajetje k drugim.
//!
//! V kodi pravilo 1 i pravilo 2 jestje spisok [`SEAM`], pravilo 4 jest
//! [`FIRST_PALATALIZATION`], pravilo 5 jest [`SECOND_PALATALIZATION`]. Pravilo
//! 3 jest cztjenije osnovy v `lemma.rs`, i jego prodolzzenije jest pravilo 3b
//! v [`SEAM`].
//!
//! Sji pravila zaminjajut russkije sklonjenija osnov na zadnjejazycznyj
//! soglasnyj, na szipjaszczij, na `ц` i na glasnyj. Tje sja otliczajut ot
//! tvjerda tipa *toljko* tjemi avtomaticzeskimi sljedstvijami.
//!
//! # Kak pravilo 2 jest poluczilo czetyrje soglasnyje (§13)
//!
//! Pravilo 2 jest ranjsze dopuskalo toljko `cz` i `szcz`, po spisku
//! iskljuczenijev §2.2. Togda jest bylo vozmozzno vyvesti `otjecze` i
//! `druzzje`, no nje `piszesz` iz §7.3. Riszenije: spisok §2.2 jest byl
//! oszibocen. `zz` jest po prirodi **tvjerdyj** soglasnyj, i `sz` tozze, kak
//! `ж` i `ш` v russkom jazyci, potomu i oni nje imjat mjagkogo znaczenijego,
//! kotoroje by `j` oznaczal. Oba rody soglasnyh otvjergajut `j`, po
//! protivopolozznym priczinam, i odno pravilo tjepjerj pokryvajet czetyrje
//! soglasnyje — `otjecze`, `druzze`, `piszesz`.
//!
//! Iz togo jesut vyszli tri sljedstvija, i kazzdoje sja jest priblizilo *k*
//! russkomu jazyku, a nje otdalilo ot jego:
//!
//! | | bylo | jest | russkij |
//! |---|---|---|---|
//! | zvatjeljnyj padjezz ot `drug` | `druzzje` | `druzze` | `друже` |
//! | tvoritjeljnyj padjezz ot `nozz` | `nozzjem` | `nozzom` | `ножом` |
//! | mnozzestvjennoje czislo ot `noczj'` | `noczjev`, `noczjam` | `noczev`, `noczam` | `ночей`, `ночам` |

crate::dsl::letters! {
    /// Czeredovanija nastojaszczej osnovy (§7.11).
    ///
    /// **Smycznyj soglasnyj hranit svoje misto pjerjed svojim refleksom;
    /// szczeljevyj sja slivajet s svojim.**
    ///
    /// | | |
    /// |---|---|
    /// | smycznyje `t d k g` i gubnyje | pribavljenije — `letcz`, `vidzz`, `iskcz`, `ljublj` |
    /// | szczeljevyje `s z h` | zamina — `pisz`, `vozz`, `masz` |
    ///
    /// Razdjel jest fonjeticzeskij, a nje proizvoljnyj. Smycznyj soglasnyj jest
    /// slyszim pjerjed svojim refleksom, potomu pisatj jego niczego nje stojit i
    /// hranit korjenj czitajemym: `vidzz` `[vidʒ]` pokazyvajet `vid-`, a russkoje
    /// `вижу` nje pokazyvajet. Dva szczeljevaja soglasnaja podrjad sja nje
    /// hranitje: `s` + `sz` by bylo `[sʃ]`; to nje jest slavjanskij zvuk, i ono
    /// sja slivajet v `[ʃː]`, potomu sja piszet toljko refleks.
    ///
    /// Pravila gubnyh soglasnyh jesut vsjegda byla pribavljenije — `p` → `plj`
    /// hranit `p` — potomu to jest pravilo, kotoromu oni uzze jesut slidovali,
    /// rasprostranjeno na drugije smycznyje.
    ///
    /// Dva omografa, kotoraja jest sozdal polnostjju zaminjajuszczij variant,
    /// jestje isczezla. `voditj` i `vozitj` jestje oba davala `vozzu`, a `letjetj`
    /// (po vozduhu) jest sovpadal s `leczitj` (boljnogo) v `leczu`. Obje pari sja
    /// tu razdjeljajetje, i imjenno potomu, czto `d` i `t` jestje smycznaja, a `z`
    /// jest szczeljevyj — `vodzzu` protiv `vozzu`, `letczu` protiv `leczu`.
    ///
    /// Ni odin vyvod nje trjebujet razdjelitjeljego `'`: `tcz`, `dzz`, `kcz` i
    /// `gzz` jesut odnoznaczny pri zzadnom cztjeniji, i jedinstvjennaja forma,
    /// kotoraja jego jest trjebovala — pribavljenije `z` → `z'zz` — nje jest
    /// prinjata.
    ///
    /// Czeredovanije sja primjenjajet **po klassu**, nikogda po vidu osnovy: glagol
    /// klassogo 1 s osnovoj na gubnyj sovsjem nje prinimajet czeredovanijego. To
    /// jest provjerjeno na 1 977 russkih glagolah bjez iskljuczenijego
    /// (`COMPARATIVE_GRAMMAR.md`, `Method`). Pravilo s kljuczem *konczajet sja na
    /// gubnyj* by isportilo kazzdyj iz 1 977, i potomu [`mutate_present_stem`] sja
    /// vyzyvajet toljko dlja klassov, kotoryje czeredujut.
    ///
    /// `ov` → `u` jest obrazovanije osnovy klassogo 2, a nje jotacija (§7.3), i
    /// ono zaminjajet. Ono stojit pjervym, potomu czto `njegodov` sja konczajet na
    /// `v` i inacze by prinjalo pravilo gubnyh i dalo `njegodovlj`.
    ///
    /// Pravilo `st` → `szcz` i pravilo `sk` → `szcz` iz §7.11 jestje
    /// **ustranjeni**: obszczeje pravilo sja primjenjajet k poslidnomu soglasnomu
    /// gruppy, a oba jestje smycznaja, potomu `krjest` → `krjestcz` i `isk` →
    /// `iskcz` nje trjebujetje svojih pravilov.
    pub const MUTATIONS = [
        ov => u,
        // stops — additive
        t => tcz, d => dzz, k => kcz, g => gzz,
        p => plj, b => blj, v => vlj, m => mlj,
        // fricatives — replacive
        s => sz, z => zz, h => sz,
    ];
}

/// Kotoruju palatalizaciju zapuskajet okonczanije (§2.4).
///
/// Rusinskij jazyk hranit tri palatalizacijy. Russkij jest vtoruju polnostjju
/// vyrovnjal (0 %); ukrainskij ju hranit v 99 %, starocjerkovnoslavjanskij v
/// 66 %. Ona nje jest ukraszenije: ona razliczajet mistnyj padjezz `druzi` ot
/// zvatjeljna `druzze` v soglasnom, a `-i` protiv `-je` jih razliczajet v
/// glasnom. Morfonologija, pjerjenjesena iz russkoj realizacijy, jeje nje imit,
/// i togda kazzdaja osnova na zadnjejazycznyj soglasnyj jest tiho oszibocna v
/// dvu jaczejku.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Palatal {
    /// Bjez izminjenijego.
    None,
    /// Pjerjed pjerjednymi glasnymi i `j` — zvatjeljnoje `-je`, nastojaszczaja
    /// osnova, sravnitjeljnaja stjepjenj. `k`→`cz`, `g`→`zz`, `h`→`sz`, i
    /// **`c`→`cz`**.
    First,
    /// Pjerjed `-i` iz jatja — mistnyj padjezz jedinstvjennogo czislogo,
    /// datjeljnyj padjezz jedinstvjennogo czislogo zzenskogo rodogo,
    /// dvojstvjennoje czislo srjednogo i zzenskogo rodogo. `k`→`c`, `g`→`z`,
    /// `h`→`s`.
    Second,
}

crate::dsl::letters! {
    /// §2.4 — **pjervaja** palatalizacija, pjerjed pjerjednymi glasnymi i `j`.
    /// Pravilo 4 iz §3.8.
    ///
    /// `c` jest tu, potomu czto ono samo jest vyvod staroj palatalizacijy i
    /// sja vozvraszczajet pjerjed pjerjednym glasnym, toczno kak
    /// starocjerkovnoslavjanskoje `otьcь` -> `otьče`; ono upravljajet cilym
    /// klassom na `-jec`.
    pub const FIRST_PALATALIZATION = [ k => cz, g => zz, h => sz, c => cz ];

    /// §2.4 — **vtoraja** palatalizacija, pjerjed `-i` iz jatja. Pravilo 5 iz
    /// §3.8.
    ///
    /// `dz` nje suszczestvujet: starocjerkovnoslavjanskij jazyk jego jest imjel
    /// kak vyvod iz `g`, a rusinskij davajet `z`, po vostocznoslavjanskomu
    /// obrazcu.
    pub const SECOND_PALATALIZATION = [ k => c, g => z, h => s ];
}

/// Primjenjajet palatalizaciju k poslidnomu soglasnomu osnovy. Osnova bjez
/// podhodjaszczego soglasnogo sja vozvraszczajet bjez izminjenijego, potomu
/// funkciju jest bjezopasno vyzyvatj vsjegda.
///
/// ```
/// use ruthenian_core::spelling::{palatalize, Palatal};
/// // first: the vocative `drug` -> `druzze`
/// assert_eq!(palatalize("drug", Palatal::First), "druzz");
/// // first also applies to `c`, which governs the whole -jec class (§2.4):
/// // `otjec` -> `otjecze`
/// assert_eq!(palatalize("otjec", Palatal::First), "otjecz");
/// // second: the locative `drug` -> `druzi`, and `kniga` -> `knizi`
/// assert_eq!(palatalize("drug", Palatal::Second), "druz");
/// assert_eq!(palatalize("knig", Palatal::Second), "kniz");
/// // the two are distinct, which is the whole point
/// assert_ne!(
///     palatalize("drug", Palatal::First),
///     palatalize("drug", Palatal::Second)
/// );
/// // non-velar stems are untouched
/// assert_eq!(palatalize("zzen", Palatal::Second), "zzen");
/// ```
pub fn palatalize(stem: &str, which: Palatal) -> String {
    let table = match which {
        Palatal::None => return stem.to_string(),
        Palatal::First => FIRST_PALATALIZATION,
        Palatal::Second => SECOND_PALATALIZATION,
    };
    for (from, to) in table {
        if ends_with_letter(stem, from) {
            let cut = stem.len() - from.len();
            return format!("{}{}", &stem[..cut], to);
        }
    }
    stem.to_string()
}

/// Primjenjajet k osnovi czeredovanije nastojaszczej osnovy (§7.11).
///
/// Vyzyvaj ju toljko dlja klassov, kotoryje czeredujut (§7.3: klass 4 v
/// pjervom lici jedinstvjennogo czislogo, klass 6 vsjudu). Vybiratj po odnomu
/// poslidnomu soglasnomu osnovy — to jest oszibka, kotoroj sjej pakjet nje
/// dolzzen dilatj.
///
/// ```
/// use ruthenian_core::spelling::mutate_present_stem;
/// // A stop is kept, so the root stays visible.
/// assert_eq!(mutate_present_stem("vid"), "vidzz");   // vidjetj -> vidzzu
/// assert_eq!(mutate_present_stem("let"), "letcz");   // letjetj -> letczu
/// assert_eq!(mutate_present_stem("isk"), "iskcz");   // iskatj' -> iskczu
/// assert_eq!(mutate_present_stem("ljub"), "ljublj"); // ljubitj -> ljublju
///
/// // A fricative merges with its reflex: [s] + [sz] is no Slavic sound.
/// assert_eq!(mutate_present_stem("pis"), "pisz");    // pisatj' -> piszesz
/// assert_eq!(mutate_present_stem("voz"), "vozz");    // vozitj  -> vozzu
/// assert_eq!(mutate_present_stem("mah"), "masz");    // mahatj' -> maszu
///
/// // Both homographs of the fully replacive version stay separate, because
/// // d and t are stops where z is a fricative.
/// assert_ne!(mutate_present_stem("vod"), mutate_present_stem("voz"));
/// assert_eq!(mutate_present_stem("lecz"), "lecz");   // leczitj -> leczu
///
/// // Class 2's stem formation replaces rather than adds.
/// assert_eq!(mutate_present_stem("njegodov"), "njegodu");
///
/// // An already-mutated stem is not mutated twice.
/// assert_eq!(mutate_present_stem("vidzz"), "vidzz");
/// assert_eq!(mutate_present_stem("pisz"), "pisz");
/// ```
pub fn mutate_present_stem(stem: &str) -> String {
    for (from, to) in MUTATIONS {
        if ends_with_letter(stem, from) {
            let cut = stem.len() - from.len();
            return format!("{}{}", &stem[..cut], to);
        }
    }
    stem.to_string()
}

/// `ends_with`, kotoryj nje prinimajet konjeca digrafa za bukvu: `sz` sja
/// konczajet na bukvu `sz`, a nje na bukvu `z`.
///
/// To jest najopasnjejszoje djejstvije v pakjeti, potomu czto kazzdyj rusinskij
/// szipjaszczij soglasnyj jest digraf, vtoroj znak kotorogo jest i sam bukva.
fn ends_with_letter(stem: &str, letter: &str) -> bool {
    if !stem.ends_with(letter) {
        return false;
    }
    let before = &stem[..stem.len() - letter.len()];
    // `z` is the tail of *three* digraphs — `zz`, `sz` and `cz` — and `cz` is the
    // one that is easy to forget, because `zz` and `sz` come to mind as a pair.
    // Omitting it makes `lecz` (from `leczitj` "heal") match the `z` mutation and
    // come out `lecz'zz`. `szcz` is covered by the same `c` test.
    //
    // The other letters need no exclusion: no Ruthenian digraph ends in `t`, `d`,
    // `s`, `h`, `k`, `g` or a labial, except `sz` for `s`.
    match letter {
        "z" => !(before.ends_with('z') || before.ends_with('s') || before.ends_with('c')),
        "s" => !stem.ends_with("sz"),
        "c" => !stem.ends_with("cz"),
        _ => true,
    }
}

/// Konczajet li sja osnova na szipjaszczij soglasnyj (`zz`, `sz`, `cz`, `szcz`)
/// (§2.2, §3.8 pravilo 2).
///
/// Odin istocznik istiny dlja [`SEAM`] i dlja cztjenijego mjagkih osnovov
/// srjednogo rodogo na `-e` v `lemma.rs` (`czudoviszcze`, `lozze`).
pub(crate) fn ends_with_hushing(stem: &str) -> bool {
    ["zz", "sz", "cz", "szcz"]
        .iter()
        .any(|h| ends_with_letter(stem, h))
}

/// Primjenjajet [`SEAM`] — pravila szovogo iz §3.8, v porjadoci spisokogo. Ta
/// funkcija jest interprjetator i nje sodjerzzajet lingvistiki; pravila jesut
/// v objavljeniji.
///
/// Pravilo 2 pokryvajet zvatjeljnyj padjezz (`otjecze`, `druzze`),
/// nastojaszczije okonczanija glagologo (`piszesz`, §7.3), sravnitjeljnuju
/// stjepjenj (`dorozzejsz`, §4.3), mjagkije osnovy srjednogo rodogo na
/// szipjaszczij (`czudoviszcze`, `czudoviszczego`, `czudoviszczem`, §3.4) i
/// mnozzestvjennoje czislo trjetogo sklonjenijego (`noczev`, `noczam`, §3.6).
/// Tvjerdyje osnovy na szipjaszczij i na `c` prinimajut tvjerdyje okonczanija
/// `-om` i `-ogo` (`nozzom`, `otjecogo`) bjez izminjenijego.
///
/// **Mjezzdu pravilom 1 i pravilom 3 jest ranjsze stojalo jeszcze odno pravilo,
/// i jego ustranjenije jest sdilalo pravilo 2 prostym.** Ono jest glasilo: *po
/// `zz sz cz szcz c` bjezudarnoje `o` sja piszet `je`*, po russkomu `ножом`
/// protiv `товарищем`. Ono jest imjelo dvje oszibci. Pjervaja: jego nje jest
/// vozmozzno ni postroitj, ni provjeritj, potomu czto §2.1 dilajet udarjenije
/// nastojaszczim, no njepisanym, i ni odna paradigma togo pravilogo nje jest
/// primjenjala. Vtoraja: jego vyvod jest byl fonologiczeski oszibocen:
/// `nozzjem` utvjerzzdajet mjagkoje `zz`, a §2.2 takogo soglasnogo nje imit —
/// `zz` jest tvjerdyj soglasnyj, i `sz` tozze, kak `ж` i `ш` v russkom jazyci.
///
/// Bjez togo pravilogo okonczanija jesut prosto njeizminny, i formy, kotoryh
/// ono jest iskalo, vyhodjat praviljno i tak: `nozzom` i `otjecom` jestje
/// russkoje `ножом` i `отцом`. Pravilo jest lovilo *bjezudarnyj* tip
/// `товарищем`, a toj czasti rusinskij jazyk nje vidit.
///
/// **Pravilo 2 jest to, czto sja jest ostalo, i ono jest tjepjerj odno
/// utvjerzzdjenije o czetyrjeh soglasnyh.** Okonczanije nikogda nje oznaczajet
/// mjagkosti na soglasnom, kotoryj nje imit mjagkogo znaczenijego.
///
/// Jego jedinstvjennaja granica: ono sja primjenjajet k **naczaljnomu** `j`
/// okonczanijego pjerjed glasnym, a nje k ljubomu `j` v okonczaniji. `j`,
/// kotoryj nje stojit pjerjed glasnym, jest mjagkij znak pravilogo 3, a nje
/// skoljzjaszczij zvuk. Potomu tvoritjeljnyj padjezz `-jju` iz §3.6 hranit oba
/// znaka, a szirszeje pravilo by iz `noczjju` sdilalo `noczju`.
///
/// ```
/// use ruthenian_core::spelling::spell_ending;
/// // rule 1
/// assert_eq!(spell_ending("knig", "y"), "i");        // knigi
/// assert_eq!(spell_ending("dom", "y"), "y");         // domy
/// // rule 2, across all four hard-or-inherently-palatal consonants
/// assert_eq!(spell_ending("otjecz", "je"), "e");     // otjecze
/// assert_eq!(spell_ending("druzz", "je"), "e");      // druzze
/// assert_eq!(spell_ending("pisz", "jesz"), "esz");  // piszesz
/// // the deleted rule's cells: the ending is simply invariant now
/// assert_eq!(spell_ending("nozz", "om"), "om");      // nozzom
/// assert_eq!(spell_ending("otjec", "ogo"), "ogo");   // otjecogo
/// assert_eq!(spell_ending("dom", "om"), "om");       // domom
/// // and rule 2 does not touch a soft sign: §3.6 keeps both
/// assert_eq!(spell_ending("nocz", "jju"), "jju");    // noczjju
/// // rule 3b
/// assert_eq!(spell_ending("czitaj", "jesz"), "esz");  // czitajesz
/// ```
pub fn spell_ending(stem: &str, ending: &str) -> String {
    let mut out = ending.to_string();
    for rule in SEAM {
        if !out.starts_with(rule.from) {
            continue;
        }
        if !rule.after.iter().any(|l| ends_with_letter(stem, l)) {
            continue;
        }
        if rule.only_before_vowel {
            let next = out[rule.from.len()..].chars().next();
            if !matches!(next, Some(v) if VOWELS.contains(&v)) {
                continue;
            }
        }
        out.replace_range(0..rule.from.len(), rule.to);
    }
    out
}

crate::dsl::rewrites! {
    /// Pravila szovogo iz §3.8, **v porjadoci primjenjenijego** — spisok jest
    /// porjadok.
    ///
    /// **Pravilo 2 stojit pjerjed pravilom 1, i tot porjadok nosit nagruzku**,
    /// potomu czto vyvod pravilogo 2 pitajet pravilo 1. Mjagkij rjad §3.2
    /// sodjerzzajet `-jy`, i mjagkaja osnova na szipjaszczij dohodit do pravila 1
    /// toljko togda, kogda skoljzjaszczij `j` jest uzze snjat: `nozzj` + `-jy` jest
    /// `nozz` + `-y` jest `nozzi`, mnozzestvjennoje czislo, kotoroje imit i
    /// tvjerdoje `nozz`. V obratnom porjadoci pravilo 1 nikogda nje vidit `y`, i
    /// forma sja ostavajet `nozzy` — napisanije, kotoroje pravilo 1 prjamo
    /// zaprjeszczajet. Ni odna drugaja para pravilov nje vzaimodjejstvujet; i ta
    /// para nje jest vzaimodjejstvovala, poka mjagkije okonczanija nje jesut
    /// poluczili `y`.
    ///
    /// `V` v pravili 2 razliczajet skoljzjaszczij `j` ot mjagka znaka: `j`,
    /// kotoryj nje stojit pjerjed glasnym, jest mjagkij znak pravilogo 3 iz §3.8 i
    /// sja ostavajet. Potomu sklonjenije III hranit `noczj`, `noczjju`, `noczjma`,
    /// a `nozz` + `-je` tirjajet svoj `j`.
    ///
    /// Pravilo 3b zakryvajet spisok: `j` v konjeci osnovy i `j` v naczali
    /// okonczanijego sja piszetje odin raz. Nastojaszczaja osnova klassogo 1 sja
    /// konczajet na `j` po postrojeniju (§7.3), potomu to jest kazzdaja forma
    /// kazzdogo takogo glagologo — `czitaj` + `-jesz` jest `czitajesz`.
    pub const SEAM = [
        // rule 2 — a glide is unwritable after a hushing consonant
        "j" => ""  / [zz sz cz szcz] _ V ;
        // rule 1 — `y` is written `i` after a velar or hushing consonant
        "y" => "i" / [k g h zz sz cz szcz] _ ;
        // rule 3b — `jj` across the seam is written once
        "j" => ""  / [j] _ ;
    ];
}

/// Prostyje glasnyje (§2.3).
const VOWELS: [char; 6] = ['a', 'e', 'i', 'o', 'u', 'y'];

/// Sojedinjajet osnovu i okonczanije i primjenjajet pravila szovogo iz §3.8.
///
/// Toljko tak sja stroit forma, potomu ni odin vyzyvajuszczij nje obhodit
/// pravilov pisjmogo prostym sklejivanijem.
///
/// ```
/// use ruthenian_core::spelling::join;
/// assert_eq!(join("dom", "ogo"), "domogo");
/// assert_eq!(join("knig", "y"), "knigi");     // rule 1
/// assert_eq!(join("otjecz", "je"), "otjecze"); // rule 2
/// // Rule 2 before rule 1: the glide comes off, and *then* the `y` it uncovers
/// // is respelled. The other order leaves `nozzy`, which rule 1 forbids.
/// assert_eq!(join("nozz", "y"), "nozzi");
/// assert_eq!(join("nozz", "jy"), "nozzi");
/// assert_eq!(join("sj", "im"), "sjim");       // the stem is invariant (§2.5)
/// assert_eq!(join("kon", "ji"), "konji");
/// assert_eq!(join("czitaj", "jesz"), "czitajesz"); // rule 3b: jj is one j
/// ```
pub fn join(stem: &str, ending: &str) -> String {
    format!("{stem}{}", spell_ending(stem, ending))
}
