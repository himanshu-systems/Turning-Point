"""The music and the sounds of the film, made here from nothing but arithmetic. music.py -> music.wav, work/sound/sound.wav (48 kHz, stereo)"""
import numpy as np, sys, os
from scipy.signal import butter, sosfilt, fftconvolve
sys.path.insert(0,os.path.dirname(os.path.abspath(__file__))+'/..'); from edit import *
SR=48000; N=int(T*SR); rng=np.random.default_rng(7); t_=lambda n: np.arange(n)/SR
def filt(x,kind,f,o=2): return sosfilt(butter(o,np.array(f)/(SR/2),kind,output='sos'),x,axis=0)
def put(b,x,at,g=1.,pan=0.):
    i=int(at*SR); x=x if x.ndim==2 else np.stack([x*np.cos((pan+1)*np.pi/4),x*np.sin((pan+1)*np.pi/4)],1)*1.414; n=min(len(x),len(b)-i)
    if i>=0 and n>0: b[i:i+n]+=g*x[:n]
def env(n,a,d,r=None): e=np.minimum(1,t_(n)/max(a,1e-4))*np.exp(-t_(n)/d); return e
hz=lambda m: 440*2**((m-69)/12)
def room(sec,dark,seed):
    r=np.random.default_rng(seed); n=int(sec*SR); x=r.normal(size=(n,2))*np.exp(-t_(n)*6.9/sec)[:,None]; x=filt(x,'low',dark); x=filt(x,'high',180); x[:int(.012*SR)]=0; return x/np.sqrt((x**2).sum(0))
HALL=room(4.2,4200,1); PLATE=room(1.6,7000,2)
wet=lambda x,ir: fftconvolve(x,ir,axes=0)[:len(x)]
# ---- the harmony: one bar is 3 s, a pulse of 80; D minor that opens to F and ends on D without a third
BAR=3.0
CH={'Dm':(38,[50,57,60,65,69]),'Bb':(34,[50,53,58,62,69]),'Gm':(31,[50,55,58,62,65]),'F':(29,[48,53,57,60,67]),'A':(33,[49,52,57,61,64]),'C':(36,[48,52,55,60,67]),'D':(38,[50,57,62,64,69]),'Dn':(38,[45,50,57,62])}
PLAN=[(0,'Dm',12),(12,'Dm',3),(15,'Bb',3),(18,'Gm',3),(21,'Dm',3),(24,'Bb',3),(27,'Dm',3),(30,'Gm',3),(33,'Bb',3),(36,'Dm',4.4),  # the restart: silence after it
 (45,'Gm',3),(48,'Bb',3),(51,'Dm',3),(54,'Gm',3),(57,'Bb',3),(60,'Dm',3),(63,'Gm',3),(66,'Bb',3),(69,'F',3),(72,'C',3),(75,'Dm',3),(78,'Bb',3),(81,'F',3),(84,'Bb',3),(87,'F',3),(90,'C',3),(93,'Bb',3),(96,'F',3),(99,'Dm',3),(102,'Bb',3),(105,'C',3),
 (108,'Dm',3),(111,'Gm',3),(114,'Bb',3),(117,'Dm',3),(120,'Gm',3),(123,'Dm',3),(126,'Bb',3),(129,'Gm',3),(132,'Dm',3),(135,'F',3),(138,'Bb',3),(141,'F',3),(144,'C',3),(147,'Bb',3),(150,'F',3),(153,'Dm',3),(156,'Bb',3),(159,'C',4),(163.5,'Dm',4.6),(168.1,'Bb',2.4),(170.5,'F',3.2),(173.7,'D',6.3)]
pad=np.zeros((N,2)); bass=np.zeros((N,2)); pl=np.zeros((N,2)); beat=np.zeros((N,2))
def voice(m,sec,seed):
    n=int(sec*SR); r=np.random.default_rng(seed); o=np.zeros((n,2)); t=t_(n)
    for k in range(5):
        f=hz(m)*2**((k-2)*4.2/1200)*(1+.0009*np.sin(2*np.pi*(.11+.07*k)*t+r.uniform(0,6))); ph=2*np.pi*np.cumsum(f)/SR+r.uniform(0,6); s=sum(np.sin(h*ph)/h**1.55 for h in range(1,9)); p=(k-2)/2.4; o+=np.stack([s*(1-p),s*(1+p)],1)*.5
    return o
for i,(a,c,d) in enumerate(PLAN):
    lo,ns=CH[c]; n=int((d+1.6)*SR); e=np.minimum(1,t_(n)/1.1)*np.clip((d+1.6-t_(n))/1.6,0,1); 
    if a==36: e=np.minimum(1,t_(n)/1.1)*np.clip((d-t_(n))/.05,0,1)
    v=sum(voice(m,d+1.6,i*10+j)*(.9 if j<3 else .5) for j,m in enumerate(ns)); put(pad,v*(e**1.4)[:,None],a,.05)
    n=int(d*SR); s=np.sin(2*np.pi*hz(lo)*t_(n))+.28*np.sin(4*np.pi*hz(lo)*t_(n))+.1*np.sin(6*np.pi*hz(lo)*t_(n)); put(bass,np.tanh(1.3*s)*np.minimum(1,t_(n)/.04)*np.clip((d-t_(n))/.12,0,1)*(.55+.45*np.exp(-t_(n)/1.2)),a,.12)
