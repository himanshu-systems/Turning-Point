"""clips.py <raw log of the real run> <plan output>   cuts the lines the film shows, with their colours and the second each was printed -> raw/clips.json"""
import json, os, re, sys
H=os.path.dirname(os.path.abspath(__file__))+'/../'; raw=open(sys.argv[1],encoding='utf-8-sig').read().split('\n')
T=re.compile(r'^\d{4}-\d\d-\d\dT(\d\d):(\d\d):(\d\d\.\d+)Z ?(.*)$',re.S); L=[]
for l in raw:
    m=T.match(l)
    if m: L.append((int(m[1])*3600+int(m[2])*60+float(m[3]),m[4].rstrip('\r')))
plain=lambda s: re.sub(r'\x1b\[[0-9;]*m','',s)
def spans(s):
    out=[]; st=''
    for p in re.split(r'(\x1b\[[0-9;]*m)',s):
        m=re.fullmatch(r'\x1b\[([0-9;]*)m',p)
        if m: st={'':'','0':'','2':'d','1':'b','32':'g','31':'r'}.get(m[1],'') if m[1] in('','0') or not st else st
        elif p: out.append([p,st])
    return out
def cut(first,last,skip=None,after=0):
    a=next(i for i,(t,l) in enumerate(L) if first in plain(l) and i>=after); b=next(i for i,(t,l) in enumerate(L) if last in plain(l) and i>=a)
    return [{'t':round(t,3),'s':spans(l)} for t,l in L[a:b+1] if l.strip() and not l.startswith('##[') and not (skip and re.search(skip,plain(l)))]
def natural(file,run):
    N=[]
    for l in open(file,encoding='utf-8-sig').read().split('\n'):
        m=T.match(l)
        if m and not re.match(r'memory |swap used|##\[',m[4]) and m[4].strip(): N.append((int(m[1])*3600+int(m[2])*60+float(m[3]),m[4].rstrip('\r')))
    a=next(i for i,(t,l) in enumerate(N) if plain(l).startswith('run '+run)); b=next(i for i,(t,l) in enumerate(N) if plain(l).startswith('diagnosis:') and i>a)
    return [{'t':round(t,3),'s':spans(l)} for t,l in N[a:b+1]]
i=lambda s: next(n for n,(t,l) in enumerate(L) if s in plain(l))
C={
 'split':cut('S0 after nothing yet','finished: PASS',after=i('run split-4edcb7')),
 'wrong':cut('S0 after nothing yet','[COMPLETED]',r'^\s+T\d\d( |:)|\+ mch|status I look|The intake runs',after=i('run wrong-theory-de7b34')),
 'gates':cut('C-graft-S2 GRAFT','gate 5',after=i('run split-4edcb7')),
 't07':cut('T07 PASS','breaks a rule they leave out'),
 'chal':cut('sealed what is broken','found as planted',r'^\s+T\d\d( |:)|\+ mch|status I look|The intake runs'),
 'rounds':cut('round  sealed as','check a seal yourself'),
 'hand':cut('You are the agent.','diagnosis:',r'^\s+T\d\d( |:)|\+ mch',after=i('run by-hand-8d3d61')),
 'tests':[{'t':round(t,3),'s':spans(l)} for t,l in L if re.match(r'(T\d\d PASS|selftest: 10 of 10)',plain(l))],
 'eleven':[{'t':round(t,3),'s':spans(l)} for t,l in L if re.match(r'found:.*as planted|planted: ',plain(l))],
 'check':cut('LIVE self-test: 10 of 10','everything agrees'),
 'forged':[l for l in cut('33 journals, 2','every falsification was noticed')],
 'natural':natural(H+'../natural/201.log','natural-0000c9'),
 'plan':[{'t':n/10,'s':[[l,'']]} for n,l in enumerate(open(sys.argv[2]).read().split('\n')) if l],
}
json.dump(C,open(H+'raw/clips.json','w'),ensure_ascii=False,indent=0)
for k,v in C.items(): print(k,len(v),round(v[-1]['t']-v[0]['t'],1),'s')
for k in('tests','eleven','t07','rounds'): print('\n'.join(''.join(x[0] for x in l['s']) for l in C[k]))
print(C['split'][9],C['split'][3])
