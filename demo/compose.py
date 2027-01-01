"""compose.py <from> <to> <out.mp4> [scale]     frames from..to of the film without sound: the 3D shots, and the recordings on the 3D display"""
import sys,os,subprocess,functools,numpy as np,cv2
from PIL import Image,ImageDraw,ImageFont
from edit import *; from cut import *
cv2.setNumThreads(1); W,HT,FPS=1920,1080,30; RW,RH=2560,1440; FN=H+'/three/fonts/'
EM=np.array([0x97,0xdc,0x3d],np.float32)
def ease(k): k=min(1,max(0,k)); return k*k*k*(k*(6*k-15)+10)
MATCH=json.load(open(WORK+'/match.json')) if os.path.exists(WORK+'/match.json') else dict(x=2111,y=313,w=1194)
def cam(C,t):
    K=[(c[0],MATCH['x'],MATCH['y'],MATCH['w']) if c[1]=='match' else c for c in C]
    if t<=K[0][0]: return K[0][1:]
    # a smooth path through the points: monotone cubic (no overshoot), width in logarithm
    ts=[k[0] for k in K]; i=max(j for j in range(len(K)) if ts[j]<=t); 
    if i>=len(K)-1: return K[-1][1:]
    out=[]
    for d in (1,2,3):
        v=[np.log(k[d]) if d==3 else k[d] for k in K]; s=[(v[j+1]-v[j])/(ts[j+1]-ts[j]) for j in range(len(v)-1)]; m=[0.]+[0. if s[j-1]*s[j]<=0 else 2*s[j-1]*s[j]/(s[j-1]+s[j]) for j in range(1,len(s))]+[0. if len(s)<2 else s[-1]*.5]
        h=ts[i+1]-ts[i]; u=(t-ts[i])/h; y=(2*u**3-3*u*u+1)*v[i]+(u**3-2*u*u+u)*h*m[i]+(-2*u**3+3*u*u)*v[i+1]+(u**3-u*u)*h*m[i+1]; out.append(float(np.exp(y) if d==3 else y))
    return tuple(out)
def push(t): return 1+.045*ease((t-8.5)/4.1)*(1-ease((t-12.5)/2.2)) if t<15 else 1.   # one slow push on receipt 05, through the cut from the drawn row to the live one
@functools.lru_cache(8)
def idx(s): return np.load(f'{WORK}/clips/{s}/idx.npy')
@functools.lru_cache(3)
def pic(s,k): 
    a=cv2.imread(f'{WORK}/clips/{s}/{k:05d}.png'); g=cv2.GaussianBlur(cv2.resize(a,(640,360),interpolation=cv2.INTER_AREA),(0,0),5); return cv2.addWeighted(a,1.,cv2.resize(g,(RW,RH)),.22,0)   # the light of a real screen spills a little
@functools.lru_cache(1)
def plate():
    p=WORK+'/shots/plate.jpg'; a=cv2.imread(p).astype(np.float32); return a
@functools.lru_cache(1)
def gloss():
    y,x=np.mgrid[0:270,0:480].astype(np.float32); d=(x*.62+y*1.)/480; g=np.clip(1-np.abs(d-.36)/.20,0,1)**1.5*5.+np.clip(1-np.abs(d-.80)/.10,0,1)**1.5*2.2; return g
def when(P,t):
    p=[q for q in P if q[0]<=t+1e-6][-1]; return (p[1],p[2]) if len(p)>2 else (p[1]+t-p[0],None if len(p)==2 else p[2])
def src(sc,t): 
    a,_=when(sc['P'],t); still=len([q for q in sc['P'] if q[0]<=t+1e-6][-1])>2; i=idx(sc['src']); return a,still,int(i[min(len(i)-1,max(0,int(round(a*30))))])
