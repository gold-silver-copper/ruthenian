//! Vyvod rusinskoj formy iz praslavjanskoj (§2.6): istoriczeskije zvukovyje
//! zakony na jazyci pakjetogo `sound-law` i poszagovyj sljed vyvodogo.
//! Spisokogo iskljuczenijev njet.
//!
//! # Zvukovyje sootvjetstvija (§2.6)
//!
//! Tablica pokazyvajet, kakij refljeks vybirajet rusinskij jazyk dlja kazzdogo
//! obszczeslavjanskogo rozhozzdenijego. **Fonologija sljedujet russkomu jazyku**
//! (§1), s iskljuczenijami, kotoryje jesut nazvany nizze.
//!
//! | | praslavjanskij | rusinskij | starocjerkovnoslavjanskij | primjer |
//! |---|---|---|---|---|
//! | polnoglasije `*TorT`, `*TolT`, `*TerT` | `*golvà`, `*gordъ`, `*melkò` | `-oro-`, `-olo-`, `-jerje-` | `-ra-`, `-la-`, `-rje-` | `golova`, `gorod`, `moloko`, `bjerjeg` |
//! | `*tj`, `*dj`, `*kt` pjerjed pjerjednim glasnym | `*medja`, `*světja` | `tcz`, `dzz` | `szt` (`szcz` v §2.6a), `zzd` | `mjedzza`, `svjetcza` |
//! | soczetanija `*stj`/`*skj`, `*zdj`/`*zgj` | `*pustja`, `*dъzdjь` | `szcz`, `zzdzz` | `szt`, `zzd` | `puszcza`, `dozzdzzj` |
//! | zadnjejazycznyje infinitivy `*-kti`/`*-gti` | `*pekti`, `*mogti` | `-kti`, `-gti` | `-szt` | `pjekti`, `mogti`, `tjekti` |
//! | nosovyje glasnyje `*ǫ`, `*ę` | `*rǫka`, `*pętь` | `u`, `ja` | `ǫ`, `ę` | `ruka`, `pjatj` |
//! | `*dl`, `*tl` | `*mydlo` | uproszczeno v `l` | uproszczeno | `mylo` |
//! | naczaljnoje `*je-`, `*o-` | `*edinъ`, `*elenь` | `o-` | `je-` | `odin`, `oljenj` |
//! | slabyj jer po szumnom i `r l m n v` | `*blъxa`, `*slьza` | `o`, `je` | padajet | `bloha`, `sljeza` |
//! | **jatj `*ě` (v korjenjah)** | `*lěsъ`, `*světъ`, `*věra`, `*květъ` | **`je`** (v imjennyh okonczanijah `-i`, §3.2) | `ě` | `ljes`, `svjet`, `vjera`, `cvjet` (`domi`, `ruci`) |
//!
//! **Granicy additivnogo refljeksogo `*tj`/`*dj`.** Vsjudu, takzze na konjeci slovogo,
//! `*tj` dajet `tcz` i `*dj` dajet `dzz`: smycznyje `t` i `d` sja sohranjajetje
//! pjerjed szipjaszczim, cztoby korjenj ostaval sja vidimym (`*medja` → `mjedzza`,
//! `*světja` → `svjetcza` bjez iskljuczenijego). Sje jest otstupljenije ot pravila
//! "sljedovatj russkomu jazyku", prinjatoje radi prozracznosti korjenjego, a nje
//! radi katjegorijy; niczto v grammatici ot sjega nje zavisit. V dvuh pozicijah
//! istoriczeskije zakony §2.6 dajut drugoj ishod:
//! - **Soczetanija `*stj`, `*skj`, `*sť`, `*šč` → `szcz` i `*zdj`, `*zgj`, `*zď`,
//!   `*ždž` → `zzdzz`** stojajut pjerjed `*tj`/`*dj`, ibo tje gruppy jesut slili
//!   sja jeszcze v obszczeslavjanskom i vostocznoslavjanskom jazyci i dajut
//!   ustanovlenyje zaglavnyje slova slovarjego. Jotacija osnovy
//!   glagologo (§7.11) jest tot zze zakon: `propustitj` → `propuszczu`.
//! - **Zadnjejazycznyje
//!   infinitivy `*-kti`, `*-gti`** hranjat svoj soglasnyj osnovy pjerjed `-ti`
//!   (`*pekti` → `pjekti`, `*mogti` → `mogti`, `*tekti` → `tjekti`, `*bergti` →
//!   `bjerjegti`, kak v ukrainskom jazyci `пекти`, `могти`), cztoby citatnaja
//!   forma glagologo nikogda nje skryvala rozliczijego mjezzdu `k` i `g` (§7.3).
//!
//! **Jatj `*ě` → `je` v korjenjah, `-i` v imjennyh okonczanijah (§2.6, §3.2).**
//! V korjenjah jatj `*ě` davajet `je` (`*lěsъ` → `ljes`, `*světъ` → `svjet`,
//! `*věra` → `vjera`, `*rěka` → `rjeka`, `*sněgъ` → `snjeg`, `*květъ` → `cvjet`,
//! `*svěťa` → `svjetcza`, `*viděti` → `vidjetj`), bjez ljeksiczeskih iskljuczenijev
//! i bjez osobogo pravila dlja `-ěti`. V imjennyh okonczanijah (`ruthenian-core`,
//! §3.2–§3.5) jatj ostajet sja `-i` (`domi`, `polji`, `okni`, `ruci`, `nozi`),
//! cztoby mjestnyj padjezz (`domi`) nje sovpadal s zvatjeljnym (`domje`), mjagkij
//! srjednij rod (`polji`) nje sovpadal s imjenitjeljnym (`polje`), a vtoraja
//! palatalizacija (§2.4) hranila rozliczije (`ruci`, `nozi`).
//!
//! **Stolbjec starocjerkovnoslavjanskogo jazykogo.** Juzznyj
//! starocjerkovnoslavjanskij jazyk imjejet `szt`, `zzd`; vostocznoslavjanskij
//! cjerkovnoslavjanskij knizznyj registr, kotoryj stroit modulj `ocs_doublet`
//! (§2.6a), pjerjedajet `szt` kak `szcz` (`svjeszcza`, `mjezzda`).
//!
//! Sji sootvjetstvija jesut vzjaty iz sravnitjeljnoj litjeratury, a nje
//! izmjerjeny: istoriczeskije zvukovyje zakony njeljzja sosczitatj po
//! sovrjemjennomu korpusu. Izmjerjenoje jest opisano v `ruthenian_core::design`.
//!
//! # Vnutrjennaja zapisj
//!
//! Vnutri vsje pravila rabotajut s simvolami slavjanskoj fonjemnoj zapisi
//! (`č š ž ŝ ć đ Ž x ě ǫ ę ъ ь ľ ň ř ś`), gdje kazzdaja fonjema jest odin znak
//! `Unicode`. Poetomu pravila dlja soczetanijev, polnoglasije i zakon Gavlikogo,
//! kotoryj prohodit slovo sprava nalivo i povtorjajet sja, nikogda nje
//! stalkivajut sja s rusinskimi digrafami `ASCII` (`cz sz zz szcz tcz dzz`).
//! Posljednaja stupjenj vydajet praviljnuju rusinskuju zapisj `ASCII`
//! (§2.1–§2.6).
//!
//! # Jeszcze nje v kodi
//!
//! - Sjej modulj vyvodit rodnuju rusinskuju formu; knizznuju formu stroit modulj
//!   `ocs_doublet` (§2.6a).
//! - Sootvjetstvija nje jesut izmjerjeny; tjesty sravnivajut vyvod toljko s
//!   primjerami i s potomokami v drugih jazykah.

use std::sync::OnceLock;

use serde::{Deserialize, Serialize};
use sound_law::{Program, RuleSet, sound_laws};

/// Odin szag v poszagovom sljedi vyvodogo: odino srabotavszeje pravilo.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DerivationStep {
    /// Nazvanije pravilogo v nabori pravilov.
    pub rule: String,
    /// Forma pjerjed pravilom.
    pub before: String,
    /// Forma po pravili.
    pub after: String,
}

