"""Puts everything on one clock: the voice leads, and each movement hangs on a spoken word. voice/words.json + raw/clips.json -> scenes/timeline.json"""
import json, os, re, textwrap
H=os.path.dirname(os.path.abspath(__file__))+'/../'; W=json.load(open(H+'voice/words.json')); C=json.load(open(H+'raw/clips.json')); FPS=30
# scene: (lines, quiet before the first word, quiet after the last, extra quiet before a line)
PLAN=[('house',['1a','1b','1c'],1.0,.95,{'1b':.4,'1c':.8}),('point',['2a','2b','2c'],.5,.75,{'2b':.4,'2c':1.0}),('run',['3a','3b','3c'],.9,.6,{'3b':.7,'3c':1.15}),
 ('rescue',['4a','4b','4c'],.4,1.5,{'4b':.55,'4c':.7}),('controls',['5a','5b','5c'],.6,1.3,{'5b':.55,'5c':.55}),('twins',['6a','6b','6c','6d'],.7,1.75,{'6b':.5,'6c':.6,'6d':.8}),
 ('gates',['7a','7b','7c'],.5,1.4,{'7b':1.0,'7c':.6}),('seal',['8a','8b','8c'],.55,1.2,{'8b':.7,'8c':.65}),('proof',['9a','9d','9b','9c'],.5,1.0,{'9d':1.0,'9b':.7,'9c':.8}),('you',['10a','10b'],.5,2.4,{'10b':3.2})]
GAP=.32; t=0; at0={}; scenes=[]
for name,ids,lead,tail,pre in PLAN:
    s=t; t+=lead
    for n,i in enumerate(ids): t+=(GAP if n else 0)+pre.get(i,0); at0[i]=t; t+=W[i]['dur']
    t+=tail; scenes.append({'id':name,'from':s,'to':t})
END=t; S={s['id']:s for s in scenes}
norm=lambda w: re.sub(r'[^a-z]','',w.lower())
def at(line,word,n=1):
    for w,x in W[line]['words']:
        if norm(w)==word:
            n-=1
            if not n: return at0[line]+x
    raise SystemExit(f'{line}: no word {word}')
end=lambda line: at0[line]+W[line]['dur']
plain=lambda l: ''.join(x[0] for x in l['s'])
def clip(name,anchors,cols,drop=None,marks={},upto=None):
    """rows of one window. anchors: (text in a log line, second of the film); between two anchors the log keeps its own rhythm"""
    L=[l for l in C[name] if not (drop and re.search(drop,plain(l)))]; ix=lambda s,frm=0: next(i for i,l in enumerate(L) if s in plain(l) and i>=frm); A=[]; k=0
    for s,f in anchors: k=ix(s,k); A.append((k,f))
    rows=[]
    for i,l in enumerate(L):
        if i<A[0][0]: f=A[0][1]
        elif i>=A[-1][0]: f=A[-1][1]+min(1.2,(l['t']-L[A[-1][0]]['t']))+.05*(i-A[-1][0])
        else:
            a=max(x for x in A if x[0]<=i); b=min(x for x in A if x[0]>i); T0,T1=L[a[0]]['t'],L[b[0]]['t']; u=(l['t']-T0)/(T1-T0) if T1>T0 else (i-a[0])/(b[0]-a[0]); f=a[1]+u*(b[1]-a[1])
        if upto and f>upto: break
        txt=plain(l); st=''.join((x[1] or ' ')[0]*len(x[0]) for x in l['s']); ind=min(8,len(txt)-len(txt.lstrip()))
        m=next(((c,f2) for q,(c,f2) in marks.items() if q in txt),None); pos=0; first=True
        for piece in textwrap.wrap(txt.strip(),cols-ind,subsequent_indent='  ',break_long_words=True,break_on_hyphens=False,drop_whitespace=True) or ['']:
            body=piece if first else piece[2:]; j=txt.index(body.split('  ')[0][:12],pos) if body else pos
            # colours, letter by letter
            sp=[]; q=j
            for ch in body:
                while q<len(txt) and txt[q]!=ch: q+=1
                c=st[q] if q<len(st) else ' '; q+=1
                if sp and sp[-1][1]==c: sp[-1][0]+=ch
                else: sp.append([ch,c])
            pos=q; rows.append({'at':round(f,3),'log':l['t'],'pad':ind+(0 if first else 2),'s':sp,**({'mark':m[0],'markAt':round(max(m[1],f),3)} if m else {})}); first=False
    return rows
