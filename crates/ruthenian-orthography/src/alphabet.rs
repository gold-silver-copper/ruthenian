//! Zadanyj alfavit: kakije znaki jesut v jem, kak oni sootvjetstvujut drug
//! drugu i kakije stroki jesut praviljny.
//!
//! Alfavit nje jest toljko spisok znakov. Tri kontjekstnyje pravila vhodjat v
//! jego opisanije. Oni djelajut sootvjetstvije vzaimno odnoznacznym, i obratnoje
//! cztjenije nikogda nje gadajet:
//!
//! * za `ъ` stojajet `е ё ю я и` — toljko v tjeh mjestah russkoje pisjmo stavit
//!   jego. Potomu `'` pjerjed `j`/`i` jest tvjerdyj znak, a `'` v drugih mjestah
//!   jest czistyj rozdjelitjelj.
//! * `ь` stojajet za soglasnym, a `й` nje stojajet za jim. Oba sja piszetje `j`,
//!   potomu czitatjelj otliczajet ja po prjedyduszczej bukvi; tje pravila
//!   djelajut jego rjeszenije tocznym, a nje dogadkoj.
//! * za `ж ш ч щ` nje stojajet `э`. Za jimi sja piszet `e`, a nje `je`, potomu
//!   `e` za szipjaszczim soglasnym sja czitajet kak `е` (sm. [`is_hushing`]).
//!
//! Tri pravila jesut provjerjeny po 41 462 linijama russkoj prozy pjerjed tjem,
//! kak oni jesut stali czastiju alfavitogo: 50 036 sluczajev `ь`, i ni pjerjed odinjem
//! iz jim nje jest glasnogo; 31 285 sluczajev `й`, i ni pjerjed odinjem iz jim
//! nje jest soglasnogo; i za vsjakim `ъ` stojajet `я`, `е` ili `и`.
//!
//! # §2.1 Alfavit jest czistyj `ASCII`
//!
//! Rusinskij jazyk sja piszet v `ASCII` bjez nadstrocznyh znakov. V jem nje jest
//! ni diakritikov, ni nakladnyh znakov, ni bukvov vnje `a`–`z`. Digrafy
//! `cz sz zz szcz ja je jo ju` i rozdjelitjelj `'` zamjenjajut diakritiki.
//!
//! Alfavit rjadom s kirillicej, kotoroj on sootvjetstvujet (tablica v kodi jest
//! [`LETTERS`]):
//!
//! | kir. | rus. | kir. | rus. | kir. | rus. |
//! |---|---|---|---|---|---|
//! | `а` | `a` | `к` | `k` | `ц` | `c` |
//! | `б` | `b` | `л` | `l` | `ч` | `cz` |
//! | `в` | `v` | `м` | `m` | `ш` | `sz` |
//! | `г` | `g` | `н` | `n` | `щ` | `szcz` |
//! | `д` | `d` | `о` | `o` | `ъ` | `'` |
//! | `е` | `je` | `п` | `p` | `ы` | `y` |
//! | `ж` | `zz` | `р` | `r` | `ь` | `j` |
//! | `з` | `z` | `с` | `s` | `э` | `e` |
//! | `и` | `i` | `т` | `t` | `ю` | `ju` |
//! | `й` | `j` | `у` | `u` | `я` | `ja` |
//! | | | `ф` | `f` | | |
//! | | | `х` | `h` | | |
//!
//! Tridjesjat dvje bukvi, a nje tridjesjat tri: **`ё` nje jest odina iz jim**
//! (§2.3). To jest udarnoje `е`, i rusinskoje pisjmo piszet `je` v oboju
//! sluczaju.
//!
//! **Rozdjelitjelj `'` jest odin znak s odinjem pravilom**: *sljedujuszczij znak
//! naczinajet novuju bukvu*. `sz'czi` jest `ш` + `ч`, a nje `щ`; `s'zadi` jest
//! `с` + `з`, a nje `ш`. Russkij tvjerdyj znak jest to zze pravilo na granici
//! morfjemy (`pod'jezd`), potomu to jest odina myslj, a nje dvje.
//!
//! Sootvjetstvije jest **vzaimno odnoznaczno dlja vsjakogo kirilliczeskogo
//! slovogo**. Potomu jazyki-istoczniki sja czitajut mjehaniczeski. Kontjekstnyje
//! pravila, kotoryje djelajut sootvjetstvije obratimym, jesut opisany vysze —
//! v naczali togo moduljego.
//!
//! # §2.2 Soglasnyje
//!
//! | | gubnyje | zubnyje | aljvjeoljarnyje | njebnyje | zadnjejazycznyje |
//! |---|---|---|---|---|---|
//! | smycznyje | `p b` | `t d` | | | `k g` |
//! | affrikaty | | `c` | `cz` `dzz` | | |
//! | szczeljevyje | `f v` | `s z` | `sz zz` | `szcz` | `h` |
//! | nosovyje | `m` | `n` | | | |
//! | plavnyje | | `l r` | | `j` | |
//!
//! Vsjakij soglasnyj, kromje `j`, `cz`, `szcz`, `zz` i `sz`, imjejet **tvjerdoje**
//! i **mjagkoje** (palatalizovanoje) znaczenije. Mjagkostj pjerjed glasnym sja
//! piszet `j`-digrafami — **`ja je ji jo ju jy`**, po odinomu na vsjakij glasnyj
//! iz §2.3, — a v konjeci slovogo ili pjerjed soglasnym odinjem `j` (`konj`).
//!
//! Dva digrafa iz szesti nje imjejetje svojego zvukogo. `ji` jest izlisznyj, jako
//! `i` i tak trjebujet pjerjed soboj mjagkij soglasnyj. `jy` jest jeszcze huzze:
//! v slavjanskih jazykah nje jest palatalizovanogo soglasnogo pjerjed zadnym
//! glasnym, potomu `jy` sja proiznosit toczno kak `ji`. Oba digrafa sja piszetje
//! tjem nje mjenje, jako §3.2 strojit mjagkije okonczanija kak `j` + tvjerdyje. Jesli
//! by digraf izczeznul v dvu jaczejku, roditjeljnyj `zjemljy` i datjeljnyj
//! `zjemlji` stala by odinoj formoj. Pisjmo jest morfofonjemno: ono piszet
//! okonczanije i ostavljajet slijanije czitajuszczemu, kak §2.5 djelajet s
//! ogluszenijem v konjeci slovogo, a §3.9 s njeizmjennymi osnovami.
//!
//! **Pjatj iskljuczenijev imjejet dvje raznaja priczini.** `j` jest sam njebnyj
//! soglasnyj. `cz` i `szcz` jestje njebna po prirodi, potomu u jeju nje jest
//! tvjerdogo znaczenijego, s kotorym mjagkoje sja rozliczalo by. `zz` i
//! `sz` jestje protivnyj sluczaj: ona jestje **tvjerda** po prirodi, kak `ж` i
//! `ш` v russkom jazyci, i nje imjejetje mjagkogo znaczenijego. V oboju sluczaju
//! `j` niczego nje oznaczajet. Potomu ni odin iz pjati nikogda nje prinimajet
//! jego (§3.8, pravilo 2a). V kodi to pravilo jest [`is_hushing`].
//!
//! # §2.3 Glasnyje
//!
//! `a e i o u y` — szestj glasnyh; `y` jest zadnaja para k `i`. Jotirovanyj
//! rjad `ja je ju` jest `j` + glasnyj, a nje otdjeljnyje fonjemy.
//!
//! **Glasnogo `jo` nje jest.** Russkoje `ё` nje jest osobyj glasnyj: to jest
//! udarnoje `е` posli vostocznoslavjanskogo pjerjehodogo `*e > o`, potomu `нёс` i
//! `несу` jestje odin korjenj, i rozliczno jest toljko mjesto udarjenijego. §2.1 nje
//! piszet udarjenijego. Jesli by pisjmo pisalo tot pjerjehod, ono zapisalo by
//! czerjedovanije, kotorogo jazyk nje vidit, i osnova nje byla by
//! njeizmjenna (§2.5). To jest to zze vozrazzenije, kotoroje jest ustranilo bjeglyj
//! glasnyj i uslovije o udarjeniji v pravili 2 iz §3.8. Rusinskoje pisjmo
//! piszet `je` vjezdje: `zzeltyj`, `njes` rjadom s `njesu`, `czetvjertyj`.
//!
//! Russkoje pisjmo samo pjeczatajet `е` vmjesto `ё` vnje slovarjev, potomu
//! russkij tjekst i tak vygljadit tak. Posljedovatjeljnostj `jo` potomu jest
//! svobodna i znaczit `j` + `o`. Togo trjebujut `bataljon` i mjagkij
//! zvatjeljnyj padjezz na `-jo` (`zjemljo` v §3.5). V kodi to jest
//! [`Unmapped::Yo`] i spisok [`DIGRAPHS`], v kotorom `jo` nje jest.
//!
//! # Jeszcze nje v kodi
//!
//! Sljedujuszczije utvjerzzdjenija opisyvajut jazyk, no nikakoj kod v tom
//! pakjeti nje ispolnjajet jih.
//!
//! ## §2.2: `dzz` i mjagkije digrafy
//!
//! Affrikata `dzz` iz tablicy soglasnyh nje imjejet svojej stroki v [`DIGRAPHS`]:
//! pisjmo vidit jeje kak `d` + `zz`. Digrafy `ji`, `jo`, `jy` takzze nje jesut v
//! spiski: czitatjelj czitajet jih kak `j` i glasnyj.
//!
//! ## §2.4 Tri palatalizacijy
//!
//! Unasljedovany, produktivny i polnostiju avtomaticzny:
//!
//! | | pjerjed | `k` | `g` | `h` | **`c`** | kdje djejstvujet |
//! |---|---|---|---|---|---|---|
//! | **pjervaja** | pjerjednymi glasnymi, `j` | `cz` | `zz` | `sz` | **`cz`** | zvatjeljnyj padjezz na `-je`, nastojaszczaja osnova, sravnitjeljnaja stjepjenj |
//! | **vtoraja** | `-i` iz jatja | `c` | `z` | `s` | — | mjestnyj padjezz jedinstvjennogo czislogo, datjeljnyj padjezz jedinstvjennogo czislogo zzenskogo rodogo, dvojstvjennoje czislo |
//! | **trjetjaja** | za `i`, `j`, `r` | `c` | `z` | `s` | — | njekotoryje slovoobrazovatjeljnyje suffiksy |
//!
//! Russkij jazyk jest polnostiju ustranil vtoruju (0 %); ukrainskij sohranjajet jeje
//! v 99 %, a starocjerkovnoslavjanskij v 66 %. Rusinskij jazyk sohranjajet tri.
//!
//! **Pjervaja palatalizacija djejstvujet i na `c`.** `c` samo jest plod
//! prjezznoj palatalizacijy i sja vozvraszczajet pjerjed pjerjednym glasnym:
//! `otjec` → zvatjeljnyj `otjecze`, toczno kak starocjerkovnoslavjanskoje
//! `otьcь` → `otьče`. To nje jest rjedkij sluczaj: jemu sljedujet cjelyj klas na
//! `-jec` (`otjec`, `hlopjec`, `konjec`, `kupjec`), a on jest vjelik i czast.
//!
//! V rusinskom jazyci **nje jest `dz`** `[dz]`. V jem jest `dzz` `[dʒ]`; to jest
//! drugij soglasnyj, i on prihodit drugim putjem. `dzz` jest plod jotacijy,
//! kotoraja pribavljajet zvuk (§2.6, §7.11 — `mjedzza`, `vidzzu`), a `dz` byl by
//! plod *palatalizacijy*, i takogo plodogo nje jest. V starocjerkovnoslavjanskom
//! jazyci `dz` jest byl plod vtoroj palatalizacijy zvukogo `g` (`kъnędzь`). Rusinskaja
//! vtoraja palatalizacija davajet vmjesto togo `z` (`drug` → `druzi`), kak v
//! vostocznoslavjanskih jazykah. Potomu pravila `dz → zz` nje jest: dlja jego
//! nje jest vhodov.
//!
//! ## §2.5 Fonotaktika
//!
//! Najdlinnjejszij slog jest `CCCVCC`. **Bjeglogo glasnogo nje jest**: osnova jest
//! njeizmjenna v cjeloj paradigmi, potomu `son` davajet `sona`, `sonu`, `sonom`,
//! a `otjec` davajet `otjeca`, `otjecu` (§3.9). Zvonkostj sja upodobljajet
//! nazad vnutri slovogo; ogluszenije v konjeci slovogo sja **nje** piszet.
//!
//! Odino sljedstvije nado nazvatj, jako ono uproszczajet to, czto sljedujet:
//! **citatnaja forma jest vsjegda osnova.** Niczto nje nado vosstanavlivatj iz
//! kosvjennoj formy, i ni odina slovarnaja statja nje trjebujet znakogo bjeglosti.