/// Rusinskoje nazvanije zvukovogo zakonogo po gruppi, k kotoroj sja otnosit
/// pravilo `rule`. Odina tablica sluzzit i skompilirovanym slovarnym statjam,
/// i zzivomu instrumjentu vyvodogo.
///
/// Funkcija uznajet gruppu po naczalu nazvanijego pravilogo. Kazzdoje pravilo
/// iz [`PSL_LAWS`] i iz [`crate::ocs_doublet::OCS_DOUBLET_LAWS`] poluczajet
/// svoje nazvanije; njeznakomoje pravilo poluczajet obszczeje nazvanije
/// `Zvukovoj zakon`.
pub fn sound_law_label(rule: &str) -> &'static str {
    let rule = rule.trim();
    let starts = |prefixes: &[&str]| prefixes.iter().any(|p| rule.starts_with(p));
    if rule == "havlik" {
        "Zakon Gavlikogo"
    } else if starts(&["strong_hard_jer"]) {
        "Siljnyj tvjerdyj jer"
    } else if starts(&["strong_soft_jer"]) {
        "Siljnyj mjagkij jer"
    } else if starts(&["weak_hard_jer"]) {
        "Slabyj tvjerdyj jer"
    } else if starts(&["weak_soft_jer"]) {
        "Slabyj mjagkij jer"
    } else if starts(&["tense_jer"]) {
        "Naprjazzennyj jer"
    } else if starts(&["liquid_jer", "syllabic_", "tautosyllabic_"]) {
        "Jer pri plavnom"
    } else if rule == "prothetic_j_a" {
        "Protjeticzeskij j pjerjed a"
    } else if rule == "prothetic_j_yat" {
        "Protjeticzeskij j pjerjed jatjem"
    } else if rule == "root_before_ti" {
        "s mjezzdu korjenjem i ti"
    } else if starts(&["yat_"]) {
        "Jatj v je"
    } else if starts(&["pleophony", "telt_"]) {
        "Polnoglasije"
    } else if starts(&["init_or_", "init_ol_"]) {
        "Mjetatjeza plavnyh"
    } else if starts(&["nasal_e"]) {
        "Nosovoj *e v ja"
    } else if starts(&["nasal_o"]) {
        "Nosovoj *o v u"
    } else if starts(&[
        "additive_",
        "final_kt_tj",
        "kt_front",
        "tcz_to_szcz",
        "dzz_to_zzd",
        "zzanin_to_zzdanin",
    ]) {
        "Refljeks *tj / *dj"
    } else if starts(&["cluster_"]) {
        "Soczetanija *stj / *zdj"
    } else if starts(&["infinitive_"]) {
        "Infinitiv na -tj"
    } else if rule == "go_stem_id" {
        "Osnova id- v infinitivi"
    } else if rule == "go_prefix" {
        "Forma pristavki pjerjed idti"
    } else if starts(&["init_ji"]) {
        "Naczaljnoje *ji v i"
    } else if starts(&["init_"]) {
        "Naczaljnoje *je v o"
    } else if starts(&["dl_tl"]) {
        "Uproszczenije *dl, *tl"
    } else if starts(&["gv_front", "kv_front"]) {
        "Vtoraja palatalizacija"
    } else if starts(&["jer_"]) {
        "Jer ostavajet v pjervom slogi"
    } else if starts(&["onset_"]) {
        "Zvonkostj naczala slovogo"
    } else if starts(&["labial_j", "sonorant_j", "fricative_j", "soft_son"]) {
        "Smjagczenije pjerjed j"
    } else if starts(&["dz_to_z"]) {
        "*dz v z"
    } else if rule == "render_retained" {
        "Zapisj sohranjenyh zvukov"
    } else if rule == "render_je" {
        "Zapisj mjagkogo je"
    } else if rule == "render_ja" {
        "Zapisj mjagkogo ja"
    } else if starts(&["render_hush", "ch_to_x"]) {
        "Zapisj szipjaszczih i h"
    } else if starts(&["clean_"]) {
        "Orfograficzeskaja norma (§2)"
    } else if starts(&["ablaut_"]) {
        "Czeredovanije glasnyh"
    } else if rule == "first_palatalization" {
        "Pjervaja palatalizacija"
    } else if rule == "affix" {
        "Slovoobrazovanije"
    } else if rule == "iotation" {
        "Jotacija osnovy (§7.11)"
    } else if rule == "theme_loss" {
        "Otpad tjematiczeskogo glasnogo"
    } else if rule == "stop_loss" {
        "Uproszczenije *dl, *tl"
    } else if rule == "double_s" {
        "Odino s vmjesto ss"
    } else if rule == "spelling" {
        "Pravilo pisjmogo (§3.8)"
    } else if rule == "long_ending" {
        "Okonczanije polnoj formy"
    } else {
        "Zvukovoj zakon"
    }
}

/// Polnyj sljed vyvodogo rusinskoj formy iz praslavjanskoga etimona.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DerivationTrace {
    /// Etimon, kak on jest dan.
    pub input: String,
    /// Etimon po normalizaciji funkcijej [`normalize_psl`].
    pub normalized: String,
    /// Rusinskaja forma, rjezuljtat vyvodogo.
    pub output: String,
    /// Srabotavszije pravila po porjadoku.
    pub steps: Vec<DerivationStep>,
    /// Promjezzutocznaja forma s vostocznoslavjanskim refljeksom jatjego
    /// (`*ě → je/e`); sovpadajet s [`Self::output`].
    pub russian_yat_form: String,
    /// Dvojnaja vjetvj s ukrainskim refljeksom jatjego (`*ě → i`), nuzzna dlja
    /// tocznoj projekcijy v ukrainskij jazyk (`*ě → і`, `*i → и`).
    #[serde(default)]
    pub ukrainian_yat_form: String,
    /// Istina, jesli v etimoni jest hotja by odin jatj (`*ě`).
    pub has_yat: bool,
}

/// Normalizujet praslavjanskoje zaglavnoje slovo (iz fajla `ProtoSlavic.jsonl`
/// slovarjego `Wiktionary` ili iz vvoda poljzovatjeljego):
/// - ubirajet naczaljnuju zvjezdoczku `*` i probjely v naczali i v konjeci;
/// - ubirajet konczenoje `(n)` po prjedlozi (`vъ(n)`, `sъ(n)`, `kъ(n)`):
///   pristavnoje `n-` po prjedlozi rusinskij jazyk nje prinimajet (§1, §5.1);
/// - pjerjevodit bukvy `Unicode` v malyje (i `Ž`, `Č`, `Š`, `Ě` i t. d.);
/// - zamjenjajet kirilliczeskije bukvy, shozzije s latinskimi, kotoryje sja
///   vstrjeczajut v vygruzkah `Wiktionary` (`а`→`a`, `о`→`o`, `р`→`p`, `е`→`e`, `с`→`s`, `х`→`x`);
/// - ubirajet znaki udarjenijego, tonogo i dolgoty, no sohranjajet fonjemnyje
///   `ě`, `ǫ`, `ę`, `ъ`, `ь`, `č`, `š`, `ž`, `ť`, `ď`, `ľ`, `ň`, `ř`, `ś`
///   i sostavnoj slogovoj kruzzok `\u{0325}`.
pub fn normalize_psl(proto: &str) -> String {
    let trimmed = proto.trim().trim_start_matches('*');
    // Strip Wiktionary optional post-prepositional `(n)` (`vъ(n)`, `sъ(n)`, `kъ(n)` — not adopted per §1/§5.1).
    let trimmed = trimmed.strip_suffix("(n)").unwrap_or(trimmed);
    // `*(j)ešče`, `*rǫko(j)ętь`: East Slavic has the optional `j`.
    let trimmed = &trimmed.replace("(j)", "j");
    // Compose NFD base + combining pairs (e.g. e+030C->ě, e+0328->ę, o+0328->ǫ, d+030C->ď)
    // BEFORE stripping accent/tone/length marks.
    let composed = crate::compose_nfd(trimmed);
    let mut out = String::with_capacity(composed.len());

    for ch in composed.chars() {
        // Skip combining accent / tone / length marks, but keep U+0325 (syllabic ring below).
        if matches!(
            ch as u32,
            0x0300 | 0x0301 | 0x0302 | 0x0303 | 0x0304 | 0x0306 | 0x030B | 0x030F | 0x0311
        ) {
            continue;
        }
        if ch == '\u{0325}' {
            out.push(ch);
            continue;
        }

        // Map Cyrillic visual confusables & precomposed accented Proto-Slavic vowels.
        let mapped =
            match ch {
                // Cyrillic homoglyphs attested in ProtoSlavic.jsonl (`ěsninа`, `роlъ vъtora`)
                'а' | 'А' => 'a',
                'е' | 'Е' => 'e',
                'о' | 'О' => 'o',
                'р' | 'Р' => 'p',
                'с' | 'С' => 's',
                'х' | 'Х' => 'x',
                'і' | 'І' => 'i',
                // Precomposed Proto-Slavic accented / long vowels
                'á' | 'à' | 'â' | 'ã' | 'ā' | 'ă' | 'ȁ' | 'ȃ' | 'Á' | 'À' | 'Â' | 'Ã' | 'Ā' => {
                    'a'
                }
                'é' | 'è' | 'ê' | 'ẽ' | 'ē' | 'ĕ' | 'ȅ' | 'ȇ' | 'É' | 'È' | 'Ê' | 'Ẽ' | 'Ē' => {
                    'e'
                }
                'í' | 'ì' | 'î' | 'ĩ' | 'ī' | 'ĭ' | 'ȉ' | 'ȋ' | 'Í' | 'Ì' | 'Î' | 'Ĩ' | 'Ī' => {
                    'i'
                }
                'ó' | 'ò' | 'ô' | 'õ' | 'ō' | 'ŏ' | 'ő' | 'ȍ' | 'ȏ' | 'Ó' | 'Ò' | 'Ô' | 'Õ'
                | 'Ō' => 'o',
                'ú' | 'ù' | 'û' | 'ũ' | 'ū' | 'ŭ' | 'ű' | 'ȕ' | 'ȗ' | 'Ú' | 'Ù' | 'Û' | 'Ũ'
                | 'Ū' => 'u',
                'ý' | 'ỳ' | 'ŷ' | 'ỹ' | 'ȳ' | 'Ý' | 'Ỳ' | 'Ŷ' | 'Ỹ' | 'Ȳ' => 'y',
                'ǭ' | 'Ǭ' | 'Ǫ' => 'ǫ',
                'Ę' => 'ę',
                'Ě' => 'ě',
                'Č' => 'č',
                'Š' => 'š',
                'Ž' => 'ž',
                'Ť' => 'ť',
                'Ď' => 'ď',
                'Ľ' => 'ľ',
                'Ň' => 'ň',
                'Ř' => 'ř',
                'Ś' => 'ś',
                'ŕ' | 'Ŕ' => 'r',
                'ĺ' | 'Ĺ' => 'l',
                'ǹ' | 'Ǹ' => 'n',
                'Ъ' => 'ъ',
                'Ь' => 'ь',
                other => {
                    if other.is_ascii_uppercase() {
                        other.to_ascii_lowercase()
                    } else {
                        other
                    }
                }
            };
        out.push(mapped);
    }

    // `*orz-ruxъ`: a hyphen inside marks only the seam of the reconstruction.
    let (core, start) = match out.strip_prefix('-') {
        Some(core) => (core, "-"),
        None => (out.as_str(), ""),
    };
    let (core, end) = match core.strip_suffix('-') {
        Some(core) => (core, "-"),
        None => (core, ""),
    };
    format!("{start}{}{end}", core.replace('-', ""))
}

