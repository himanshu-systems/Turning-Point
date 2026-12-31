import bpy, sys, math, random, time
from mathutils import Vector
a=dict(x.split('=') for x in sys.argv[1:]); out=a['out']; W,H=map(int,a.get('size','960x540').split('x')); samples=int(a.get('spp','64')); lit=a.get('lit','111111111111'); view=a.get('view','hero')
bpy.ops.wm.read_factory_settings(use_empty=True); sc=bpy.context.scene; random.seed(4)
def lin(h): 
    c=[int(h[i:i+2],16)/255 for i in(1,3,5)]; return tuple(x/12.92 if x<=.04045 else ((x+.055)/1.055)**2.4 for x in c)+(1,)
def mat(n,col,rough=.85,trans=0,emit=0):
    m=bpy.data.materials.new(n); m.use_nodes=True; t=m.node_tree; b=t.nodes['Principled BSDF']; b.inputs['Base Color'].default_value=lin(col); b.inputs['Roughness'].default_value=rough; b.inputs['Specular IOR Level'].default_value=.25
    if emit: b.inputs['Emission Color'].default_value=lin(col); b.inputs['Emission Strength'].default_value=emit
    else:
        nz=t.nodes.new('ShaderNodeTexNoise'); nz.inputs['Scale'].default_value=55; nz.inputs['Detail'].default_value=6; bp=t.nodes.new('ShaderNodeBump'); bp.inputs['Strength'].default_value=.06; bp.inputs['Distance'].default_value=.02
        t.links.new(nz.outputs['Fac'],bp.inputs['Height']); t.links.new(bp.outputs['Normal'],b.inputs['Normal'])
    return m
card=mat('card','#efece4'); card2=mat('card2','#dcd8cd'); base=mat('base','#c9c8c0'); yel=mat('yellow','#f0b92c',.7); tape=mat('tape','#fbf6e6',.6); org=mat('orange','#f0682a',.75); ink=mat('ink','#1b2321',.7); grey=mat('grey','#8f958f',.8)
def box(n,c,s,m,rot=(0,0,0),bev=.008):
    bpy.ops.mesh.primitive_cube_add(size=1,location=c,rotation=rot); o=bpy.context.object; o.name=n; o.scale=s; bpy.ops.object.transform_apply(location=False,rotation=False,scale=True); o.data.materials.append(m)
    if bev: b=o.modifiers.new('b','BEVEL'); b.width=bev; b.segments=2
    return o
GROUPS=[]
def grp(o,g):
    if g not in GROUPS: GROUPS.append(g)
    o.lightgroup=g
def light(loc,e,col,size=.3,rot=(0,0,0),g='sky'):
    d=bpy.data.lights.new('l','AREA'); d.energy=e; d.color=col; d.size=size; o=bpy.data.objects.new('l',d); o.location=loc; o.rotation_euler=rot; o.visible_camera=False; sc.collection.objects.link(o); grp(o,g); return o