def pluck(m,g=1.):
    n=int(1.8*SR); f=hz(m); t=t_(n); x=np.sin(2*np.pi*f*t+2.1*np.exp(-t/.07)*np.sin(2*np.pi*f*2.001*t))*np.exp(-t/.42)+.22*np.sin(2*np.pi*f*3.0*t)*np.exp(-t/.10); return x*np.minimum(1,t/.003)*g
chord=lambda t: next((c for a,c,d in reversed(PLAN) if a<=t<a+d),None)
PAT=[0,2,4,1,3,2,4,3]; STEP=.375
for k in range(int(T/STEP)):
    t=k*STEP; c=chord(t+.01); on=(15<=t<39.6) or (45<=t<70) or (72<=t<83) or (84<=t<126) or (138<=t<162.5)
    if not c or not on: continue
    q=CH[c][1]; m=q[PAT[k%8]%len(q)]+(12 if k%16 in(6,13) else 0); dens=.55 if t<45 else .8
    if k%2 and rng.random()>dens: continue
    put(pl,pluck(m,.5+.5*(k%4==0)),t+rng.normal(0,.003),.055,pan=.45*np.sin(k*1.7))
def thump(): n=int(.42*SR); t=t_(n); return np.sin(2*np.pi*(46*t+34*.045*(1-np.exp(-t/.045))))*np.exp(-t/.13)
def tick(b): n=int(.09*SR); return filt(rng.normal(size=n),'band',(5200,11000))*np.exp(-t_(n)/(.018 if b else .010))
for k in range(int(T/.75)):
    t=k*.75
    if (28.5<=t<39.6) or (45<=t<69.7) or (84<=t<126) or (138<=t<162.5):
        if k%2==0: put(beat,thump(),t,.16)
        put(beat,tick(0),t+.375,.020,pan=.3); 
        if k%4==3: put(beat,tick(1),t+.5625,.014,pan=-.35)
dl=np.zeros_like(pl); 
for j in range(1,5): s=int(j*.5625*SR); dl[s:]+=np.roll(pl,j%2,axis=1)[:-s]*(.42**j)
pad=filt(pad,'low',1500); swell=np.interp(np.arange(N)/SR,[0,3,11,16,28,39.9,40.4,44.9,46,70,73,83,100,126,130,138,150,162,164,168,171,174,177,180],[.5,1.,.7,.55,.6,.8,.0,.0,.6,.7,1.,.7,.8,.65,.85,.75,.8,.8,.75,.9,1.25,1.3,.9,0])
mus=(pad+.55*wet(pad,HALL))*swell[:,None]+(pl+dl*.8+.5*wet(pl+dl,HALL))+bass*np.clip(swell*1.1,0,1.1)[:,None]+beat+.2*wet(beat,PLATE)
mus=filt(mus,'high',28); mus[int(40.2*SR):int(46.2*SR)]*=np.interp(np.arange(int(46.2*SR)-int(40.2*SR))/SR,[0,.25,5.1,6.],[1,0,0,1])[:,None]; mus*=np.interp(np.arange(N)/SR,[0,.01,177.6,179.9],[0,1,1,0])[:,None]
# ---- the sounds
fx=np.zeros((N,2))
def boom(f0=38,l=2.2,hard=1.): n=int(l*SR); t=t_(n); x=np.sin(2*np.pi*(f0*t+f0*1.6*.07*(1-np.exp(-t/.07))))*np.exp(-t/(l*.27)); return x+hard*.22*filt(rng.normal(size=n),'low',900)*np.exp(-t/.05)
def metal(base,l=2.6,g=1.):
    n=int(l*SR); t=t_(n); r=np.random.default_rng(int(base)); o=np.zeros((n,2))
    for k,ra in enumerate([1,1.483,2.09,2.77,3.61,4.53,5.4,6.83]): f=base*ra*(1+r.normal(0,.004)); a=np.exp(-t/(l*.33/(1+.45*k)))/(1+.5*k); p=r.uniform(-.7,.7); s=np.sin(2*np.pi*f*t+r.uniform(0,6))*a; o+=np.stack([s*(1-p),s*(1+p)],1)*.5
    return o*np.minimum(1,t/.002)[:,None]*g
def whoosh(l,lo,hi,peak=.6):
    n=int(l*SR); x=rng.normal(size=(n,2)); t=t_(n)/l; e=np.where(t<peak,(t/peak)**2.2,((1-t)/(1-peak))**1.6); o=np.zeros((n,2)); K=10
    for k in range(K):
        a,b=k*n//K,(k+1)*n//K; m=(k+.5)/K; f=lo*(hi/lo)**(np.sin(np.pi*min(1,m/peak/2+.0)) if m<peak else 1-.6*(m-peak)/(1-peak)); s=filt(x,'band',(f*.6,min(f*1.7,20000)),1); w=np.interp(np.arange(n),[a-n/K/1.,(a+b)/2,b+n/K/1.],[0,1,0]); o+=s*w[:,None]
    return o*e[:,None]
