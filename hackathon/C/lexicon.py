"""Acquire a lexeme without assuming any other line of the dump exists."""
import re
from sound import clean, descend, CODE
from flex import noun, adjective, verb, join, change, FIRST, CASES, NUM, personal

SUBJECTS = dict(zip('azъ ty onъ vě va oně my vy oni'.split(),range(9)))
SUBJECTS.update(ona=2,ono=2)

LIVING = re.compile(r':(?:people|.* family members|family members|occupations|.*animals|fish|insects|birds|canids|mammals|deities)$',re.I)
KIN = re.compile(r'\b(man|woman|god|boy|girl|king|prince|wolf|horse|friend|person|child|brother|sister|mother|father|son|daughter|dog|cat|bear|cow|ox|husband|wife|servant|slave|guest|warrior|teacher|bird)\b',re.I)


def evidence(row, wanted):
    for item in row.get('forms',[]):
        if wanted.issubset(item.get('tags',[])):
            x=clean(item['form'])
            if x and ' ' not in x: return x
    return ''


def meaning(row):
    gloss=[]
    for sense in row.get('senses',[]):
        for g in sense.get('glosses',[]):
            g=re.split(r'\*|\(|/',g)[0].strip().encode('ascii','ignore').decode()
            if g and g not in gloss: gloss.append(g)
    return gloss


def features(row,gloss):
    sources=[row]+row.get('senses',[])
    tags={t for obj in sources for t in obj.get('tags',[])}
    cats=[c for obj in sources for c in obj.get('categories',[])]
    args=[t.get('args',{}).get('1','') for t in row.get('head_templates',[])]
    g=next((x[0].upper() for x in ('masculine','feminine','neuter') if x in tags or x[0] in args),'')
    alive='animate' in tags or any(LIVING.search(c) for c in cats) or any(KIN.match(a) for a in gloss)
    return g, alive and 'inanimate' not in tags


def project_verb(row,raw,w,log):
    # Non-citation witnesses (especially fossils of the copula) still point
    # to a lemma. Do not manufacture infinitives from finite endings.
    if not w.endswith(('tj','ti','czj')):
        links=[f['word'] for s in row.get('senses',[]) for f in s.get('form_of',[]) if f.get('word')]
        base=evidence(row,{'infinitive'}) or next((clean(x) for x in links if clean(x).endswith(('ti','ťi'))),'')
        if not base and links and links[0].endswith('anъ'): base=links[0][:-2]+'ti'
        if not base and ' ' in raw: base=raw.split()[0]
        if not base and any('*byti' in g for s in row.get('senses',[]) for g in s.get('glosses',[])): base='byti'
        if base and descend(base).endswith(('tj','ti','czj')):
            w=descend(base)
            log.append('citation link: '+w)
        else:
            # Some nominal records actually carry pos=verb. Mark a
            # productive denominal reading rather than claiming attestation.
            w=join(w,'itj')
            log.append('unresolved: conjectural denominal +itj: '+w)
    first=evidence(row,{'first-person','present','singular'})
    if not first and raw.endswith('pьsati'):
        first=raw[:-6]+'pišǫ'  # normative principal part for sparse records
        log.append('supplied principal part')
    if first: log.append('present 1sg: '+first.translate(CODE))
    witness=descend(first)
    # A weak reduced root vowel can be recovered by unifying the two
    # principal parts. Require the entire projected 1sg to match.
    if first and raw.endswith('ati'):
        for i,c in enumerate(raw):
            if c not in 'ьъ' or i>=len(first) or first[i] not in 'iy': continue
            candidate=descend(raw[:i]+first[i]+raw[i+1:])
            if verb(candidate,mark=True)[0]['First.Singular']==witness:
                w=candidate
                log.append('level root from present: '+w)
                break
    strong=''
    if not witness.endswith('u') and w.endswith(('sti','czj')):
        third=evidence(row,{'third-person','present','plural'})
        if third.endswith(('ǫtь','ętь')):
            strong=descend(third[:-3])
            log.append('present 3pl minus ending: '+strong)
    f,m=verb(w,witness,strong=strong)
    log.append('class '+str(m['series'])+': '+m['stem']+' / '+m['present'])
    a=m['stem']
    d={'action':f['PastPassive']+'ije','agent':join(a,'tjelj'),
       'reflexive':w+' sja','active':join(f['PresentActive'],'yj'),'passive':join(f['PastPassive'],'yj')}
    return w,f,m,d


def entry(row):
    source,pos=row['word'],row['pos']
    raw=clean(source)
    log=[]
    w=descend(raw,log)
    gloss=meaning(row)
    f,m,d={},{},{}
    if pos in ('noun','name'):
        g,alive=features(row,gloss)
        f,m=noun(w,g,alive)
        if g: m['sourceGender']=g
        s=m['stem']
        d={'relational':join(s,'skij'),'collective':join(s,'stvo'),'possessive':join(s,'ov'),
           'diminutive':join(change(s,FIRST),'ik')}
    elif pos=='verb':
        w,f,m,d=project_verb(row,raw,w,log)
    elif raw=='jь' and pos in ('pron','det'):
        # The anaphoric pronoun also supplies the suffixed article.
        # It is not a zero-root lexical adjective.
        f=personal(2,0)
        if pos=='det': f['Article']=w
        else: w=f['Nominative.Singular']
        log.append('anaphor: '+w)
    elif pos=='adj' or w in ('jak','nijak','njejak') or pos=='det' and raw.endswith(('ъ','ь')):
        s=w[:-2] if w.endswith(('yj','ij')) and raw.endswith(('ъjь','ьjь')) else w
        if len(s)>1 and s.endswith('j') and not s.endswith(('aj','oj','uj','ij','yj','jej')): s=s[:-1]
        f=adjective(s)
        w=f['Nominative.Singular.Masculine']
        log.append('long: '+w)
        m={'stem':s,'series':'adjective'}
        comp=join(change(s,FIRST),'jejsz')
        d={'comparative':join(comp,'yj'),'superlative':join('naj',join(comp,'yj')),
           'quality':join(s,'ostj'),'adverb':join(s,'o')}
    elif pos=='pron' and raw in ('kъto','čьto','nikъto','ničьto'):
        pre='ni' if raw.startswith('ni') else ''
        who=raw.endswith('kъto')
        s='k' if who else 'cz'
        v='o' if who else 'e'
        endings=['to','to',v+'ga' if who else 'to',v+'go',v+'ga',v+'mu','jem',v+'m']
        f={c+'.Singular':pre+join(s,e) for c,e in zip(CASES,endings)}
        w=f['Nominative.Singular']
    elif pos=='pron' and raw in SUBJECTS:
        n,p=divmod(SUBJECTS[raw],3)
        g={'ona':'F','ono':'N'}.get(raw,'M')
        f=personal(p,n,g)
        w=f['Nominative.'+NUM[n]]
        m=dict(person=p+1,gender=g,number=NUM[n])
        log.append('personal: '+w)
    if not f: f={'Citation':w}
    return dict(source=source,pos=pos,lemma=w,forms=f,trace=log,reading=m,derived=d,gloss=gloss)
