"""One seam, two vowel series, one agreement resolver."""
import re

CASES = 'Nominative Vocative Accusative Genitive Ablative Dative Instrumental Locative'.split()
NUM = 'Singular Dual Plural'.split()
GENDER = 'Masculine Feminine Neuter'.split()
PERSON = 'First Second Third'.split()
CELLS = [p+'.'+n for n in NUM for p in PERSON]
HUSH = ('zz','cz','sz')
VEL = ('k','g','h')
VOW = tuple('aeiouy')
FIRST = dict(k='cz',g='zz',h='sz',c='cz')
SECOND = dict(k='c',g='z',h='s')
JOT = dict(t='tcz',d='dzz',k='kcz',g='gzz',s='sz',z='zz',h='sz', **{c:c+'lj' for c in 'pbvm'})


def change(s, table):
    if s.endswith(HUSH): return s
    return s[:-1]+table.get(s[-1:],s[-1:])


def join(s, e):
    if s.endswith(HUSH) and e.startswith('j') and e[1:].startswith(VOW): e=e[1:]
    if s.endswith(HUSH+VEL) and e.startswith('y'): e='i'+e[1:]
    if s.endswith('j') and e.startswith('j'): e=e[1:]
    return s+e


def parse_noun(w, gender=''):
    # Agreement gender and the inflectional series can disagree (sluga).
    for end,kind,soft in [('ja','A',True),('je','N',True),('a','A',False),('o','N',False),
                          ('e','N',True),('j','I' if gender=='F' else 'M',True)]:
        if w.endswith(end) and len(w)>len(end):
            return w[:-len(end)], kind, soft, (gender if kind=='A' and gender=='M' else 'FMNF'['AMNI'.index(kind)])
    if w.endswith(VOW): return w,'N',True,'N'
    return w,'M',False,'M'


def resolve(c,n,k,alive,long):
    if c==1 and (n or long): return 0
    if c==4 and n: return 5
    if c==2:
        if not n and k=='A': return 2
        if alive and n==2: return 3
        if alive and not n and k=='M': return 4
        return 0
    return c


def nominal(s,k,soft=False,alive=False,long=False,bare=False):
    # ! = first palatalization; @ = second (< yat), never spelling y -> i.
    if long:
        sg = ['aja','','uju']+['oj']*5 if k=='A' else ['yj' if k=='M' else 'oje','','','ogo','a','omu','ym','om']
        d,dp,p,gp,dt,ins,loc = 'aja','yma','yje','yh','ym','ymi','yh'
        gd='oju'
    else:
        sg = {'M':['','ju' if soft else '!je','','ogo','a','u','om','@i'],
              'N':['o','o','','ogo','a','u','om','@i'],
              'A':['a','jo' if soft else 'o','u','y','y','@i','oj','@i'],
              'I':['j','i','','i','i','i','jju','i']}[k]
        d = 'a' if k=='M' else '@i'
        p = 'a' if k=='N' else 'i' if k=='I' else 'y'
        gd,gp,dt,ins,loc='u','ov','am' if k=='A' else 'om','ami','ah'
        dp=dt+'a'
        if k=='I': gd,gp,dt,dp,ins,loc='ju','jev','jam','jma','jami','jah'
    rows = [sg,[d,'','',gd,'',dp,dp,gd],[p,'','',gp,'',dt,ins,loc]]
    f={}
    for n,num in enumerate(NUM):
        for c,case in enumerate(CASES):
            r=resolve(c,n,k,alive,long)
            e=rows[n][r]
            root=s
            if e.startswith(('!','@')):
                root=change(s,FIRST if e[0]=='!' else SECOND)
                e=e[1:]
            if (long or not soft) and s.endswith('j') and e.startswith('o'): e='e'+e[1:]
            if not long and soft and k!='I' and not (r==1 and k!='N'):
                e='je'+e[1:] if e.startswith('o') else 'j'+e
            if bare and not n and r in (0,1): e=''
            # In -jje the first j is a sign, not a second glide.
            sign=soft and k in ('A','N') and root.endswith('j')
            exception=e=='yj' and s in ('jak','nijak','njejak')
            f[case+'.'+num]=root+e if sign or exception else join(root,e)
    return f


def noun(w, gender='', alive=False):
    s,k,soft,g=parse_noun(w,gender)
    return nominal(s,k,soft,alive,bare=k=='N' and w==s), dict(stem=s,series=k,soft=soft,gender=g,animate=alive)


def adjective(s,alive=False):
    f={}
    for g,k in zip(GENDER,'MAN'):
        for long in (True,False):
            for tag,val in nominal(s,k,alive=alive,long=long).items():
                f[('' if long else 'Short.')+tag+'.'+g]=val
    return f