def chips(l,rate,lo=2600,hi=9500,rise=False):
    n=int(l*SR); o=np.zeros((n,2)); K=int(l*rate)
    for _ in range(K):
        u=rng.random()**(1.7 if not rise else .6); a=int(u*(n-3000)); f=np.exp(rng.uniform(np.log(lo),np.log(hi))); m=int(rng.uniform(.006,.05)*SR); m=min(m,n-a); s=np.sin(2*np.pi*f*t_(m)+rng.uniform(0,6))*np.exp(-t_(m)/(m/SR/4))*rng.uniform(.1,1)**2; p=rng.uniform(-.9,.9); o[a:a+m]+=np.stack([s*(1-p),s*(1+p)],1)*.5
    return o
key_=lambda s: (lambda n,r: (filt(r.normal(size=n),'band',(1500,5200))*np.exp(-t_(n)/.006)+.5*np.sin(2*np.pi*(180+30*r.random())*t_(n))*np.exp(-t_(n)/.012)))(int(.05*SR),np.random.default_rng(s))
put(fx,whoosh(1.5,90,900,.86),.05,.50); put(fx,boom(36,2.6),1.28,.62); put(fx,metal(118,3.4),1.28,.10)                       # the figure arrives with its weight
put(fx,whoosh(1.9,500,5200,.35),3.05,.30); put(fx,chips(2.6,300),3.05,.11); put(fx,boom(44,1.6,.4),3.12,.30)                       # and breaks up
put(fx,metal(392,3.4),4.15,.030); put(fx,whoosh(2.6,120,500,.5),4.0,.16)                                                              # the question lights
put(fx,whoosh(1.7,200,1500,.75),6.5,.20); put(fx,metal(660,1.8),9.2,.030); put(fx,boom(60,.7,.3),10.98,.22)                           # one delivery comes to rest; the cut
B=THREE['b'][0]; put(fx,whoosh(1.2,150,900,.7),B-.35,.18); put(fx,boom(41,2.),B+.1,.26); put(fx,metal(210,1.6),B+2.45,.035); put(fx,whoosh(1.5,250,1500,.5),B+2.2,.10)
EIGHT=[0,2,3,7,8,10,12,15]
def eight(at,step,g,up=True):   # the eight deliveries: eight notes, wherever they are seen to be there
    for i in range(8): put(fx,metal(523*2**(EIGHT[i if up else 7-i]/12),1.3),at+step*i,g,pan=-.5+i/7)
eight(12.95,.13,.013); eight(39.75,.085,.014,False); eight(86.8,.12,.018); put(fx,metal(660,2.2),97.75,.035); eight(B+4.25,.165,.017)
put(fx,whoosh(1.8,300,2100,.6),B+5.8,.17); put(fx,boom(50,1.6,1.2),B+7.62,.52); put(fx,metal(147,2.4),B+7.62,.075)                    # the program goes in
C=THREE['c'][0]; put(fx,whoosh(1.1,150,900,.7),C-.3,.16); put(fx,whoosh(1.3,200,1800,.45),C+2.7,.22); put(fx,metal(165,2.),C+3.35,.045)
for i in range(5): put(fx,metal(700+70*i,.7),C+5.95+.13*i,.020)
put(fx,metal(1046,1.6),C+7.85,.034)
D=THREE['d'][0]; put(fx,whoosh(1.6,120,600,.6),D-.6,.18); put(fx,metal(392,3.),D+.1,.028); put(fx,whoosh(3.4,2500,350,.8),D+2.6,.26); put(fx,chips(3.2,260,rise=True),D+3.0,.10); put(fx,boom(37,3.),D+6.2,.55); put(fx,metal(147,4.),D+6.2,.085); put(fx,metal(660,2.),D+6.9,.030)
Eo=THREE['e'][0]; put(fx,whoosh(1.4,120,1000,.8),Eo-.5,.30); put(fx,boom(36.7,4.2),Eo+.85,.60); put(fx,metal(147,5.),Eo+.85,.09)
put(fx,boom(33,2.2,.2),40.45,.42)                                                                                                    # the queue is gone, and the music with it
if os.path.exists(WORK+'/keys.json'):
    for i,(t,k) in enumerate(json.load(open(WORK+'/keys.json'))): put(fx,key_(i),t,.11 if k=='c' else .17 if k=='enter' else .13,pan=-.15+.1*(i%3))
fx=fx+.35*wet(fx,HALL)*1.; import soundfile as sf
print('music',np.abs(mus).max(),'sound',np.abs(fx).max()); sf.write(WORK+'/sound/music.wav',(mus/np.abs(mus).max()*.8).astype(np.float32),SR); sf.write(WORK+'/sound/sound.wav',(fx/np.abs(fx).max()*.8).astype(np.float32),SR); json.dump(dict(m=float(np.abs(mus).max()),f=float(np.abs(fx).max())),open(WORK+'/sound/peaks.json','w'))
