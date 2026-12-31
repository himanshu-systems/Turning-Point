"""srt.py <out.srt>: the captions, from the measured time of every word"""
import sys; from edit import *; import textwrap
w=json.load(open(H+'/voice/words.json')); C=[]
for k,t in SAY.items():
    W_=w[k]['words']; end=t+w[k]['dur']; cur=[]
    def flush(until):
        if cur: C.append([cur[0][1],until,' '.join(x for x,_ in cur)])
    for j,(x,a) in enumerate(W_):
        cur.append((x,t+a)); nxt=t+W_[j+1][1] if j+1<len(W_) else end; L=len(' '.join(y for y,_ in cur)); rest=len(' '.join(y for y,_ in W_[j+1:]))
        if j+1==len(W_) or (x[-1] in '.?!:' and L>=16 and rest>=10) or (L>=42 and x[-1]==',' and rest>=12) or L>=74: flush(nxt); cur=[]
for i in range(len(C)):
    lim=C[i+1][0]-.04 if i+1<len(C) else T-.1; C[i][1]=min(lim,max(C[i][1]+.25,C[i][0]+1.0))
def f(s): m=round(s*1000); return f'{m//3600000:02d}:{m//60000%60:02d}:{m//1000%60:02d},{m%1000:03d}'
open(sys.argv[1],'w').write('\n'.join(f"{i+1}\n{f(a)} --> {f(b)}\n"+'\n'.join(textwrap.wrap(x,42))+'\n' for i,(a,b,x) in enumerate(C)))
print(len(C),'captions; longest',max(len(c[2]) for c in C),'fastest',round(max(len(c[2])/(c[1]-c[0]) for c in C),1),'chars/s; lines',max(len(textwrap.wrap(c[2],42)) for c in C))