/// Nakladnyj akut. To jest znak udarjenijego.
///
/// **Udarjenije sja nje piszet** (§2.1). Ono jest nastojaszczeje, slovarnoje i
/// postojannoje v vsjakom slovi, no obycznyj tjekst nje otmjeczajet jego — kak v
/// russkom, ukrainskom i poljskom pisjmi i kak v mjezzduslavjanskom jazyci,
/// kotoryj sovsjem nje zapisyvajet udarjenijego. Slovari i uczebnyje knigi mogut
/// otmjeczatj jego nakladnym akutom nad glasnym (`pisátj`). Obycznyj tjekst
/// nikogda togo nje djelajet, i napisanije s udarjenijem i bjez jego jestje dvje
/// raznaja stroki.
pub const STRESS: char = '\u{0301}';

/// Rozdjelitjelj i tvjerdyj znak: odin znak, odino pravilo — «sljedujuszczij
/// znak naczinajet novuju bukvu».
///
/// `sz'czi` jest `ш` + `ч`, a nje `щ`; `s'zadi` jest `с` + `з`, a nje `ш`.
/// Russkij tvjerdyj znak jest to zze pravilo na granici morfjemy (`pod'jezd`),
/// potomu to jest odina myslj, a nje dvje (§2.1).
pub const SEP: char = '\'';

