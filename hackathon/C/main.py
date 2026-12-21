"""Slovo rodit slovo. Protocol, grammar induction and exhibit."""
import sys
sys.dont_write_bytecode=True
import json
from collections import Counter, defaultdict
from itertools import combinations
from flex import CASES, NUM, PERSON, GENDER, FIRST, SECOND, JOT, noun, verb, adjective
from lexicon import entry
from voice import PROGRAM, Voice, run, sentence


def diagnostics(entries,groups,pos):
    # Same citation, different lexemes. A question separates a pair iff
    # their forms differ there. Search the quotient by identical questions.
    tests={}
    equal=distinct=0
    for indices in groups.values():
        lexemes=[entries[i]['forms'] for i in indices if entries[i]['pos']==pos]
        for a,b in combinations(lexemes,2):
            if a==b:
                equal+=1
                continue
            for cell in a:
                if a[cell]!=b[cell]: tests[cell]=tests.get(cell,0) | 1<<distinct
            distinct+=1
    representatives={}
    for cell,mask in tests.items(): representatives.setdefault(mask,cell)
    goal=(1<<distinct)-1
    for width in range(len(representatives)+1):
        for choice in combinations(representatives,width):
            covered=0
            for mask in choice: covered|=mask
            if covered==goal:
                return dict(indistinguishablePairs=equal,separablePairs=distinct,
                            minimumQuestions=[representatives[m] for m in choice])


def grammar(entries):
    series=Counter()
    examples={}
    hits=Counter()
    homonyms=defaultdict(list)
    for i,e in enumerate(entries):
        homonyms[e['lemma']].append(i)
        m=e['reading']
        family=str(m.get('series','fixed'))+('j' if m.get('soft') else '')
        series[family]+=1
        if m.get('witness'):
            hits[('agrees' if m['witness']==e['forms']['First.Singular'] else 'diverges')]+=1
        if family not in examples or len(e['lemma'])<len(entries[examples[family]]['lemma']): examples[family]=i
    # Generate compact teaching paradigms with the actual engine. Keep the
    # branch point visible: no suffix guessing from shared final letters.
    models={}
    for w in ('dom','konj','kniga','polje','okno','noczj','zjemlja','drug'):
        f,_=noun(w,'F' if w=='noczj' else '',w in ('drug','konj'))
        models[w]=[' '.join(f[c+'.'+n] for c in CASES) for n in NUM]
    for w in ('idti','priidti','poidti','naidti','jisti','bytj','czitatj','cilovatj','dvignutj','ljubitj','vidjetj',"pisatj'"):
        f,_=verb(w.strip("'"),mark=w.endswith("'"))
        models[w]=[' '.join(f[p+'.'+n] for p in PERSON) for n in NUM]
    for a in ('dobr','jak'):
        f=adjective(a)
        models[a]=[' '.join(f[c+'.Singular.'+g] for c in CASES) for g in GENDER]
    return dict(cases=CASES,numbers=NUM,persons=PERSON,genders=GENDER,models=models,
                distribution=series,exampleIndex=examples,principalParts=hits,
                diagnosticCells={p:diagnostics(entries,homonyms,p) for p in ('noun','verb')},
                homonyms={k:v for k,v in homonyms.items() if len(v)>1},
                mutations=dict(first=FIRST,second=SECOND,jotation=JOT),
                laws=['Osnova nje tirjajet glasnogo: son, sonogo, sonom.',
                      'Dva doma, tri domy, pjatj domov. Dvojstvjennoje czislo: dva druga idjetje.',
                      'Kto? Drug. Kogo? Drugogo. Vizzu druga. Vizzu drugov.',
                      'V gorodi: mistnyj padjezz. Iz goroda: otlozznyj padjezz.',
                      'Ja piszu. Ja jesm pisal. Ja budu pisatj. Ja pisal by.',
                      'Slovo + slovo: slovo rodit slovo.'])


def reverse(entries):
    index=defaultdict(list)
    for i,e in enumerate(entries):
        for k,v in e['forms'].items(): index[v].append((i,k))
        for k,v in e['derived'].items(): index[v].append((i,'+'+k))
    return index


HELP='''SLOVO / RUSINSKIJ JAZYK
? domu                       | razbor
! dom                        | slovarj
* gord noun                  | ot korjenjego
+ ja vidjetj +drug           | rjeczj
+ 2:dobr:drug idti           | rjeczj
+ +drug vidjetj nov:kniga    | rjeczj
= 8 "dom" sczitaj piszi      | kod
kod  /  tekst  /  pravila  /  konjec'''


def play(entries,voice):
    print(HELP)
    print(voice.story())
    index=None
    while True:
        try:
            line=input('> ').strip()
        except EOFError: break
        if line in ('konjec','quit','exit'): break
        try:
            cmd,_,arg=line.partition(' ')
            if cmd=='kod': print(PROGRAM+'\n---\n'+run(PROGRAM,voice))
            elif cmd=='tekst': print(voice.story())
            elif cmd=='pravila':
                g=grammar(entries)
                print(*g['laws'],sep='\n')
                for w,rows in g['models'].items(): print(w,':',' / '.join(rows))
                for p,a in g['diagnosticCells'].items(): print(p,':',*a['minimumQuestions'])
            elif cmd=='=': print(run(arg,voice))
            elif cmd=='+':
                a,b,*rest=arg.split()
                print(sentence(voice.clause(a,b,rest[0] if rest else '',aspect=rest[1] if len(rest)>1 else '')))
            elif cmd in ('!','*'):
                if cmd=='*':
                    w,_,p=arg.partition(' ')
                    found=[entry(dict(word=w,pos=p or 'noun'))]
                else: found=[e for e in entries if e['lemma']==arg]
                if not found: print('Njet.')
                for e in found:
                    print(e['lemma'],e['pos'],'; '.join(e['gloss']))
                    print(' -> '.join(e['trace']))
                    for section in ('reading','forms','derived'):
                        print('  '.join(k+'='+str(v) for k,v in e[section].items()))
            elif line and line!='pomoczj':
                if index is None: index=reverse(entries)
                readings=defaultdict(list)
                for i,k in index.get(arg if cmd=='?' else line,[]): readings[i].append(k)
                if not readings: print('Njet.')
                for i,tags in readings.items():
                    e=entries[i]
                    print(i,e['lemma'],e['pos'],'; '.join(e['gloss']),' / '.join(tags))
            else: print(HELP)
        except (ValueError,IndexError,TypeError,KeyError): print('Oszibka. Pomoczj: pomoczj')


def main():
    with open(sys.argv[1],encoding='utf8') as src:
        entries=[entry(json.loads(line)) for line in src if line.strip()]
    voice=Voice(entries)
    if '--play' in sys.argv: play(entries,voice)
    elif '--run' in sys.argv: print(run(sys.stdin.read(),voice))
    else:
        result=dict(entries=entries,grammar=grammar(entries),text=voice.story(),program=PROGRAM,output=run(PROGRAM,voice))
        print(json.dumps(result,ensure_ascii=True,separators=(',',':')))


if __name__=='__main__': main()
