//! Pisatjelj: prostoje sootvjetstvije i rozdjelitjelj vjezdje, kdje obratnoje
//! cztjenije dalo by drugoj tjekst.
//!
//! Rjeszenije o rozdjelitjelji jest *mjestno*. Najdlinnjejszij digraf imjejet
//! czetyrje znaki, i ni odin digraf nje sodjerzzajet `j`, `i` ili `'` nje v
//! naczali. Potomu to, trjebujet li granica rozdjelitjelj, rjeszajetje toljko
//! dvje bukvi, kotoraja sja vstrjeczajetje na jej, i klas bukvy pjerjed jima
//! (on jest nudzzn czitatjelju dlja rjeszenijego o `j`). Polnyj tjest vsjakih
//! trojkov dokazyvajet, czto okno jest dovoljno vjeliko: jesli kogda-libo odina
//! trojka nje projdjet, to malo jest okno, a nje pravilo jest njevjerno.
//!
//! Tak pisatjelj ispolnjajet pravilo rozdjelitjeljego iz §2.1 — «sljedujuszczij
//! znak naczinajet novuju bukvu» — i pravilo iz §2.2, czto `j` nikogda nje
//! stojajet za szipjaszczim soglasnym (`zzena`, a nje `zzjena`).

use crate::alphabet::{Class, Letter, SEP, STRESS, find_cyrillic, is_hushing};
use crate::reader::{Grapheme, tokenize};

/// Odina kirilliczeskaja bukva vhodogo s tjem, czto pisatjelju nado znatj o jej.
#[derive(Clone, Copy)]
struct Unit {
    /// Rjad tablicy alfavita.
    letter: &'static Letter,
    /// Jest li bukva zaglavna?
    upper: bool,
    /// Stojajet li za jeju znak udarjenijego?
    stress: bool,
}

/// Odin eljemjent vhodogo: bukva ili njejtraljnyj znak.
enum Item {
    /// Bukva alfavita.
    Letter(Unit),
    /// Njejtraljnyj znak; on prohodit bjez izmjenjenijego i djelit slova.
    Neutral(char),
}

/// Pjerjevodit provjerjenuju kirilliczeskuju stroku v rusinskoje pisjmo.
pub fn write(cyrillic: &str) -> String {
    let items = split(cyrillic);
    let mut out = String::with_capacity(cyrillic.len() * 2);

    // Case is a token-level property: an all-uppercase token gets uppercase
    // digraphs (`SZCZUKA`), anything else gets Title-case ones (`Szczuka`).
    // Decoding is per unit — a unit whose first character is uppercase came from
    // an uppercase letter — and the two rules agree in every case, which is what
    // lets mixed case round-trip without a special path.
    let mut idx = 0;
    while idx < items.len() {
        match &items[idx] {
            Item::Neutral(c) => {
                out.push(*c);
                idx += 1;
            }
            Item::Letter(_) => {
                let start = idx;
                while matches!(items.get(idx), Some(Item::Letter(_))) {
                    idx += 1;
                }
                write_token(&items[start..idx], &mut out);
            }
        }
    }
    out
}

/// Piszet odino slovo — rjad bukvov bjez njejtraljnyh znakov.
///
/// Slovo jest cjelo zaglavno, jesli v jem jestje hotja by dvje bukvi i vsjakaja
/// jest zaglavna. Pjerjed vsjakoj bukvoj, kromje pjervoj, funkcija spraszivajet
/// [`reads_back`] i stavit rozdjelitjelj, jesli czitatjelj nje vosstanovil by
/// paru.
fn write_token(items: &[Item], out: &mut String) {
    let units: Vec<Unit> = items
        .iter()
        .filter_map(|i| match i {
            Item::Letter(u) => Some(*u),
            Item::Neutral(_) => None,
        })
        .collect();

    let all_upper = units.len() >= 2 && units.iter().all(|u| u.upper);

    for (n, u) in units.iter().enumerate() {
        if n > 0 {
            let prev = units[n - 1];
            let before = if n >= 2 {
                Some(units[n - 2].letter.class)
            } else {
                None
            };
            let next = units.get(n + 1).map(|u| u.letter);
            if !reads_back(prev.letter, u.letter, next, before) {
                out.push(SEP);
            }
        }
        let after_hushing = n > 0 && is_hushing(units[n - 1].letter.lower);
        push_spelling(*u, all_upper, after_hushing, out);
    }
}

