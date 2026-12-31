from opening import *
N=190
def build():
    global M,L,name,cam,sweep
    clear(); M=materials(); box(80,80,.1,M['floor'],at=(0,20,-1.05),bevel=0); L=lights(); name=as_mesh(text('TURNING POINT',.84,'ArchivoX8',depth=.34,bevel=.024,m=M['metal'],seg=4,track=1.03)); cam=camera((0,-11,0),(0,0,0),lens=50,fstop=2.0,focus=11)
    sweep=area((-9,-5,2.4),(0,0,0),(.5,4),900,(.93,1,.96)); line=box(9.6,.02,.012,glow('line',EMERALD,6.),at=(0,1.2,-.98),bevel=0)
def pose(f):
    t=f/FPS; s=settle(t,-.05,1.35); name.location=(0,10*(1-s),-.02); name.rotation_euler=(0,0,math.radians(6*(1-s))); k=ease(t,-.2,1.2)
    for n in L: L[n].data.energy=POWER[n]*(.85 if n in('key','top') else 1)*k
    x=-9+18*ease(t,.9,4.6,2); sweep.location=(x,-6,2.2); sweep.rotation_euler=(Vector((x*.35,0,0))-Vector(sweep.location)).to_track_quat('-Z','Y').to_euler(); sweep.data.energy=1100*k
    p=Vector((-.5+.16*t,-12.2+.10*t,.42)); aim(cam,p,(0,0,-.05)); cam.data.dof.focus_distance=(p-Vector((0,name.location.y,0))).length
def animate(f0,f1):
    for f in range(f0-1,f1+2):
        pose(f)
        for o in [name,cam,sweep]: key(o,f,'location','rotation_euler')
        for l in [*L.values(),sweep]: l.data.keyframe_insert('energy',frame=f)
        cam.data.dof.keyframe_insert('focus_distance',frame=f)
def before(f): pass