/// Srjednij rod na `*-ę` jest v slovarji s osnovoj inyh padjezzev i s `-o`: `*jьmę` → `*jьmeno`,
/// `*telę` → `*telęto`. Vsjakoje inoje slovo ostajet, jako jest.
///
/// ```
/// use slovnik_phonology::{cited_neuter, derive_psl};
/// assert_eq!(cited_neuter("*vermę"), "vermeno");
/// assert_eq!(derive_psl(&cited_neuter("*imę")).output, "imjeno");
/// assert_eq!(cited_neuter("*slovo"), "slovo");
/// ```
pub fn cited_neuter(proto: &str) -> String {
    let word = normalize_psl(proto);
    match (word.strip_suffix("mę"), word.ends_with('ę')) {
        (Some(bare), _) => format!("{bare}meno"),
        (None, true) => format!("{word}to"),
        (None, false) => word,
    }
}

/// Zvukovyje zakony po porjadoku: obszczeslavjanskij → vostocznoslavjanskij →
/// rusinskij jazyk (§2.6). Porjadok jest czastj pravilogo: kazzdyj zakon vidit
/// rjezuljtat prjedyduszczih zakonov.
///
/// Vnutrjennyje simvoly, kotoryje zzivut do posljednoj stupjeni, to jest do
/// zapisi `ASCII`:
/// - `ŝ` = `szcz` (`*stj`/`*skj`/`*sť`/`*šč`)
/// - `Ž` = `zzdzz` (`*zdj`/`*zgj`/`*zď`/`*ždž`)
/// - `ć` = additivnoje `tcz` (`*tj`/`*ť`/`*kt` pjerjed pjerjednym glasnym)
/// - `đ` = additivnoje `dzz` (`*dj`/`*ď`)
/// - `Ä` = jotovanoje `ja` (iz `*ę` po njeszipjaszczom soglasnom)
/// - `Ъ` / `Ь` = siljnyj tvjerdyj / mjagkij jer (zakon Gavlikogo)
/// - `ᵂ` / `ᵽ` = slabyj tvjerdyj / mjagkij jer (zakon Gavlikogo)
///
/// Infinitiv `idti` hranit osnovu `id-` (`idu`, `idjesz`) i bjez pristavki,
/// i po kazzdoj glagoljnoj pristavki (`naidti`, `priidti`, `voidti`). Pravilo
/// `go_stem_id` czitajet cjeluju cjepj pristavok, a nje odin konjec slovogo:
/// `biti`, `piti`, `liti` nje jesut formy glagola `idti`. Pjerjed `idti`
/// pristavka prinimajet polnuju formu (`vo-`, `obo-`, `pjerje-`).
///
/// Klasy zvukov: `C` — soglasnyje; `C_NO_J` — soglasnyje bjez `j`;
/// `C_NOT_HUSH` — njeszipjaszczije soglasnyje; `HUSH` — szipjaszczije;
/// `HUSH_OR_J` i `HUSH_OR_C` — szipjaszczije s `j` i s `c`; `LABIAL` — gubnyje;
/// `LIQUID` — plavnyje; `SOFT_SON` — mjagkije `ľ ň ř ś`; `V_FULL`, `V_FRONT`,
/// `V_PLAIN`, `V_BACK` — polnyje, pjerjednyje, prostyje i zadnyje glasnyje;
/// `JER` — jery; `NEXT_SYL` — glasnyj sljedujuszczogo slogogo v zakoni Gavlikogo;
/// `NON_V` — soglasnyje vnutri slovogo (bjez probjelogo i djefisogo, cztoby zakon
/// Gavlikogo rabotal v kazzdom slovi otdjeljno); `VOICED_OBST` — zvonkije
/// szumnyje; `SOFT_KEEP_BEFORE` — soglasnyje, pjerjed kotorymi `lj` hranit
/// mjagkij znak; `PALATALIZABLE_C`, `PALATALIZABLE_OR_HUSH` — soglasnyje,
/// kotoryje nosjat mjagkij znak v konjeci slovogo; `BACK_OR_CONS` — zadnyje
/// glasnyje i soglasnyje.
///
/// Otobrazzenija: `SOFT_BASE` snimajet mjagkostj (`ľ` → `l`); `SON_J` i `FRIC_J`
/// dajut ishod soglasnogo pjerjed `j`; `RENDER_HUSH` zapisyvajet szipjaszczije
/// digrafami. Soglasovanije `HAVLIK` jest tablica zakonogo Gavlikogo: po jeru i po
/// sljedujuszczomu glasnomu ona dajet siljnyj ili slabyj jer.
///
/// Gruppy pravilov nosjat tje zze nomjery, czto i v kodi.
///
/// 1. **Normalizacija vhodogo** (`ch_to_x`, `syllabic_*`): `ch` → `x`; slogovyje
///    `r`, `l`, `n` s kruzzokom → `ьr`, `ьl`, `ьn`.
/// 2. **Vtoraja palatalizacija czerjez `v` i `*dz` → `z`** (`kv_front`,
///    `gv_front`, `dz_to_z`; §2.4). Pjerjed pjerjednym glasnym `kv` → `cv`,
///    `gv` → `zv`: `*květъ` → `cvjet`, `*gvězda` → `zvjezda`. Zvuk `dz` v
///    rusinskom jazyci nje jest: starocjerkovnoslavjanskij jazyk dajet jega kak
///    ishod vtoroj palatalizacijy `g` (`kъnędzь`), a rusinskij, kak vsje
///    vostocznoslavjanskije jazyki, dajet `z` (`*kъnędzь` → `knjazj`).
///    Vtoraja palatalizacija jest iskljuczenije iz pravila "fonologija sljedujet
///    russkomu jazyku": russkij jazyk jest jeje utratil (0 %), ukrainskij
///    hranit (99 %), starocjerkovnoslavjanskij hranit (66 %).
/// 3. **Jotacija soczetanijev i refljeksy `*tj`, `*dj`.**
///    - `cluster_stj`, `cluster_zdj`: `*stj`, `*skj`, `*sť`, `*šč` → `szcz`;
///      `*zdj`, `*zgj`, `*zď`, `*ždž` → `zzdzz`. Sji istoriczeskije pravila §2.6
///      stojajut pjerjed `*tj`/`*dj`, ibo tje soczetanija jesut slili sja v
///      obszczeslavjanskom i vostocznoslavjanskom jazyci i dajut ustanovlenyje
///      slova slovarjego; oni sja otliczajut ot sinhronnoj jotacijy glagoljnoj
///      osnovy (§7.11), kotoraja djejstvujet na posljednyj soglasnyj osnovy.
///    - `final_kt_tj_jer`: `*-ktь`, `*-tjь`, `*-ťь` v konjeci slovogo → `-czj`
///      (`*noťь` → `notczj`, `*peťь` → `pjetczj`, `*moťь` → `motczj`, §3.6).
///      Zadnjejazycznyje infinitivy `*-kti`, `*-gti` ostajut sja `-kti`, `-gti`
///      (`*pekti` → `pjekti`, `*mogti` → `mogti`, `*tekti` → `tjekti`, §7.3).
///    - `additive_tj`, `additive_dj`, `kt_front`: **additivnyj refljeks** vnutri
///      slovogo `*tj`/`*ť`/`*kt` (pjerjed pjerjednym glasnym, kromje infinitivogo
///      `*-kti`) → `tcz`, `*dj`/`*ď` → `dzz` (`*medja` → `mjedzza`, `*světja` →
///      `svjetcza`). Juzznyj starocjerkovnoslavjanskij jazyk dajet `szt`, `zzd`
///      (v vostocznoslavjanskom knizznom registri §2.6a `szcz`, `zzd`); russkij
///      dajet `cz`, `zz`. Smycznyje `t` i `d` sja sohranjajetje pjerjed
///      szipjaszczim radi prozracznosti korjenjego (`mjedzza` hranit `mjed-`,
///      `svjetcza` hranit `t`, a russkije slova `свеча`, `межа` smycznyj
///      skryvajut).
///    - `labial_j`: gubnyj soglasnyj + `j` → gubnyj + mjagkoje `l` (`*zemja` →
///      `zjemlja`).
///    - `sonorant_j`, `fricative_j`: `nj`, `lj`, `rj` → mjagkije `ň`, `ľ`, `ř`;
///      `sj`, `zj`, `xj` → `š`, `ž`, `š`.
/// 4. **Naczaljnoje `*jь-` → `i-` i `*(j)e-` → `o-`** (`init_ji_to_i`,
///    `init_je_to_o`). `*jь-` pjerjed soglasnym dajet `i-` (`*jьgra` → `igra`).
///    `*je-` dajet `o-` toljko pjerjed njeszipjaszczim soglasnym i pjerjednym
///    glasnym: `*edinъ` → `odin`, `*elenь` → `oljenj`.
///    Starocjerkovnoslavjanskij jazyk hranit `je-`.
///    Naczaljnoje `*a-` prinimajet `j` (`prothetic_j_a`): `*agoda` → `jagoda`,
///    `*aviti` → `javitj`. Bjez `j` sutj toljko sojuz `*a`, sluzzebnyje slova s
///    nim (`*abo`, `*aby`, `*ale`) i vosklicanije `*ax`.
/// 5. **Mjetatjeza plavnyh v naczali slovogo** (`init_or_metathesis`,
///    `init_ol_metathesis`): `*orT-` → `roT-`, `*olT-` → `loT-` (`*orbota` →
///    `robota`, `*olkъtь` → `lokotj`).
/// 6. **Polnoglasije** (`pleophony_*`), toljko mjezzdu soglasnymi: `*TorT` →
///    `ToroT`, `*TolT` → `ToloT`, `*TerT` → `TjerjeT`, `*TelT` → `ToloT`, a po
///    szipjaszczom soglasnom `*TelT` → `TeloT`. Primjery: `*golvà` → `golova`,
///    `*gordъ` → `gorod`, `*melkò` → `moloko`, `*bergъ` → `bjerjeg`, `*šelmъ` →
///    `szelom`. Starocjerkovnoslavjanskij jazyk dajet tu `-ra-`, `-la-`,
///    `-rje-`. Po sjemu refljeksu vjetvj jazykogo jest slyszna: `golova`, a nje
///    `glava`.
/// 7. **Jer pri plavnom soglasnom v odinom slozi** (`liquid_jer_v`,
///    `tautosyllabic_*`): `*ČьlT` → `ČelT`, `*TъlT`/`*TьlT` → `TolT`, `*TъrT` →
///    `TorT`, `*TьrT` → `TjerT` (`*vьlkъ` → `volk`, `*zьrno` → `zjerno`); i
///    `*CľьvV` → `CľevV` (`*pľьvati` → `pljevatj`, `*bľьvati` → `bljevatj`).
/// 8. **Uproszczenije `*dl`, `*tl` → `l`** (`dl_tl_to_l`): `*mydlo` → `mylo`.
///    Starocjerkovnoslavjanskij jazyk uproszczajet tak zze.
/// 9. **Nosovyje glasnyje** (`nasal_*`): `*ǫ` → `u` (`*rǫka` → `ruka`); `*ę` →
///    `ja` (`*pętь` → `pjatj`), no `a` po szipjaszczom soglasnom, po `j` i po
///    mjagkom `ľ ň ř ś` (`*čęsto` → `czasto`). Starocjerkovnoslavjanskij jazyk
///    hranit `ǫ`, `ę`. Tu zze stojajet `yat_after_hush`: `*ě` → `a` po
///    szipjaszczom soglasnom, no nje po `j` (`*jěxati` hranit `jě-`).
/// 10. **Naprjazzenyje jery** (`tense_jer_*`): pjerjed `j` + jer `ъ` → `y`,
///     `ь` → `i`. Sje jesut okonczanija polnoj formy prilagatjeljnogo `-ъjь`,
///     `-ьjь` (`*dobrъjь` → `dobryj`), i kazzdoje `ь` pjerjed `j` vnutri slovogo:
///     `*sǫdьja` → `sudija`, `*kopьje` → `kopije`, `*zmьja` → `zmija`, `*pьjanъ` →
///     `pijan`, kak `и` v starocjerkovnoslavjanskom `копиѥ`. Cjena: `*sěmьja` →
///     `sjemija`, gdje russkij jazyk imjet `семья`.
/// 11. **Zakon Gavlikogo** (`havlik`, `strong_*`, `weak_hard_*`). Pravilo prohodit
///     slovo sprava nalivo i povtorjajet sja. Jer pjerjed slabym jerom jest
///     siljn. Jer pjerjed polnym glasnym, pjerjed siljnym jerom ili v konjeci
///     slovogo jest slab. Siljnyj `ъ` → `o`, siljnyj `ь` → `e` (`*sъnъ` → `son`,
///     `*dьnь` → `djenj`). Slabyj `ъ` isczezajet; toljko pjerjed `j` + glasnyj
///     on dajet rozdjelitjelj `'` (`*obъjězdъ` → `ob'jezd`).
///     Slabyj jer ostavajet, gdje bjez jego naczalo slogogo nje sja vygovarivajet (`jer_*`):
///     pjerjed slogom siljnogo jerogo (`*pьpьrь` → `pjepjerj`), po szumnom i `r l m n v`
///     (`*blъxa` → `bloha`, `*snъxa` → `snoha`), pjerjed szumnym i `r`, jesli slovo nje
///     naczinajet `s` ili `z` (`*pьstrъ` → `pjestr`, no `*sъkryti` → `skrytj`), mjezzdu dvoma zvukami odinogo mjestogo
///     (`*sъsǫdъ` → `sosud`, `*dъťerь` → `dotczerj`), pjerjed dvojnym szipjaszczim
///     (`*tьšča` → `tjeszcza`). Cjena: `*šьvьcь` → `szevjec`.
/// 12. **Infinitiv** (`infinitive_ti`, §7.3): `-ti` po glasnom → `-tj`
///     (`*viděti` → `vidjetj`, `*znati` → `znatj`); po soglasnom `-ti` sja nje
///     mjenjajet (`*nesti` → `njesti`, `*pekti` → `pjekti`, `*mogti` → `mogti`).
/// 13. **Jatj `*ě` → `je` v korjenjah** (`yat_to_je`, §2.6): `*lěsъ` → `ljes`,
///     `*světъ` → `svjet`, `*věra` → `vjera`, `*rěka` → `rjeka`, `*sněgъ` →
///     `snjeg`, `*květъ` → `cvjet`, `*svěťa` → `svjetcza`, `*xlěbъ` → `hljeb`.
///     V imjennyh okonczanijah (`ruthenian-core`, §3.2–§3.5) jatj ostajet sja
///     `-i` (`domi`, `polji`, `okni`, `ruci`, `nozi`), cztoby mjestnyj padjezz
///     nje sovpadal s zvatjeljnym (`domje`) i mjagkij srjednij rod nje sovpadal
///     s imjenitjeljnym (`polje`). Starocjerkovnoslavjanskij jazyk hranit `ě`.
///     Pjerjed tim zakonom jatj v naczali slova prinimajet `j`
///     (`prothetic_j_yat`), kak v vsjeh vostocznoslavjanskih jazykah: `*ěsti` →
///     `jesti`, `*ěda` → `jeda`, kak `*jěxati` → `jehatj`. Bjez togo zakona
///     prisutstvije `j` by zavisilo ot napisanija rjekonstrukcijy, a `isti` by
///     sovpadalo s `idti` v vsjeh licznyh formah (`idu`).
/// 14. **Naczalo slovogo** (`onset_*`): pjervyj szumnyj soglasnyj imjet zvonkostj
///     sljedujuszczego (`*sъdorvъ` → `zdorov`, `*kъde` → `gdje`, `*bъčela` → `pczela`), i
///     `st` pjerjed `p`, `k` tjerjajet `t` (`*stъpica` → `spica`). Vnutri slovogo osnova
///     hranit svoj zvuk: `*otъborъ` → `otbor`.
/// 15. **Slabyj mjagkij jer `ᵽ`** (`weak_soft_jer_*`):
///     - po glasnom, po `c` i po `j` jer isczezajet i mjagkij znak nje
///       ostavljajet;
///     - v konjeci slovogo po soglasnom, kotoryj nosit mjagkij znak, on dajet `j`
///       (`*pętь` → `pjatj`, `*dьnь` → `djenj`, `*noťь`/`*nočь` → `notczj`,
///       `*myšь` → `myszj`; §3.2, §3.6);
///     - v sjerjedini slovogo po szipjaszczom soglasnom on isczezajet (§3.8,
///       pravilo 2a: po szipjaszczom `j` nje stojajet);
///     - po `l` pjerjed soglasnym mjagkij znak sja hranit (`*tolьko` →
///       `toljko`, `*bolьnъ` → `boljn`);
///     - vsje ostaljnyje slabyje mjagkije jery v sjerjedini slovogo isczezajut
///       (`*bьrati` → `bratj`, `*sьrdьce` → `sjerdcje`, `*sъlnьce` →
///       `solncje`).
/// 16. **Mjagkije `ľ ň ř ś`** (`soft_son_*`): pjerjed `e`, `i`, `Ä` mjagkostj
///     uzze jest v glasnom; pjerjed zadnym glasnym sja piszet `j` (`ľa` →
///     `lja`); `ľy` → `li`; v konjeci slovogo sja piszet `j` (`*konjь` → `konj`);
///     pjerjed `j` i pjerjed soglasnym mjagkostj sja nje piszet.
/// 17. **Zapisj `ASCII`** (`render_*`, §2.1–§2.3): `e` → `je`, kromje pozicijy po
///     szipjaszczom soglasnom i po `j`, gdje `e` sja nje mjenjajet; `Ä` → `ja`;
///     szipjaszczije i `x` → digrafy i `h`.
/// 18. **Orfograficzeskaja czistka** (`clean_*`), soglasno s pakjetom
///     `ruthenian-orthography`: `j` nje stojajet mjezzdu szipjaszczim soglasnym
///     i glasnym (§2.2, §3.8, pravilo 2); `j` nje stojajet po `c` v konjeci
///     slovogo; sluczajnoje `jj` sja ukoraczivajet
///     soglasnom jesut sohranjeny dlja `-ьje`.
pub const PSL_LAWS: RuleSet<'static> = sound_laws! {
    classes {
        C = [
            "p", "b", "t", "d", "k", "g", "f", "v", "s", "z", "c", "x",
            "m", "n", "l", "r", "j",
            "č", "š", "ž", "ŝ", "ć", "đ", "Ž",
            "ľ", "ň", "ř", "ś"
        ];
        C_NO_J = [
            "p", "b", "t", "d", "k", "g", "f", "v", "s", "z", "c", "x",
            "m", "n", "l", "r",
            "č", "š", "ž", "ŝ", "ć", "đ", "Ž",
            "ľ", "ň", "ř", "ś"
        ];
        C_NOT_HUSH = [
            "p", "b", "t", "d", "k", "g", "f", "v", "s", "z", "c", "x",
            "m", "n", "l", "r", "ľ", "ň", "ř", "ś"
        ];
        HUSH = ["č", "š", "ž", "ŝ", "ć", "đ", "Ž"];
        HUSH_OR_J = ["č", "š", "ž", "ŝ", "ć", "đ", "Ž", "j"];
        HUSH_OR_C = ["č", "š", "ž", "ŝ", "ć", "đ", "Ž", "c", "j"];
        LABIAL = ["p", "b", "v", "m"];
        GO_PREFIX = [
            "do", "za", "na", "po", "pri", "pro", "vy", "u", "o", "pere", "vo", "so",
            "obo", "oto", "podo", "nado", "izo", "rozo", "vozo", "nizo"
        ];
        GO_SHORT = [
            "per", "vъ", "vъn", "sъ", "obъ", "otъ", "podъ", "nadъ", "izъ",
            "ob(o)", "niz(o)", "vъz(o)"
        ];
        LIQUID = ["l", "r"];
        // What follows *a in the closed class that keeps it bare.
        BARE_A = ["le", "no", "že", "bo", "by", "če", "bьje", "šutь", "xъ", "xati", "xъkati"];
        SOFT_SON = ["ľ", "ň", "ř", "ś"];
        V_FULL = ["a", "e", "i", "o", "u", "y", "ě", "ǫ", "ę", "Ä"];
        V_FRONT = ["e", "i", "ě", "ę"];
        V_PLAIN = ["a", "e", "i", "o", "u", "y", "Ä"];
        V_BACK = ["a", "o", "u"];
        JER = ["ъ", "ь"];
        NEXT_SYL = ["a", "e", "i", "o", "u", "y", "ě", "Ä", "Ъ", "Ь", "ᵂ", "ᵽ"];
        // Non-vowel word-internal consonants for Havlík's law syllable scan
        // (deliberately excludes space and hyphen so multi-word entries scan per word).
        NON_V = [
            "p", "b", "t", "d", "k", "g", "f", "v", "s", "z", "c", "x",
            "m", "n", "l", "r", "j",
            "č", "š", "ž", "ŝ", "ć", "đ", "Ž",
            "ľ", "ň", "ř", "ś"
        ];
        VOICED_OBST = ["b", "d", "g", "z", "ž", "đ", "Ž"];
        VOICELESS = ["p", "t", "k", "s", "c", "x", "č", "š", "ŝ", "ć"];
        OBST = [
            "p", "b", "t", "d", "k", "g", "s", "z", "c", "x",
            "č", "š", "ž", "ŝ", "ć", "đ", "Ž"
        ];
        SONORANT = ["l", "r", "m", "n", "v", "ľ", "ř", "ň"];
        WEAK = ["ᵂ", "ᵽ"];
        NO_HISS = ["b", "p", "v", "m", "d", "t", "g", "k", "x", "r", "l", "n"];
        SOFT_KEEP_BEFORE = ["k", "g", "b", "m", "n", "p", "s", "t", "v", "z", "c", "č", "š", "ž"];
        PALATALIZABLE_C = ["p", "b", "t", "d", "k", "g", "f", "v", "s", "z", "x", "m", "n", "l", "r"];
        PALATALIZABLE_OR_HUSH = [
            "p", "b", "t", "d", "k", "g", "f", "v", "s", "z", "x", "m", "n", "l", "r",
            "č", "š", "ž", "ŝ", "ć", "đ", "Ž"
        ];
        BACK_OR_CONS = [
            "a", "o", "u", "y",
            "p", "b", "t", "d", "k", "g", "f", "v", "s", "z", "c", "x",
            "m", "n", "l", "r", "č", "š", "ž", "ŝ", "ć", "đ", "Ž"
        ];
    }
    maps {
        GO_FULL = [
            "per" => "pere", "vъ" => "vo", "vъn" => "vo", "sъ" => "so",
            "obъ" => "obo", "otъ" => "oto", "podъ" => "podo", "nadъ" => "nado", "izъ" => "izo",
            "ob(o)" => "obo", "niz(o)" => "nizo", "vъz(o)" => "vozo"
        ];
        STAY = ["ᵂ" => "Ъ", "ᵽ" => "Ь"];
        VOICE = [
            "p" => "b", "t" => "d", "k" => "g", "s" => "z", "c" => "c", "x" => "x",
            "č" => "č", "š" => "ž", "ŝ" => "ŝ", "ć" => "ć"
        ];
        UNVOICE = [
            "b" => "p", "d" => "t", "g" => "k", "z" => "s", "ž" => "š", "đ" => "ć", "Ž" => "ŝ"
        ];
        SOFT_BASE = [
            "ľ" => "l",
            "ň" => "n",
            "ř" => "r",
            "ś" => "s"
        ];
        SON_J = [
            "n" => "ň",
            "l" => "ľ",
            "r" => "ř"
        ];
        FRIC_J = [
            "s" => "š",
            "z" => "ž",
            "x" => "š"
        ];
        RENDER_HUSH = [
            "č" => "cz",
            "š" => "sz",
            "ž" => "zz",
            "ŝ" => "szcz",
            "ć" => "tcz",
            "đ" => "dzz",
            "Ž" => "zzdzz",
            "x" => "h"
        ];
    }
    agreements {
        // Havlík's Law: jer before weak jer (ᵂ/ᵽ) -> strong (Ъ/Ь);
        // jer before full vowel, strong jer, or word end ("") -> weak (ᵂ/ᵽ).
        HAVLIK = [
            ("ъ", "ᵂ") => "Ъ", ("ъ", "ᵽ") => "Ъ",
            ("ь", "ᵂ") => "Ь", ("ь", "ᵽ") => "Ь",
            ("ъ", "a") => "ᵂ", ("ъ", "e") => "ᵂ", ("ъ", "i") => "ᵂ", ("ъ", "o") => "ᵂ",
            ("ъ", "u") => "ᵂ", ("ъ", "y") => "ᵂ", ("ъ", "ě") => "ᵂ", ("ъ", "Ä") => "ᵂ",
            ("ъ", "Ъ") => "ᵂ", ("ъ", "Ь") => "ᵂ", ("ъ", "") => "ᵂ",
            ("ь", "a") => "ᵽ", ("ь", "e") => "ᵽ", ("ь", "i") => "ᵽ", ("ь", "o") => "ᵽ",
            ("ь", "u") => "ᵽ", ("ь", "y") => "ᵽ", ("ь", "ě") => "ᵽ", ("ь", "Ä") => "ᵽ",
            ("ь", "Ъ") => "ᵽ", ("ь", "Ь") => "ᵽ", ("ь", "") => "ᵽ",
        ];
    }
    rules {
        // 1. Input normalization inside sound-law
        ch_to_x: "ch" => "x";
        syllabic_r: "r\u{0325}" => "ьr";
        // before `*-ьce` a vowel opens the cluster (*vesl\u{325}ce -> vjesjeljce)
        syllabic_l_velar: "l\u{0325}" => "olь" / "{[k|g|x]}" _ "c";
        syllabic_l_front: "l\u{0325}" => "elь" / "" _ "c";
        syllabic_l: "l\u{0325}" => "ьl";
        syllabic_n_velar: "n\u{0325}" => "on" / "{[k|g|x]}" _ "c";
        syllabic_n_front: "n\u{0325}" => "en" / "" _ "c";
        syllabic_n: "n\u{0325}" => "ьn";

        // 2. East Slavic 2nd palatalization across v, and dz -> z (§2.4)
        kv_front: "kv" => "cv" / "" _ "{V_FRONT}";
        gv_front: "gv" => "zv" / "" _ "{V_FRONT}";
        dz_to_z: "dz" => "z";

// `*wed-ti` → `*wedsti`: mjezzdu dvumja zubnymi sja `s` pojavljajet, i korjenj ostajet vidjen.
        root_before_ti: "ti" => "sti" / "{[d|t|b|p]}" _ "$";
                go_stem_id: "{[jьti|iti]}" => "idti" / "^{GO_PREFIX|GO_SHORT*}" _ "$";
        go_prefix: "{p:GO_SHORT}" => "{p|GO_FULL}" / "" _ "idti$";

        // 3. Consonant-cluster iotation (before *tj/*dj); velar infinitives *-kti/*-gti stay -kti/-gti (§7.3)
        cluster_stj: "{[stj|skj|sť|šč]}" => "ŝ";
        cluster_zdj: "{[zdj|zgj|zď|ždž]}" => "Ž";
        // Velar infinitives *-kti / *-gti keep their consonant before -ti (*pekti -> pjekti, §7.3).
        additive_tj: "{[tj|ť]}" => "ć";
        additive_dj: "{[dj|ď]}" => "đ";
        kt_front: "kt" => "ć" / "" _ "{V_FRONT}" unless "" _ "i$";
        labial_j: "{c:LABIAL}j" => "{c}ľ";
        sonorant_j: "{c:[n|l|r]}j" => "{c|SON_J}";
        fricative_j: "{c:[s|z|x]}j" => "{c|FRIC_J}";

        // 4. East Slavic initial *jь- > i- and *(j)e- > o- before C + front vowel (§2.6)
        init_ji_to_i: "jь" => "i" / "^" _ "{C}";
        init_je_to_o: "{[je|e]}" => "o" / "^" _ "{C_NOT_HUSH}{V_FRONT}";

        // Initial *a- takes prothetic j (*agoda -> jagoda, *aviti -> javitj), but the
        // conjunction *a, words fused with it and the exclamation *ax stay bare.
        prothetic_j_a: "a" => "ja" / "^" _ "{C}" unless "" _ "{BARE_A}$";

        // 5. Initial *orT- / *olT- metathesis -> roT- / loT-
        init_or_metathesis: "or" => "ro" / "^" _ "{C}";
        init_ol_metathesis: "ol" => "lo" / "^" _ "{C}";

        // 6. East Slavic pleophony (*TorT, *TolT, *TelT, *TerT — §2.6)
        pleophony_tort: "o{l:LIQUID}" => "o{l}o" / "{C}" _ "{C}";
        pleophony_telt_hush: "el" => "elo" / "{HUSH}" _ "{C}";
        pleophony_telt: "el" => "olo" / "{C_NOT_HUSH}" _ "{C}";
        pleophony_tert: "er" => "ere" / "{C}" _ "{C}";

        // 7. Tautosyllabic liquid + jer (*ČьlT -> ČelT, *TъlT/*TьlT -> TolT, *TъrT -> TorT, *TьrT -> TjerT)
        // and *CľьvV -> CľevV (*pľьvati -> pljevatj, *bľьvati -> bljevatj)
        liquid_jer_v: "ľьv" => "ľev" / "" _ "{V_FULL}";
        tautosyllabic_hush_il: "ьl" => "el" / "{HUSH}" _ "{C}";
        tautosyllabic_ul: "{[ъl|ьl]}" => "ol" / "{C}" _ "{C}";
        tautosyllabic_ur: "ъr" => "or" / "{C}" _ "{C}";
        tautosyllabic_ir: "ьr" => "er" / "{C}" _ "{C}";

        // 8. East Slavic cluster simplification (*dl, *tl -> l — §2.6)
        dl_tl_to_l: "{[dl|tl]}" => "l";

        // 9. Denasalization (*ǫ -> u, *ę -> ja / a after hushing — §2.6)
        nasal_o: "ǫ" => "u";
        nasal_e_after_hush: "ę" => "a" / "{HUSH_OR_J}" _ "";
        nasal_e_after_soft: "ę" => "a" / "{SOFT_SON}" _ "";
        nasal_e: "ę" => "Ä";
        // Backing of *ě -> a after hushing consonants (NOT after j: *jěxati stays jě-)
        yat_after_hush: "ě" => "a" / "{HUSH}" _ "";

        // 10. Tense jers: *ь before j is i everywhere (*sǫdьja -> sudija, *kopьje -> kopije,
        // *zmьja -> zmija, *znanьje -> znanije), *ъ is y in the long adjective ending -ъjь
        tense_jer_back: "ъ" => "y" / "" _ "j{JER}";
        tense_jer_front: "ь" => "i" / "" _ "j";

        // 11. Havlík's Law (right-to-left iterative strong/weak jer classification)
        havlik[rtl, iterative]: "{j:JER}" => "{j|HAVLIK[n]}" / "" _ "{gap:NON_V*}{n:NEXT_SYL?}";
        // A weak jer stays where its fall would leave an onset that cannot be spoken:
        // before the syllable of a strong jer (*pьsьcь -> pjesjec, *pьpьrь -> pjepjerj),
        jer_before_strong: "{j:WEAK}" => "{j|STAY}" / "^{C_NO_J*}" _ "{C_NO_J*}{[Ъ|Ь]}";
        // after an obstruent and a sonorant (*blъxa -> bloha, *slьza -> sljeza, *snъxa -> snoha),
        jer_after_sonorant: "{j:WEAK}" => "{j|STAY}" / "{OBST}{SONORANT}" _ "{C_NO_J}";
        // before an obstruent and `r`, unless a hiss begins the word (*pьstrъ -> pjestr,
        // *bъdrъ -> bodr, but *sъkryti -> skrytj, *sъtrava -> strava),
        jer_before_tr: "{j:WEAK}" => "{j|STAY}" / "^{NO_HISS}" _ "{OBST}r";
        jer_before_str: "{j:WEAK}" => "{j|STAY}" / "^{NO_HISS}" _ "{OBST}{OBST}r";
        // between two sounds of one place (*sъsǫdъ -> sosud, *dъťerь -> dotczerj),
        jer_in_sibilants: "{j:WEAK}" => "{j|STAY}" / "^{[s|z]}" _ "{[s|z]}";
        jer_in_dentals: "{j:WEAK}" => "{j|STAY}" / "^{[t|d]}" _ "{[t|d|ć|đ]}";
        // and before a double hush (*tьšča -> tjeszcza, *dъždžiti -> dozzdzzitj).
        jer_before_double_hush: "{j:WEAK}" => "{j|STAY}" / "^{C_NO_J}" _ "{[ŝ|Ž]}";
        strong_hard_jer: "Ъ" => "o";
        strong_soft_jer: "Ь" => "e";
        // Weak hard jer before j + vowel survives as Ruthenian hard-sign separator `'` (*obъjězdъ -> ob'jezd)
        weak_hard_jer_before_j: "ᵂ" => "'" / "{C_NO_J}" _ "j";
        weak_hard_jer: "ᵂ" => "";

        // 12. Infinitive reduction (§7.3: -ti -> -tj after vowel; -sti/-kti/-gti stay -ti)
        infinitive_ti: "ti" => "tᵽ" / "{V_FULL}" _ "$";

        // 13. Yat reflex in lexical roots (*ě -> je, §2.6; nominal endings keep -i in ruthenian-core).
        //     Word-initial yat first takes East Slavic prothetic j (*ěsti -> jesti, *jěxati -> jehatj).
        prothetic_j_yat: "ě" => "jě" / "^" _ "";
        yat_to_je: "ě" => "e";

        // 15. Resolve weak soft jer ᵽ
        // Drop after vowels, c, or j (never take final soft sign)
        weak_soft_jer_after_v: "ᵽ" => "" / "{V_PLAIN}" _ "";
        weak_soft_jer_after_c_j: "ᵽ" => "" / "{[c|j]}" _ "";
        // Word-final soft sign after palatalizable or hushing consonants
        // (*pętь -> pjatj, *dьnь -> djenj, *noťь/*nočь -> notczj, *myšь -> myszj, §3.2/§3.6)
        weak_soft_jer_final: "ᵽ" => "j" / "{PALATALIZABLE_OR_HUSH}" _ "$";
        // Drop medial weak soft jers after hushing consonants (§3.8 rule 2a: no j before V/C)
        weak_soft_jer_after_hush_medial: "ᵽ" => "" / "{HUSH}" _ "";
        // Keep medial soft sign after l before consonant (*tolьko -> toljko, *bolьnъ -> boljn)
        weak_soft_jer_medial_l: "ᵽ" => "j" / "{[l|ľ]}" _ "{SOFT_KEEP_BEFORE}";
        // Drop remaining medial weak soft jers (*bьrati -> bratj, *sьrdьce -> sjerdcje, *sъlnьce -> solncje)
        weak_soft_jer_medial_drop: "ᵽ" => "";

        // An initial obstruent takes the voice of the next one (*sъdorvъ -> zdorov, *kъde -> gdje,
        // *bъčela -> pczela); inside a word the stem keeps its sound (*otъborъ -> otbor).
        onset_voicing: "{c:VOICELESS}" => "{c|VOICE}" / "^" _ "{VOICED_OBST}";
        onset_devoicing: "{c:VOICED_OBST}" => "{c|UNVOICE}" / "^" _ "{VOICELESS}";
        onset_stop_drop: "st" => "s" / "^" _ "{[p|k]}";

        // 16. Resolve precomposed soft sonorants (ľ, ň, ř, ś)
        soft_son_before_front: "{s:SOFT_SON}" => "{s|SOFT_BASE}" / "" _ "{[e|i|Ä]}";
        soft_son_before_back: "{s:SOFT_SON}{v:V_BACK}" => "{s|SOFT_BASE}j{v}";
        soft_son_before_y: "{s:SOFT_SON}y" => "{s|SOFT_BASE}i";
        soft_son_final: "{s:SOFT_SON}" => "{s|SOFT_BASE}j" / "" _ "$";
        soft_son_before_j: "{s:SOFT_SON}" => "{s|SOFT_BASE}" / "" _ "j";
        soft_son_before_c: "{s:SOFT_SON}" => "{s|SOFT_BASE}" / "" _ "{C}";

        // 17. Render to Ruthenian ASCII (§2.1–§2.3)
        // `e` stays bare `e` after hushing consonants and after `j`; becomes `je` elsewhere
        render_je: "e" => "je" unless "{HUSH_OR_J}" _ "";
        render_ja: "Ä" => "ja";
        render_hush_and_x: "{h:[č|š|ž|ŝ|ć|đ|Ž|x]}" => "{h|RENDER_HUSH}";

        // 18. Orthographic cleanup matching `ruthenian-orthography`
        // No `j` before a vowel after hushing consonants (§2.2, §3.8 rule 2)
        clean_hush_jv: "j" => "" / "{[szcz|cz|sz|zz]}" _ "{[a|e|i|o|u|y]}";
        // No `j` after `c` before vowel or word-finally
        clean_c_j_final: "j" => "" / "c" _ "$";
        clean_jj: "jj" => "j";
    }
};

