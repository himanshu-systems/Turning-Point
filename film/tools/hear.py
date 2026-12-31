"""hear.py <parakeet dir> <sound or film>   what a listener who has never seen the script understands, line by line"""
import json, os, re, subprocess, sys, numpy as np, sherpa_onnx
H=os.path.dirname(os.path.abspath(__file__))+'/../'; d=sys.argv[1]+'/'; T=json.load(open(H+'scenes/timeline.json')); W=json.load(open(H+'voice/words.json'))
x=np.frombuffer(subprocess.run(['ffmpeg','-v','error','-i',sys.argv[2],'-ac','1','-ar','16000','-f','f32le','-'],capture_output=True,check=True).stdout,np.float32); a=float(sys.argv[3]) if len(sys.argv)>3 else 0
rec=sherpa_onnx.OfflineRecognizer.from_transducer(encoder=d+'encoder.int8.onnx',decoder=d+'decoder.int8.onnx',joiner=d+'joiner.int8.onnx',tokens=d+'tokens.txt',num_threads=3,model_type='nemo_transducer')
N={'ten':'10','eleven':'11','twelve':'12','two':'too','six':'6'}; norm=lambda s: ''.join(N.get(w,w) for w in re.sub(r'[^a-z0-9 ]','',s.lower().replace('sixty-eight','68')).split()); odd=0; prev=0
for i,at in T['lines'].items():
    if (at+W[i]['dur']-a)*16000>len(x): continue
    assert at>=prev, f'{i} starts before the line before it ends'; prev=at+W[i]['dur']
    s=rec.create_stream(); s.accept_waveform(16000,np.concatenate([x[max(0,int((at-a-.25)*16000)):int((at-a+W[i]['dur']+.25)*16000)],np.zeros(4000,np.float32)])); rec.decode_stream(s)
    if norm(s.result.text)!=norm(W[i]['text']): odd+=1; print(i,'said:',W[i]['text'],'| heard:',s.result.text)
print('lines heard differently:',odd)