@functools.lru_cache(64)
def lamp(x,y,w,h): m=np.zeros((RH//4,RW//4),np.float32); cv2.rectangle(m,(int(x/4),int(y/4)),(int((x+w)/4),int((y+h)/4)),1.,-1); return cv2.GaussianBlur(m,(0,0),5)
def lit(sc,t):
    A=[(ease((t-a)/.45)*ease((b-t)/.40),lamp(x,y,w,h),st[0] if st else .52) for (a,b,x,y,w,h,*st) in sc['L']]; A=[a for a in A if a[0]>0]
    if not A: return None
    s=sum(a[0] for a in A); L=A[0][0]*A[0][1]
    for a in A[1:]: L=np.maximum(L,a[0]*a[1])
    return 1-(min(1,s)*sum(a[0]*a[2] for a in A)/s)*(1-L)      # going from one line to the next does not light up the rest
def font(n,s): return ImageFont.truetype(FN+n,s)
@functools.lru_cache(256)
def text(s,size=23,f='GeistMono-500.ttf',col=(196,206,201)):
    F=font(f,size*2); w=int(F.getlength(s))+8; im=Image.new('L',(w,size*3)); ImageDraw.Draw(im).text((2,size//2),s,font=F,fill=255); a=np.asarray(im.resize((w//2,size*3//2),Image.LANCZOS),np.float32)/255; return a
def put(out,a,x,y,col,k=1.):
    h,w=a.shape; x,y=int(round(x)),int(round(y)); r=out[y:y+h,x:x+w]; m=(a*k)[...,None]; r[:]=r*(1-m)+np.array(col,np.float32)*m
def label(out,sc,t,a,still):
    k=ease((t-sc['t'][0])/.5+ (1 if sc.get('_c') else 0)); y0=996; web=sc['src'] not in('take','chk'); g=np.clip((np.arange(HT)-(880 if web else 930))/(105 if web else 110),0,1)**1.2*(.965 if web else .80); out*= (1-g)[:,None,None].astype(np.float32)
    x=78; live=sc['src'] in('take','chk') and sc.get('clock',True) is not None
    if live: cv2.circle(out,(x+6,y0+17),6,tuple(float(v) for v in EM),-1,cv2.LINE_AA); x+=26
    s=text(sc['live']); put(out,s,x,y0,(201,206,196),.92); x+=s.shape[1]+30
    if sc['src']=='take' and sc.get('clock',True):
        c=f'{int(a//60):02d}:{a%60:04.1f}'; put(out,text(c),x,y0,(240,244,240)); x+=text('00:00.0').shape[1]+26
        cuts=[(q[0],q[1]-(p[1]+(q[0]-p[0] if len(p)==2 else 0))) for p,q in zip(sc['P'],sc['P'][1:]) if len(q)==2]
        if still: put(out,text('paused'),x,y0,(150,158,152))
        else:
            for ct,d in cuts:
                if 0<=t-ct<1.3 and d>.05: put(out,text(f'{d:.0f} s of waiting cut' if d>=1 else 'waiting cut'),x,y0,(150,158,152),1-ease((t-ct-.9)/.4))
GLOW=None
def glow():
    global GLOW
    if GLOW is None: l=np.zeros((60,RW),np.float32); l[30,1775:2455]=np.sin(np.pi*np.linspace(0,1,680))**.5; GLOW=cv2.GaussianBlur(l,(0,0),1.1)*2.1+cv2.GaussianBlur(l,(0,0),9)*5
    return GLOW
def recording(sc,f):
    t=f/FPS; cx,cy,w=cam(sc['C'],t); w/=push(t); z=W/w; a,still,k=src(sc,t); im=pic(sc['src'],k); M=lit(sc,t)
    SS=2 if z<1.05 else 1; pl=plate(); ph,pw=pl.shape[:2]; s=RW/(.76*pw); ox,oy=-.12*pw*s,(-(ph/2-.03*pw)*s+RH/2)
    A=lambda sx,tx,ty,q=1: np.array([[z*sx*q,0,((tx-cx)*z+W/2)*q+(q-1)/2+(z*sx*q-1)/2*(sx!=1)],[0,z*sx*q,((ty-cy)*z+HT/2)*q+(q-1)/2+(z*sx*q-1)/2*(sx!=1)]],np.float64)
    if cx-w/2<20 or cx+w/2>RW-20 or cy-w*9/32<20 or cy+w*9/32>RH-20:
        o=cv2.warpAffine(pl,A(s,ox,oy),(W,HT),flags=cv2.INTER_CUBIC,borderMode=cv2.BORDER_REFLECT_101)
        yy=((np.arange(HT)-HT/2)/z+cy-1536).astype(np.float32); u=max(0,int((1440-60-cy)*z+HT/2))
        if u<HT:
            lo=cv2.resize(im,(RW//8,RH//8),interpolation=cv2.INTER_AREA).astype(np.float32); lo=lo*cv2.resize(M,(RW//8,RH//8),interpolation=cv2.INTER_AREA)[...,None] if M is not None else lo; amb=lo.mean((0,1)); lo=cv2.GaussianBlur(lo,(0,0),4)[::-1]; m=np.array([[z*8,0,(0-cx)*z+W/2],[0,z*8,(1632-cy)*z+HT/2-u]]); rf=cv2.warpAffine(lo,m,(W,HT-u),flags=cv2.INTER_LINEAR); y=yy[u:]
            fade=np.clip(1-y/520,0,1)*(y>0)*np.clip(y/40,0,1); fl=np.exp(-np.clip(y+60,0,None)/260.)*(y>-60); o[u:]+=rf*(fade*.34)[:,None,None]+(fl[:,None,None]*amb*.10).astype(np.float32)
    else: o=np.zeros((HT,W,3),np.float32)
    big=cv2.warpAffine(im,A(1,0,0,SS),(W*SS,HT*SS),flags=cv2.INTER_LINEAR if SS==2 else cv2.INTER_CUBIC,borderMode=cv2.BORDER_REPLICATE)
    if SS==2: big=cv2.resize(big,(W,HT),interpolation=cv2.INTER_AREA)
    X=(np.array([0,RW])-cx)*z+W/2; Y=(np.array([0,RH])-cy)*z+HT/2; mx=np.clip(np.arange(W)+.5-X[0],0,1)*np.clip(X[1]-np.arange(W)-.5,0,1); my=np.clip(np.arange(HT)+.5-Y[0],0,1)*np.clip(Y[1]-np.arange(HT)-.5,0,1)
    x0,x1=max(0,int(X[0])),min(W,int(np.ceil(X[1]))); y0,y1=max(0,int(Y[0])),min(HT,int(np.ceil(Y[1])))
    b=big[y0:y1,x0:x1].astype(np.float32); g4=cv2.warpAffine(gloss(),A(RW/480,0,0),(W,HT),flags=cv2.INTER_LINEAR,borderMode=cv2.BORDER_REPLICATE)[y0:y1,x0:x1]; b+=(g4*.55)[...,None]
    if M is not None: b*=cv2.warpAffine(M,A(4,0,0),(W,HT),flags=cv2.INTER_LINEAR,borderMode=cv2.BORDER_REPLICATE)[y0:y1,x0:x1][...,None]
    r=sc.get('row')
    if r:
        q=ease((t-r[0]+.01)/.3 if r[0]>12 else 1)*ease((r[1]-t)/.6)
        if q>0:
            for yc in (281,345): m=A(1,0,yc-30); G=cv2.warpAffine(glow(),m,(W,HT),flags=cv2.INTER_LINEAR)[y0:y1,x0:x1]; b+=(G*.75*q)[...,None]*EM
    mk=(my[y0:y1,None]*mx[None,x0:x1]).astype(np.float32)[...,None]; o[y0:y1,x0:x1]=o[y0:y1,x0:x1]*(1-mk)+b*mk; label(o,sc,t,a,still); return o
CUR=[None,None,None]
def shot(n,i,cnt):
    v=f'{WORK}/shots/{n}.mkv'
    if CUR[0]!=n or CUR[1]!=i:
        if CUR[2]: CUR[2].kill()
        CUR[2]=subprocess.Popen(['ffmpeg','-v','error','-threads','1','-ss',f'{max(0,i/30-.004):.4f}','-i',v,'-f','rawvideo','-vf','scale=in_color_matrix=bt601:flags=accurate_rnd+full_chroma_int','-pix_fmt','bgr48le','-'],stdout=subprocess.PIPE,bufsize=W*HT*6)
    a=np.frombuffer(CUR[2].stdout.read(W*HT*6),np.uint16).reshape(HT,W,3); CUR[:2]=[n,i+1]; return a.astype(np.float32)/257.
@functools.lru_cache(1)
def noise():
    r=np.random.default_rng(7); h,w=HT+256,W+256; a=cv2.resize(r.normal(0,1,(h//2,w//2)).astype(np.float32),(w,h),interpolation=cv2.INTER_CUBIC)*.75+r.normal(0,.55,(h,w)).astype(np.float32); return a
def grain(f): r=np.random.default_rng(f); y,x=r.integers(0,256,2); g=noise()[y:y+HT,x:x+W]; return g[::-1] if f%2 else g[:,::-1] if f%3 else g
def frame(f):
    t=f/FPS; o=None
    for n,(s,c) in THREE.items():
        i=f-round(s*FPS)
        if 0<=i<c: 
            o=shot(n,i,c); z=push(t)
            if n=='a' and z>1.0005: o=cv2.warpAffine(o,np.float32([[z,0,960*(1-z)],[0,z,540*(1-z)]]),(W,HT),flags=cv2.INTER_CUBIC,borderMode=cv2.BORDER_REPLICATE)
            if n in NOTE: k=ease((t-s-.6)/.6)*ease((s+c/30-t)/.5); o[900:]*=1-.72*k*np.clip((np.arange(900,HT)-900)/90,0,1)[:,None,None]; put(o,text(NOTE[n],20),78,1000,(196,204,199),k)
    if o is None:
        for sc in SCENES:
            if sc['t'][0]-1e-6<=t<sc['t'][1]-1e-6: o=recording(sc,f); break
    if o is None: o=np.zeros((HT,W,3),np.float32)
    g=grain(f); o+=(g*(.55+.047*np.sqrt(np.clip(o[...,1],0,255))))[...,None]      # one fine grain over everything: film, and no bands in the dark
    if f>=5393: o*=max(0,(5400-f)/8)
    return np.clip(o+.5,0,255).astype(np.uint8)
if __name__=='__main__':
    a,b,out=int(sys.argv[1]),int(sys.argv[2]),sys.argv[3]; sc=float(sys.argv[4]) if len(sys.argv)>4 else 1; w,h=int(W*sc)//2*2,int(HT*sc)//2*2
    p=subprocess.Popen(['ffmpeg','-y','-v','error','-f','rawvideo','-pix_fmt','bgr24','-s',f'{w}x{h}','-r','30','-i','-','-vf','scale=out_color_matrix=bt709:out_range=tv,format=yuv420p','-c:v','libx264','-preset','veryfast','-crf','9','-threads','1','-colorspace','bt709','-color_primaries','bt709','-color_trc','bt709',out],stdin=subprocess.PIPE)
    for f in range(a,b):
        x=frame(f); p.stdin.write((x if sc==1 else cv2.resize(x,(w,h),interpolation=cv2.INTER_AREA)).tobytes())
    p.stdin.close(); p.wait()