/// Czto djelajet bukva: dlja kontjekstnyh pravilov i dlja togo, kak czitatjelj
/// rjeszajet o `j`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Class {
    /// Glasnyj: `а е и о у ы э ю я`. V rusinskom jazyci jest szestj glasnyh,
    /// `a e i o u y` (§2.3); `е ю я` jesut `j` + glasnyj, a nje otdjeljnyje
    /// fonjemy. Toljko nad glasnym mozzet stojatj znak udarjenijego.
    Vowel,
    /// Soglasnyj (§2.2). Za jim `j` sja czitajet kak `ь`.
    Consonant,
    /// Tvjerdyj znak `ъ`. On ograniczivajet bukvu, kotoraja stojajet za jim
    /// (sm. [`AFTER_HARD_SIGN`]).
    HardSign,
    /// Mjagkij znak `ь`. On stojajet toljko za soglasnym.
    SoftSign,
    /// `й` — soglasnyj po zvuku, no on trjebujet svoj klas, jako i rjeszenije
    /// czitatjeljego o `j`, i pravilo o `й` za soglasnym smotrjat na jego.
    ShortI,
}

/// Odin rjad sootvjetstvija. `latin` jest napisanije strocznymi bukvami.
#[derive(Debug, Clone, Copy)]
pub struct Letter {
    /// Strocznaja kirilliczeskaja bukva.
    pub lower: char,
    /// Zaglavnaja kirilliczeskaja bukva.
    pub upper: char,
    /// Rusinskoje napisanije strocznymi bukvami: odina bukva, digraf ili `'`.
    pub latin: &'static str,
    /// Klas bukvy dlja kontjekstnyh pravilov.
    pub class: Class,
}