/// Piszet napisanije odinoj bukvy v jeje rjegistri i znak udarjenijego za jim.
///
/// Strocznaja bukva sja piszet strocznymi znakami. Zaglavnaja bukva v cjelo
/// zaglavnom slovi sja piszet zaglavnymi znakami (`SZCZ`), a v drugih slovah
/// toljko jeje pjervyj znak jest zaglavnyj (`Szcz`).
fn push_spelling(u: Unit, all_upper: bool, after_hushing: bool, out: &mut String) {
    let lat = spelling(u.letter, after_hushing);
    if !u.upper {
        out.push_str(lat);
    } else if all_upper {
        for c in lat.chars() {
            out.push(c.to_ascii_uppercase());
        }
    } else {
        let mut cs = lat.chars();
        if let Some(first) = cs.next() {
            out.push(first.to_ascii_uppercase());
            out.push_str(cs.as_str());
        }
    }
    if u.stress {
        out.push(STRESS);
    }
}

/// Kak sja piszet bukva, jesli izvjestno, stojajet li pjerjed jeju szipjaszczij
/// soglasnyj.
///
/// `е` jest `je` vjezdje, kromje mjestogo za `ж ш ч щ`. Tam `j` oznaczalo by
/// protivopostavljenije po mjagkosti, kotorogo nje imjejet ni odin iz czetyrjem
/// (§2.2, §3.8, pravilo 2). Czitatjelj obraszczajet to toczno, jako alfavit
/// glasit, czto za szipjaszczim soglasnym nje stojajet `э`.
fn spelling(l: &Letter, after_hushing: bool) -> &'static str {
    match after_hushing && l.lower == 'е' {
        true => "e",
        false => l.latin,
    }
}

/// Vosstanovit li czitatjelj toczno ta dvje bukvi iz jeju prosta
/// sojedinjenija?
///
/// Okno dostigajet odinu bukvu v vsjakuju storonu, i obje storoni jestje
/// nudzzni:
///
/// * `before` — klas bukvy pjerjed `prev`. On jest nudzzn czitatjelju, cztoby
///   rjeszitj, jest li odino `j` `ь` ili `й`;
/// * `next` — **toljko kogda `cur` jest tvjerdyj znak**, jako `'` sja czitajet
///   kak tvjerdyj znak ili kak czistyj rozdjelitjelj po tomu, czto stojajet *za*
///   jim. Bjez togo `подъезд` davajet lisznyj rozdjelitjelj i vyhodit
///   `pod''jezd`.
///
/// Vzgljad vpjerjed jest ograniczen tvjerdym znakom naroczno. Jesli by `next`
/// vhodilo vsjegda, to prjedpolagalo by, czto mjezzdu `cur` i `next` nje budjet
/// rozdjelitjeljego. No imjenno to sljedujuszczij szag jeszcze nje jest rjeszil,
/// i prjedpolozzenije jest njevjerno: s jim `Ийон` vyhodit `I'j'on`, i `и` jest
/// otdjeljeno ot `й`, jako proba `ijo` czitajet svoj hvost kak `ё`.
///
/// Ograniczenije jest nadjezzno. Tvjerdyj znak jest jedinstvjennaja jedinica,
/// cztjenije kotoroj zavisit ot prava kontjeksta, i rozdjelitjelj nikogda nje
/// stojajet srazu za jim: za `ъ` stojajet toljko `е ё ю я и`, napisanija
/// kotoryh sja naczinajut s `j` ili `i`, i ni odin digraf nje sodjerzzajet ni
/// odinogo iz jima nje v naczali. Toljko dvje pjervaja bukvi sja provjerjajetje;
/// `next` jest kontjekst, a nje utvjerzzdjenije.
fn reads_back(prev: &Letter, cur: &Letter, next: Option<&Letter>, before: Option<Class>) -> bool {
    let mut probe = String::with_capacity(12);
    probe.push_str(prev.latin);
    probe.push_str(spelling(cur, is_hushing(prev.lower)));
    if cur.class == Class::HardSign
        && let Some(n) = next
    {
        probe.push_str(n.latin);
    }
    let toks = tokenize(&probe, before);
    let letters: Vec<char> = toks
        .iter()
        .filter_map(|g| match g {
            Grapheme::Letter { cyr, .. } => Some(*cyr),
            _ => None,
        })
        .collect();
    letters.len() >= 2 && letters[0] == prev.lower && letters[1] == cur.lower
}

/// Djelit kirilliczeskuju stroku na bukvy i njejtraljnyje znaki. Znak
/// udarjenijego za bukvoj vhodit v jeje jedinicu.
fn split(s: &str) -> Vec<Item> {
    let mut items = Vec::new();
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        match find_cyrillic(c) {
            Some(l) => {
                let stress = chars.peek() == Some(&STRESS);
                if stress {
                    chars.next();
                }
                items.push(Item::Letter(Unit {
                    letter: l,
                    upper: c == l.upper,
                    stress,
                }));
            }
            None => items.push(Item::Neutral(c)),
        }
    }
    items
}
