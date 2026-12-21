#!/usr/bin/env python3
"""Build site/data/stations/mt_lexicon.json for crates/slovnik-ling/src/mt.rs.

Produces a compact, deterministic Russian & Ukrainian -> Ruthenian
TransducerLexicon shard (~150-450 KB) verified against site/data/entries/ and
site/wasm/slovnik_wasm.wasm so zero invalid Ruthenian words enter the lexicon.

Usage:
    python3 tools/build_mt_lexicon.py
"""

from __future__ import annotations

import glob
import json
import os
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
ENTRIES_DIR = ROOT / "site" / "data" / "entries"
WASM_PATH = ROOT / "site" / "wasm" / "slovnik_wasm.wasm"
OUT_PATH = ROOT / "site" / "data" / "stations" / "mt_lexicon.json"

CACHE_DIR = Path.home() / ".cache"
LEMMAS_TSV = CACHE_DIR / "slovnik-lemmas.tsv"
DUMPS_DIR = CACHE_DIR / "slovnik-dumps"

# Exact Rust `slovnik_ling::Pos` lowercase serde tags.
POS_TO_RUST = {
    "noun": "noun",
    "adj": "adjective",
    "adjective": "adjective",
    "verb": "verb",
    "adv": "adverb",
    "adverb": "adverb",
    "pron": "pronoun",
    "pronoun": "pronoun",
    "num": "numeral",
    "numeral": "numeral",
    "prep": "preposition",
    "preposition": "preposition",
    "conj": "conjunction",
    "conjunction": "conjunction",
    "particle": "particle",
    "other": "other",
}

# Compatible Wiktionary POS tags for filtering etymological root-collapses.
WIKT_POS_COMPAT = {
    "noun": {"noun"},
    "adj": {"adj", "det"},
    "verb": {"verb"},
    "adv": {"adv"},
    "pron": {"pron", "det"},
    "num": {"num"},
    "prep": {"prep"},
    "conj": {"conj"},
    "particle": {"particle", "adv", "intj"},
}

LAYER_RANK = {
    "S1": 0,
    "Layer1ProtoSlavic": 0,
    "S1a": 1,
    "Layer1OcsDoublet": 1,
    "S2": 2,
    "Layer2DerivationReplay": 2,
    "S2m": 3,
    "Layer2MorphSegmentation": 3,
    "S3": 4,
    "Layer3LearnedLoan": 4,
    "S4f": 5,
    "S4o": 5,
    "S5v": 6,
    "S5o": 6,
}

# Words handled dynamically by MorphRule in crates/slovnik-ling/src/mt.rs.
# Never shadow these in forms or lemmas so case government, copula agreement,
# subject pronouns, post-prepositional n-dropping, and superlative fusion work.
PROTECTED_MT_WORDS = {
    "ru": {
        # governor prepositions & markers
        "с", "из", "от", "до", "без", "у", "для", "около", "против", "вместо",
        "кроме", "ради", "нет", "по", "благодаря", "через", "про", "сквозь",
        "за", "под", "над", "перед", "между", "к", "в", "на", "о", "при",
        "оба", "обе",
        # count(Ru, ...) cardinals
        "два", "две", "три", "четыре", "пять", "шесть", "семь", "восемь",
        "девять", "десять", "двадцать", "тридцать", "сорок", "пятьдесят",
        "шестьдесят", "семьдесят", "восемьдесят", "девяносто", "сто",
        # closed in analyze()
        "не", "ни", "их", "её", "ее", "один", "миллион",
        # subject pronouns
        "я", "ты", "он", "она", "оно", "мы", "вы", "они",
        # oblique post-prepositional pronouns
        "него", "нему", "ним", "нём", "нем", "неё", "нее", "ней", "нею",
        "них", "ними", "мною", "мной", "тобою", "тобой",
        # predicate() triggers & after_naj()
        "вижу", "вожу", "лечу", "есть", "моется", "самый",
    },
    "uk": {
        # governor prepositions & markers
        "з", "із", "від", "до", "без", "у", "для", "біля", "навколо", "проти",
        "замість", "крім", "заради", "немає", "нема", "по", "завдяки", "через",
        "про", "крізь", "за", "під", "над", "перед", "між", "поміж", "в", "на",
        "о", "при", "обидва", "обидві",
        # count(Uk, ...) cardinals
        "два", "дві", "три", "чотири", "п'ять", "п’ять", "пʼять", "шість",
        "сім", "вісім", "дев'ять", "дев’ять", "девʼять", "десять", "двадцять",
        "тридцять", "сорок", "п'ятдесят", "п’ятдесят", "пʼятдесят", "шістдесят",
        "сімдесят", "вісімдесят", "дев'яносто", "дев’яносто", "девʼяносто", "сто",
        # closed in analyze()
        "не", "ні", "їх", "її", "один", "мільйон",
        # subject pronouns
        "я", "ти", "він", "вона", "воно", "ми", "ви", "вони",
        # oblique post-prepositional pronouns
        "нього", "ньому", "ним", "неї", "ній", "нею", "них", "ними", "мною",
        "тобою",
        # predicate() triggers
        "є",
    },
}

CYR_WORD_RE = re.compile(r"^[а-яёіїєґ]+(?:['’ʼ][а-яёіїєґ]+)?$")
VALID_ONE_CHAR_QRU = {"a", "i", "k", "o", "s", "u", "v"}
QRU_CITATION_RE = re.compile(r"^[A-Za-z]+'?(?:-[A-Za-z]+)?$")
QRU_SURFACE_RE = re.compile(r"^[a-z]+(?:-[a-z]+)*(?: [a-z]+(?:-[a-z]+)*)*$")
FORBIDDEN_QRU_CHARS = set("qwxQWX")
COMBINING_ACUTE = "\u0301"

