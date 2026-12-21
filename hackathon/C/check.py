"""End-to-end protocol and algebra checks. Usage: python3 demo/check.py DUMP"""
import json
import os
import subprocess
import sys
sys.dont_write_bytecode=True
from main import entry, grammar, reverse, Voice, run
from flex import CASES, NUM, CELLS

cmd=[sys.executable,os.path.join(os.path.dirname(__file__),'main.py'),sys.argv[1]]
raw=subprocess.check_output(cmd)
assert raw==subprocess.check_output(cmd)
result=json.loads(raw)
rows=result['entries']
with open(sys.argv[1],encoding='utf8') as f:
    pairs=[(a['word'],a['pos']) for a in (json.loads(x) for x in f if x.strip())]
assert pairs==[(x['source'],x['pos']) for x in rows]
for i,e in enumerate(rows):
    f=e['forms']
    assert all(v and v.isascii() for v in [e['lemma'],*f.values(),*e['derived'].values()]),i
    if e['pos']=='noun':
        assert f['Nominative.Singular']==e['lemma']
        for n in NUM:
            assert all(c+'.'+n in f for c in CASES)
            if n!='Singular': assert f['Ablative.'+n]==f['Dative.'+n]
        assert f['Accusative.Dual']==f['Nominative.Dual']
    if e['pos']=='verb': assert set(CELLS)<=f.keys()
assert subprocess.check_output(cmd+['--run'],input=result['program'].encode()).decode()==result['output']+'\n'
assert subprocess.run(cmd+['--play'],input=b'',stdout=subprocess.PIPE,check=True).stdout.isascii()

# Tiny independent dump: the lexical input is identical except for one
# observed present dental. No other rows are required to classify it.
def testverb(word,first):
    return entry(dict(word=word,pos='verb',forms=[dict(form=first,tags=['present','first-person','singular'])]))

sample=[testverb('pasti',w) for w in ('pasǫ','padǫ')]
assert len({e['lemma'] for e in sample})==1
assert len({e['forms']['First.Singular'] for e in sample})==2
assert len(grammar(sample)['diagnosticCells']['verb']['minimumQuestions'])==1
idx=reverse(sample)
for i,e in enumerate(sample):
    for tag,w in e['forms'].items(): assert (i,tag) in idx[w]
for prefix in ('','na','po','pri','popri'):
    for base in ('iti','jьti'):
        assert entry(dict(word=prefix+base,pos='verb'))['lemma']==prefix+'idti'
assert entry(dict(word='ěsti',pos='verb'))['lemma']=='jisti'
assert entry(dict(word='jakъ',pos='det'))['lemma']=='jakyj'
assert run('1 2 slozzi 3 ravno [ "da" piszi ] [ "nje" piszi ] jesli',Voice([]))=='da'
print(len(rows),'entries;',sum(len(e['forms']) for e in rows),'cells;',len(result['grammar']['homonyms']),'shared lemmas')
print(result['grammar']['diagnosticCells'])
