"""say.py <kokoro.onnx> <voices.bin> <out> <voice> <part> <parts> [ids]"""
import sys,json,os,numpy as np,soundfile as sf
from kokoro_onnx import Kokoro
V={'mp':[('am_michael',.62),('am_puck',.38)],'michael':[('am_michael',1)],'mpf':[('am_michael',.5),('am_puck',.3),('am_fenrir',.2)]}
k=Kokoro(sys.argv[1],sys.argv[2]); out=sys.argv[3]; os.makedirs(out,exist_ok=True); st=sum(w*k.get_voice_style(v) for v,w in V[sys.argv[4]]).astype(np.float32); p,n=int(sys.argv[5]),int(sys.argv[6]); only=sys.argv[7:]
for j,(i,t) in enumerate(json.load(open(os.path.dirname(os.path.abspath(__file__))+'/script.json'))):
    if j%n!=p or (only and i not in only): continue
    x,r=k.create(t,voice=st,speed=.98,lang='en-us'); w=np.flatnonzero(np.abs(x)>.005); x=x[max(0,w[0]-r//50):w[-1]+r//10]; m=r//25; x[-m:]*=np.linspace(1,0,m); sf.write(f'{out}/{i}.wav',x,r)