WARM=(1,.60,.26); PALE=(1,.86,.68)
def house(ox,oy,lit,tag='',one=False,parcels=True):
    BW,FH,T,D=1.0,1.12,.07,2.3; ww,wh,sill=.56,.70,.24; n,fl=4,3; X0=ox-n*BW/2
    for f in range(fl):
        z=f*FH
        box('sill',(ox,oy,z+sill/2),(n*BW,T,sill),card); top=FH-sill-wh; box('head',(ox,oy,z+FH-top/2),(n*BW,T,top),card)
        for i in range(n+1):
            w=(BW-ww) if 0<i<n else (BW-ww)/2; x=X0+i*BW+(0 if 0<i<n else (w/2 if i==0 else -w/2)); box('pier',(x,oy,z+sill+wh/2),(w,T,wh),card,bev=.004)
        box('band',(ox,oy-T/2-.02,z+.02),(n*BW+.06,.05,.05),card2)
        box('floor',(ox,oy+D/2,z),(n*BW-.09,D-.02,.05),card2,bev=0)
        for i in range(n):
            x=X0+(i+.5)*BW; k=f*n+i
            box('ledge',(x,oy-T/2-.035,z+sill-.015),(ww+.12,.09,.035),card2,bev=.004)
            for s in(-1,1): box('jamb',(x+s*ww/2,oy-T/2-.012,z+sill+wh/2),(.035,.03,wh+.03),card2,bev=.003)
            box('lintel',(x,oy-T/2-.012,z+sill+wh),(ww+.07,.03,.035),card2,bev=.003)
            box('m1',(x,oy+.01,z+sill+wh*.66),(ww,.018,.018),card2,bev=0); box('m2',(x,oy+.01,z+sill+wh/2),(.018,.018,wh),card2,bev=0)
            if i: box('part',(X0+i*BW,oy+D/4,z+FH/2),(.04,D/2,FH),card2,bev=0)
            box('back',(x,oy+D*.42,z+FH/2),(BW-.10,.04,FH),card,bev=0)
            on=lit[k]=='1'; p=.30; r=random.uniform(-.28,.28); px=x+random.uniform(-.05,.05); m=yel if f else tape
            if on and parcels:
                box('parcel',(px,oy+.30,z+sill+p/2-.03),(p*1.12,p,p),m,(0,0,r),.012); box('tape',(px,oy+.30,z+sill+p/2-.03),(p*.22,p*1.015,p*1.015),tape if f else org,(0,0,r),.004)
                box('shelf',(px,oy+.30,z+(sill-.03)/2),(.55,.42,sill-.03),card2,bev=0)
            if on: light((x,oy+.42,z+FH-.10),9.5 if f else 5.5,WARM if f else PALE,.34,g=tag+('g' if not f else 'u' if one else f'w{k-4}'))
    top=fl*FH
    for s in(-1,1): box('side',(ox+s*(n*BW/2-T/2),oy+D/2+.02,top/2),(T,D-.06,top),card)
    box('rear',(ox,oy+D,top/2),(n*BW,T,top),card); box('lid',(ox,oy+D/2,top-.03),(n*BW-.09,D-.02,.05),card2,bev=0)
    # gable roof
    rh=1.05; ov=.22; L=n*BW+ov*2; sl=math.hypot(D/2+ov,rh*(D/2+ov)/(D/2)); ang=math.atan2(rh,D/2)
    for s in(-1,1): 
        c=(ox,oy+D/2+s*(D/4+ov/2),top+rh/2-rh*ov/D+.03); box('roof',c,(L,sl,.055),card2,(-s*ang,0,0))
    for s in(-1,1):
        me=bpy.data.meshes.new('g'); x=ox+s*(n*BW/2-T/2); me.from_pydata([(x,oy,top),(x,oy+D,top),(x,oy+D/2,top+rh)],[],[(0,1,2)]); o=bpy.data.objects.new('g',me); sc.collection.objects.link(o); me.materials.append(card); q=o.modifiers.new('s','SOLIDIFY'); q.thickness=T
    box('chim',(ox+1.2,oy+D*.72,top+rh*.95),(.34,.34,.9),card); box('chimt',(ox+1.2,oy+D*.72,top+rh*.95+.46),(.42,.42,.06),card2)
    # small round window
    return top+rh
def lamp(x,y,on=True,g='lamps'):
    bpy.ops.mesh.primitive_cylinder_add(radius=.022,depth=1.25,location=(x,y,.625)); bpy.context.object.data.materials.append(ink)
    bpy.ops.mesh.primitive_cylinder_add(radius=.07,depth=.04,location=(x,y,.02)); bpy.context.object.data.materials.append(ink)
    bpy.ops.mesh.primitive_uv_sphere_add(radius=.085,location=(x,y,1.31),segments=32,ring_count=16); b=bpy.context.object; bpy.ops.object.shade_smooth(); b.data.materials.append(mat('bulb','#ffe2ae',emit=9) if on else card2); grp(b,g)
    if on:
        d=bpy.data.lights.new('p','POINT'); d.energy=6; d.color=PALE; d.shadow_soft_size=.09; o=bpy.data.objects.new('p',d); o.location=(x,y-.12,1.31); sc.collection.objects.link(o); grp(o,g)