out={}; keys=[]; shots=[]
def shot(view,a,b,z=(1,1.04),o='50% 60%',fade=.5,**k): shots.append({'view':view,'from':round(a,3),'to':round(b,3),'zoom':z,'origin':o,'fade':fade,**k}); return shots[-1]
ORDER=[3,0,6,5,1,7,2,4]; UP=[4,5,6,7,0,1,2,3]
def off(k,t0,t1,to=0): k+= [(t0+(t1-t0)*n/8,f'w{w}',to,.16) for n,w in enumerate(ORDER)]
def on(k,t0,t1,to=1): k+= [(t0+(t1-t0)*n/8,f'w{w}',to,.30) for n,w in enumerate(UP)]
A=lambda s: S[s]['from']; B=lambda s: S[s]['to']
# 1  the house goes dark
k=[]; l0,l1=.75,at('1a','house')+.1; on(k,l0,l1); r=at('1b','restarts'); off(k,r+.15,r+1.25); k+=[(r+1.5,'gone',1,.3),(r+1.2,'sky',.72,1.0)]
shot('hero',A('house'),B('house'),(1,1.05),'42% 55%',keys=k,start={'sky':1,'g':1,'w':0,'gone':0}); out['lit']=[round(l0+(l1-l0)*n/8+.05,3) for n in range(8)]; out['dark']=[round(r+.15+1.1*n/8,3) for n in range(8)]
# 2  drawing, house, house with its lights on
k=[(at('2a','drawing')-.1,'sky',1,.5),(at('2a','snapshot')-.2,'bg',1,.5)]; on(k,at('2b','keeps'),at('2b','on')+.1); k=[(t,g.replace('w','cw'),v,d) for t,g,v,d in k]+[(at('2b','keeps')-.1,'cg',1,.4)]
sw=at0['2c']-.55; shot('plan',A('point'),sw,(1,1.03),keys=k,start={'sky':.5}); shot('hero',sw,B('point'),(1,1.03),'40% 60%',keys=[],start={'sky':1,'g':1,'w':1,'gone':0})
out['point']={'git':at('2a','git'),'disk':at('2a','disk'),'virtax':at('2b','virtax'),'title':at0['2c']-.05,'machine':at('2c','machine'),'thinking':at('2c','thinking'),'only':at('2c','rolls')}
# 3+4  the real run
SKIP=r'\+ mch.*(bench|source)|gate \d|\+ mch.*(for gate|for open|for control)|REVIEWABLE|OPEN_CHECKED|ready to finish|recovery output|the same right code|control |stops: it|^\s+- '
gone=at('3b','gone')-.1; wake=at('4b','half'); lit=at('4b','lights'); graft=at('4c','code')
out['run']=clip('split',[('S0 after',A('run')+.5),('S1 after',at('3a','every')),('S2 after',end('3a')-.2),('restart_intake',at('3b','restarts')-.1),('S3 after',gone),('S6 after',at('3c','six')-.1),('68 of 68',at('3c','right')-.1),('[STALLED]',at('3c','nothing')-.3),('[SEARCHING]',A('rescue')+.1),('S3 rejected',end('4a')-.1),('for carry, from S2',wake),('GRAFT',graft),('diagnosis',at('4c','six')+.2),('finished: PASS',at('4c','twelve')-.05)],58,SKIP,
 {'S3 after':('r',gone),'68 of 68':('g',0),'for carry':('g',wake),'GRAFT':('g',graft),'finished: PASS':('g',0)})