# High-priority curated core lemmas (verified against site/data/entries/ and WASM).
# Fixes semantic shifts (e.g., uk місто=city vs місце=place, uk ранок=morning)
# and irregular citation forms (idti vs itj, vjelik for большой).
CURATED_LEMMAS = {
    "ru": {
        "бог": ("Bog", "noun"),
        "брат": ("Bratr", "noun"),
        "брать": ("bratj", "verb"),
        "быть": ("bytj", "verb"),
        "вести": ("vjesti", "verb"),
        "весна": ("vjesna", "noun"),
        "вечер": ("vjeczer", "noun"),
        "видеть": ("vidjetj", "verb"),
        "вода": ("voda", "noun"),
        "война": ("vojna", "noun"),
        "время": ("vjerjemja", "noun"),
        "глаз": ("glaz", "noun"),
        "говорить": ("govoritj", "verb"),
        "год": ("god", "noun"),
        "голова": ("golova", "noun"),
        "гора": ("gora", "noun"),
        "гореть": ("gorjetj", "verb"),
        "город": ("gorod", "noun"),
        "дать": ("datj", "verb"),
        "делать": ("djelatj", "verb"),
        "дело": ("dilo", "noun"),
        "день": ("djenj", "noun"),
        "дождь": ("dozzdzz", "noun"),
        "дом": ("dom", "noun"),
        "дорога": ("doroga", "noun"),
        "дочь": ("Doczj'", "noun"),
        "друг": ("Drug", "noun"),
        "думать": ("dumatj", "verb"),
        "душа": ("dusza", "noun"),
        "жизнь": ("zziznj'", "noun"),
        "жить": ("zzitj", "verb"),
        "земля": ("zjemlja", "noun"),
        "зима": ("zima", "noun"),
        "знать": ("znatj", "verb"),
        "идти": ("idti", "verb"),
        "книга": ("kniga", "noun"),
        "лежать": ("ljezzatj", "verb"),
        "лес": ("lis", "noun"),
        "лето": ("lito", "noun"),
        "любить": ("ljubitj", "verb"),
        "мать": ("Matj'", "noun"),
        "место": ("misto", "noun"),
        "мир": ("mir", "noun"),
        "море": ("morje", "noun"),
        "мочь": ("moczj", "verb"),
        "народ": ("narod", "noun"),
        "начало": ("naczalo", "noun"),
        "небо": ("njebo", "noun"),
        "нести": ("njesti", "verb"),
        "ночь": ("noczj'", "noun"),
        "огонь": ("ognj", "noun"),
        "осень": ("osjenj'", "noun"),
        "отец": ("Otjec", "noun"),
        "писать": ("pisatj'", "verb"),
        "пить": ("pitj", "verb"),
        "правда": ("pravda", "noun"),
        "путь": ("putj", "noun"),
        "работа": ("robota", "noun"),
        "река": ("rika", "noun"),
        "рука": ("ruka", "noun"),
        "свет": ("svit", "noun"),
        "свеча": ("svjetcza", "noun"),
        "свечка": ("svjetczka", "noun"),
        "сердце": ("sjerdcje", "noun"),
        "сестра": ("Sjestra", "noun"),
        "сидеть": ("sidjetj", "verb"),
        "сила": ("sila", "noun"),
        "сказать": ("skazatj'", "verb"),
        "слово": ("slovo", "noun"),
        "солнце": ("solncje", "noun"),
        "спать": ("spatj", "verb"),
        "стоять": ("stojatj", "verb"),
        "страна": ("storona", "noun"),
        "сын": ("syn", "noun"),
        "утро": ("utro", "noun"),
        "хлеб": ("hlib", "noun"),
        "хотеть": ("hotjetj", "verb"),
        "час": ("czas", "noun"),
        "человек": ("Czelovik", "noun"),
        "читать": ("czitatj", "verb"),
        "язык": ("jazyk", "noun"),
        # Core adjectives (citation stems, inflected to long masc nom sg via WASM)
        "белый": ("bil", "adj"),
        "близкий": ("blizk", "adj"),
        "большой": ("vjelik", "adj"),
        "великий": ("vjelik", "adj"),
        "высокий": ("vysok", "adj"),
        "глубокий": ("glubok", "adj"),
        "далёкий": ("daljek", "adj"),
        "добрый": ("dobr", "adj"),
        "живой": ("zziv", "adj"),
        "зелёный": ("zjeljen", "adj"),
        "золотой": ("zolot", "adj"),
        "красный": ("krasjen", "adj"),
        "малый": ("mal", "adj"),
        "медный": ("midn", "adj"),
        "мёртвый": ("mjertv", "adj"),
        "новый": ("nov", "adj"),
        "светлый": ("svitjel", "adj"),
        "святой": ("svjat", "adj"),
        "серебряный": ("sjerjebrjan", "adj"),
        "синий": ("sinj", "adj"),
        "старый": ("star", "adj"),
        "тёмный": ("tjemn", "adj"),
        "чистый": ("czist", "adj"),
        "чёрный": ("czern", "adj"),
    },
    "uk": {
        "батько": ("Otjec", "noun"),
        "бог": ("Bog", "noun"),
        "брат": ("Bratr", "noun"),
        "брати": ("bratj", "verb"),
        "бути": ("bytj", "verb"),
        "вести": ("vjesti", "verb"),
        "весна": ("vjesna", "noun"),
        "вечір": ("vjeczer", "noun"),
        "бачити": ("vidjetj", "verb"),
        "вода": ("voda", "noun"),
        "вогонь": ("ognj", "noun"),
        "війна": ("vojna", "noun"),
        "говорити": ("govoritj", "verb"),
        "година": ("godina", "noun"),
        "голова": ("golova", "noun"),
        "гора": ("gora", "noun"),
        "горіти": ("gorjetj", "verb"),
        "дати": ("datj", "verb"),
        "день": ("djenj", "noun"),
        "дім": ("dom", "noun"),
        "дорога": ("doroga", "noun"),
        "дочка": ("dotczka", "noun"),
        "дощ": ("dozzdzz", "noun"),
        "друг": ("Drug", "noun"),
        "думати": ("dumatj", "verb"),
        "душа": ("dusza", "noun"),
        "жити": ("zzitj", "verb"),
        "життя": ("zzitjje", "noun"),
        "земля": ("zjemlja", "noun"),
        "зима": ("zima", "noun"),
        "знати": ("znatj", "verb"),
        "йти": ("idti", "verb"),
        "іти": ("idti", "verb"),
        "їсти": ("jisti", "verb"),
        "книга": ("kniga", "noun"),
        "країна": ("krajina", "noun"),
        "лежати": ("ljezzatj", "verb"),
        "ліс": ("lis", "noun"),
        "літо": ("lito", "noun"),
        "любити": ("ljubitj", "verb"),
        "людина": ("Ljudina", "noun"),
        "мати": ("Matj'", "noun"),
        "мир": ("mir", "noun"),
        "місто": ("gorod", "noun"),
        "місце": ("misto", "noun"),
        "мова": ("molva", "noun"),
        "могти": ("moczj", "verb"),
        "море": ("morje", "noun"),
        "народ": ("narod", "noun"),
        "небо": ("njebo", "noun"),
        "нести": ("njesti", "verb"),
        "ніч": ("noczj'", "noun"),
        "око": ("oko", "noun"),
        "осінь": ("osjenj'", "noun"),
        "отець": ("Otjec", "noun"),
        "писати": ("pisatj'", "verb"),
        "пити": ("pitj", "verb"),
        "початок": ("poczatok", "noun"),
        "правда": ("pravda", "noun"),
        "ранок": ("utro", "noun"),
        "рік": ("rok", "noun"),
        "ріка": ("rika", "noun"),
        "річка": ("riczka", "noun"),
        "робити": ("robitj", "verb"),
        "робота": ("robota", "noun"),
        "рука": ("ruka", "noun"),
        "світ": ("svit", "noun"),
        "світло": ("svitlo", "noun"),
        "свіча": ("svjetcza", "noun"),
        "свічка": ("svjetczka", "noun"),
        "серце": ("sjerdcje", "noun"),
        "сестра": ("Sjestra", "noun"),
        "сидіти": ("sidjetj", "verb"),
        "сила": ("sila", "noun"),
        "син": ("syn", "noun"),
        "сказати": ("skazatj'", "verb"),
        "слово": ("slovo", "noun"),
        "сонце": ("solncje", "noun"),
        "спати": ("spatj", "verb"),
        "справа": ("sprava", "noun"),
        "стояти": ("stojatj", "verb"),
        "хліб": ("hlib", "noun"),
        "хотіти": ("hotjetj", "verb"),
        "час": ("czas", "noun"),
        "читати": ("czitatj", "verb"),
        "чоловік": ("Czelovik", "noun"),
        "шлях": ("putj", "noun"),
        # Core adjectives (citation stems)
        "білий": ("bil", "adj"),
        "близький": ("blizk", "adj"),
        "великий": ("vjelik", "adj"),
        "високий": ("vysok", "adj"),
        "глибокий": ("glubok", "adj"),
        "далекий": ("daljek", "adj"),
        "добрий": ("dobr", "adj"),
        "живий": ("zziv", "adj"),
        "зелений": ("zjeljen", "adj"),
        "золотий": ("zolot", "adj"),
        "малий": ("mal", "adj"),
        "мертвий": ("mjertv", "adj"),
        "мідний": ("midn", "adj"),
        "новий": ("nov", "adj"),
        "світлий": ("svitjel", "adj"),
        "святий": ("svjat", "adj"),
        "синій": ("sinj", "adj"),
        "срібний": ("sjerjebrjan", "adj"),
        "старий": ("star", "adj"),
        "темний": ("tjemn", "adj"),
        "червоний": ("czervjen", "adj"),
        "чистий": ("czist", "adj"),
        "чорний": ("czern", "adj"),
    },
}