/// Strojit tablicu [`LETTERS`] iz rjadov vida (strocznaja bukva, zaglavnaja
/// bukva, rusinskoje napisanije, klas). Makros sluzzit tomu, cztoby tablica v kodi
/// vygljadjela kak tablica alfavitogo iz §2.1, po odinomu rjadu na bukvu.
macro_rules! letters {
    ($(($l:literal, $u:literal, $lat:literal, $c:ident)),* $(,)?) => {
        /// Tablica alfavitogo (§2.1): tridjesjat dvje kirilliczeskaja bukvi i
        /// jih rusinskoje napisanije. `ё` v jej nje jest: to jest udarnoje `е`
        /// (§2.3, [`Unmapped::Yo`]).
        pub const LETTERS: &[Letter] = &[
            $(Letter { lower: $l, upper: $u, latin: $lat, class: Class::$c }),*
        ];
    };
}

letters![
    ('а', 'А', "a", Vowel),
    ('б', 'Б', "b", Consonant),
    ('в', 'В', "v", Consonant),
    ('г', 'Г', "g", Consonant),
    ('д', 'Д', "d", Consonant),
    ('е', 'Е', "je", Vowel),
    ('ж', 'Ж', "zz", Consonant),
    ('з', 'З', "z", Consonant),
    ('и', 'И', "i", Vowel),
    ('й', 'Й', "j", ShortI),
    ('к', 'К', "k", Consonant),
    ('л', 'Л', "l", Consonant),
    ('м', 'М', "m", Consonant),
    ('н', 'Н', "n", Consonant),
    ('о', 'О', "o", Vowel),
    ('п', 'П', "p", Consonant),
    ('р', 'Р', "r", Consonant),
    ('с', 'С', "s", Consonant),
    ('т', 'Т', "t", Consonant),
    ('у', 'У', "u", Vowel),
    ('ф', 'Ф', "f", Consonant),
    ('х', 'Х', "h", Consonant),
    ('ц', 'Ц', "c", Consonant),
    ('ч', 'Ч', "cz", Consonant),
    ('ш', 'Ш', "sz", Consonant),
    ('щ', 'Щ', "szcz", Consonant),
    ('ъ', 'Ъ', "'", HardSign),
    ('ы', 'Ы', "y", Vowel),
    ('ь', 'Ь', "j", SoftSign),
    ('э', 'Э', "e", Vowel),
    ('ю', 'Ю', "ju", Vowel),
    ('я', 'Я', "ja", Vowel),
];

