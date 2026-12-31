"""words.py <parakeet dir> <lines dir>   when each word is said, and whether every line can be heard back as written -> voice/words.json"""
import json, os, re, sys, difflib, numpy as np, soundfile as sf, sherpa_onnx
from scipy.signal import resample_poly
H=os.path.dirname(os.path.abspath(__file__))+'/../'; d=sys.argv[1]+'/'
rec=sherpa_onnx.OfflineRecognizer.from_transducer(encoder=d+'encoder.int8.onnx',decoder=d+'decoder.int8.onnx',joiner=d+'joiner.int8.onnx',tokens=d+'tokens.txt',num_threads=3,model_type='nemo_transducer')
NUM={'10':'ten','68':'sixtyeight','8':'eight','5':'five','4':'four','12':'twelve','11':'eleven','17':'seventeen','52':'fiftytwo','2':'two','vertex':'virtax','virtex':'virtax','vertax':'virtax','sixty':'sixty'}
norm=lambda s:[NUM.get(w,w) for w in re.sub(r"[^a-z0-9 ]",'',s.lower().replace('-','').replace('sixty eight','sixtyeight').replace('fifty two','fiftytwo')).split()]
out={}; bad=0
for i,t in json.load(open(H+'voice/script.json')):
    x,r=sf.read(f'{sys.argv[2]}/{i}.wav',dtype='float32'); y=resample_poly(x,16000,r).astype(np.float32); s=rec.create_stream(); s.accept_waveform(16000,np.concatenate([y,np.zeros(4800,np.float32)])); rec.decode_stream(s); R=s.result
    want,got=norm(t),norm(R.text); q=difflib.SequenceMatcher(None,want,got).ratio()
    toks=list(zip(R.tokens,R.timestamps)) if len(R.timestamps) else []; ws=[]
    for tok,at in toks:
        if tok.startswith((' ','Ġ','▁')) or not ws: ws.append([tok.strip(' Ġ▁'),float(at)])
        else: ws[-1][0]+=tok
    # the script's words, placed on the times that were heard
    mine=t.split(); a=[re.sub(r'[^a-z0-9]','',w.lower()) for w in mine]; b=[re.sub(r'[^a-z0-9]','',w[0].lower()) for w in ws]; at=[None]*len(a)
    for m in difflib.SequenceMatcher(None,a,b,autojunk=False).get_matching_blocks():
        for k in range(m.size): at[m.a+k]=ws[m.b+k][1]
    dur=len(x)/r; at[0]=0.0; known=[(k,v) for k,v in enumerate(at) if v is not None]+[(len(a),dur)]
    at=[float(np.interp(k,[p[0] for p in known],[p[1] for p in known])) if v is None else v for k,v in enumerate(at)]
    out[i]={'text':t,'dur':round(dur,3),'words':[[w,round(v,2)] for w,v in zip(mine,at)],'timed':len(known)-1}
    if q<1: bad+=1; print(i,round(q,2),'|',R.text.strip())
json.dump(out,open(H+'voice/words.json','w'),indent=0); print('lines not heard word for word:',bad,'of',len(out)); print(out['2c']['words'],out['2c']['timed'])