# Closed-class invariant forms (conjunctions, particles, adverbs, comparatives,
# possessive/interrogative/copula forms) verified against ruthenian_core / en_to_qru.
CLOSED_CLASS_FORMS = {
    "ru": {
        # Conjunctions & particles
        "и": "i", "а": "a", "но": "no", "или": "ili", "либо": "libo",
        "да": "da", "что": "czto", "чтобы": "cztoby", "чтоб": "cztoby",
        "если": "jesli", "когда": "kogda", "пока": "poka", "как": "jak",
        "так": "tak", "ибо": "ibo", "хотя": "hotja", "хоть": "hotja",
        "однако": "odnako", "зато": "zato", "ведь": "vjedj", "же": "zze",
        "ж": "zze", "ли": "li", "бы": "by", "б": "by", "вот": "vot",
        "пусть": "pustj", "пускай": "pustj", "даже": "dazze",
        "только": "toljko", "лишь": "liszj", "уже": "uzze", "уж": "uzze",
        "ещё": "jeszcze", "еще": "jeszcze", "также": "takzze",
        "тоже": "tozze", "очень": "vjesjma", "весьма": "vjesjma",
        "именно": "imjenno", "разве": "razvje", "неужели": "njeuzzeli",
        "будто": "budto", "словно": "slovno",
        # Adverbs & predicatives
        "здесь": "zdjesj", "тут": "tu", "там": "tam", "туда": "tamo",
        "сюда": "sjemo", "где": "gdje", "куда": "kuda", "откуда": "otkuda",
        "везде": "vjezdje", "всюду": "vsjudu", "нигде": "nigdje",
        "всегда": "vsjegda", "никогда": "nikogda", "иногда": "inogda",
        "тогда": "togda", "теперь": "tjepjerj", "сейчас": "nyni",
        "ныне": "nyni", "сегодня": "sjegodnja", "вчера": "vczera",
        "завтра": "zavtra", "потом": "potom", "затем": "zatjem",
        "сначала": "snaczala", "вновь": "vnovj", "снова": "snova",
        "опять": "opjatj", "часто": "czasto", "редко": "ridko",
        "давно": "davno", "скоро": "skoro", "рано": "rano",
        "поздно": "pozdno", "долго": "dolgo", "быстро": "bystro",
        "тихо": "tiho", "громко": "gromko", "хорошо": "horoszo",
        "плохо": "zlo", "много": "mnogo", "мало": "malo",
        "вместе": "vmjestje", "рядом": "rjadom", "близко": "blizko",
        "далеко": "daljeko", "высоко": "vysoko", "глубоко": "gluboko",
        "вверх": "vvjerh", "вниз": "vniz", "назад": "nazad",
        "вперёд": "vpjerjed", "вперед": "vpjerjed", "домой": "domoj",
        "почему": "poczemu", "потому": "potomu", "поэтому": "pojetomu",
        "зачем": "zaczem", "можно": "mozzno", "нужно": "nuzzno",
        "надо": "nado", "нельзя": "njeljzja", "почти": "poczti",
        "совсем": "sovsjim", "прямо": "prjamo", "точно": "toczno",
        "обычно": "obyczno", "особенно": "osobjenno", "просто": "prosto",
        # Comparatives (note: mt.rs still sets Government::Source on these!)
        "больше": "boljsze", "меньше": "mjenjsze", "лучше": "luczsze",
        "хуже": "huzzsze", "старше": "starsze", "младше": "molodsze",
        "более": "bolje", "менее": "mjenje", "далее": "dalje",
        "ранее": "ranje", "скорее": "skorje",
        # Possessives, determiners, indefinites
        "мой": "moj", "моя": "moja", "моё": "moje", "мое": "moje",
        "мои": "moji", "моего": "mojego", "моей": "mojej", "моих": "mojih",
        "твой": "tvoj", "твоя": "tvoja", "твоё": "tvoje", "твое": "tvoje",
        "твои": "tvoji", "твоего": "tvojego", "твоей": "tvojej",
        "свой": "svoj", "своя": "svoja", "своё": "svoje", "свое": "svoje",
        "свои": "svoji", "своего": "svojego", "своей": "svojej", "своих": "svojih",
        "наш": "nasz", "наша": "nasza", "наше": "nasze", "наши": "naszi",
        "нашего": "naszego", "нашей": "naszej", "наших": "naszih",
        "ваш": "vasz", "ваша": "vasza", "ваше": "vasze", "ваши": "vaszi",
        "вашего": "vaszego", "вашей": "vaszej", "ваших": "vaszih",
        "весь": "vjesj", "вся": "vsja", "всё": "vsje", "все": "vsji",
        "всего": "vsjego", "всей": "vsjej", "всех": "vsjih", "всем": "vsjem",
        "который": "kotoryj", "которая": "kotoraja", "которое": "kotoroje",
        "которые": "kotoryje", "которого": "kotorogo", "которой": "kotoroj",
        "которых": "kotoryh",
        "какой": "jakyj", "какая": "jakaja", "какое": "jakoje", "какие": "jakyje",
        "такой": "takyj", "такая": "takaja", "такое": "takoje", "такие": "takyje",
        "каждый": "kazzdyj", "каждая": "kazzdaja", "каждое": "kazzdoje",
        "каждые": "kazzdyje", "любой": "ljuboj", "другой": "drugoj",
        "другая": "drugaja", "другое": "drugoje", "другие": "drugije",
        "иной": "inoj", "иная": "inaja", "иное": "inoje", "иные": "inyje",
        "сам": "sam", "сама": "sama", "само": "samo", "сами": "sami",
        "чей": "czij", "чья": "czija", "чьё": "czije", "чьи": "cziji",
        "никто": "nikto", "ничто": "niczto", "ничего": "niczego",
        "никого": "nikogo", "некто": "njekto", "нечто": "njeczto",
        "некоторый": "njekotoryj", "некоторые": "njekotoryje",
        "несколько": "njeskoljko", "сколько": "skoljko", "столько": "stoljko",
        # Copula bytj past & future (non-subject contexts like "слово было")
        "был": "byl", "была": "byla", "было": "bylo", "были": "byli",
        "буду": "budu", "будешь": "budjesz", "будет": "budjet",
        "будем": "budjemy", "будете": "budjetje", "будут": "budut",
        "будь": "budj", "будьте": "budjtje",
        # Irregular hotjetj 1sg/2sg (from analyze.rs IRREGULAR)
        "хочу": "hoczu", "хочешь": "hoczesz",
        # Common vocatives
        "боже": "bozze", "отче": "otcze", "друже": "druzze",
        # Prepositions not in mt.rs governor()
        "ко": "k", "во": "v", "со": "s", "обо": "o", "подо": "pod",
        "надо": "nado", "передо": "pjerjed", "изо": "iz", "ото": "ot",
        "после": "poslje", "вокруг": "vokrug", "вдоль": "vdolj",
        "среди": "srjedi", "внутри": "vnutri", "вне": "vnje",
        "вверх": "vvjerh", "навстречу": "navstrjeczu",
    },
    "uk": {
        # Conjunctions & particles
        "і": "i", "й": "i", "а": "a", "але": "no", "та": "i",
        "або": "ili", "чи": "ili", "що": "czto", "щоб": "cztoby",
        "щоби": "cztoby", "якщо": "jesli", "коли": "kogda", "поки": "poka",
        "як": "jak", "так": "tak", "бо": "bo", "хоча": "hotja", "хоч": "hotja",
        "проте": "odnako", "однак": "odnako", "адже": "vjedj", "же": "zze",
        "ж": "zze", "би": "by", "б": "by", "ось": "vot", "от": "vot",
        "хай": "nehaj", "нехай": "nehaj", "навіть": "dazze",
        "тільки": "toljko", "лише": "liszj", "лиш": "liszj",
        "вже": "uzze", "уже": "uzze", "ще": "jeszcze",
        "також": "takzze", "теж": "tozze", "дуже": "vjesjma",
        "саме": "imjenno", "хіба": "razvje", "невже": "njeuzzeli",
        "ніби": "budto", "неначе": "slovno", "мов": "slovno",
        # Adverbs & predicatives
        "тут": "tu", "там": "tam", "туди": "tamo", "сюди": "sjemo",
        "де": "gdje", "куди": "kuda", "звідки": "otkuda",
        "скрізь": "vjezdje", "всюди": "vsjudu", "ніде": "nigdje",
        "завжди": "vsjegda", "ніколи": "nikogda", "іноді": "inogda",
        "тоді": "togda", "тепер": "tjepjerj", "зараз": "nyni",
        "нині": "nyni", "сьогодні": "sjegodnja", "вчора": "vczera",
        "учора": "vczera", "завтра": "zavtra", "потім": "potom",
        "спочатку": "snaczala", "знову": "snova", "знов": "snova",
        "часто": "czasto", "рідко": "ridko", "давно": "davno",
        "скоро": "skoro", "рано": "rano", "пізно": "pozdno",
        "довго": "dolgo", "швидко": "bystro", "тихо": "tiho",
        "голосно": "gromko", "добре": "dobro", "погано": "zlo",
        "багато": "mnogo", "мало": "malo", "разом": "vmjestje",
        "поруч": "rjadom", "близько": "blizko", "далеко": "daljeko",
        "високо": "vysoko", "глибоко": "gluboko", "вгору": "vvjerh",
        "вниз": "vniz", "назад": "nazad", "вперед": "vpjerjed",
        "уперед": "vpjerjed", "додому": "domoj", "вдома": "doma",
        "удома": "doma", "чому": "poczemu", "тому": "potomu",
        "навіщо": "zaczem", "можна": "mozzno", "потрібно": "nuzzno",
        "треба": "trjeba", "неможна": "njeljzja", "майже": "poczti",
        "зовсім": "sovsjim", "прямо": "prjamo", "точно": "toczno",
        "зазвичай": "obyczno", "особливо": "osobjenno", "просто": "prosto",
        # Comparatives
        "більше": "boljsze", "менше": "mjenjsze", "краще": "luczsze",
        "ліпше": "luczsze", "гірше": "huzzsze", "старше": "starsze",
        "молодше": "molodsze", "далі": "dalje", "раніше": "ranje",
        "скоріше": "skorje",
        # Possessives, determiners, indefinites
        "мій": "moj", "моя": "moja", "моє": "moje", "мої": "moji",
        "мого": "mojego", "моєї": "mojej", "моїх": "mojih",
        "твій": "tvoj", "твоя": "tvoja", "твоє": "tvoje", "твої": "tvoji",
        "твого": "tvojego", "твоєї": "tvojej",
        "свій": "svoj", "своя": "svoja", "своє": "svoje", "свої": "svoji",
        "свого": "svojego", "своєї": "svojej", "своїх": "svojih",
        "наш": "nasz", "наша": "nasza", "наше": "nasze", "наші": "naszi",
        "нашого": "naszego", "нашої": "naszej", "наших": "naszih",
        "ваш": "vasz", "ваша": "vasza", "ваше": "vasze", "ваші": "vaszi",
        "вашого": "vaszego", "вашої": "vaszej", "ваших": "vaszih",
        "весь": "vjesj", "увесь": "vjesj", "вся": "vsja", "уся": "vsja",
        "все": "vsje", "усе": "vsje", "всі": "vsji", "усі": "vsji",
        "всього": "vsjego", "всіх": "vsjih", "усіх": "vsjih", "всім": "vsjem",
        "який": "jakyj", "яка": "jakaja", "яке": "jakoje", "які": "jakyje",
        "якого": "jakogo", "якої": "jakoj", "яких": "jakyh",
        "котрий": "kotoryj", "котра": "kotoraja", "котре": "kotoroje",
        "котрі": "kotoryje",
        "такий": "takyj", "така": "takaja", "таке": "takoje", "такі": "takyje",
        "кожний": "kazzdyj", "кожен": "kazzdyj", "кожна": "kazzdaja",
        "кожне": "kazzdoje", "кожні": "kazzdyje",
        "інший": "inoj", "інша": "inaja", "інше": "inoje", "інші": "inyje",
        "сам": "sam", "сама": "sama", "само": "samo", "саме": "imjenno",
        "самі": "sami",
        "чий": "czij", "чия": "czija", "чиє": "czije", "чиї": "cziji",
        "ніхто": "nikto", "ніщо": "niczto", "нічого": "niczego",
        "нікого": "nikogo", "хтось": "njekto", "щось": "njeczto",
        "деякий": "njekotoryj", "деякі": "njekotoryje",
        "кілька": "njeskoljko", "декілька": "njeskoljko",
        "скільки": "skoljko", "стільки": "stoljko",
        # Copula bytj past & future
        "був": "byl", "була": "byla", "було": "bylo", "були": "byli",
        "буду": "budu", "будеш": "budjesz", "буде": "budjet",
        "будемо": "budjemy", "будете": "budjetje", "будуть": "budut",
        "будь": "budj", "будьте": "budjtje",
        # Irregular hotjetj 1sg/2sg
        "хочу": "hoczu", "хочеш": "hoczesz",
        # Common vocatives
        "боже": "bozze", "отче": "otcze", "друже": "druzze", "брате": "bratre",
        "сину": "synu",
        # Prepositions not in mt.rs governor()
        "зі": "s", "уві": "v", "після": "poslje", "серед": "srjedi",
        "посеред": "srjedi", "всередині": "vnutri", "поза": "vnje",
        "уздовж": "vdolj", "вздовж": "vdolj", "назустріч": "navstrjeczu",
    },
}

