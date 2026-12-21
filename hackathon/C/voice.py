"""Agreement and a small concatenative language using the same lexemes."""
import re
from flex import NUM, CASES, GENDER, PERSON, COPULA, verb, noun, nominal, personal

PRONOUNS={}
for n in range(3):
    for p in range(3):
        for g in ('MFN' if n==0 and p==2 else 'M'):
            forms=personal(p,n,g)
            PRONOUNS.setdefault(forms['Nominative.'+NUM[n]],(p,n,g,forms))

UNITS='nolj odin dva tri czetyrje pjatj szestj sjedmj osmj djevjatj djesjatj'.split()


def count(n,g='M'):
    if not 0<=n<1000: raise ValueError('0..999')
    h,t,u=n//100,n//10%10,n%10
    z=[]
    if h: z.append(('' if h==1 else 'dvje' if h==2 else UNITS[h])+'sto')
    if t==1:
        z.append(UNITS[u].removesuffix('je').removesuffix('j')+'nadjesjat' if u else UNITS[10])
        u=0
    elif t: z.append(UNITS[t]+'djesjat')
    if u or not n:
        z.append({'F':'odna','N':'odno'}.get(g,'odin') if u==1 else 'dvje' if u==2 and g=='F' else UNITS[u])
    return ' '.join(z),(0 if u==1 else 1 if u==2 else 2),(0 if 1<=u<=4 else 3)


class Voice:
    def __init__(self,entries):
        self.bank={}
        for e in entries:
            self.bank.setdefault((e['lemma'],e['pos']),[]).append(e)

    def pick(self,w,pos):
        name,_,index=w.partition('#')
        candidates=self.bank.get((name,pos),[])
        if index and not 1<=int(index)<=len(candidates): raise ValueError('njet slovogo')
        return candidates[int(index or 1)-1] if candidates else None

    def np(self,spec,c=0,n=0):
        # a:b:c means adjectival stems a,b modifying noun c; + marks life
        if spec in PRONOUNS:
            _,n,g,forms=PRONOUNS[spec]
            return forms[CASES[c]+'.'+NUM[n]],g,n
        *mods,w=spec.split(':')
        alive=w.startswith('+')
        w=w.lstrip('+')
        e=self.pick(w,'noun')
        if e and not alive: f,m=e['forms'],e['reading']
        else: f,m=noun(w.split('#')[0],e['reading']['gender'] if e else '',alive)
        g=m['gender']
        if mods and mods[0].isdecimal():
            numeral,n,c=count(int(mods.pop(0)),g)
            words=[numeral]
        else: words=[]
        tag=CASES[c]+'.'+NUM[n]
        for adj in mods:
            words.append(nominal(adj,{'F':'A','M':'M','N':'N'}[g],alive=m['animate'],long=True)[tag])
        return ' '.join(words+[f[tag]]),g,n

    def clause(self,subj,v,obj='',n=0,aspect=''):
        # Orientation: role -> case; subject projects agreement into VP.
        s,g,n=self.np(subj,0,n)
        e=self.pick(v,'verb')
        f=e['forms'] if e else verb(v.rstrip("'"),mark=v.endswith("'"))[0]
        key=PERSON[PRONOUNS.get(subj,(2,))[0]]+'.'+NUM[n]
        l=f['Past.'+NUM[n]+'.'+next(x for x in GENDER if x.startswith(g))]
        finite={'':f[key],'by':l+' by','bylo':COPULA[key]+' '+l,'budjet':f['Future.'+key]}[aspect]
        return ' '.join(filter(None,[s,finite,self.np(obj,2)[0] if obj else '']))

    def story(self):
        writer=verb('pisatj',mark=True)[1]['stem']+'tjelj'
        city=self.np('star:gorod',7)[0]
        return ' '.join(sentence(x) for x in [
            'v '+city+' '+self.clause('+'+writer,'zzitj'),
            self.clause('on',"pisatj'",'1:slovo'),
            self.clause('slovo','roditj','drug:slovo'),
            self.clause('2:slovo','roditj','3:slovo'),
            'tak sja '+self.clause('kniga','roditj'),
            self.clause('+'+writer,'czitatj','kniga'),
            'a '+self.clause('kniga','czitatj','+'+writer)])


def sentence(s): return s[:1].upper()+s[1:]+'.'

# (a b) -> (a b b) -> (b b a) -> (b b+a). No named registers.
PROGRAM='''0 1
11 [
  udvoj "slovo" sczitaj piszi
  udvoj povjerni slozzi
] povtori
"+pisatjelj" "czitatj" "kniga" skazzi piszi
"kniga" "czitatj" "+pisatjelj" skazzi piszi'''


def parse(src):
    if len(src)>8192 or not src.isascii(): raise ValueError('ASCII')
    levels=[[]]
    for tok in re.findall(r'"[^"\n]*"|\[|\]|[^\s\[\]"]+|"',src):
        if tok=='[':
            if len(levels)>24: raise ValueError('glubina')
            levels.append([])
        elif tok==']':
            if len(levels)==1: raise ValueError(']')
            body=levels.pop()
            levels[-1].append(body)
        elif tok=='"': raise ValueError(tok)
        else: levels[-1].append(tok)
    if len(levels)!=1: raise ValueError('[')
    return levels[0]


def run(src,voice):
    stack,out=[],[]
    fuel=10000
    def pop(t):
        a=stack.pop()
        if not isinstance(a,t): raise ValueError('tip')
        return a
    def execute(body):
        nonlocal fuel
        for op in body:
            fuel-=1
            if fuel<0: raise ValueError('granica')
            if isinstance(op,list): stack.append(op)
            elif op.startswith('"'): stack.append(op[1:-1])
            elif op.isdecimal(): stack.append(int(op))
            elif op=='udvoj': stack.append(stack[-1])
            elif op=='povjerni': stack.append(stack.pop(-3))
            elif op=='zamjeni': stack[-2],stack[-1]=stack[-1],stack[-2]
            elif op=='brosi': stack.pop()
            elif op in ('slozzi','umnozzi','otnimi','ravno'):
                b,a=pop(int),pop(int)
                value={'slozzi':a+b,'umnozzi':a*b,'otnimi':a-b,'ravno':int(a==b)}[op]
                if value.bit_length()>2048: raise ValueError('granica')
                stack.append(value)
            elif op=='jesli':
                no,yes=pop(list),pop(list)
                execute(yes if pop(int) else no)
            elif op=='povtori':
                block,n=pop(list),pop(int)
                if not 0<=n<=fuel: raise ValueError('granica')
                fuel-=n
                for _ in range(n): execute(block)
            elif op=='sczitaj':
                word=pop(str)
                n=pop(int)
                if not 0<=n<1000: raise ValueError('0..999')
                stack.append(voice.np(str(n)+':'+word)[0])
            elif op=='skazzi':
                obj,v,subject=pop(str),pop(str),pop(str)
                stack.append(sentence(voice.clause(subject,v,obj)))
            elif op=='piszi': out.append(str(pop((str,int))))
            else: raise ValueError(op)
            if stack and isinstance(stack[-1],str) and len(stack[-1])>8192: raise ValueError('granica')
    execute(parse(src))
    return '\n'.join(out)