/// Skompilirovanaja programma zakonov [`PSL_LAWS`]. Ona sja kompilirujet odin
/// raz, pri pjervom zaprosi.
static PSL_PROGRAM: OnceLock<Program<'static>> = OnceLock::new();

/// Vozvraszczajet skompilirovanuju programmu `sound-law` "praslavjanskij →
/// rusinskij". Jesli nabor zakonov sja nje kompilirujet, funkcija vozvraszczajet
/// pustuju programmu, cztoby kod nikogda nje padal.
pub fn psl_program() -> &'static Program<'static> {
    PSL_PROGRAM.get_or_init(|| match PSL_LAWS.compile() {
        Ok(p) => p,
        Err(_) => Program::from_rules(&[]),
    })
}

/// Czistit stroku do rusinskoga alfavita `ASCII`: ubirajet vsje znaki vni
/// alfavitogo, zamjenjajet `q` → `k`, `w` → `v`, `x` → `ks`, svodit povtornyje
/// rozdjelitjeli `'` v odin i ubirajet rozdjelitjelj v naczali stroki. Sama
/// funkcija rozdjelitjelj `'` nje vstavljajet: on jest toljko tam, gdje jega
/// dajet pravilo.
pub(crate) fn sanitize_ruthenian_ascii(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        if c == '\'' || c == ' ' || c == '-' {
            out.push(c);
        } else if c.is_ascii_alphabetic() {
            let lc = c.to_ascii_lowercase();
            match lc {
                'q' => out.push('k'),
                'w' => out.push('v'),
                'x' => out.push_str("ks"),
                _ => out.push(c),
            }
        }
    }
    // Collapse any repeated apostrophes and trim leading apostrophes.
    let mut cleaned = String::with_capacity(out.len());
    let mut prev_sep = false;
    for c in out.chars() {
        if c == '\'' {
            if !prev_sep && !cleaned.is_empty() {
                cleaned.push(c);
                prev_sep = true;
            }
        } else {
            cleaned.push(c);
            prev_sep = false;
        }
    }
    cleaned
}

