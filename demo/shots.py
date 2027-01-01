"""shots.py <run id>...   the finished 3D parts out of the logs of the build machines -> work/shots/<shot>.mkv and plate.jpg; a later run replaces what an earlier one made"""
import sys,subprocess,json,base64,re,os,collections
from edit import WORK as H
os.makedirs(H+'/shots/parts',exist_ok=True); R='repos/himanshu-systems/virtax/actions/'; P=collections.defaultdict(list); left=0
for run in sys.argv[1:]:
    J=json.loads(subprocess.run(['gh','api',R+f'runs/{run}/jobs?per_page=50'],capture_output=True,check=True).stdout)['jobs']; new=collections.defaultdict(list)
    for j in J:
        m=re.search(r'\((shot_(\w)) (\d+)-(\d+)\)',j['name']); n,a,b=m[2],int(m[3]),int(m[4]); p=f'{H}/shots/parts/{run}-{n}{a:04d}.mkv'; new[n].append((a,b,p))
        if os.path.exists(p): continue
        if j['conclusion']!='success': left+=1; print(j['name'],j['status'],j['conclusion']); continue
        log=subprocess.run(['gh','api',R+f"jobs/{j['id']}/logs"],capture_output=True,check=True).stdout.decode('utf8','replace'); g=lambda k: base64.b64decode(''.join(x[1] for x in re.finditer(r'^\S+Z '+k+r'\|([A-Za-z0-9+/=]+)\s*$',log,re.M)))
        x=g('OUT'); open(p,'wb').write(x); q=g('PLATE'); print(j['name'],len(x))
        if q: open(H+'/shots/plate.jpg','wb').write(q)
    for n,L in new.items():
        lo,hi=min(a for a,*_ in L),max(b for _,b,_ in L); K=[]
        for a,b,p in P[n]:   # of a part that is only partly replaced, the beginning stays
            if b<lo or a>hi: K.append((a,b,p))
            elif a<lo:
                q=p[:-4]+f'-{lo-1:04d}.mkv'; K.append((a,lo-1,q))
                if not os.path.exists(q): subprocess.run(['ffmpeg','-y','-v','error','-i',p,'-frames:v',str(lo-a),'-c:v','libx265','-preset','medium','-x265-params','crf=6:log-level=error','-pix_fmt','yuv444p10le',q],check=True)
        P[n]=K+L
for n,L in P.items():
    L.sort(); o=f'{H}/shots/{n}.mkv'; assert L[0][0]==0 and all(x[1]+1==y[0] for x,y in zip(L,L[1:])),(n,L); names=''.join(f"file '{p}'\n" for *_,p in L); l=f'{H}/shots/{n}.txt'
    if all(os.path.exists(p) for *_,p in L) and not (os.path.exists(o) and os.path.exists(l) and open(l).read()==names):
        open(l,'w').write(names); subprocess.run(['ffmpeg','-y','-v','error','-f','concat','-safe','0','-i',l,'-c','copy',o],check=True)
        c=subprocess.run(['ffprobe','-v','error','-count_packets','-select_streams','v','-show_entries','stream=nb_read_packets,width,height,pix_fmt','-of','csv=p=0',o],capture_output=True).stdout.decode().strip(); print(n,c,'wanted',L[-1][1]+1)
print('not finished:',left)
