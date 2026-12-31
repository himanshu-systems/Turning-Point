from blocks import *
N=396
XS=[-5.25,-3.15,-1.05,1.05,3.15,5.25]
def build():
    global M,L,B,cam,plate
    clear(); M=materials(); L=stage(M); L['back'].data.energy*=.42
    lab=['','4/5','4/5','4/5','5/5','5/5']  # the program of each save on the public tests, as the recording shows it
    B=[Block(M,f'S{i}',XS[i],lit=i<3,plate=None if i==5 else lab[i],ok=i>3) for i in range(6)]
    plate=Plate(M,'5/5',True); cam=camera((0,-14,2),(0,0,0),lens=50,fstop=2.0,focus=14)
def lerp(a,b,k): return Vector(a).lerp(Vector(b),k)
def pose(f):
    t=f/FPS
    for i,b in enumerate(B):
        sink={0:(.55,.0),1:(.55,.1),3:(.55,.15),4:(.55,.05),5:(5.2,.0)}.get(i); z=0 if sink is None else -1.34*ease(t,sink[0]+.9,sink[0]+2.6,3)
        if i==2: z=.0
        b.e.location=(b.x,0,z); key(b.e,f,'location')
    # save 2: its memory comes on, row after row, when it wakes
    for i,b in enumerate(B):
        if i==2: b.light(f,.28 if t<4.2 else 1.,None if t<4.2 else 8.5*ease(t,4.2,5.6,2) if t<5.6 else None,.28)
        elif i<2: b.light(f,.28*(1-ease(t,1.2,2.6)))
        else: b.light(f,0.)
    old=B[2].plate.e; a=ease(t,5.75,6.75,3); old.location=(0-.0*a,.0+2.6*max(0,a-.45),H/2+.10+1.5*min(a/.5,1)-3.4*max(0,a-.5)); old.rotation_euler=(-1.3*max(0,a-.4),0,.2*a); key(old,f,'location','rotation_euler')
    # the right program: out of save 5, over the others, into save 2, with weight
    up=settle(t,2.3,3.1); go=ease(t,5.9,7.5,3); dn=settle(t,7.45,7.95); z=H/2+.10+1.42*up-.0; x=XS[5]+(XS[2]-XS[5])*go; z=z-1.42*dn if t>7.45 else z+.12*math.sin(math.pi*go)
    plate.e.location=(x,-.02*(1-dn),z); plate.e.rotation_euler=(0,-.16*math.sin(math.pi*go),-.10*math.sin(math.pi*go)); key(plate.e,f,'location','rotation_euler')
    # one move of the camera: from the whole row to the window of save 2
    k=ease(t,.2,4.6,2); q=ease(t,7.9,10.6,3); p=lerp((3.2,-18.4,3.3),(2.5,-13.4,2.2),k); g=lerp((.2,0,.25),(2.05,0,.75),k); p=lerp(p,(XS[2]+.42,-5.75,.66),q); g=lerp(g,(XS[2],-.75,.42),q); aim(cam,p,g); cam.data.dof.focus_distance=(p-g).length; key(cam,f,'location','rotation_euler'); cam.data.dof.keyframe_insert('focus_distance',frame=f)
    L['key'].data.energy=POWER_KEY*ease(t,-.3,.9)*(1-.35*q); L['key'].data.keyframe_insert('energy',frame=f)
def animate(a,b):
    for f in range(a-1,b+2): pose(f)
def before(f): pass
