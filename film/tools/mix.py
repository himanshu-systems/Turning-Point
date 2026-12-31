"""Voice, music and small sounds on one clock. Every note is computed here, so nothing in the sound belongs to anybody else.
mix.py <lines dir> <out.wav>"""
import json, os, sys, numpy as np, soundfile as sf
from scipy.signal import fftconvolve, butter, sosfilt, resample_poly
H=os.path.dirname(os.path.abspath(__file__))+'/../'; T=json.load(open(H+'scenes/timeline.json')); SR=48000; N=int(T['end']*SR); rng=np.random.default_rng(7); O=T['out']; S={s['id']:s for s in T['scenes']}
db=lambda x: 10**(x/20); hz=lambda m: 440*2**((m-69)/12)
def put(b,at,x,pan=0,g=1.0):
    i=int(at*SR)
    if i<0 or i>=len(b): return
    x=x[:len(b)-i]*g; b[i:i+len(x),0]+=x*np.cos((pan+1)*np.pi/4)*1.2; b[i:i+len(x),1]+=x*np.sin((pan+1)*np.pi/4)*1.2
def lp(x,f,o=2): return sosfilt(butter(o,f,fs=SR,output='sos'),x,axis=0)
def hp(x,f,o=2): return sosfilt(butter(o,f,'high',fs=SR,output='sos'),x,axis=0)
def felt(m,d=3.2,v=1.0):
    t=np.arange(int(d*SR))/SR; f=hz(m); x=sum((.9**n)*(1/n**1.7)*np.sin(2*np.pi*f*n*(1+.00035*n*n)*t+n)*np.exp(-t*(1.1+.55*n)*(f/220)**.35) for n in range(1,8)); a=1-np.exp(-t/.006)
    return (lp(x*a,900+2200*v)+.05*lp(rng.normal(size=len(t)),700)*np.exp(-t/.02))*v*.34*np.minimum(1,(d-t)/.25)
def bell(m,d=2.4,v=1.0):
    t=np.arange(int(d*SR))/SR; f=hz(m); return (np.sin(2*np.pi*f*t)*np.exp(-t*2.4)+.32*np.sin(2*np.pi*f*3.93*t)*np.exp(-t*8)+.12*np.sin(2*np.pi*f*9.1*t)*np.exp(-t*22))*(1-np.exp(-t/.002))*v*.2*np.minimum(1,(d-t)/.2)
def pad(ms,d,v=1.0,bright=1200):
    t=np.arange(int(d*SR))/SR; out=np.zeros((len(t),2)); env=np.minimum(1,t/1.3)*np.minimum(1,np.maximum(0,(d-t))/1.6)
    for m in ms:
        for c,de in((0,-.0021),(1,.0019)):
            f=hz(m)*(1+de+.0009*np.sin(2*np.pi*(.17+.05*c)*t+m)); p=2*np.pi*np.cumsum(f)/SR; out[:,c]+=sum(np.sin(n*p+m*c)/n**1.55 for n in range(1,7))
    return lp(out,bright)*env[:,None]*v*.05
def bass(m,d,v=1.0):
    t=np.arange(int(d*SR))/SR; f=hz(m); return (np.sin(2*np.pi*f*t)+.28*np.sin(4*np.pi*f*t)*np.exp(-t*2))*(1-np.exp(-t/.02))*np.exp(-t*.55)*np.minimum(1,(d-t)/.15)*.22*v