/// Zapisujet zvuki, kotoryje ostalisja po propuski zakonov, pjerjed
/// obszczeju zapisju `ASCII`. Pravilo `render_je` samo dobavit `j` k `e`.
fn render_retained(form: &str) -> String {
    let mut out = String::with_capacity(form.len());
    let mut chars = form.chars().peekable();
    while let Some(ch) = chars.next() {
        match ch {
            'ě' => out.push('i'),
            'ǫ' => out.push_str("on"),
            'ę' => out.push_str("en"),
            'ъ' | 'Ъ' | 'ᵂ' => {
                if !matches!(chars.peek(), None | Some(' ' | '-')) {
                    out.push('o');
                }
            }
            'ь' | 'Ь' | 'ᵽ' => out.push('j'),
            'ť' => out.push_str("tj"),
            'ď' => out.push_str("dj"),
            'ľ' => out.push_str("lj"),
            'ň' => out.push_str("nj"),
            'ř' => out.push_str("rj"),
            'ś' => out.push_str("sj"),
            _ => out.push(ch),
        }
    }
    out
}

/// Provjirjajet nazvanije pravilogo i jego gruppy. Zapisj i czistka
/// ostajutsja i po propuski istoriczeskih zakonov.
fn skip_rule(name: &str, skip_laws: &[String]) -> bool {
    if name.starts_with("render_") || name.starts_with("clean_") {
        return false;
    }
    skip_laws.iter().any(|s| {
        let s = s.trim();
        s.eq_ignore_ascii_case(name)
            || s.eq_ignore_ascii_case(sound_law_label(name))
            || (name.starts_with("yat_") && s.eq_ignore_ascii_case("Jatj"))
            || (name.starts_with("nasal_") && s.eq_ignore_ascii_case("Nosovyje glasnyje"))
    })
}