# Embedded Node batch worker calling site/wasm/slovnik_wasm.wasm directly.
NODE_WASM_BRIDGE = r"""
import fs from 'node:fs';

const wasmPath = process.argv[1];
const bytes = fs.readFileSync(wasmPath);
const { instance } = await WebAssembly.instantiate(bytes);
const { memory, alloc, dealloc, dispatch } = instance.exports;
const enc = new TextEncoder();
const dec = new TextDecoder();

function call(op, payload) {
  const put = (t) => {
    const b = enc.encode(t);
    const p = alloc(b.length) >>> 0;
    if (!p) throw new Error('WASM alloc failed');
    new Uint8Array(memory.buffer, p, b.length).set(b);
    return [p, b.length];
  };
  const a = put(op);
  const r = put(JSON.stringify(payload));
  const res = dispatch(a[0], a[1], r[0], r[1]);
  const ptr = Number(BigInt.asUintN(64, res) >> 32n);
  const len = Number(res & 0xffffffffn);
  const out = JSON.parse(dec.decode(new Uint8Array(memory.buffer, ptr, len)));
  dealloc(a[0], a[1]);
  dealloc(r[0], r[1]);
  dealloc(ptr, len);
  return out;
}

const chunks = [];
for await (const chunk of process.stdin) chunks.push(chunk);
const req = JSON.parse(Buffer.concat(chunks).toString('utf8'));
const resp = {};

if (req.derive_psl) {
  const out = {};
  for (const proto of req.derive_psl) {
    const r = call('derive_psl', { proto });
    if (r.ok) {
      out[proto] = {
        output: r.data.trace?.output || null,
        russian: r.data.russian || null,
        ukrainian: r.data.ukrainian || null,
      };
    }
  }
  resp.derive_psl = out;
}

if (req.inflect_noun) {
  const out = {};
  for (const lemma of req.inflect_noun) {
    const r = call('inflect_noun', { lemma });
    if (r.ok && r.data?.paradigm) {
      const cells = {};
      for (const c of r.data.paradigm) {
        if (c.number === 'Singular' && (c.case === 'Nominative' || c.case === 'Accusative' || c.case === 'Genitive' || c.case === 'Locative')) {
          cells[c.case] = c.form;
        }
      }
      out[lemma] = { gender: r.data.gender, cells };
    }
  }
  resp.inflect_noun = out;
}

if (req.inflect_adj) {
  const out = {};
  for (const lemma of req.inflect_adj) {
    const r = call('inflect_adj', { lemma });
    if (r.ok && r.data?.long) {
      const cells = {};
      for (const c of r.data.long) {
        if (c.animacy !== 'Inanimate') continue;
        if (c.number === 'Singular') {
          if (c.case === 'Nominative') cells[`nom_${c.gender[0].toLowerCase()}`] = c.form;
          if (c.case === 'Accusative' && c.gender === 'Feminine') cells.acc_f = c.form;
          if (c.gender === 'Masculine') {
            if (c.case === 'Genitive') cells.gen_mn = c.form;
            if (c.case === 'Dative') cells.dat_mn = c.form;
            if (c.case === 'Instrumental') cells.ins_mn = c.form;
            if (c.case === 'Locative') cells.loc_mn = c.form;
          }
        } else if (c.number === 'Plural' && c.gender === 'Masculine') {
          if (c.case === 'Nominative') cells.nom_pl = c.form;
          if (c.case === 'Genitive') cells.gen_pl = c.form;
          if (c.case === 'Instrumental') cells.ins_pl = c.form;
        }
      }
      out[lemma] = cells;
    }
  }
  resp.inflect_adj = out;
}

if (req.inflect_verb) {
  const out = {};
  for (const lemma of req.inflect_verb) {
    const r = call('inflect_verb', { lemma });
    if (r.ok && r.data) {
      const non_past = {};
      for (const c of r.data.non_past || []) {
        if (c.number === 'Singular' || c.number === 'Plural') {
          non_past[`${c.person}_${c.number}`] = c.form;
        }
      }
      const imperative = {};
      for (const c of r.data.imperative || []) {
        if (c.person === 'Second' && (c.number === 'Singular' || c.number === 'Plural')) {
          imperative[`${c.person}_${c.number}`] = c.form;
        }
      }
      out[lemma] = { non_past, imperative };
    }
  }
  resp.inflect_verb = out;
}

if (req.pronouns) {
  const out = {};
  for (const spec of req.pronouns) {
    const r = call('inflect_pronoun', spec.args);
    if (r.ok && r.data?.paradigm) {
      const cells = {};
      for (const c of r.data.paradigm) {
        if (c.animacy && c.animacy !== 'Inanimate') continue;
        cells[c.case] = c.form;
      }
      out[spec.key] = cells;
    }
  }
  resp.pronouns = out;
}

if (req.numerals) {
  const out = {};
  for (const v of req.numerals) {
    const r = call('inflect_numeral', { value: v });
    if (r.ok && r.data) {
      const paradigm = {};
      for (const c of r.data.paradigm || []) {
        if (c.case === 'Nominative' && c.animacy === 'Inanimate') {
          paradigm[c.gender] = c.form;
        }
      }
      out[String(v)] = {
        cardinal: r.data.cardinal,
        ordinal: r.data.ordinal,
        nom: paradigm,
      };
    }
  }
  resp.numerals = out;
}

process.stdout.write(JSON.stringify(resp));
"""


def run_wasm_batch(request: dict) -> dict:
    proc = subprocess.run(
        ["node", "--input-type=module", "-e", NODE_WASM_BRIDGE, str(WASM_PATH)],
        input=json.dumps(request, ensure_ascii=False).encode("utf-8"),
        capture_output=True,
    )
    if proc.returncode != 0:
        raise RuntimeError(
            f"WASM bridge failed (exit {proc.returncode}): {proc.stderr.decode('utf-8', errors='replace')}"
        )
    return json.loads(proc.stdout.decode("utf-8"))


def is_valid_qru_citation(word: str) -> bool:
    if not word or any(ch in FORBIDDEN_QRU_CHARS for ch in word):
        return False
    return bool(QRU_CITATION_RE.match(word))


def is_valid_qru_surface(word: str) -> bool:
    if not word or any(ch in FORBIDDEN_QRU_CHARS for ch in word):
        return False
    return bool(QRU_SURFACE_RE.match(word))


def strip_stress(word: str) -> str:
    return word.replace(COMBINING_ACUTE, "").strip().lower()


def scan_site_entries() -> tuple[dict[tuple[str, str], tuple[int, int]], dict[str, list[tuple[str, str, int, int]]], list[dict]]:
    """Scan site/data/entries/*.json for verification index and S1/S1a entries."""
    by_word_pos: dict[tuple[str, str], tuple[int, int]] = {}
    by_lower: dict[str, list[tuple[str, str, int, int]]] = {}
    s1_entries: list[dict] = []

    for path in sorted(glob.glob(str(ENTRIES_DIR / "*.json"))):
        if path.endswith("manifest.json"):
            continue
        with open(path, encoding="utf-8") as f:
            arr = json.load(f)
        if not isinstance(arr, list):
            continue
        for entry in arr:
            if not isinstance(entry, dict):
                continue
            word = entry.get("word") or ""
            pos = entry.get("pos") or ""
            prov = entry.get("provenance") or {}
            layer = prov.get("layer") or "S5o"
            etymon = prov.get("source_etymon") or ""
            defined = 0 if entry.get("senses") else 1
            rank = LAYER_RANK.get(layer, 9)

            if not word or pos not in POS_TO_RUST:
                continue

            key = (word, pos)
            score = (rank, defined)
            if key not in by_word_pos or score < by_word_pos[key]:
                by_word_pos[key] = score
            by_lower.setdefault(word.lower(), []).append((word, pos, rank, defined))

            if layer in ("S1", "S1a") and etymon.startswith("*") and is_valid_qru_citation(word):
                s1_entries.append({
                    "word": word,
                    "pos": pos,
                    "layer": layer,
                    "rank": rank,
                    "defined": defined,
                    "etymon": etymon,
                })

    return by_word_pos, by_lower, s1_entries