def tree(x,y,h):
    for k in range(3): bpy.ops.mesh.primitive_cone_add(vertices=7,radius1=h*(.30-.07*k),depth=h*.42,location=(x,y,h*(.36+.24*k)),rotation=(0,0,random.random())); bpy.context.object.data.materials.append(card)
    bpy.ops.mesh.primitive_cylinder_add(radius=.03,depth=h*.2,location=(x,y,h*.1)); bpy.context.object.data.materials.append(card2)
def strip(pts,w=.34):
    vs=[];fs=[];N=260; cu=[]
    for i in range(N):
        t=i/(N-1)*(len(pts)-1); k=min(int(t),len(pts)-2); u=t-k; p=[pts[max(0,k-1)],pts[k],pts[k+1],pts[min(len(pts)-1,k+2)]]
        cu.append(Vector([.5*((2*p[1][j])+(-p[0][j]+p[2][j])*u+(2*p[0][j]-5*p[1][j]+4*p[2][j]-p[3][j])*u*u+(-p[0][j]+3*p[1][j]-3*p[2][j]+p[3][j])*u**3) for j in range(3)]))
    for i,c in enumerate(cu):
        d=(cu[min(i+1,N-1)]-cu[max(i-1,0)]); s=Vector((d.y,-d.x,0)).normalized()*w/2; vs+= [c+s,c-s]
    fs=[(2*i,2*i+1,2*i+3,2*i+2) for i in range(N-1)]
    me=bpy.data.meshes.new('strip'); me.from_pydata([tuple(v) for v in vs],[],fs); o=bpy.data.objects.new('strip',me); sc.collection.objects.link(o); me.materials.append(org); q=o.modifiers.new('s','SOLIDIFY'); q.thickness=.012
    for f in me.polygons: f.use_smooth=True
    for i in range(6,N-6,5): # lines of writing
        c=cu[i]; d=(cu[i+1]-cu[i-1]).normalized(); l=w*random.uniform(.35,.72); r=math.atan2(d.y,d.x); s=Vector((d.y,-d.x,0)).normalized(); b=box('w',tuple(c+s*(-(w*.78-l)/2)+Vector((0,0,.012))),(.022,l,.004),ink,(0,-math.asin(max(-1,min(1,d.z))),r),0)
vs=[];prof=[(-40,-.06),(9,-.06)]+[(9+12*math.sin(q/24*math.pi/2),-.06+12*(1-math.cos(q/24*math.pi/2))) for q in range(1,25)]+[(21,60)]
for y,z in prof: vs+=[(-90,y,z),(90,y,z)]
me=bpy.data.meshes.new('cyc'); me.from_pydata(vs,[],[(2*i,2*i+1,2*i+3,2*i+2) for i in range(len(prof)-1)]); cy=bpy.data.objects.new('cyc',me); sc.collection.objects.link(cy); me.materials.append(mat('dusk','#5b7391',.95))
for f in me.polygons: f.use_smooth=True

def trees(ox=0,s=1): tree(ox-2.75*s,.8,1.5); tree(ox+2.75*s,.3,1.15); tree(ox+2.95*s,1.5,1.7)
def plinth(ox=0,w=6.9,d=5.0): box('plinth',(ox,.35,0),(w,d,.12),base,bev=.02)
def aim(o,t): o.rotation_euler=(Vector(t)-o.location).to_track_quat('-Z','Y').to_euler()
ALL='1'*12; frames=1; kx=-7; key=230; animate=None
LONG=[(-2.30,-.35,.075),(-2.55,-1.0,.08),(-1.9,-1.32,.10),(-.9,-1.12,.19),(.1,-1.3,.09),(1.2,-1.15,.17),(2.2,-1.32,.085),(3.2,-1.2,.10),(3.62,-1.35,.04),(3.95,-1.7,-.0),(4.9,-1.9,.0),(6.6,-1.5,.06),(8.8,-2.0,.0)]
def note(ox): strip([(ox-2.15,-.3,.075),(ox-2.2,-1.0,.08),(ox-1.25,-1.25,.12),(ox-.25,-1.05,.18),(ox+.75,-1.3,.09),(ox+1.75,-1.1,.15),(ox+2.25,-1.35,.07)])
UP='111100000000' if a.get('gone') else ALL
if view in('hero','side'):
    plinth(); house(0,-.1,UP); trees(); strip(LONG)
    for i in range(5): lamp(-2.35+i*1.12,-1.62,g=f'l{i}')
    cam=(-5.6,-11.8,3.5); tgt=(.62,0,1.72); lens=38; foc=(0,-.1,2)
    if view=='side': tgt=(-3.05,0,1.72); lens=39; cam=(-4.3,-13.2,3.3)