/// Primjenjajet pravila programmy po odinomu i zapisyvajet szagi sljedogo. Pjerjed
/// pravilom `yat_to_je` vyvod sja rozdvajajet: vtoraja vjetvj zamjenjajet `ě` na
/// `i` i prohodit vsje ostaljnyje pravila, i tak dajet formu s ukrainskim
/// refljeksom jatjego (`ukrainian_yat_form`).
///
/// Obje vjetvi propuskajut odni i tje zze pravila iz `skip_laws`.
fn step_program_with_yat_fork(
    program: &'static Program<'static>,
    proto: &str,
    skip_laws: &[String],
) -> DerivationTrace {
    let normalized = normalize_psl(proto);
    let mut current = normalized.clone();
    let mut steps = Vec::new();
    let mut record = |name: &str, before: String, after: String| {
        if before != after {
            steps.push(DerivationStep {
                rule: name.to_owned(),
                before,
                after: after.clone(),
            });
        }
        after
    };
    let mut ukrainian: Option<String> = None;
    let mut render_pending = !skip_laws.is_empty();

    for rule in program.rules() {
        let name = rule.name.as_ref();
        if skip_rule(name, skip_laws) {
            continue;
        }
        if render_pending && name.starts_with("render_") {
            render_pending = false;
            ukrainian = ukrainian.map(|form| render_retained(&form));
            let after = render_retained(&current);
            current = record("render_retained", current, after);
        }
        let single = Program::from_rules(std::slice::from_ref(rule));
        if name == "yat_to_je" && current.contains('ě') {
            ukrainian = Some(current.replace('ě', "i"));
        } else if let Some(form) = &mut ukrainian {
            *form = single.apply(form);
        }
        let after = single.apply(&current);
        current = record(name, current, after);
    }

    let output = sanitize_ruthenian_ascii(&current);
    let has_yat = ukrainian.is_some();
    let russian_yat_form = output.clone();
    let ukrainian_yat_form = ukrainian
        .as_deref()
        .map_or_else(|| output.clone(), sanitize_ruthenian_ascii);
    DerivationTrace {
        input: proto.to_owned(),
        normalized,
        output,
        steps,
        russian_yat_form,
        ukrainian_yat_form,
        has_yat,
    }
}

