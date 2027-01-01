from opening import *
N=330
def build():
    global M,L,num,sub,front,dust,bars,cam,pane,ask_o,ask,back
    clear(); M=materials(); box(80,80,.1,M['floor'],at=(0,20,-2.15),bevel=0); L=lights()
    met,front=dissolving(M['metal']); num=as_mesh(text('5/5',4.1,'ArchivoX8',depth=.95,bevel=.055,m=met,seg=4)); num.data.materials[0]=met
    sub=text('TESTS PASSED',.36,'ArchivoX6',depth=.06,bevel=.012,m=M['metal'],at=(0,-1.2,-1.86),track=1.35); sm,sf=dissolving(M['metal']); sub.data.materials[0]=sm; front=(front,sf)
    dust=Dust(num,int(os.environ.get('CHIPS',40000)),M['metal']); pane,ask_o,ask,back=question(M,(0,5.2,.25))
    # s: letter for letter as wide as the same row on the live screen, where the film cuts to it
    bars=[bar(M,r,s=1.243 if i==0 else 1.) for i,r in enumerate(ROWS)]; cam=camera((0,-11,0),(0,0,0),lens=44,fstop=1.1,focus=11)
FREE=3.15  # the second at which the figure lets go, from left to right
when=lambda h,n: FREE+(h[:,0]+3.6)/7.2*.85+n*.13
# where the seven others drift, and the one that stays
P=[None,(-4.6,-3.6,1.6,.22,.1,.5),(4.4,-2.6,-1.15,-.1,-.2,-.55),(6.1,3.2,1.9,.3,.1,.25),(-6.2,3.6,-.7,0,.3,-.3),(3.2,-5.6,2.0,.2,.2,-.75),(-3.3,-5.9,-1.35,-.2,.25,.6),(1.9,4.2,2.7,.1,-.15,.1)]
DIST=BAR_TEXT/.52*50/36  # the row ends up as wide as the same row on the live screen: 52 % of the picture
def pose(f,sub_=0.):
    t=f/FPS
    # the figure: far and dark, then it surges, overshoots a little and rests with its weight
    s=settle(t,.15,1.55); y=13*(1-s)-.35*ease(t,2.2,FREE+.6); num.location=(0,y,0); sub.location=(0,-1.2+.6*y,-1.86); num.rotation_euler=(0,0,math.radians(-9*(1-s)+1.2*math.sin(t*.8)))
    x=-3.8+ (t-FREE)/.85*7.4+1.3
    for v in front: v.outputs[0].default_value=x if t>FREE-.55 else -30
    # the light: the key opens with the figure; after the break only the question is lit
    k=ease(t,.1,1.4); d=1-.86*ease(t,FREE+.7,FREE+1.7); L['key'].data.energy=POWER['key']*k*d; L['top'].data.energy=POWER['top']*k*d; L['rimR'].data.energy=520*(.25+.75*k)*(.35+.65*d); L['rimL'].data.energy=420*(.25+.75*k)*(.35+.65*d); L['edge'].data.energy=420*k*(.3+.7*d)
    q=ease(t,FREE+.8,FREE+1.6)*(1-ease(t,7.5,9.3)); ask.default_value=4.2*q; back.energy=260*q; ask_o.rotation_euler=(0,0,math.radians(-26+30*ease(t,FREE+.4,8.5,2)))
    # the camera: one push, through the place where the figure was; then it settles on one delivery
    a=ease(t,1.2,6.2,2); b=ease(t,6.35,9.6,3); c0=Vector((-.9+.9*a,-11.2+2.2*a,.35-.15*a)); t0=Vector((0,2*a,-.12+.25*a)); bp=Vector((0,3.2,0)); c1=bp+Vector((0,-DIST,0)); aim(cam,c0.lerp(c1,b),t0.lerp(bp,b)); cam.data.lens=44+6*b
    near=(Vector(cam.location)-Vector((0,num.location.y-.4,0))).length; far=(Vector(cam.location)-Vector((0,5.6,.2))).length; one=(Vector(cam.location)-bars[0].location).length; g=ease(t,FREE+.4,FREE+1.7); cam.data.dof.focus_distance=(near*(1-g)+far*g)*(1-b)+one*b; cam.data.dof.aperture_fstop=1.1+3.4*b
    # one delivery stays whole and comes to the front
    b0=bars[0]; r=ease(t,5.4,9.3,3); st=Vector((-3.7+.16*t,-5.6+.03*t,-1.42+.05*t)); b0.location=st.lerp(bp,r); b0.rotation_euler=(.24*(1-r),.16*(1-r),(.50-.03*t)*(1-r))
    for i in range(1,8):
        px,py,pz,rx,ry,rz=P[i]; away=ease(t,FREE+1.5+.1*i,FREE+3.0+.1*i,2); bars[i].location=(px*(1+.02*t)+.07*t*(-1)**i-away*0,py-.05*t+away*3.2,pz+.06*math.sin(t+i)-6.2*away**1.6); bars[i].rotation_euler=(rx+.10*t+away*1.4,ry+.03*t,rz+.05*t*(-1)**i)
    return t
def dust_at(t): dust.o.location=(0,num.location.y,0); dust.pose(t,when,shrink=lambda a:np.clip(1.3-a/2.3,0,1)**.5)
def animate(f0,f1):
    for f in range(f0-1,f1+2):
        pose(f)
        for o in [num,sub,cam,ask_o,*bars]: key(o,f,'location','rotation_euler')
        for v in front: v.outputs[0].keyframe_insert('default_value',frame=f)
        key(ask,f,'default_value') if False else ask.keyframe_insert('default_value',frame=f); back.keyframe_insert('energy',frame=f); cam.data.keyframe_insert('lens',frame=f); cam.data.dof.keyframe_insert('focus_distance',frame=f); cam.data.dof.keyframe_insert('aperture_fstop',frame=f)
        for l in L.values(): l.data.keyframe_insert('energy',frame=f)
def before(f): dust_at(f/FPS); dust.o.hide_render=f/FPS<FREE-.3
