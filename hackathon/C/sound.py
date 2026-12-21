"""Historical layer. Internal symbols remain atomic until the last pass."""
import re
import unicodedata as ud

# Transcript notation, not surface orthography.
CODE = str.maketrans(dict(zip('ъьěęǫčšžťďľňřś', 'BYEANCSZTDLNRS'), ś='s~'))
SOFT = dict(zip('ľňřś', 'lnrs'))
HUSH = 'čžš'
C = 'pbtdkgfvszcxmnlrjčžšľňřś'
V = 'aeiouyěęǫ'
PREFIX = dict.fromkeys('do za na po pri pro vy u o pere vo so obo oto podo nado izo razo vozo nizo'.split())
PREFIX.update({'per':'pere','vъ':'vo','vъn':'vo','sъ':'so','vъz':'vozo','vъzo':'vozo',
               **{x+'ъ':x+'o' for x in ('ob','ot','pod','nad','iz','raz','niz')}})


def clean(w):
    w = w.lower().strip().lstrip('*').translate(str.maketrans('аеорсхі','aeopcxi'))
    w = ud.normalize('NFC', re.sub('[\u0300-\u0306\u030b\u030f\u0311]', '', ud.normalize('NFD', w)))
    w = re.sub(r'([rln])\u0325', r'ь\1', w.replace('ch','x').removesuffix('(n)'))
    return re.sub('[^a-zъьěęǫčšžťďľňřś -]', '', w)


def go(w):
    # Accept the WHOLE prefix language, not just any word ending in iti.
    for tail in ('jьti','iti'):
        if not w.endswith(tail):
            continue
        p = w[:-len(tail)]
        paths = {0:''}
        for i in range(len(p)):
            if i in paths:
                for old,new in PREFIX.items():
                    if p.startswith(old,i):
                        paths.setdefault(i+len(old), paths[i] + (new or old))
        if len(p) in paths:
            return paths[len(p)]+'idti'
    return w


def descend(raw, log=None):
    w = clean(raw)
    def stage(law, new):
        nonlocal w
        if log is not None and (new != w or law == 'start'):
            log.append(law+': '+new.translate(CODE))
        w = new

    def rule(law, pattern, sub):
        stage(law, re.sub(pattern, sub, w))

    stage('start', w)
    if ' ' in w or '-' in w:
        stage('parts', ''.join(descend(x) if x and x not in '- ' else x for x in re.split('([ -])', w)))
        return w
    stage('id', go(w))
    rule('kv/gv', '[kg](?=v[eiěę])', lambda m: 'c' if m[0]=='k' else 'z')
    rule('dz', 'dz', 'z')
    rule('clusters', 's[tk]j|sť', 'šč')
    rule('clusters', 'z[dg]j|zď', 'ždž')
    rule('velar', '(?:[kg]t|ť|tj)[iь]$', 'čь')
    rule('stop+j', 'ť|tj|kt(?=[eiěę])', 'tč')
    rule('stop+j', 'ď|dj', 'dž')
    rule('labial+j', '([pbvm])j', r'\1ľ')
    rule('jotation', '[nlrszx]j', lambda m: dict(zip('nlrszx','ňľřšžš'))[m[0][0]])
    rule('initial', '^jь(?=['+C+'])', 'i')
    rule('initial', '^j?e(?=['+C.replace(HUSH,'')+'][eiěę])', 'o')
    rule('metathesis', '^o([rl])(?=['+C+'])', r'\1o')

    def liquid(m):
        left = w[m.start()-1]
        a,b = m[0]
        if a == 'o': return 'o'+b+'o'
        if a == 'e': return 'ere' if b=='r' else 'elo' if left in HUSH else 'olo'
        front = a=='ь' and (b=='r' or left in HUSH)
        return ('e' if front else 'o') + b
    rule('liquid', '(?<=['+C+'])[oeъь][rl](?=['+C+'])', liquid)
    rule('liquid', 'ľьv(?=['+V+'])', 'ľev')
    rule('dl/tl', '[dt]l', 'l')
    rule('nasal', 'ǫ', 'u')
    rule('nasal', '(?<=[jšžčľňřś])ę', 'a')
    rule('nasal', 'ę', 'ja')
    rule('backing', '(?<=[šžč])ě', 'a')
    rule('tense', '[ьъ](?=j[ъь])', lambda m: 'i' if m[0]=='ь' else 'y')
    # A single bit: was the next syllable a weak jer? Full vowels clear it.
    out = list(w)
    weak = False
    for i in reversed(range(len(w))):
        a = w[i]
        if a in V:
            weak = False
        if a not in 'ъь': continue
        l = w[i-1] if i else '#'
        r = w[i+1] if i+1<len(w) else '#'
        if weak:
            out[i] = 'o' if a=='ъ' else 'e'
        elif a=='ъ':
            out[i] = "'" if r=='j' and w[i+2:i+3] and w[i+2] in V else ''
        else:
            keep = (r=='j' and l in C and l!='j' or r=='#' and l in C and l not in 'cjľňřś'
                    or l in 'lľ' and r in 'kgbmnpstvzcčžš')
            out[i] = 'j' if keep else ''
        weak = not weak
    stage('Havlik',''.join(out))
    rule('infinitive','ěti$', 'etj')
    rule('infinitive','(?<=[aeiouy])ti$', 'tj')
    rule('prothesis','^ě','jě')
    if w=='světča': stage('candle: lexical e', w.replace('ě','e'))
    rule('yat','ě','i')
    rule('voicing','^s(?=dorov)', 'z')
    rule('soft','[ľňřś](?=[aou]|$)',lambda m: SOFT[m[0]]+'j')
    rule('soft','([ľňřś])y', r'\1i')
    stage('soft', w.translate(str.maketrans(SOFT)))
    rule('front','(?<![čšžj])e','je')
    stage('ASCII',w.translate(str.maketrans({'č':'cz','ž':'zz','š':'sz','x':'h'})))
    rule('seam',r'(?<=[csz]z)j(?=[aeiouy])|(?<=c)j$', '')
    rule('seam',r'(?<=[aeiouy])jj|jj(?=[^aeiouy]|$)', 'j')
    return w
