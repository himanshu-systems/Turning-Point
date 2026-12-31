"""render.py <shot> <out> <w> <spp> <frames: a-b or a,b,c>   renders pictures of one shot; every picture can be made on its own"""
import sys,os,time,importlib; sys.path.insert(0,os.path.dirname(os.path.abspath(__file__))); from world import *
shot,out_,w,spp,fr=sys.argv[1:6]; w=int(w); fr=list(range(int(fr.split('-')[0]),int(fr.split('-')[1])+1)) if '-' in fr else [int(x) for x in fr.split(',')]; os.makedirs(out_,exist_ok=True)
m=importlib.import_module(shot); m.build(); setup(w,w*9//16,int(spp),threads=int(os.environ.get('THREADS',0)))
m.animate(min(fr),max(fr))
for f in fr:
    p=f'{out_}/{f:04d}.{os.environ.get("AS","jpg")}'
    if os.path.exists(p): continue
    t=time.time(); bpy.context.scene.frame_set(f); m.before(f); shoot(f,p); print(f,round(time.time()-t,1),flush=True)
