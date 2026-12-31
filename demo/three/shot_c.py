from blocks import *
N=285; SAVE='S2'
def sheet(M,parent,w,lines,red=None):
    e=empty((0,0,0),parent); box(w,.9,.035,M['glass'],bevel=.012,seg=2,parent=e)
    return e
class Talk:
    """a conversation: one pane per message, standing over the machine"""
    def __init__(s,M,n,x,bad=None):
        s.e=empty((x,0,0)); s.p=[]
        for i in range(n):
            q=empty((0,0,0),s.e); box(1.62,.05,.30,M['glass'],bevel=.022,seg=3,parent=q); r=np.random.default_rng(i+n)
            for j in range(2): w=.45+.85*r.random(); box(w,.012,.030,(M['white'] if i!=bad else M['red']),at=(-.70+w/2,-.03,.055-.11*j),bevel=0,parent=q)
            s.p.append(q)
def build():
    global M,L,A,C,cam,TA,TC
    clear(); M=materials(); L=stage(M); A=Block(M,SAVE,0,True,'',rows=ROWS305); C=Block(M,SAVE,0,True,'',rows=ROWS305); TA=Talk(M,5,-1.75,bad=3)  # five messages, as many as that save had
    TC=Talk(M,1,1.75); cam=camera((0,-11,1.6),(0,0,.4),lens=50,fstop=2.2,focus=11)
T=dict(split=2.75,old=5.7,new=7.6)
def pose(f):
    t=f/FPS; k=settle(t,T['split'],T['split']+1.0); A.e.location=(-1.75*k,0,0); C.e.location=(1.75*k,.012 if k<.01 else 0,0); key(A.e,f,'location'); key(C.e,f,'location')
    w=1.6+7*ease(t,.2,1.5,2); A.light(f,1.,w if t<1.5 else None); C.light(f,1.,w if t<1.5 else None)
    for i,q in enumerate(TA.p):
        s=settle(t,T['old']+.13*i,T['old']+.13*i+.55); q.location=(0,-.0,H/2+.72+.32*i+3.4*(1-s)); key(q,f,'location')
    s=settle(t,T['new'],T['new']+.6); TC.p[0].location=(0,0,H/2+.72+3.6*(1-s)); key(TC.p[0],f,'location')
    a=ease(t,.0,9.,1.6); m=ease(t,T['split']+.8,T['new']+.3,2); p=Vector((-1.6+2.4*a,-8.4-4.3*m,.9+1.0*m)); g=Vector((0,0,.12+.95*m)); aim(cam,p,g); cam.data.dof.focus_distance=(p-Vector((0,-.6,0))).length; key(cam,f,'location','rotation_euler'); cam.data.dof.keyframe_insert('focus_distance',frame=f)
    L['key'].data.energy=POWER_KEY*ease(t,-.4,.7); L['key'].data.keyframe_insert('energy',frame=f)
def animate(a,b):
    for f in range(a-1,b+2): pose(f)
def before(f): pass