/// Rusinskije napisanija iz njeskoljkih znakov; najdlinnjejszeje stojajet
/// pjervym. Czitatjelj jest zzadnoje najdlinnjejszeje sovpadjenije po tomu
/// spisku, i ta zzadnostj jest opredjeljenije togo, kak sja czitajet rusinskij
/// tjekst — ostaljnoje jest opredjeljeno czerjez jeje.
///
/// V spiski nje jest `jo` (§2.3): `ё` nje jest bukva alfavitogo, potomu `jo`
/// jest `j` + `o`.
pub const DIGRAPHS: &[(&str, char)] = &[
    ("szcz", 'щ'),
    ("sz", 'ш'),
    ("cz", 'ч'),
    ("zz", 'ж'),
    ("ja", 'я'),
    ("je", 'е'),
    ("ju", 'ю'),
];

/// Bukvy, pjerjed kotorymi mozzet stojatj `ъ`. Spisok jest rozszirjen ot
/// jotirovanym glasnym do `и`, jako v korpusi jesut zasvjedjetjeljstvovany
/// `предъидешь`, `предъизбранным`, `предъизбрал` — pravilo jest vyvjedjeno iz
/// trjem nastojaszczim slovom, a nje iz ljubovi k porjadku.
/// `ъ` mozzet stojatj toljko pjerjed jimi. `ё` **nje** jest v jih czisli: jego
/// sovsjem nje jest v zadanom alfaviti (sm. [`Unmapped::Yo`]).
pub const AFTER_HARD_SIGN: &[char] = &['е', 'ю', 'я', 'и', 'Е', 'Ю', 'Я', 'И'];

/// Szipjaszczije soglasnyje `ж ш ч щ`. Za jimi `е` sja piszet `e` i nikogda
/// `je`.
///
/// Vsjakij iz jim jest plod palatalizacijy — `*g > ž`, `*x > š`, `*k > č`,
/// `*skj > šč`, — potomu v obszczeslavjanskom jazyci vsjakij jest byl mjagok po
/// prirodi. Potom `ж` i `ш` jestje stala tvjerda v vostocznoslavjanskih
/// jazykah, a `ч` i `щ` jestje sja ostala mjagka. Ni v odinu epohu ni odin iz
/// czetyrjem nje jest imjel
/// **protivopostavljenijego** tvjerdogo i mjagkogo, potomu `j` za jimi nikogda
/// niczego nje jest oznaczalo (§2.2, §3.8, pravilo 2).
///
/// To jest polovina pravilogo iz §2.2 o pjati iskljuczenijah: `cz` i `szcz`
/// jestje njebna po prirodi, `zz` i `sz` jestje tvjerda po prirodi, a pjatoje
/// iskljuczenije, `j`, jest sam njebnyj soglasnyj. Ni odin iz pjati nje
/// prinimajet `j`.
///
/// Obratnoje cztjenije jest toczno, a nje dogadka. Ono stojajet na tom zze
/// osnovaniji, kak drugije kontjekstnyje pravila alfavitogo: za `ж ш ч щ` `э`
/// stojajet **nolj** raz v korpusi iz 41 462 linijama, potomu `e` za odinjem iz
/// jim mozzet bytj toljko `е`.
pub fn is_hushing(c: char) -> bool {
    matches!(c, 'ж' | 'ш' | 'ч' | 'щ' | 'Ж' | 'Ш' | 'Ч' | 'Щ')
}

