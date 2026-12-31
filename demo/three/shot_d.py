from opening import *
N=290
ASK_OFF=3.2; HOME=6.15   # the second at which the last chip is home
when=lambda h,n: 1.+(4.4-h[:,0]*1.)/8.8*1.25+n*.13   # in the time that runs backwards from HOME+1
def build():
    global M,L,num,sub,front,dust,bars,cam,pane,ask_o,ask,back
    clear(); M=materials(); box(80,80,.1,M['floor'],at=(0,20,-2.15),bevel=0); L=lights()
    met,front=dissolving(M['metal'],way=-1); num=as_mesh(text('12/12',3.15,'ArchivoX8',depth=.8,bevel=.045,m=met,seg=4,at=(0,0,.95))); num.data.materials[0]=met
    sub=text('DELIVERIES HANDLED',.30,'ArchivoX6',depth=.05,bevel=.010,m=M['metal'],at=(0,-.6,-.66),track=1.35)
    dust=Dust(num,int(os.environ.get('CHIPS',40000)),M['metal'],seed=9); pane,ask_o,ask,back=question(M,(0,5.2,.25)); bars=[bar(M,r) for r in ROWS]; cam=camera((0,-11,0),(0,0,0),lens=44,fstop=1.4,focus=11)
def back_time(t): return HOME+1.-t+.0
def pose(f):
    t=f/FPS; b_=back_time(t)
    q=(ease(t,-.6,.5))*(1-ease(t,ASK_OFF,ASK_OFF+1.0)); ask.default_value=4.2*q; back.energy=260*q; ask_o.rotation_euler=(0,0,math.radians(5-9*t/3))
    x=(b_-1.)/1.25*9.6-4.6+1.3; front.outputs[0].default_value=x if b_>.4 else -30
    k=.10+.90*ease(t,HOME-1.5,HOME+.5); out_=0
    for n in L: L[n].data.energy=POWER[n]*(k if n in('key','top') else .3+.7*k)
    # the figure goes back into the dark, the name comes to its place
    num.location=(0,9*out_,.3*out_); sub.location=(0,-.6,-.66-2.4*(1-settle(t,HOME-.7,HOME+.55)))
    pane.location.z=.25 if t<4.3 else -40
    # delivery 05 comes to rest under the figure; the seven others are lit again behind it
    r=settle(t,HOME-.5,HOME+.75); bars[0].location=(0,-2.6,(-1.36)*r-4.6*(1-r)-2.4*out_); bars[0].rotation_euler=(-.05*(1-r)*8,0,0); bars[0].scale=(.86,)*3
    for i in range(1,8):
        x,y,z=[(-5.6,4.2,2.5),(5.9,3.6,2.3),(-6.4,2.4,-.5),(6.5,2.8,-.7),(-2.6,6.5,3.3),(2.9,6.0,3.2),(-6.9,1.2,1.1)][i-1]; r=settle(t,HOME-.8+.1*i,HOME+.6+.1*i); bars[i].location=(x+.03*t*(-1)**i,y+3*out_,z+.05*math.sin(t+i)-7*(1-r)); bars[i].rotation_euler=(.12*math.sin(i),.05*(-1)**i,.30*(-1)**i+.02*t)
    a=ease(t,0,3.2,2); p=Vector((0,-9.4-2.7*ease(t,3.0,HOME+.4,2)+.55*ease(t,HOME+.4,9.4,1.5),.15)); g=Vector((0,2,.05)); p.x=.7*ease(t,HOME,15,1.5)-.35; aim(cam,p,g); cam.data.dof.focus_distance=(p-Vector((0,5.8,.2))).length*(1-ease(t,ASK_OFF,HOME-.9))+(p-Vector((0,-.6,0))).length*ease(t,ASK_OFF,HOME-.9); cam.data.dof.aperture_fstop=1.4+1.2*ease(t,HOME-1,HOME)
def animate(f0,f1):
    for f in range(f0-1,f1+2):
        pose(f)
        for o in [num,sub,cam,ask_o,pane,*bars]: key(o,f,'location','rotation_euler')
        front.outputs[0].keyframe_insert('default_value',frame=f); ask.keyframe_insert('default_value',frame=f); back.keyframe_insert('energy',frame=f); cam.data.dof.keyframe_insert('focus_distance',frame=f); cam.data.dof.keyframe_insert('aperture_fstop',frame=f)
        for l in L.values(): l.data.keyframe_insert('energy',frame=f)
def before(f):
    t=f/FPS; dust.o.location=(0,0,0); dust.pose(back_time(t),when,shrink=lambda a:np.clip(1.3-a/5.5,0,1)**.5,fps=-FPS); dust.o.hide_render=t>HOME+.4
