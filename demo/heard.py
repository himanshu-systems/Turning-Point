"""heard.py <parakeet dir> <sound or film>   listens to the finished sound: is every line heard, at its time?"""
import sys,subprocess,re,difflib,numpy as np,sherpa_onnx; from edit import *
d=sys.argv[1]+'/'; rec=sherpa_onnx.OfflineRecognizer.from_transducer(encoder=d+'encoder.int8.onnx',decoder=d+'decoder.int8.onnx',joiner=d+'joiner.int8.onnx',tokens=d+'tokens.txt',num_threads=3,model_type='nemo_transducer')
x=np.frombuffer(subprocess.run(['ffmpeg','-v','error','-i',sys.argv[2],'-ac','1','-ar','16000','-f','f32le','-'],capture_output=True,check=True).stdout,np.float32); w=json.load(open(H+'/voice/words.json')); bad=0
N={'05':'zero five','5':'five','8':'eight','500':'five hundred','4':'four','12':'twelve','68':'sixty eight','9':'nine','30':'thirty','29':'twenty nine','17':'seventeen','2':'two','1':'one','10':'ten'}
n=lambda s:' '.join(N.get(q,q) for q in re.sub(r"[^a-z0-9 ]",' ',s.lower().replace("'",'')).split())
for k,t in SAY.items():
    a,b=max(0,t-.35),t+w[k]['dur']+.35; s=rec.create_stream(); s.accept_waveform(16000,np.concatenate([x[int(a*16000):int(b*16000)],np.zeros(4800,np.float32)])); rec.decode_stream(s); r=s.result; q=difflib.SequenceMatcher(None,n(w[k]['text']).split(),n(r.text).split()).ratio(); first=a+(r.timestamps[0] if len(r.timestamps) else 0)-t
    if q<1 or abs(first)>.45: bad+=1; print(k,round(q,2),f'{first:+.2f}s',r.text.strip())
print('lines to look at:',bad,'of',len(SAY))
