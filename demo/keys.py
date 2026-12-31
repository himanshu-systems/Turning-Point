"""keys.json: when a key was really pressed in the recordings, on the clock of the film"""
import json,re,numpy as np; from cut import SCENES; from edit import WORK
d=WORK+'/take/'; b=open(d+'left.log','rb').read(); i=b.index(b'\n')+1; t=-2.4521569;   # the log of the terminal began that much before the film
K=[]
for l in open(d+'left.timing'):
    a,n=l.split(); t+=float(a); s=b[i:i+int(n)]; i+=int(n); q=re.sub(rb'\x1b\[[0-9;?]*[a-zA-Z]',b'',s)
    if len(q)==1 and 32<=q[0]<127: K.append((t,'c'))
begin=float(open(d+'marks').readline().split()[0])
for l in open(d+'marks'):
    a=l.split(' ',2)
    if a[1]=='enter': K.append((float(a[0])-begin,'enter'))
x=np.load(WORK+'/clips/chk/idx.npy'); C=[(f/30,'c') for f in range(1,len(x)) if x[f]!=x[f-1] and f/30<3.5]+[(3.95,'enter')]
out=[]
for sc in SCENES:
    if sc['src'] not in('take','chk'): continue
    P=sc['P']
    for j,p in enumerate(P):
        if len(p)>2: continue
        e=P[j+1][0] if j+1<len(P) else sc['t'][1]
        for k,w in (K if sc['src']=='take' else C):
            u=p[0]+k-p[1]
            if p[0]<=u<e: out.append((round(u,3),w))
out.sort(); json.dump(out,open(WORK+'/keys.json','w')); print(len(out),out[:3],[u for u,w in out if w=='enter'])