def brush(v=1.0,d=.16): t=np.arange(int(d*SR))/SR; return hp(lp(rng.normal(size=len(t)),7500),2600)*np.exp(-t/.045)*(1-np.exp(-t/.01))*.05*v
# --- music: a slow four in D, a small felt piano, a music box and a warm chord under it
BPM=80; BEAT=60/BPM; BAR=4*BEAT; mus=np.zeros((N+SR*4,2))
PROG=[(38,[62,66,69,73]),(47-12,[62,66,69,71]),(43,[59,62,66,69]),(45,[61,64,69,71]),(38,[62,66,69,76]),(42,[61,64,69,73]),(43,[59,62,66,71]),(45,[62,64,69,73])]
dark0,dark1=O['dark'][0],T['out']['point']['virtax']+.8; act=lambda s,t: S[s]['from']<=t<S[s]['to']; nb=int(T['end']/BAR)+1; MEL=[78,None,81,None,None,76,None,None, 74,None,None,78,None,None,None,None]
for b in range(nb):
    t=b*BAR; root,ch=PROG[b%8]; hush=dark0-.3<t+BAR*.5<dark1; full=S['run']['from']<=t<S['proof']['to']-3; end=t>=S['you']['to']-3.4
    if t>T['end']-1.5: break
    if hush:
        x=pad([38,45,50],BAR+1.6,.75,420); i=int(t*SR); mus[i:i+len(x)]+=x[:len(mus)-i]; continue
    x=pad(ch,BAR+1.6,1.0 if full else .85,1500 if full else 1100); i=int(t*SR); mus[i:i+len(x)]+=x[:len(mus)-i]; put(mus,t,bass(root,BAR*.98,.95 if full else .6))
    for k,n in enumerate([0,2,1,3,2,1,3,2] if full else [0,None,2,None,1,None,3,None]):
        if n is not None and not(end and k>2): put(mus,t+k*BEAT/2+rng.normal()*.004,felt(ch[n]+(12 if b%4==3 and k==6 else 0),2.6,.60+.18*(k==0)+rng.random()*.08),(n-1.5)*.22)
    if b%4 in(0,1) or not full:
        for k in range(8):
            m=MEL[(b%2)*8+k]
            if m and not end: put(mus,t+k*BEAT/2,bell(m,2.4,.34 if full else .5),.35)
    if full and b%2: [put(mus,t+(k*BEAT/2),brush(.9 if k%4==2 else .4),-.3+.1*k) for k in range(8)]
    if full and not b%2: [put(mus,t+k*BEAT,brush(.6),.2) for k in(1,3)]
# --- small sounds, in the same key
fx=np.zeros((N+SR*4,2))
def click(v=1.0,f=210): t=np.arange(int(.09*SR))/SR; return (np.sin(2*np.pi*f*t)*np.exp(-t/.016)+.5*lp(rng.normal(size=len(t)),3500)*np.exp(-t/.004))*v*.24
def whoosh(v=1.0,d=.7):
    n=int(d*SR); t=np.arange(n)/SR; x=rng.normal(size=n); a=lp(hp(x,250),1500)*np.sin(np.pi*t/d)**2; return a*v*.06
def thud(v=1.0): t=np.arange(int(.6*SR))/SR; return (np.sin(2*np.pi*(52*t+38*(1-np.exp(-t/.05))*.05*20))*np.exp(-t/.13)+.25*lp(rng.normal(size=len(t)),500)*np.exp(-t/.05))*v*.5
SCALE=[62,66,69,71,74,78,81,83]
def lightsoff(t0): [put(fx,x,click(.9,230-14*i),.1*(i%3-1)) for i,x in enumerate(t0)]
def lightson(t0,step,ms=SCALE): [put(fx,t0+i*step,bell(m,2.0,.62),.12*(i%3-1)) for i,m in enumerate(ms)]
K=[(s['view'],k) for s in T['shots'] for k in s.get('keys',[])]
offs=[k[0] for v,k in K if k[1].lstrip('c').startswith('w') and k[2]==0 and k[1][-1].isdigit()]; ons=sorted(k[0] for v,k in K if k[1].lstrip('c').startswith('w') and k[2]==1 and k[1][-1].isdigit())
for i in range(0,len(offs),8): lightsoff(sorted(offs[i:i+8]))
for i in range(0,len(ons),8): [put(fx,x,bell(m,2.0,.55),.12*(j%3-1)) for j,(x,m) in enumerate(zip(ons[i:i+8],SCALE))]
for i,x in enumerate(O['lamps']): put(fx,x,bell([74,78,81,83,86][i],2.2,.6),-.4+.2*i)
for k in(k for v,k in K if v=='hero' and k[1][0]=='l'): put(fx,k[0],bell(74+[0,4,7,9,12][int(k[1][1])],2.0,.4))
p=O['point']; [put(fx,x-.1,click(.5,320)) for x in(p['git'],p['disk'],p['virtax'],p['machine'],p['thinking'])]
for s in T['scenes']:
    if s['id'] in('run','twins','gates','seal','proof','you'): put(fx,s['from']+.02,whoosh(.9))