/// Nahodit rjad tablicy [`LETTERS`] po kirilliczeskoj bukvi, strocznoj ili
/// zaglavnoj. Vozvraszczajet `None`, jesli znak nje jest bukva alfavitogo.
pub fn find_cyrillic(c: char) -> Option<&'static Letter> {
    LETTERS.iter().find(|l| l.lower == c || l.upper == c)
}

/// Njejtraljnyje znaki prohodjat bjez izmjenjenijego tuda i obratno: cifry,
/// znaki prjepinanija, probjely. V jih czisli naroczno nje jest [`SEP`] —
/// jedinstvjennogo znakogo, kotoryj nje jest bukva, no imjejet znaczenije v
/// rusinskom pisjmi, — i upravljajuszczih znakov, kromje probjeljnyh. `BEL` nje
/// jest znak prjepinanija, i propuskatj jego znaczilo by molcza propuskatj to,
/// protiv czego zadanyj alfavit jest sozdan. Novaja linija i tabuljacija
/// sja ostavajut njejtraljny: oni jesut upravljajuszczije znaki, no i obycznyj
/// tjekst.
pub fn is_neutral(c: char) -> bool {
    c != SEP
        && c != STRESS
        && !c.is_alphabetic()
        && !is_combining(c)
        && (!c.is_control() || c.is_whitespace())
}

/// Jest li znak nakladnyj znak iz bloka `U+0300..=U+036F`? Iz jim alfavit
/// prinimajet toljko akut ([`STRESS`]).
fn is_combining(c: char) -> bool {
    matches!(c as u32, 0x0300..=0x036F)
}

/// Poczemu znak ili mjesto v stroci nje vhodit v zadanyj alfavit.
/// Vsjakij otkaz nazyvajet odinu iz tjeh priczinam; niczto nje prohodit molcza.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unmapped {
    /// `ё`, kotorogo **nje jest v zadanom alfaviti**.
    ///
    /// To nje jest osobyj glasnyj: to jest udarnoje `е` posli
    /// vostocznoslavjanskogo pjerjehodogo `*e > o`, potomu `нёс` i `несу` jestje
    /// odin korjenj. Pjerjehod zavisit toljko ot udarjenija, a §2.1 nje piszet
    /// udarjenijego. Jesli by pisjmo pisalo jego, ono zapisalo by
    /// czerjedovanije, kotorogo jazyk nje vidit, i osnova nje byla by
    /// njeizmjenna (§2.5).
    ///
    /// Russkoje pisjmo samo pjeczatajet `е` vmjesto `ё` vnje slovarjev, potomu
    /// zamjena `ё` na `е` pjerjed pjerjevodom jest to, czto russkij tjekst i tak
    /// obyczno djelajet. Jako `ё` jest vnje alfavita, pjerjevod tuda i obratno
    /// sja ostavajet toczen i nje tjerjajet niczego molcza.
    Yo,
    /// `э` za `ж ш ч щ`. Za szipjaszczimi soglasnymi stojajet `е` i nikogda
    /// `э`, potomu `e` za odinjem iz jim sja czitajet kak `е` — sm.
    /// [`is_hushing`].
    HushingContext,
    /// `ѣ ѳ і ѵ` i podobnyje — alfavit znajet jih toljko dlja togo, cztoby
    /// otvjergnutj jih.
    PreReform,
    /// Kirillica, no nje russkaja: `ґ є ї ў` i drugije.
    ForeignCyrillic,
    /// Latinskije bukvy vnutri kirilliczeskogo tjekstogo. Obrazcovyj kod molcza
    /// jest pjerjevodjel jih i djelal iz `"cat дом"` stroku `"цат дом"`.
    LatinInCyrillic,
    /// Kirilliczeskaja bukva vnutri rusinskogo tjekstogo.
    CyrillicInLatin,
    /// Latinskaja bukva bjez rusinskogo znaczenijego: `q`, `w`, `x`.
    NotInAlphabet,
    /// Upravljajuszczij znak, kotoryj nje jest probjeljnyj (sm.
    /// [`is_neutral`]).
    Control,
    /// `'` v kirilliczeskom tjeksti. To jest rusinskij rozdjelitjelj, potomu on
    /// nje mozzet bytj i prostym znakom tjekstogo. V korpusi nje jest ni odinogo,
    /// potomu to niczego nje stoit.
    Apostrophe,
    /// Nakladnyj znak, kotoryj nje jest akut.
    ForeignMark,
    /// Znak udarjenijego, kotoryj nje stojajet nad glasnym.
    StrayStress,
    /// `ъ` vnje tjeh mjest, v kotoryh russkoje pisjmo stavit jego (sm.
    /// [`AFTER_HARD_SIGN`]).
    HardSignContext,
    /// Tvjerdyj znak, rjegistr kotorogo nje soglasujet sja s bukvoj za jim
    /// (`подЪезд`). `'` nje imjejet rjegistrogo v rusinskom pisjmi, potomu rjegistr
    /// tvjerdogo znakogo sja vosstanavlivajet po susjednoj bukvi. Trjebovanije
    /// soglasovanijego djelajet to vosstanovljenije tocznym, a nje dogadkoj.
    /// Nastojaszczeje pisjmo nikogda nje naruszajet jego.
    HardSignCase,
    /// `ь` nje za soglasnym. I `ь`, i `й` sja piszetje `j`; to pravilo jest
    /// polovina togo, po czemu czitatjelj otliczajet ja.
    SoftSignContext,
    /// `й` za soglasnym — drugaja polovina.
    ShortIContext,
}