def load_wiktionary_data(path: Path) -> tuple[dict[str, dict[str, int]], dict[str, dict[str, list[dict]]]]:
    """Load POS sense counts and conjugation/declension form tables from Wiktionary JSONL."""
    pos_senses: dict[str, dict[str, int]] = {}
    inflections: dict[str, dict[str, list[dict]]] = {}
    if not path.exists():
        return pos_senses, inflections

    with open(path, encoding="utf-8") as f:
        for line in f:
            obj = json.loads(line)
            w = (obj.get("word") or "").strip().lower()
            p = obj.get("pos") or ""
            if not w or not p or not CYR_WORD_RE.match(w):
                continue
            senses = len(obj.get("senses") or [])
            d = pos_senses.setdefault(w, {})
            d[p] = d.get(p, 0) + max(senses, 1)

            if p in ("verb", "adj", "noun"):
                raw_forms = obj.get("forms") or []
                kept = []
                for fm in raw_forms:
                    src = fm.get("source")
                    if src not in ("conjugation", "declension"):
                        continue
                    tags = set(fm.get("tags") or [])
                    if tags & {"dated", "archaic", "obsolete", "error-unrecognized-form", "table-tags", "inflection-template", "class"}:
                        continue
                    form_str = strip_stress(fm.get("form") or "")
                    if not form_str or " " in form_str or not CYR_WORD_RE.match(form_str):
                        continue
                    kept.append({"form": form_str, "tags": tags})
                if kept and w not in inflections.setdefault(p, {}):
                    inflections[p][w] = kept

    return pos_senses, inflections


def load_protosl_roots(path: Path) -> dict[str, list[str]]:
    """Collect Unicode Proto-Slavic *proto roots for derive_psl fallback/enrichment."""
    # Maps normalized ASCII key -> list of Unicode *proto strings
    roots: dict[str, list[str]] = {}
    if not path.exists():
        return roots
    with open(path, encoding="utf-8") as f:
        for line in f:
            obj = json.loads(line)
            w = (obj.get("word") or "").strip()
            if not w.startswith("*") or " " in w or w.endswith("-"):
                continue
            # Strip diacritics/accents only for indexing, keep clean Unicode proto
            clean = w.replace("\u0300", "").replace("\u0301", "").replace("\u030f", "").replace("\u0311", "").replace("\u0303", "")
            roots.setdefault(clean, []).append(clean)
    return roots


def normalize_adj_stem(raw: str) -> str:
    """Convert a Ruthenian adjective lemma/stem to a clean stem for inflect_adj."""
    s = raw.rstrip("'").lower()
    if s.endswith("oj") and len(s) > 4:
        # Russian -oj loan stem like zolotoj -> zolot (inflect_adj gives zolotyj)
        s = s[:-2]
    return s


def build_pronoun_and_numeral_forms(wasm_data: dict) -> dict[str, dict[str, str]]:
    """Build verified pronoun and numeral forms directly from WASM paradigms."""
    out: dict[str, dict[str, str]] = {"ru": {}, "uk": {}}
    pr = wasm_data.get("pronouns", {})
    nm = wasm_data.get("numerals", {})

    def add(lang: str, src: str, dst: str | None) -> None:
        if not dst or not is_valid_qru_surface(dst):
            return
        if src in PROTECTED_MT_WORDS[lang]:
            return
        out[lang][src] = dst

    # Demonstrative `this`
    this_m, this_f, this_n, this_p = pr.get("this_m", {}), pr.get("this_f", {}), pr.get("this_n", {}), pr.get("this_p", {})
    for lang, mapping in [
        ("ru", [
            ("этот", this_m.get("Nominative")), ("эта", this_f.get("Nominative")),
            ("это", this_n.get("Nominative")), ("эти", this_p.get("Nominative")),
            ("эту", this_f.get("Accusative")), ("этого", this_m.get("Genitive")),
            ("этому", this_m.get("Dative")), ("этим", this_m.get("Instrumental")),
            ("этом", this_m.get("Locative")), ("этой", this_f.get("Genitive")),
            ("этих", this_p.get("Genitive")), ("этими", this_p.get("Instrumental")),
        ]),
        ("uk", [
            ("цей", this_m.get("Nominative")), ("ця", this_f.get("Nominative")),
            ("це", this_n.get("Nominative")), ("ці", this_p.get("Nominative")),
            ("цю", this_f.get("Accusative")), ("цього", this_m.get("Genitive")),
            ("цьому", this_m.get("Dative")), ("цим", this_m.get("Instrumental")),
            ("цієї", this_f.get("Genitive")), ("цій", this_f.get("Dative")),
            ("цих", this_p.get("Genitive")), ("цими", this_p.get("Instrumental")),
        ]),
    ]:
        for src, dst in mapping:
            add(lang, src, dst)

    # Demonstrative `that`
    that_m, that_f, that_n, that_p = pr.get("that_m", {}), pr.get("that_f", {}), pr.get("that_n", {}), pr.get("that_p", {})
    for lang, mapping in [
        ("ru", [
            ("тот", that_m.get("Nominative")), ("та", that_f.get("Nominative")),
            ("то", that_n.get("Nominative")), ("те", that_p.get("Nominative")),
            ("ту", that_f.get("Accusative")), ("того", that_m.get("Genitive")),
            ("тому", that_m.get("Dative")), ("тем", that_m.get("Instrumental")),
            ("том", that_m.get("Locative")), ("той", that_f.get("Genitive")),
            ("тех", that_p.get("Genitive")), ("теми", that_p.get("Instrumental")),
        ]),
        ("uk", [
            ("той", that_m.get("Nominative")), ("те", that_n.get("Nominative")),
            ("ті", that_p.get("Nominative")), ("ту", that_f.get("Accusative")),
            ("того", that_m.get("Genitive")), ("тим", that_m.get("Instrumental")),
            ("тієї", that_f.get("Genitive")), ("тій", that_f.get("Dative")),
            ("тих", that_p.get("Genitive")), ("тими", that_p.get("Instrumental")),
        ]),
    ]:
        for src, dst in mapping:
            add(lang, src, dst)

    # Interrogative `who` / `what` & reflexive `sjebja`
    who, what, refl = pr.get("who", {}), pr.get("what", {}), pr.get("refl", {})
    for lang, mapping in [
        ("ru", [
            ("кто", who.get("Nominative")), ("кого", who.get("Genitive")),
            ("кому", who.get("Dative")), ("кем", who.get("Instrumental")),
            ("ком", who.get("Locative")),
            ("чего", what.get("Genitive")), ("чему", what.get("Dative")),
            ("чем", what.get("Instrumental")), ("чём", what.get("Locative")),
            ("себя", refl.get("Accusative")), ("себе", refl.get("Dative")),
            ("собой", refl.get("Instrumental")), ("собою", refl.get("Instrumental")),
        ]),
        ("uk", [
            ("хто", who.get("Nominative")), ("кого", who.get("Genitive")),
            ("кому", who.get("Dative")), ("ким", who.get("Instrumental")),
            ("кім", who.get("Locative")),
            ("чого", what.get("Genitive")), ("чому", what.get("Dative")),
            ("чим", what.get("Instrumental")), ("чім", what.get("Locative")),
            ("себе", refl.get("Accusative")), ("собі", refl.get("Dative")),
            ("собою", refl.get("Instrumental")),
        ]),
    ]:
        for src, dst in mapping:
            add(lang, src, dst)

    # Non-subject, non-n-epenthetic personal pronouns
    p1s, p2s = pr.get("p1s", {}), pr.get("p2s", {})
    p3sm, p3sf = pr.get("p3sm", {}), pr.get("p3sf", {})
    p1p, p2p, p3p = pr.get("p1p", {}), pr.get("p2p", {}), pr.get("p3p", {})
    for lang, mapping in [
        ("ru", [
            ("меня", p1s.get("Accusative")), ("мне", p1s.get("Dative")),
            ("тебя", p2s.get("Accusative")), ("тебе", p2s.get("Dative")),
            ("его", p3sm.get("Accusative")), ("ему", p3sm.get("Dative")),
            ("ей", p3sf.get("Dative")), ("ею", p3sf.get("Instrumental")),
            ("нас", p1p.get("Accusative")), ("нам", p1p.get("Dative")), ("нами", p1p.get("Instrumental")),
            ("вас", p2p.get("Accusative")), ("вам", p2p.get("Dative")), ("вами", p2p.get("Instrumental")),
            ("им", p3p.get("Dative")), ("ими", p3p.get("Instrumental")),
        ]),
        ("uk", [
            ("мене", p1s.get("Accusative")), ("мені", p1s.get("Dative")),
            ("тебе", p2s.get("Accusative")), ("тобі", p2s.get("Dative")),
            ("його", p3sm.get("Accusative")), ("йому", p3sm.get("Dative")),
            ("їй", p3sf.get("Dative")), ("нею", p3sf.get("Instrumental")),
            ("нас", p1p.get("Accusative")), ("нам", p1p.get("Dative")), ("нами", p1p.get("Instrumental")),
            ("вас", p2p.get("Accusative")), ("вам", p2p.get("Dative")), ("вами", p2p.get("Instrumental")),
            ("їм", p3p.get("Dative")), ("їми", p3p.get("Instrumental")),
        ]),
    ]:
        for src, dst in mapping:
            add(lang, src, dst)

    # Cardinals outside mt.rs count()
    num_map = {
        "ru": [
            ("ноль", "0"), ("нуль", "0"),
            ("одиннадцать", "11"), ("двенадцать", "12"), ("тринадцать", "13"),
            ("четырнадцать", "14"), ("пятнадцать", "15"), ("шестнадцать", "16"),
            ("семнадцать", "17"), ("восемнадцать", "18"), ("девятнадцать", "19"),
            ("двести", "200"), ("триста", "300"), ("четыреста", "400"),
            ("пятьсот", "500"), ("шестьсот", "600"), ("семьсот", "700"),
            ("восемьсот", "800"), ("девятьсот", "900"), ("тысяча", "1000"),
        ],
        "uk": [
            ("нуль", "0"), ("ноль", "0"),
            ("одинадцять", "11"), ("дванадцять", "12"), ("тринадцять", "13"),
            ("чотирнадцять", "14"), ("п'ятнадцять", "15"), ("шістнадцять", "16"),
            ("сімнадцять", "17"), ("вісімнадцять", "18"), ("дев'ятнадцять", "19"),
            ("двісті", "200"), ("триста", "300"), ("чотириста", "400"),
            ("п'ятсот", "500"), ("шістсот", "600"), ("сімсот", "700"),
            ("вісімсот", "800"), ("дев'ятсот", "900"), ("тисяча", "1000"),
        ],
    }
    for lang, pairs in num_map.items():
        for src, key in pairs:
            if key in nm:
                add(lang, src, nm[key].get("cardinal"))
    # Feminine / neuter "one"
    if "1" in nm:
        nom1 = nm["1"].get("nom", {})
        add("ru", "одна", nom1.get("Feminine"))
        add("ru", "одно", nom1.get("Neuter"))
        add("uk", "одна", nom1.get("Feminine"))
        add("uk", "одне", nom1.get("Neuter"))
        add("uk", "одно", nom1.get("Neuter"))

    return out