elif view=='three':          # what comes back: from the files, from the disk, from the Point
    for n,ox in enumerate((-5.9,0,5.9)): plinth(ox,5.3,4.6); house(ox,-.1,ALL if n==2 else '111100000000' if n==1 else '0'*12,tag='abc'[n],one=(n!=2))
    cam=(0,-26,4.2); tgt=(0,0,2.1); lens=50; foc=(0,-.1,2)
elif view=='plan':           # the drawing, the house, the house with its lights on
    plinth(-5.9,5.3,4.6); sheet=box('sheet',(-5.9,-.1,2.35),(4.1,.03,4.2),mat('blueprint','#24548f',.8),(-.14,0,0),bev=0); line=mat('chalk','#e8f0fa',.9)
    def ln(x,z,w,h): b=box('ln',(0,0,0),(w,.012,h),line,bev=0); b.parent=sheet; b.location=(x,-.022,z)
    for z in(-1.65,-.72,.21,1.14): ln(0,z,2.9,.028)
    for x in(-1.45,1.45): ln(x,-.25,.028,2.8)
    for f in range(3):
        for i in range(4):
            cx=-1.09+i*.727; cz=-1.19+f*.93
            for s in(-1,1): ln(cx+s*.19,cz,.02,.5); ln(cx,cz+s*.25,.40,.02)
    for s in(-1,1): b=box('ln',(0,0,0),(1.72,.012,.028),line,bev=0); b.parent=sheet; b.location=(s*.80,-.022,1.47); b.rotation_euler=(0,s*.41,0)
    for s in(-1.5,1.5): box('leg',(-5.9+s,.62,1.05),(.09,.09,2.35),card2,(.55,0,0))
    for n,ox in((1,0),(2,5.9)): plinth(ox,5.3,4.6); house(ox,-.1,ALL if n==2 else '111100000000',tag='abc'[n],one=(n!=2))
    cam=(0,-26,4.2); tgt=(0,0,2.1); lens=50; foc=(0,-.1,2)
elif view=='twins':
    for n,ox in((0,-3.15),(1,3.15)): plinth(ox,5.6,4.6); house(ox,-.1,ALL,tag='ab'[n],one=True)
    note(-3.15); cam=(0,-19.5,3.6); tgt=(0,0,2.35); lens=50; foc=(0,-.1,2)
elif view=='seal':           # what the program broke: no light upstairs, and the wrong words outside
    plinth(0,5.9,4.6); house(0,-.1,'111100000000',one=True); note(0)
    cam=(0,-19.5,3.6); tgt=(-2.9,0,2.25); lens=52; foc=(0,-.1,2)
elif view=='box':
    box('lid',(0,.55,2.72),(5.2,3.9,5.3),card,bev=.03)
    cam=(0,-19.5,3.6); tgt=(-2.9,0,2.25); lens=52; foc=(0,-1.6,2)