/// Mjesto, kotoroje nje jest praviljno, s smjeszczenijem, po kotoromu mozzno
/// ukazatj na jego.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AlphabetError {
    /// Smjeszczenije v bajtah ot naczala stroki.
    pub offset: usize,
    /// Znak, kotoryj jest najdjen na tom mjesti.
    pub found: char,
    /// Priczina otkazogo.
    pub kind: Unmapped,
}

impl core::fmt::Display for AlphabetError {
    /// Piszet oszibku kak smjeszczenije v bajtah, najdjenyj znak i priczinu.
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "byte {}: {:?} ({:?})",
            self.offset, self.found, self.kind
        )
    }
}

impl core::error::Error for AlphabetError {}

/// Bukvy kirillicy, kotoryh nje jest v russkom pisjmi posli rjeformy, i bukvy
/// staroj cjerkovnoj kirillicy. Spisok sluzzit toljko tomu, cztoby otkaz
/// nazval jih [`Unmapped::PreReform`].
const PRE_REFORM: &[char] = &[
    'ѣ', 'Ѣ', 'ѳ', 'Ѳ', 'і', 'І', 'ѵ', 'Ѵ', 'ѕ', 'Ѕ', 'ѯ', 'Ѯ', 'ѱ', 'Ѱ', 'ѡ', 'Ѡ', 'ѫ', 'Ѫ', 'ѧ',
    'Ѧ', 'ꙗ', 'Ꙗ', 'ѥ', 'Ѥ',
];

/// Nazyvajet priczinu, po kotoroj znak nje jest kirilliczeskaja bukva
/// alfavitogo. Porjadok provjerkov jest vazzn: snaczala dorjeformjennyje bukvy,
/// potom upravljajuszczije znaki, nakladnyje znaki, drugaja kirillica;
/// ostaljnoje sja sczitajet latinicej.
pub fn classify_foreign(c: char) -> Unmapped {
    if PRE_REFORM.contains(&c) {
        Unmapped::PreReform
    } else if c.is_control() {
        Unmapped::Control
    } else if is_combining(c) {
        Unmapped::ForeignMark
    } else if matches!(c as u32, 0x0400..=0x04FF | 0x0500..=0x052F | 0xA640..=0xA69F) {
        Unmapped::ForeignCyrillic
    } else {
        Unmapped::LatinInCyrillic
    }
}

/// Rusinskaja storona: vsjakij znak, kotoryj mozzet stojatj v praviljnoj
/// rusinskoj stroci.
///
/// To jest §2.1 v kodi: rozdjelitjelj, znak udarjenijego, njejtraljnyje znaki i
/// bukvy `ASCII`, kotoryje vhodjat v napisanije hotja by odinoj bukvy iz
/// [`LETTERS`]. Potomu `q`, `w` i `x` nje jesut bukvy.
pub fn ruthenian_char_allowed(c: char) -> bool {
    if c == SEP || c == STRESS || is_neutral(c) {
        return true;
    }
    let lc = c.to_ascii_lowercase();
    c.is_ascii_alphabetic() && LETTERS.iter().any(|l| l.latin.contains(lc))
}
