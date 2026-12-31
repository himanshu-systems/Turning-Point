"""speak.py <kokoro.onnx> <voices.bin> <out dir> [voice] [ids...]   one audio file a line of voice/script.json"""
import json, os, sys, numpy as np, soundfile as sf
from kokoro_onnx import Kokoro
VOICES={'warm':([('af_heart',.72),('af_nicole',.28)],'en-us',.975),'emma':([('bf_emma',1)],'en-gb',.97),'michael':([('am_michael',1)],'en-us',.97)}
SAY={'Virtax':'Virr-tax','tp break':'T P break'}   # words that need another spelling to be said right
if __name__=='__main__':
    k=Kokoro(sys.argv[1],sys.argv[2]); out=sys.argv[3]; mix,lang,speed=VOICES[sys.argv[4] if len(sys.argv)>4 else 'warm']; only=sys.argv[5:]; os.makedirs(out,exist_ok=True)
    style=sum(w*k.get_voice_style(v) for v,w in mix).astype(np.float32)
    for i,t in json.load(open(os.path.join(os.path.dirname(os.path.abspath(__file__)),'../voice/script.json'))):
        if only and i not in only: continue
        for a,b in SAY.items(): t=t.replace(a,b)
        x,r=k.create(t,voice=style,speed=speed,lang=lang); w=np.flatnonzero(np.abs(x)>.006); x=x[max(0,w[0]-r//40):w[-1]+r//12]; n=r//25; x[-n:]*=np.linspace(1,0,n); sf.write(f'{out}/{i}.wav',x,r)