def personal(person,n,g='M'):
    # Nominative, accusative, genitive, dative, instrumental, locative.
    # Only third singular needs gender; oblique stems unite the numbers.
    if person==2:
        if n==2: row=('oni','jih','jih','jim','jimi','jih')
        elif n==1: row=('ona','ja','jeju','jima','jima','jeju')
        elif g=='F': row=('ona','ju','jeje','jej','jeju','jej')
        else: row=('ono' if g=='N' else 'on','jego','jego','jemu','jim','jem')
    elif n:
        b='nv'[person]+'a'
        row=(('my','vy')[person],b+'s',b+'s',b+'m',b+'mi',b+'s') if n==2 else (('vje','va')[person],b,b+'ju',b+'ma',b+'ma',b+'ju')
    else:
        s='tjebj' if person else 'mjenj'
        dat='tjebje' if person else 'mnje'
        row=('ty' if person else 'ja',s+'a',s+'ego',dat,'toboj' if person else 'mnoj',dat)
    nom,acc,gen,dat,ins,loc=row
    abl=dat if n else gen if person==2 else acc
    return {c+'.'+NUM[n]:x for c,x in zip(CASES,(nom,nom,acc,gen,abl,dat,ins,loc))}


def finite(s,second=False):
    v='i' if second else 'je'
    f={}
    for key,e in zip(CELLS,['ju' if second else 'u']+[v+x for x in ('sz','t','vje','ta','tje','my','tje')]+['jat' if second else 'ut']):
        root=s
        if second and key==CELLS[0]:
            root=change(s,JOT)
            if root!=s: e='u'
        elif s.endswith(VEL) and e.startswith(('je','i')) and not second:
            root=change(s,FIRST)
        f[key]=join(root,e)
    return f

COPULA = dict(zip(CELLS, ['jes'+x for x in ('m','i','t','vje','ta','tje','my','tje','ut')]))
BUD = finite('bud')


def verb(w, witness='', mark=False, strong=''):
    # witness: an independently projected present 1sg. Transfer only the
    # information missing from the infinitive, not the whole inflected form.
    a=w[:-2]
    p=a
    cl=1
    observed=witness.removesuffix('u')
    # In athematic verbs the first person can hide a dental (eat).
    if strong and not witness.endswith('u') and w.endswith(('sti','czj')):
        observed=strong
    mono=len(re.findall('[aeiouy]',a))<=1
    if w=='bytj': p='bud'
    elif w.endswith('czj'):
        stop=observed[-1:] if observed.endswith(('k','g')) else 'g' if w.endswith('moczj') else 'k'
        a=p=w[:-3]+stop
    elif w.endswith('sti'):
        stop = 'd' if w.endswith(('jisti','vjesti','sisti','klasti','krasti')) else 't' if w.endswith(('mjesti','pljesti')) else 's'
        if observed.endswith(('d','s','t','z')): stop=observed[-1]
        a=p=a[:-1]+stop
    elif w.endswith('ti'): pass
    elif observed==a+'v' or a.endswith(('zzi','ply')) and mono: p=a+'v'
    elif a.endswith('ova'): p,cl=a[:-3]+'uj',2
    elif a.endswith('nu'): p,cl=a[:-1],3
    elif not mono and a.endswith('i') and observed!=a+'j': p,cl=a[:-1],4
    elif not mono and a.endswith('je') and observed!=a+'j': p,cl=a[:-2],5
    elif a.endswith('a') and (mark or observed and observed!=a+'j' and observed in (change(a[:-1],JOT),a[:-1]+'j',change(a[:-1],FIRST),re.sub('s[kt]$','szcz',a[:-1]))):
        p,cl=change(a[:-1],JOT),6
    else: p=a+'j'
    second=cl in (4,5)
    f=COPULA.copy() if w=='bytj' else finite(p,second)
    f['Infinitive']=w
    imp='budj' if w=='bytj' else p if p.endswith('j') else join(change(p,FIRST) if p.endswith(VEL) and cl==1 else p,'i')
    for i,end in zip((1,3,4,6,7),('','vje','ta','my','tje')): f['Imperative.'+CELLS[i]]=imp+end
    for key in CELLS: f['Future.'+key]=BUD[key]+(' '+w if w!='bytj' else '')
    past = a[:-1] if a.endswith(('d','t')) else a
    for n,num in enumerate(NUM):
        for g,end in zip(GENDER,['l','la','lo']):
            f['Past.'+num+'.'+g]=join(past,['', 'la','li'][n] or end)
    f['PresentGerund']=join(p,'ja')
    f['PastGerund']=a+'v'
    f['PresentActive']=f[CELLS[-1]][:-1]+'szcz'
    f['PastActive']=a+'vsz'
    f['PresentPassive']=join(p,'im' if second else 'jem')
    if second or not a.endswith(VOW):
        base=change(p,JOT) if second and p.endswith(tuple('pbvm')) else change(p,FIRST) if p.endswith(VEL) else p
        passive=join(base,'jen')
    else: passive=a+('t' if cl==3 or cl==1 and mono else 'n')
    f['PastPassive']=passive
    return f,dict(stem=a,present=p,series=cl if w!='bytj' else 'copula',witness=witness)
