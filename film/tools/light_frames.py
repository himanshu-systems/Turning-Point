"""Mixes the lights of every still for every frame that needs them. scenes/timeline.json + raw/<view>/layers.npz -> raw/pub/light/*.jpg, scenes/light.json"""
import json, os, sys, hashlib, multiprocessing as mp
sys.path.insert(0,os.path.dirname(os.path.abspath(__file__))); from lights import *
H=os.path.dirname(os.path.abspath(__file__))+'/../'; T=json.load(open(H+'scenes/timeline.json')); FPS=T['fps']; OUT=H+'raw/pub/light/'; ROUGH=os.environ.get('ROUGH')   # ROUGH=1: small test pictures where a view is not rendered yet
def where(v): return next((d for d in [H+'raw/'+v]+([H+'raw/t-'+v,H+'raw/t-'+v.replace('-gone','')] if ROUGH else []) if os.path.exists(d+'/layers.npz')),None)
names={'side':['g','sky']+[f'w{i}' for i in range(8)]+[f'l{i}' for i in range(5)],'plan':['bg','cg','sky']+[f'cw{i}' for i in range(8)],'twins':['ag','au','bg','bu','sky'],'seal':['g','sky']}; names['hero']=names['side']; names['three']=names['plan']
ease=lambda u: u*u*(3-2*u)
def state(s,t):
    st={}
    for g in names[s['view']]+['gone']:
        fam=g.rstrip('0123456789'); v=s['start'].get(g,s['start'].get(fam,0))
        for t0,k,to,d in s['keys']:
            if k in(g,fam) and t>t0: v=v+(to-v)*ease(min(1,(t-t0)/d))
        st[g]=round(v*48)/48
    return st
def jobs():
    want={}; frames={}
    for n,s in enumerate(T['shots']):
        if 'keys' not in s or s.get('movie'): continue
        nxt=T['shots'][n+1]['fade'] if n+1<len(T['shots']) else 0; frames[n]={}
        for f in range(max(0,int((s['from']-s['fade']/2)*FPS)-1),int((s['to']+nxt/2)*FPS)+2):
            st=state(s,f/FPS); name=s['view']+'-'+hashlib.sha1(json.dumps([s['view'],st],sort_keys=True).encode()).hexdigest()[:10]; frames[n][f]=name; want.setdefault(s['view'],{})[name]=st
    return want,frames
def mix(a):
    view,todo=a; a_,b_=where(view),where(view+'-gone'); b_=b_ if b_ is None or ('/t-' in a_)==('/t-' in b_) else H+'raw/t-'+view+'-gone'; a_=a_ if b_ is None or ('/t-' in a_)==('/t-' in b_) else H+'raw/t-'+view; L=load(a_); G=load(b_) if any(s['gone'] for s in todo.values()) else None
    for name,st in todo.items():
        gone=st.pop('gone'); x=add(L,**st) if gone<1 else 0
        if gone: y=add(G,**st); x=(x*(1-gone) if gone<1 else 0)+y*gone
        save(develop(x),OUT+name+'.jpg')
    return view,len(todo)
if __name__=='__main__':
    want,frames=jobs(); have=[v for v in want if where(v) and (v not in('hero','side') or where(v+'-gone'))]; W=[]
    for v in have:
        todo=[(n,s) for n,s in want[v].items() if '--all' in sys.argv or not os.path.exists(OUT+n+'.jpg')]
        for i in range(0,len(todo),70): W.append((v,dict(todo[i:i+70])))
    json.dump({'frames':frames},open(H+'scenes/light.json','w')); print({v:len(x) for v,x in want.items()},'ready:',have)
    if W:
        with mp.Pool(int(os.environ.get('JOBS','3')),maxtasksperchild=1) as p:
            for r in p.imap_unordered(mix,W,chunksize=1): print(r,flush=True)
    if where('box'):
        B=load(where('box')); a=B['alpha']; a=a.reshape(a.shape[0],a.shape[1],1); c=add(B,sky=1); c=np.where(a>.02,c/np.maximum(a,.02),0); Image.fromarray((np.clip(np.dstack([develop(c),a]),0,1)*255+.5).astype(np.uint8),'RGBA').save(H+'raw/pub/box.png')
    keep={n for v in want.values() for n in v}; [os.remove(OUT+f) for f in os.listdir(OUT) if f[:-4] not in keep]
