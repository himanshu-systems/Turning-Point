"""shots.py <run id>: the finished 3D parts out of the logs of the build machines -> shots/<shot>.mkv, shots/plate.jpg"""
import sys,subprocess,json,base64,re,os,collections
from edit import WORK as H
os.makedirs(H+'/shots/parts',exist_ok=True); R='repos/himanshu-systems/virtax/actions/'
J=json.loads(subprocess.run(['gh','api',R+f'runs/{sys.argv[1]}/jobs?per_page=50'],capture_output=True,check=True).stdout)['jobs']; P=collections.defaultdict(list); left=0
for j in J:
    m=re.search(r'\((shot_(\w)) (\d+)-(\d+)\)',j['name']); n,a,b=m[2],int(m[3]),int(m[4]); p=f'{H}/shots/parts/{n}{a:04d}.mkv'; P[n].append((a,b,p))
    if os.path.exists(p): continue
    if j['conclusion']!='success': left+=1; print(j['name'],j['status'],j['conclusion']); continue
    log=subprocess.run(['gh','api',R+f"jobs/{j['id']}/logs"],capture_output=True,check=True).stdout.decode('utf8','replace'); g=lambda k: base64.b64decode(''.join(x[1] for x in re.finditer(r'^\S+Z '+k+r'\|([A-Za-z0-9+/=]+)\s*$',log,re.M)))
    x=g('OUT'); open(p,'wb').write(x); q=g('PLATE'); print(j['name'],len(x)); 
    if q: open(H+'/shots/plate.jpg','wb').write(q)
for n,L in P.items():
    L.sort(); o=f'{H}/shots/{n}.mkv'
    if all(os.path.exists(p) for *_,p in L) and not os.path.exists(o):
        open(H+'/shots/l.txt','w').write(''.join(f"file '{p}'\n" for *_,p in L)); subprocess.run(['ffmpeg','-y','-v','error','-f','concat','-safe','0','-i',H+'/shots/l.txt','-c','copy',o],check=True)
        c=subprocess.run(['ffprobe','-v','error','-count_packets','-select_streams','v','-show_entries','stream=nb_read_packets,width,height,pix_fmt','-of','csv=p=0',o],capture_output=True).stdout.decode().strip(); print(n,c,'wanted',L[-1][1]+1)
print('not finished:',left)