for x in(O['twins']['page'],O['proof']['tally'],O['proof']['plan'],O['proof']['git'],T['shots'][-1]['from']-.1): put(fx,x,whoosh(.9))
[put(fx,x[1],click(.8,160 if i<2 else 300)) for i,x in enumerate(O['controls'])]
[put(fx,O['twins']['bad']+.17*i,click(.6,170)) for i in range(5)]; [put(fx,O['twins']['good']+.17*i,bell([74,76,78,81,83][i],1.2,.4)) for i in range(5)]
sp=next(s for s in T['shots'] if s.get('movie') and s['view']=='split'); put(fx,sp['movie'][0],whoosh(1.2,1.3)); fk=next(s for s in T['shots'] if s['view']=='fake'); put(fx,fk['movie'][0],whoosh(1.3,2.4)); put(fx,O['fake']['zero'],thud(.45))
q=O['seal']; put(fx,q['down']+.6,thud(.9)); put(fx,q['up'],whoosh(1.4,1.0)); put(fx,O['pick2'],click(.5,300)); put(fx,O['pick6'],click(.5,300)); put(fx,O['graft']+.9,bell(78,1.6,.5))
[put(fx,O['typed']+i*.075,click(.32,520)) for i in range(8)]
for r in O['hand']:
    if r.get('typed'): [put(fx,r['at']+i*.05,click(.25,520)) for i in range(len(r['s'][-1][0]))]
# --- a small room for music and sounds
n=int(2.2*SR); ir=lp(rng.normal(size=(n,2)),4200)*np.exp(-np.arange(n)/SR/.55)[:,None]; ir/=np.sqrt((ir**2).sum(0))
wet=lambda x,a: x+a*np.stack([fftconvolve(x[:,c],ir[:,c])[:len(x)] for c in(0,1)],1)
mus=wet(mus,.30)[:N]; fx=wet(fx,.22)[:N]
# --- voice
v=np.zeros(N+SR*2); say=np.zeros(N+SR*2,bool)
for i,at in T['lines'].items():
    x,r=sf.read(f'{sys.argv[1]}/{i}.wav'); x=resample_poly(x,SR//1000,r//1000) if r!=SR else x; j=int(at*SR); v[j:j+len(x)]+=x; say[max(0,j-int(.12*SR)):j+len(x)+int(.10*SR)]=True
v=hp(v,75)[:N]; say=say[:N]; rms=lambda x: np.sqrt((x**2).mean()); v*=db(-19)/rms(v[say]); lev=np.abs(v); 
env=lp(say.astype(float),2.6,1); env=np.clip(env,0,1)      # 1 while somebody speaks
loud=rms(mus[int(S['run']['from']*SR):int(S['proof']['from']*SR)]); mus*=(db(-19-8)/loud)*(1-env*(1-db(-8)))[:,None]
f=np.ones(N); a=int(1.2*SR); f[:a]=np.linspace(.15,1,a); z=int(1.6*SR); f[-z:]=np.linspace(1,0,z)**1.5
out=(mus+fx*.62)*f[:,None]+v[:,None]; print('voice',round(20*np.log10(rms(v[say])),1),'music under voice',round(20*np.log10(rms(mus[say])),1),'music alone',round(20*np.log10(rms(mus[~say])),1),'peak',round(20*np.log10(np.abs(out).max()),1),'dB')
sf.write(sys.argv[2],out.astype(np.float32),SR,subtype='FLOAT')