def first(rows,s): return next(x['at'] for x in rows if s in ''.join(y[0] for y in x['s']))
R=out['run']; out['saves']=[{'n':n,'at':first(R,f'S{n} after'),'bad':n>2,'no':round(A('rescue')+.35+(6-n)*.28,3) if n>2 else None} for n in range(7)]; out['pick2']=at('4b','two')-.1; out['pick6']=at('4c','six')-.1; out['graft']=graft
k=[]; off(k,gone,gone+.8); k+=[(gone+1.1,'gone',1,.3),(gone+.7,'sky',.75,.8),(wake-.5,'gone',0,.3),(lit,'sky',1,.6)]; on(k,lit-.15,lit+.75)
shot('side',A('run'),B('rescue'),(1,1.05),'74% 55%',keys=k,start={'sky':1,'g':1,'w':1,'gone':0})
# 5  the same code with less
k=[(at('5b','disk')-.1,'bg',1,.4),(at('5c','whole')-.2,'cg',1,.4)]+[(at('5c','whole')+.02*0+n*.07,f'cw{w}',1,.3) for n,w in enumerate(UP)]
shot('three',A('controls'),B('controls'),(1,1.03),keys=k,start={'sky':.85}); out['controls']=[[at('5a','files'),at('5a','none')],[at('5b','disk'),at('5b','four')],[at('5c','whole'),at('5c','twelve')]]
# 6  the same moment, woken twice
cut=at0['6b']-.35; out['wrong']=clip('wrong',[('S0 after',A('twins')+.2),('S2 after',at0['6a']),('S3 after',at('6a','fine')-.2),('38 of 68',at('6a','thinking')),('[STALLED]',at('6a','wrong'))],58,None,{'S3 after':('g',0),'38 of 68':('r',at('6a','wrong'))},cut)
shot('side',A('twins'),cut,(1,1.03),'74% 60%',keys=[],start={'sky':1,'g':1,'w':1,'gone':0}); w0=at('6b','same')-.1
shot('split',cut,w0+1.45,(1,1),movie=[w0,1.34,40]); page=at0['6d']-.45; shot('twins',w0+1.45,page,(1,1.03),'50% 60%',fade=.3,keys=[],start={'sky':1,'ag':1,'au':1,'bg':1,'bu':1})
shot('split',page,B('twins'),(1.04,1.08),movie=[page-9,1.34,40],fade=.5,dim=.62); out['twins']={'old':at('6b','old')-.1,'new':at('6b','other')-.05,'bad':at('6c','wrong')-.05,'good':at('6c','right')-.05,'page':page,'machine':at('6d','machine'),'talk':at('6d','conversation')}
# 7  five lamps, then the painted house
fk=at0['7b']-.5; g0=at('7a','five')-.1; g1=end('7a')-.9; out['gates']=clip('gates',[('GRAFT',A('gates')+.4),('gate 1',g0),('gate 5',g1)],58,r'REVIEWABLE',{f'gate {n}':('g',0) for n in range(1,6)}); G=[first(out['gates'],f'gate {n}') for n in range(1,6)]; out['lamps']=G
shot('side',A('gates'),fk,(1,1.03),'74% 60%',keys=[(x,f'l{n}',1,.25) for n,x in enumerate(G)],start={'sky':1,'g':1,'w':1,'gone':0}); turn=at('7c','unseen')-.55; shot('fake',fk,B('gates'),(1,1),movie=[turn,2.6,78]); out['copy']=at('7a','each')+.1; out['fake']={'says':at('7b','printed')-.1,'zero':at('7c','zero')-.05}
# 8  the sealed answer
seal=at('8a','seal')-.1; says=at('8b','both')-.1; opens=at('8b','open')-.05
out['chal']=clip('chal',[('sealed what',at('8a','program')),('round 1  ',seal),('round 3  ',seal+.5),('round 1 of 3',end('8a')+.2),('diagnosis',says),('the seal opens',opens+.35),('found as planted',end('8b')-.35)],58,None,{'round 1  ':('w',seal),'diagnosis':('w',says),'the seal opens':('w',opens),'found as planted':('g',0)},at0['8c']-.25)
out['rounds']=clip('rounds',[('round  sealed',at0['8c']-.2),('  1 ',at0['8c']),('  2 ',at0['8c']+.35),('  3 ',at0['8c']+.7),('check a seal',end('8c')+.1)],58,None,{'  1 ':('g',0),'  2 ':('g',0),'  3 ':('g',0)})
out['seal']={'down':seal-.15,'up':opens,'swap':at0['8c']-.25}; shot('seal',A('seal'),B('seal'),(1,1.02),'75% 60%',keys=[],start={'sky':1,'g':1})
# 9  what is measured, and what is not
ten=at('9a','ten'); ev=at('9a','eleven')-.75; pl=at0['9b']-.5; fo=at0['9d']-.5; gt=at0['9c']-.45
out['tests']=clip('tests',[('T01',ten-.2),('T10',end('9a')-1.9),('selftest',end('9a')-1.6)],58,None,{'selftest':('g',0)}); out['proof']={'tally':ev,'forged':fo,'plan':pl,'git':gt,'enough':at('9c','git')-.1}
C['eleven']=C['eleven'][:22]   # the twelfth pair is the first failure again, run a second time
out['eleven']=clip('eleven',[('no save has both',ev+.35),('Git is as good',fo-1.45),('found',fo-1.3)],58,None,{'found:':('g',0)}); assert sum('found:' in ''.join(x[0] for x in r['s']) for r in out['eleven'])==11
out['forged']=clip('forged',[('33 journals',fo+.15),('two items',at('9d','forged')-.1),('finished a second',at('9d','caught')-.1),('every falsification',at('9d','caught')+.15)],58,None,{'2116 checks':('g',0),'every falsification':('g',0)}); assert sum('noticed in' in ''.join(x[0] for x in r['s'])+'' for r in out['forged'])<=17
nb=at('9b','nothing',2)-.1; out['natural']=clip('natural',[('run natural',pl+.2),('S1 after',at('9b','nothing')-.3),('5 of 5 pass',at('9b','five')-.1),('handed in',end('9b')*0+at('9b','unseen')-.2),('52 of 68',at('9b','fiftytwo')-.1),('T01 KEEP',at('9b','retry')-.1),('T04 KEEP',at('9b','fixed')+.1),('[NO_RECOVERY]',nb)],58,
 r'\+ mch|^\s+T0\d( \d|  +(src|It|hand|The)| stops)|T0[56]|code (1928|9c4e|b9a2|e065|a80c)|fresh|recovery output|paired|\d s  status|The intake runs|LIVE virtax|does not compile|diagnosis|^    - ',{'5 of 5 pass':('g',0),'code 1465f9b2':('r',0),'[STALLED]':('r',0),'[NO_RECOVERY]':('w',0)}); out['proof'].update({'pub':at('9b','five')-.1,'hid':at('9b','fiftytwo')-.1,'none':nb}); shot('side',A('proof'),gt,(1,1.05),'74% 60%',keys=[(pl,'l',0,.9),(nb,'sky',.78,.9)],start={'sky':1,'g':1,'w':1,'l':1,'gone':0}); shot('plan',gt,B('proof'),(1.52,1.60),'0% 52%',keys=[],start={'sky':1})