elif view=='fake':
    bpy.data.objects.remove(cy); vs=[]; rings=[(.01,-.06),(20,-.06)]+[(20+14*math.sin(q/20*math.pi/2),-.06+14*(1-math.cos(q/20*math.pi/2))) for q in range(1,21)]+[(34,60)]; M=96
    for R_,z in rings: vs+=[(R_*math.cos(m/M*math.tau),R_*math.sin(m/M*math.tau),z) for m in range(M)]
    me=bpy.data.meshes.new('cyc'); me.from_pydata(vs,[],[(i*M+m,i*M+(m+1)%M,(i+1)*M+(m+1)%M,(i+1)*M+m) for i in range(len(rings)-1) for m in range(M)]); cy=bpy.data.objects.new('cyc',me); sc.collection.objects.link(cy); me.materials.append(mat('dusk2','#5b7391',.95))
    for f in me.polygons: f.use_smooth=True
    plinth(); box('front',(0,0,1.75),(4.1,.05,3.42),card); wy=mat('paint','#ffca70',emit=.85); wd=mat('paint2','#e09a20',emit=.35)
    me=bpy.data.meshes.new('gable'); me.from_pydata([(-2.3,-.025,3.42),(2.3,-.025,3.42),(1.9,-.025,4.35),(-1.9,-.025,4.35)],[],[(0,1,2,3)]); o=bpy.data.objects.new('gable',me); sc.collection.objects.link(o); me.materials.append(card2); q=o.modifiers.new('s','SOLIDIFY'); q.thickness=.05
    for f in range(3):
        for i in range(4):
            x=-1.5+i; z=f*1.12+.62; box('pw',(x,-.03,z),(.56,.012,.70),wy,bev=0); box('pf',(x,-.04,z),(.022,.012,.70),card2,bev=0); box('pf2',(x,-.04,z+.1),(.56,.012,.022),card2,bev=0); box('pp',(x-.04,-.042,z-.2),(.3,.012,.28),wd,bev=0)
    for s in(-1.5,0,1.5): box('prop',(s,.78,1.42),(.09,.09,3.2),org if s==0 else card2,(.50,0,0)); box('foot',(s,1.55,.09),(.5,.5,.07),card2)
    trees(); light((-3,-8,5),150,PALE,2.5); frames=int(a.get('frames','78')); R=11.6
    def animate(u):
        e=u*u*(3-2*u); ang=math.radians(-101+e*(122)); co.location=(math.cos(ang)*R,math.sin(ang)*R+.3,2.6+e*.9); aim(co,(0,.45*e,1.95)); c.dof.focus_distance=R-.6*e
elif view=='split':          # one living house becomes two
    frames=int(a.get('frames','40')); before=set(sc.objects); plinth(0,5.6,4.6); house(0,-.1,ALL,one=True); first=[o for o in sc.objects if o not in before]
    e1=bpy.data.objects.new('e1',None); e2=bpy.data.objects.new('e2',None); [sc.collection.objects.link(e) for e in(e1,e2)]
    for o in first:
        d=o.copy(); sc.collection.objects.link(d)
        if d.type=='LIGHT': d.visible_camera=False
        if o.type=='LIGHT': d.data=o.data.copy(); o['full']=d['full']=o.data.energy
        o.parent=e1; d.parent=e2
    cam=(0,-19.5,3.6); tgt=(0,0,2.35); lens=50; foc=(0,-.1,2)
    def animate(u): e=u*u*(3-2*u); e1.location.x=-3.15*e; e2.location.x=3.15*e; e2.location.y=.05*(1-e); [setattr(o,'hide_render',e<.004) for o in e2.children]; [setattr(o.data,'energy',o['full']*(.5+.5*min(1,e*4) if e>=.004 else 1)) for x in(e1,e2) for o in x.children if o.type=='LIGHT']
w=bpy.data.worlds.new('w'); sc.world=w; w.use_nodes=True; bg=w.node_tree.nodes['Background']; bg.inputs[0].default_value=lin('#6f8fb8'); bg.inputs[1].default_value=.16
def aim(o,t): o.rotation_euler=(Vector(t)-o.location).to_track_quat('-Z','Y').to_euler()

k=light((kx,-6,9),key,(.62,.76,1),5); aim(k,(0,0,1)); r=light((8,7,6),190,(.55,.70,1),4); aim(r,(0,0,2)); w.lightgroup='sky'
if view in('three','plan'): k.data.energy=520; k.data.size=9; k2=light((9,-9,9),260,(.62,.76,1),8); aim(k2,(4,0,1))
c=bpy.data.cameras.new('c'); co=bpy.data.objects.new('c',c); sc.collection.objects.link(co); c.lens=lens if view!='fake' else 36; sc.camera=co; c.dof.use_dof=True; c.dof.aperture_fstop=.55
if view=='fake': c.lens=36; animate(0)
else: co.location=cam; aim(co,tgt); c.dof.focus_distance=(Vector(foc)-co.location).length
if view=='box': cy.visible_camera=False; sc.render.film_transparent=True