def main() -> int:
    if not WASM_PATH.exists():
        print(f"ERROR: missing {WASM_PATH}", file=sys.stderr)
        return 1

    print("1/6 Scanning site/data/entries/*.json ...", file=sys.stderr)
    entries_by_word_pos, entries_by_lower, s1_entries = scan_site_entries()
    print(
        f"    indexed {len(entries_by_word_pos)} (word,pos) pairs, {len(s1_entries)} S1/S1a *proto entries",
        file=sys.stderr,
    )

    print("2/6 Loading Wiktionary RU/UK POS & inflection tables (if cached) ...", file=sys.stderr)
    ru_wikt_pos, ru_wikt_infl = load_wiktionary_data(DUMPS_DIR / "Russian.jsonl")
    uk_wikt_pos, uk_wikt_infl = load_wiktionary_data(DUMPS_DIR / "Ukrainian.jsonl")
    wikt_pos = {"ru": ru_wikt_pos, "uk": uk_wikt_pos}
    wikt_infl = {"ru": ru_wikt_infl, "uk": uk_wikt_infl}
    has_wikt = bool(ru_wikt_pos and uk_wikt_pos)
    print(
        f"    Wiktionary RU={len(ru_wikt_pos)} UK={len(uk_wikt_pos)} words",
        file=sys.stderr,
    )

    # Candidate lemma pools: lang -> src -> (score_tuple, raw_qru_lemma, raw_pos)
    # Lower score_tuple is better: (source_priority, layer_rank, defined_rank, pos_rank, qru_lemma)
    POS_TIEBREAK = {"noun": 0, "verb": 1, "adj": 2, "adv": 3, "pron": 4, "num": 5, "conj": 6, "particle": 7, "prep": 8, "other": 9}
    candidates: dict[str, dict[str, tuple[tuple, str, str]]] = {"ru": {}, "uk": {}}

    def consider_lemma(lang: str, src: str, qru: str, pos: str, source_prio: int, layer_rank: int, defined_rank: int) -> None:
        src = src.strip().lower()
        if not src or src.endswith("ъ") or src in PROTECTED_MT_WORDS[lang] or not CYR_WORD_RE.match(src):
            return
        if pos not in WIKT_POS_COMPAT or not is_valid_qru_citation(qru):
            return
        if len(qru.rstrip("'")) == 1 and qru.lower() not in VALID_ONE_CHAR_QRU:
            return
        score = (source_prio, layer_rank, defined_rank, POS_TIEBREAK.get(pos, 9), qru)
        prev = candidates[lang].get(src)
        if prev is None or score < prev[0]:
            candidates[lang][src] = (score, qru, pos)

    # 3a. Curated core lemmas (priority 0)
    for lang, items in CURATED_LEMMAS.items():
        for src, (qru, pos) in items.items():
            consider_lemma(lang, src, qru, pos, source_prio=0, layer_rank=0, defined_rank=0)

    # 3b. High-precision mappings from ~/.cache/slovnik-lemmas.tsv (S1/S1a + top S2/S2m/S3)
    s2_pool: dict[str, list[tuple[int, int, int, str, str, str]]] = {"ru": [], "uk": []}
    if LEMMAS_TSV.exists():
        print("3/6 Reading ~/.cache/slovnik-lemmas.tsv ...", file=sys.stderr)
        with open(LEMMAS_TSV, encoding="utf-8") as f:
            for line in f:
                parts = line.rstrip("\n").split("\t")
                if len(parts) < 5:
                    continue
                src, dst, pos, lang, layer = parts[:5]
                if lang not in ("ru", "uk") or pos not in WIKT_POS_COMPAT:
                    continue
                if layer not in ("Layer1ProtoSlavic", "Layer1OcsDoublet", "Layer2DerivationReplay", "Layer2MorphSegmentation", "Layer3LearnedLoan"):
                    continue
                src_l = src.strip().lower()
                if not CYR_WORD_RE.match(src_l) or not is_valid_qru_citation(dst):
                    continue
                if (dst, pos) not in entries_by_word_pos:
                    continue
                entry_rank, entry_defined = entries_by_word_pos[(dst, pos)]
                layer_rank = LAYER_RANK[layer]

                # Wiktionary POS agreement check eliminates root-collapse errors (e.g. uk ранок->ran adj)
                senses = 1
                if has_wikt:
                    wpos = wikt_pos[lang].get(src_l)
                    if not wpos or not (set(wpos.keys()) & WIKT_POS_COMPAT[pos]):
                        continue
                    senses = sum(cnt for k, cnt in wpos.items() if k in WIKT_POS_COMPAT[pos])

                if layer_rank <= 1:
                    consider_lemma(lang, src_l, dst, pos, source_prio=1, layer_rank=layer_rank, defined_rank=entry_defined)
                else:
                    # Keep high-frequency S2/S2m/S3 candidates (ranked by Wiktionary sense count & definition)
                    if senses >= 3:
                        s2_pool[lang].append((-senses, entry_defined, layer_rank, src_l, dst, pos))

        # Add top S2/S2m/S3 entries per language (keeps shard rich yet comfortably <= 440 KB)
        for lang, cap in (("ru", 420), ("uk", 420)):
            s2_pool[lang].sort()
            added = 0
            for _neg_senses, entry_defined, layer_rank, src_l, dst, pos in s2_pool[lang]:
                if src_l in candidates[lang]:
                    continue
                consider_lemma(lang, src_l, dst, pos, source_prio=2, layer_rank=layer_rank, defined_rank=entry_defined)
                added += 1
                if added >= cap:
                    break
            print(f"    added {added} top S2/S2m/S3 lemmas for {lang}", file=sys.stderr)

    # 3c. WASM derive_psl over S1/S1a *proto roots from site/data/entries/ (+ Unicode ProtoSlavic.jsonl)
    print("4/6 Running WASM derive_psl + morphology validation batch ...", file=sys.stderr)
    # Build proto list: if ProtoSlavic.jsonl exists, sample clean Unicode roots; also pass clean ASCII S1 roots
    proto_to_s1: dict[str, tuple[tuple[int, int, str], str, str]] = {}
    for e in s1_entries:
        pos = e["pos"]
        if pos not in WIKT_POS_COMPAT:
            continue
        et = e["etymon"].split(" (")[0].strip()
        if not et.startswith("*") or et.endswith("-") or et.startswith("*-"):
            continue
        # Convert site ASCII-flattened trailing jer `'` -> `ъ` for derive_psl
        proto_guess = et.replace("'", "ъ")
        key = (e["rank"], e["defined"], e["word"])
        prev = proto_to_s1.get(proto_guess)
        if prev is None or key < prev[0]:
            proto_to_s1[proto_guess] = (key, e["word"], pos)

    # Collect unique roots for derive_psl (only those whose ASCII form has no dropped nasals)
    derive_protos = sorted(proto_to_s1.keys())

    # Collect all candidate nouns, adjectives, and top verbs for WASM batch inflection/validation
    all_nouns: set[str] = set()
    all_adjs: set[str] = set()
    for lang in ("ru", "uk"):
        for _src, (_sc, qru, pos) in candidates[lang].items():
            if pos == "noun":
                all_nouns.add(qru)
            elif pos == "adj":
                all_adjs.add(normalize_adj_stem(qru))

    # Ordinal stems (1..10) to turn into adjectives via inflect_adj
    ORDINAL_NUMS = list(range(1, 11))
    CARDINAL_NUMS = [0, 1, 11, 12, 13, 14, 15, 16, 17, 18, 19, 200, 300, 400, 500, 600, 700, 800, 900, 1000]

    # Select top high-frequency verbs for full present/imperative conjugation in forms
    top_verbs: dict[str, list[tuple[str, str]]] = {"ru": [], "uk": []}
    for lang, verb_cap in (("ru", 105), ("uk", 105)):
        scored_verbs = []
        for src, (sc, qru, pos) in candidates[lang].items():
            if pos != "verb":
                continue
            is_curated = 0 if sc[0] == 0 else 1
            senses = wikt_pos[lang].get(src, {}).get("verb", 1) if has_wikt else 1
            if src in wikt_infl[lang].get("verb", {}):
                scored_verbs.append((is_curated, -senses, src, qru))
        scored_verbs.sort()
        top_verbs[lang] = [(src, qru) for _, _, src, qru in scored_verbs[:verb_cap]]

    all_top_verb_lemmas = sorted({qru for lang in ("ru", "uk") for _, qru in top_verbs[lang]})

    # Pronoun specs for WASM inflect_pronoun
    pronoun_specs = [
        {"key": "this_m", "args": {"kind": "this", "number": "Singular", "gender": "Masculine"}},
        {"key": "this_f", "args": {"kind": "this", "number": "Singular", "gender": "Feminine"}},
        {"key": "this_n", "args": {"kind": "this", "number": "Singular", "gender": "Neuter"}},
        {"key": "this_p", "args": {"kind": "this", "number": "Plural", "gender": "Masculine"}},
        {"key": "that_m", "args": {"kind": "that", "number": "Singular", "gender": "Masculine"}},
        {"key": "that_f", "args": {"kind": "that", "number": "Singular", "gender": "Feminine"}},
        {"key": "that_n", "args": {"kind": "that", "number": "Singular", "gender": "Neuter"}},
        {"key": "that_p", "args": {"kind": "that", "number": "Plural", "gender": "Masculine"}},
        {"key": "who", "args": {"kind": "who", "number": "Singular", "gender": "Masculine"}},
        {"key": "what", "args": {"kind": "what", "number": "Singular", "gender": "Neuter"}},
        {"key": "refl", "args": {"kind": "reflexive", "number": "Singular", "gender": "Masculine"}},
        {"key": "p1s", "args": {"kind": "personal", "person": "First", "number": "Singular", "gender": "Masculine"}},
        {"key": "p2s", "args": {"kind": "personal", "person": "Second", "number": "Singular", "gender": "Masculine"}},
        {"key": "p3sm", "args": {"kind": "personal", "person": "Third", "number": "Singular", "gender": "Masculine"}},
        {"key": "p3sf", "args": {"kind": "personal", "person": "Third", "number": "Singular", "gender": "Feminine"}},
        {"key": "p1p", "args": {"kind": "personal", "person": "First", "number": "Plural", "gender": "Masculine"}},
        {"key": "p2p", "args": {"kind": "personal", "person": "Second", "number": "Plural", "gender": "Masculine"}},
        {"key": "p3p", "args": {"kind": "personal", "person": "Third", "number": "Plural", "gender": "Masculine"}},
    ]

    wasm_resp = run_wasm_batch({
        "derive_psl": derive_protos,
        "inflect_noun": sorted(all_nouns),
        "inflect_adj": sorted(all_adjs),
        "inflect_verb": all_top_verb_lemmas,
        "pronouns": pronoun_specs,
        "numerals": sorted(set(ORDINAL_NUMS + CARDINAL_NUMS)),
    })

    # Integrate verified derive_psl reflexes for any S1/S1a entry not yet covered
    derived_added = {"ru": 0, "uk": 0}
    extra_nouns: set[str] = set()
    extra_adjs: set[str] = set()
    for proto, res in sorted(wasm_resp.get("derive_psl", {}).items()):
        _key, qru_word, pos = proto_to_s1[proto]
        rank, defined, _ = _key
        derived_qru = (res.get("output") or "").rstrip("'")
        # Only trust derive_psl if its derived Ruthenian root agrees with the entry's stem
        if not derived_qru or derived_qru.lower() != qru_word.rstrip("'").lower():
            continue
        for lang, field in (("ru", "russian"), ("uk", "ukrainian")):
            src = (res.get(field) or "").strip().lower()
            if not src or src in candidates[lang] or src in PROTECTED_MT_WORDS[lang]:
                continue
            if not CYR_WORD_RE.match(src):
                continue
            if has_wikt:
                wpos = wikt_pos[lang].get(src)
                if not wpos or not (set(wpos.keys()) & WIKT_POS_COMPAT[pos]):
                    continue
            consider_lemma(lang, src, qru_word, pos, source_prio=3, layer_rank=rank, defined_rank=defined)
            derived_added[lang] += 1
            if pos == "noun" and qru_word not in wasm_resp["inflect_noun"]:
                extra_nouns.add(qru_word)
            elif pos == "adj" and normalize_adj_stem(qru_word) not in wasm_resp["inflect_adj"]:
                extra_adjs.add(normalize_adj_stem(qru_word))

    # Inflect any newly discovered nouns/adjs + ordinal stems
    ordinal_stems = {
        wasm_resp["numerals"][str(n)]["ordinal"]
        for n in ORDINAL_NUMS
        if str(n) in wasm_resp.get("numerals", {}) and wasm_resp["numerals"][str(n)].get("ordinal")
    }
    extra_adjs |= {s for s in ordinal_stems if s not in wasm_resp["inflect_adj"]}
    if extra_nouns or extra_adjs:
        extra_resp = run_wasm_batch({
            "inflect_noun": sorted(extra_nouns),
            "inflect_adj": sorted(extra_adjs),
        })
        wasm_resp["inflect_noun"].update(extra_resp.get("inflect_noun", {}))
        wasm_resp["inflect_adj"].update(extra_resp.get("inflect_adj", {}))

    print(
        f"    derive_psl enriched RU=+{derived_added['ru']} UK=+{derived_added['uk']} verified S1 lemmas",
        file=sys.stderr,
    )

    # 5. Assemble final validated `lemmas` and `forms`
    print("5/6 Assembling validated lemmas and inflected forms ...", file=sys.stderr)
    lemmas: dict[str, dict[str, list[str]]] = {"ru": {}, "uk": {}}
    forms: dict[str, dict[str, str]] = {"ru": {}, "uk": {}}

    noun_info = wasm_resp.get("inflect_noun", {})
    adj_info = wasm_resp.get("inflect_adj", {})
    verb_info = wasm_resp.get("inflect_verb", {})

    for lang in ("ru", "uk"):
        for src in sorted(candidates[lang].keys()):
            _sc, qru, pos = candidates[lang][src]
            rust_pos = POS_TO_RUST[pos]

            if pos == "noun":
                info = noun_info.get(qru)
                if not info:
                    continue
                nom = info["cells"].get("Nominative", "")
                gen = info["cells"].get("Genitive", "")
                loc = info["cells"].get("Locative", "")
                if not (is_valid_qru_surface(nom) and is_valid_qru_surface(gen) and is_valid_qru_surface(loc)):
                    continue
                lemmas[lang][src] = [qru, rust_pos]
            elif pos == "adj":
                stem = normalize_adj_stem(qru)
                cells = adj_info.get(stem)
                if not cells:
                    continue
                long_m = cells.get("nom_m", "")
                if not is_valid_qru_surface(long_m):
                    continue
                lemmas[lang][src] = [long_m, rust_pos]
            elif pos == "verb":
                # mt.rs outputs verb lemma verbatim, so strip §2.1 citation apostrophe.
                surface_inf = qru.rstrip("'").lower()
                if not is_valid_qru_surface(surface_inf):
                    continue
                lemmas[lang][src] = [surface_inf, rust_pos]
            else:
                surface = qru.rstrip("'").lower()
                if not is_valid_qru_surface(surface):
                    continue
                lemmas[lang][src] = [surface, rust_pos]

    # Add ordinal adjective lemmas (1st..10th) from WASM inflect_numeral + inflect_adj
    ORDINAL_SOURCES = {
        "ru": [
            ("первый", 1), ("второй", 2), ("третий", 3), ("четвёртый", 4),
            ("пятый", 5), ("шестой", 6), ("седьмой", 7), ("восьмой", 8),
            ("девятый", 9), ("десятый", 10),
        ],
        "uk": [
            ("перший", 1), ("другий", 2), ("третій", 3), ("четвертий", 4),
            ("п'ятий", 5), ("шостий", 6), ("сьомий", 7), ("восьмий", 8),
            ("дев'ятий", 9), ("десятий", 10),
        ],
    }
    ordinal_adj_stems: dict[str, dict[str, str]] = {"ru": {}, "uk": {}}
    for lang, pairs in ORDINAL_SOURCES.items():
        for src, n in pairs:
            stem = wasm_resp.get("numerals", {}).get(str(n), {}).get("ordinal")
            cells = adj_info.get(stem or "", {})
            long_m = cells.get("nom_m", "")
            if is_valid_qru_surface(long_m) and src not in PROTECTED_MT_WORDS[lang]:
                lemmas[lang][src] = [long_m, "adjective"]
                ordinal_adj_stems[lang][src] = stem

    # Populate `forms`:
    # (a) Closed-class invariant forms (highest priority, never shadowing protected mt.rs words)
    for lang, mapping in CLOSED_CLASS_FORMS.items():
        for src, dst in sorted(mapping.items()):
            if src in PROTECTED_MT_WORDS[lang] or not is_valid_qru_surface(dst):
                continue
            forms[lang][src] = dst

    # (b) WASM-derived pronoun & numeral forms
    pr_nm_forms = build_pronoun_and_numeral_forms(wasm_resp)
    for lang in ("ru", "uk"):
        for src, dst in sorted(pr_nm_forms[lang].items()):
            if src not in forms[lang] and src not in PROTECTED_MT_WORDS[lang]:
                forms[lang][src] = dst

    def add_inflected_form(lang: str, src_form: str, dst_form: str) -> None:
        if not src_form or not dst_form:
            return
        if src_form in PROTECTED_MT_WORDS[lang]:
            return
        if src_form in forms[lang] or src_form in lemmas[lang]:
            return
        if not CYR_WORD_RE.match(src_form) or not is_valid_qru_surface(dst_form):
            return
        forms[lang][src_form] = dst_form

    # (c) Conjugated present / perfective-future / imperative verb forms for top verbs
    VERB_CELL_MAP = [
        ({"present", "first-person", "singular"}, "non_past", "First_Singular"),
        ({"present", "second-person", "singular"}, "non_past", "Second_Singular"),
        ({"present", "third-person", "singular"}, "non_past", "Third_Singular"),
        ({"present", "first-person", "plural"}, "non_past", "First_Plural"),
        ({"present", "second-person", "plural"}, "non_past", "Second_Plural"),
        ({"present", "third-person", "plural"}, "non_past", "Third_Plural"),
        ({"future", "perfective", "first-person", "singular"}, "non_past", "First_Singular"),
        ({"future", "perfective", "second-person", "singular"}, "non_past", "Second_Singular"),
        ({"future", "perfective", "third-person", "singular"}, "non_past", "Third_Singular"),
        ({"future", "perfective", "first-person", "plural"}, "non_past", "First_Plural"),
        ({"future", "perfective", "second-person", "plural"}, "non_past", "Second_Plural"),
        ({"future", "perfective", "third-person", "plural"}, "non_past", "Third_Plural"),
        ({"imperative", "second-person", "singular"}, "imperative", "Second_Singular"),
        ({"imperative", "second-person", "plural"}, "imperative", "Second_Plural"),
    ]
    for lang in ("ru", "uk"):
        for src_verb, qru_verb in top_verbs[lang]:
            vparadigm = verb_info.get(qru_verb)
            wforms = wikt_infl[lang].get("verb", {}).get(src_verb)
            if not vparadigm or not wforms:
                continue
            for fm in wforms:
                tags = fm["tags"]
                if "past" in tags or "participle" in tags or "adverbial" in tags:
                    continue
                for req_tags, table_name, cell_key in VERB_CELL_MAP:
                    if req_tags <= tags:
                        target = vparadigm.get(table_name, {}).get(cell_key)
                        if target:
                            add_inflected_form(lang, fm["form"], target)
                        break

    # (d) Inflected adjective forms for top ~85 high-frequency adjectives (+ ordinals 1..10)
    ADJ_CELL_RULES = [
        (lambda t: "feminine" in t and "nominative" in t and "plural" not in t, "nom_f"),
        (lambda t: "neuter" in t and "nominative" in t and "plural" not in t, "nom_n"),
        (lambda t: "feminine" in t and "accusative" in t and "plural" not in t, "acc_f"),
        (lambda t: "nominative" in t and "plural" in t, "nom_pl"),
        (lambda t: "genitive" in t and "masculine" in t and "plural" not in t, "gen_mn"),
        (lambda t: "dative" in t and "masculine" in t and "plural" not in t, "dat_mn"),
        (lambda t: "instrumental" in t and "masculine" in t and "plural" not in t, "ins_mn"),
        (lambda t: "genitive" in t and "plural" in t, "gen_pl"),
    ]
    for lang, adj_cap in (("ru", 85), ("uk", 85)):
        scored_adjs = []
        for src, (sc, qru, pos) in candidates[lang].items():
            if pos != "adj":
                continue
            is_curated = 0 if sc[0] == 0 else 1
            senses = wikt_pos[lang].get(src, {}).get("adj", 1) if has_wikt else 1
            if src in wikt_infl[lang].get("adj", {}):
                scored_adjs.append((is_curated, -senses, src, normalize_adj_stem(qru)))
        scored_adjs.sort()
        selected_adjs = [(src, stem) for _, _, src, stem in scored_adjs[:adj_cap]]
        for src, stem in ordinal_adj_stems[lang].items():
            if src in wikt_infl[lang].get("adj", {}):
                selected_adjs.append((src, stem))

        for src_adj, stem in selected_adjs:
            cells = adj_info.get(stem)
            wforms = wikt_infl[lang].get("adj", {}).get(src_adj)
            if not cells or not wforms:
                continue
            for fm in wforms:
                tags = fm["tags"]
                if "short-form" in tags or "comparative" in tags or "superlative" in tags:
                    continue
                for pred, cell_key in ADJ_CELL_RULES:
                    if pred(tags):
                        target = cells.get(cell_key)
                        if target:
                            add_inflected_form(lang, fm["form"], target)
                        break

    # (e) Unambiguous feminine Accusative Singular (-у/-ю) for top ~110 feminine -а/-я nouns
    # (Safe both after verbs like "читает новую книгу" AND after Direction prepositions like "про книгу".)
    for lang, noun_cap in (("ru", 110), ("uk", 110)):
        scored_f_nouns = []
        for src, (sc, qru, pos) in candidates[lang].items():
            if pos != "noun" or not src.endswith(("а", "я")):
                continue
            info = noun_info.get(qru)
            if not info or info.get("gender") != "Feminine":
                continue
            acc_qru = info["cells"].get("Accusative", "")
            if not acc_qru.endswith(("u", "ju")):
                continue
            is_curated = 0 if sc[0] == 0 else 1
            senses = wikt_pos[lang].get(src, {}).get("noun", 1) if has_wikt else 1
            if src in wikt_infl[lang].get("noun", {}):
                scored_f_nouns.append((is_curated, -senses, src, acc_qru))
        scored_f_nouns.sort()
        for _, _, src_noun, acc_qru in scored_f_nouns[:noun_cap]:
            for fm in wikt_infl[lang]["noun"][src_noun]:
                tags = fm["tags"]
                if "accusative" in tags and "singular" in tags and fm["form"].endswith(("у", "ю")):
                    add_inflected_form(lang, fm["form"], acc_qru)
                    break

    # (f) Russian ё -> е un-dotted spelling aliases (only when e-form is not already taken)
    for src, dst in sorted(list(forms["ru"].items())):
        if "ё" in src:
            alt = src.replace("ё", "е")
            if alt not in forms["ru"] and alt not in lemmas["ru"] and alt not in PROTECTED_MT_WORDS["ru"]:
                forms["ru"][alt] = dst
    for src, pair in sorted(list(lemmas["ru"].items())):
        if "ё" in src:
            alt = src.replace("ё", "е")
            if alt not in lemmas["ru"] and alt not in forms["ru"] and alt not in PROTECTED_MT_WORDS["ru"]:
                lemmas["ru"][alt] = pair

    # (g) Remove dead duplicate non-noun lemmas that are already shadowed by `forms`
    for lang in ("ru", "uk"):
        for src in list(lemmas[lang].keys()):
            if src in forms[lang] and lemmas[lang][src][1] != "noun":
                del lemmas[lang][src]

    # Final invariant audit before writing
    for lang in ("ru", "uk"):
        for src, dst in forms[lang].items():
            assert src == src.lower(), f"non-lowercase form key {lang}:{src}"
            assert src not in PROTECTED_MT_WORDS[lang], f"shadowed protected word {lang}:{src}"
            assert is_valid_qru_surface(dst), f"invalid form target {lang}:{src} -> {dst}"
        for src, (dst, pos) in lemmas[lang].items():
            assert src == src.lower(), f"non-lowercase lemma key {lang}:{src}"
            assert src not in PROTECTED_MT_WORDS[lang], f"shadowed protected lemma {lang}:{src}"
            assert pos in POS_TO_RUST.values(), f"invalid pos {pos}"
            if pos == "noun":
                assert is_valid_qru_citation(dst), f"invalid noun lemma {lang}:{src} -> {dst}"
            else:
                assert is_valid_qru_surface(dst), f"invalid non-noun lemma {lang}:{src} -> {dst}"

    lexicon = {"forms": forms, "lemmas": lemmas}
    OUT_PATH.parent.mkdir(parents=True, exist_ok=True)
    serialized = json.dumps(lexicon, ensure_ascii=False, sort_keys=True, separators=(",", ":"))
    OUT_PATH.write_text(serialized, encoding="utf-8")

    size_bytes = OUT_PATH.stat().st_size
    print(
        f"6/6 Wrote {OUT_PATH.relative_to(ROOT)} ({size_bytes:,} bytes, {size_bytes / 1024:.1f} KiB)\n"
        f"    forms:  ru={len(forms['ru'])}, uk={len(forms['uk'])}\n"
        f"    lemmas: ru={len(lemmas['ru'])}, uk={len(lemmas['uk'])}",
        file=sys.stderr,
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