# 10  your turn
last=at0['10b']-1.5; tb=at('10a','type')
out['hand']=clip('hand',[('You are the agent',tb+1.0),('submit  ',tb+1.25),('S1 after',tb+2.0),('S2 after',tb+2.8),('S3 after',tb+3.7),('diagnosis',last-1.6)],58,r'^  run|gate \d|REVIEW|OPEN_CH|ready to|recovery|SEARCH|STALL|rejected before|KEEP|RESET|code [0-9a-f]{8}',{'S3 after':('r',0),'diagnosis':('w',0)},last)
typed=iter(['wrong 2','test','restart','submit'])
for r in out['hand']:
    if ''.join(x[0] for x in r['s']).startswith('you>'): r['s']=[['you> ','d'],[next(typed),'b']]; r['typed']=1
dk=first(out['hand'],'S3 after'); k=[]; off(k,dk,dk+.6); k+=[(dk+.9,'gone',1,.3)]; shot('side',A('you'),last,(1,1.04),'74% 60%',keys=k,start={'sky':1,'g':1,'w':1,'gone':0}); out['typed']=tb+.1
k=[]; l2=at('10b','keeps')-.05; on(k,l2,l2+.9); k+=[(l2+.2,f'l{n}',1,.4) for n in range(0)]+[(l2+.4+n*.12,f'l{n}',1,.3) for n in range(5)]+[(l2,'sky',1,1.0)]; shot('hero',last,END,(1,1.06),'42% 58%',keys=k,start={'sky':.55,'g':1,'w':0,'gone':0}); out['end']={'name':at0['10b']-.1,'line':at('10b','it')-.05}
# captions: word for word, one line, at most 48 letters
caps=[]
for _,ids,*_ in PLAN:
    for i in ids:
        ws=[(w,at0[i]+x) for w,x in W[i]['words']]; parts=[]; cur=[]
        for j,(w,x) in enumerate(ws):
            cur.append((w,x)); L_=len(' '.join(a for a,_ in cur)); rest=len(' '.join(a for a,_ in ws[j+1:])); nxt=len(ws[j+1][0]) if j+1<len(ws) else 0; brk=next((len(' '.join(a for a,_ in cur+ws[j+1:m+1])) for m in range(j+1,len(ws)) if ws[m][0][-1] in '.,:?'),L_+rest+1)
            if not rest or L_+1+nxt>48 or (w[-1] in '.:?' and L_>=14) or (w[-1]==',' and L_>=20 and brk>48): parts.append(cur); cur=[]
        for n,p in enumerate(parts): caps.append({'from':round(p[0][1]-.05,3),'to':round(parts[n+1][0][1]-.05 if n+1<len(parts) else end(i)+.35,3),'text':' '.join(a for a,_ in p)})
for a,b in zip(caps,caps[1:]): a['to']=min(a['to'],b['from'])
for s in shots: s['keys']=sorted([list(x) for x in s.get('keys',[])])
json.dump({'fps':FPS,'end':round(END,3),'scenes':scenes,'lines':{i:round(v,3) for i,v in at0.items()},'shots':shots,'captions':caps,'out':out},open(H+'scenes/timeline.json','w'),ensure_ascii=False,indent=1)
if __name__=='__main__':
    print('length',round(END,1),'s |',' '.join(f"{s['id']} {s['to']-s['from']:.1f}" for s in scenes)); print('longest caption',max(len(c['text']) for c in caps)); print('\n'.join(f"{c['from']:.1f} {c['text']}" for c in caps))
    for n in('run','wrong','gates','chal','rounds','tests','natural','hand'): print('==',n); print('\n'.join(f"{r['at']:.2f} {r.get('mark','.')} {' '*r['pad']}{''.join(x[0] for x in r['s'])}" for r in out[n]))