/// Vyvodit formu iz praslavjanskoga etimona bjez vybranyh zvukovyh zakonov.
/// `skip_laws` dajet nazvanija pravilov ili grupp po [`sound_law_label`].
/// Pustoj spisok dajet [`derive_psl`] so vsjemi zakonami; inacze
/// ostaljnyje pravila rabotajut po porjadoku.
pub fn derive_psl_ablate(proto: &str, skip_laws: &[String]) -> DerivationTrace {
    if skip_laws.is_empty() {
        return derive_psl(proto);
    }
    step_program_with_yat_fork(psl_program(), proto, skip_laws)
}

/// Vyvodit rusinskuju formu iz praslavjanskoga etimona po zakonom §2.6. Funkcija
/// prohodit pravila `Program::rules()` po odinomu i tak dajet polnyj sljed.
/// Iskljuczenijev njet.
pub fn derive_psl(proto: &str) -> DerivationTrace {
    step_program_with_yat_fork(psl_program(), proto, &[])
}

/// Vyvodit osnovu prilagatjeljnogo iz polnoj formy: `*silьnъ` + `*jь`. Po osnovi stojit polnyj
/// glasnyj okonczanijego, i zakon Gavlikogo sczitajet jery ot jega: `siljn-`, `vojenn-`. Glasnyj,
/// izze nikogda nje byl jerom, ostajet: `*zelenъ` → `zjeljen-`. Osnova bjez glasnogo nje stojit
/// sama i hranit okonczanije: `*zъlъ` → `zlyj`.
///
/// ```
/// use slovnik_phonology::derive_adjective;
/// for (proto, stem) in [
///     ("*silьnъ", "siljn"),
///     ("*vojьnьnъ", "vojenn"),
///     ("*korotъkъ", "korotk"),
///     ("*zelenъ", "zjeljen"),
///     ("*morzьnъjь", "morozn"),
///     ("*dobrъ", "dobr"),
///     ("*zъlъ", "zlyj"),
///     ("*pьstrъ", "pjestr"),
///     ("*bъdrъ", "bodr"),
///     ("*sъkromьnъ", "skromn"),
/// ] {
///     assert_eq!(derive_adjective(proto).output, stem);
/// }
/// ```
pub fn derive_adjective(proto: &str) -> DerivationTrace {
    derive_adjective_ablate(proto, &[])
}

/// Vyvodit osnovu prilagatjeljnogo, kak [`derive_adjective`], bjez vybranyh zakonov, kak
/// [`derive_psl_ablate`].
///
/// ```
/// use slovnik_phonology::derive_adjective_ablate;
/// let bjez = |zakon: &str| derive_adjective_ablate("*pьstrъ", &[zakon.into()]).output;
/// assert_eq!(bjez("Jer ostavajet v pjervom slogi"), "pstryj");
/// assert_eq!(bjez("Okonczanije polnoj formy"), "pjestryj");
/// ```
pub fn derive_adjective_ablate(proto: &str, skip_laws: &[String]) -> DerivationTrace {
    let normalized = normalize_psl(proto);
    let Some(stem) = normalized
        .strip_suffix("ъjь")
        .or(normalized.strip_suffix('ъ'))
    else {
        return derive_psl_ablate(proto, skip_laws);
    };
    let mut trace = derive_psl_ablate(&format!("{stem}ъjь"), skip_laws);
    trace.input = proto.to_owned();
    if skip_rule("long_ending", skip_laws) {
        return trace;
    }
    let bare = |long: &str| {
        let stem = long.strip_suffix("yj").or(long.strip_suffix("ij"));
        stem.filter(|stem| stem.contains(['a', 'e', 'i', 'o', 'u', 'y']))
            .unwrap_or(long)
            .to_owned()
    };
    let output = bare(&trace.output);
    if output != trace.output {
        trace.steps.push(DerivationStep {
            rule: "long_ending".to_owned(),
            before: trace.output,
            after: output.clone(),
        });
    }
    trace.output = output;
    trace.russian_yat_form = bare(&trace.russian_yat_form);
    trace.ukrainian_yat_form = bare(&trace.ukrainian_yat_form);
    trace
}

#[cfg(test)]
mod tests {
    use super::{derive_psl, derive_psl_ablate};

    #[test]
    fn ablation_replays_remaining_laws() {
        for (proto, skip, expected) in [
            ("*lěsъ", "yat_to_je", "lis"),
            ("*golvà", "Polnoglasije", "golva"),
            ("*rǫka", "nasal_o", "ronka"),
            ("*pętь", "Nosovyje glasnyje", "pjentj"),
            ("*světъ", " JATJ V JE ", "svit"),
            ("*sъdorvъ", "havlik", "sodorov"),
            ("*světja", "nasal_o", "svjetcza"),
        ] {
            let trace = derive_psl_ablate(proto, &[skip.into()]);
            assert_eq!(trace.output, expected, "{proto}");
            assert_eq!(derive_psl_ablate(proto, &[]), derive_psl(proto));
        }
        let trace = derive_psl_ablate(
            "*xlěbъ",
            &[
                "Jatj".into(),
                "render_je".into(),
                "render_hush_and_x".into(),
            ],
        );
        assert_eq!(trace.output, "hlib");
        assert_eq!(trace.russian_yat_form, trace.output);
        assert!(!trace.has_yat);
    }

    #[test]
    fn go_stem_survives_prefixation() {
        for (proto, expected) in [
            ("*jьti", "idti"),
            ("*iti", "idti"),
            ("*najьti", "naidti"),
            ("*prijьti", "priidti"),
            ("*pojьti", "poidti"),
            ("*vъniti", "voidti"),
            ("*vъjьti", "voidti"),
            ("*ob(о)jьti", "oboidti"),
            ("*niz(о)jьti", "nizoidti"),
            ("*vъz(o)jьti", "vozoidti"),
            ("*perjьti", "pjerjeidti"),
            ("*popriiti", "popriidti"),
        ] {
            let trace = derive_psl(proto);
            assert_eq!(trace.output, expected, "{proto}");
            assert_eq!(trace.russian_yat_form, expected, "{proto}");
            assert!(trace.steps.iter().any(|step| step.rule == "go_stem_id"));
        }
        for proto in [
            "*biti", "*piti", "*liti", "*napiti", "*sъniti", "*dojiti", "*pojiti",
        ] {
            assert!(!derive_psl(proto).output.ends_with("idti"), "{proto}");
        }
    }
}
