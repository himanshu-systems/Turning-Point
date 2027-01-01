"""The world of the film: milled metal, smoked glass, one emerald light. Everything is real geometry, rendered by Cycles.
X to the right, Z up, the camera looks along +Y."""
import bpy, math, numpy as np, os, sys
from mathutils import Vector, Matrix
HERE=os.path.dirname(os.path.abspath(__file__)); FONTS=HERE+'/fonts'
FPS=30; EMERALD=(.035,.80,.40); RED=(.9,.09,.07)
def clear():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    for f in('ArchivoX8','ArchivoX6','ArchivoS5','GeistMono-500','GeistMono-600'): bpy.data.fonts.load(f'{FONTS}/{f}.ttf').name=f
# ---------- materials
def mat(name,**k):
    m=bpy.data.materials.new(name); m.use_nodes=True; b=m.node_tree.nodes['Principled BSDF']
    for a,v in k.items(): b.inputs[a.replace('_',' ')].default_value=(*v,1) if isinstance(v,tuple) and len(v)==3 else v
    return m
def node(m,kind,**k):
    n=m.node_tree.nodes.new('ShaderNode'+kind)
    for a,v in k.items(): setattr(n,a,v)
    return n
def brushed(name,color,rough=.26,scale=(3,3,220),strength=.10,aniso=.55):
    m=mat(name,Base_Color=color,Metallic=1.,Roughness=rough,Anisotropic=aniso); t=m.node_tree; b=t.nodes['Principled BSDF']
    co=node(m,'TexCoord'); mp=node(m,'Mapping'); mp.inputs['Scale'].default_value=scale; n=node(m,'TexNoise'); n.inputs['Scale'].default_value=2.2; n.inputs['Detail'].default_value=5
    r=node(m,'MapRange'); r.inputs['To Min'].default_value=rough*.72; r.inputs['To Max'].default_value=rough*1.35; bu=node(m,'Bump'); bu.inputs['Strength'].default_value=strength; bu.inputs['Distance'].default_value=.004
    t.links.new(co.outputs['Object'],mp.inputs['Vector']); t.links.new(mp.outputs['Vector'],n.inputs['Vector']); t.links.new(n.outputs[0],r.inputs['Value']); t.links.new(r.outputs[0],b.inputs['Roughness']); t.links.new(n.outputs[0],bu.inputs['Height']); t.links.new(bu.outputs[0],b.inputs['Normal'])
    return m
def glow(name,color,power): return mat(name,Base_Color=(0,0,0),Emission_Color=color,Emission_Strength=power,Roughness=.4)
def materials():
    M={}
    M['metal']=brushed('metal',(.62,.63,.63),rough=.24,scale=(2.2,2.2,160),strength=.035,aniso=.7); M['graphite']=brushed('graphite',(.052,.057,.057),rough=.34,strength=.06); M['shell']=brushed('shell',(.105,.113,.112),rough=.30,scale=(2,2,120),strength=.03); M['steel']=brushed('steel',(.27,.285,.285),rough=.30)
    M['glass']=mat('glass',Base_Color=(.70,.86,.79),Roughness=.02,IOR=1.45,Transmission_Weight=1.,Specular_IOR_Level=.5)
    M['smoke']=mat('smoke',Base_Color=(.16,.20,.185),Roughness=.05,IOR=1.45,Transmission_Weight=1.)
    M['black']=mat('black',Base_Color=(.004,.005,.005),Roughness=.5)
    M['floor']=mat('floor',Base_Color=(.006,.007,.007),Roughness=.16,Specular_IOR_Level=.55)
    f=M['floor']; t=f.node_tree; n=node(f,'TexNoise'); n.inputs['Scale'].default_value=1.3; n.inputs['Detail'].default_value=6; r=node(f,'MapRange'); r.inputs['To Min'].default_value=.10; r.inputs['To Max'].default_value=.26
    c=node(f,'TexCoord'); t.links.new(c.outputs['Object'],n.inputs['Vector']); t.links.new(n.outputs[0],r.inputs['Value']); t.links.new(r.outputs[0],t.nodes['Principled BSDF'].inputs['Roughness'])
    M['text']=glow('text',EMERALD,5.); M['white']=glow('white',(.75,.85,.80),1.6); M['red']=glow('red',RED,4.); M['etch']=mat('etch',Base_Color=(.75,.80,.78),Metallic=1.,Roughness=.5)
    return M
# ---------- shapes
def link(o,m=None):
    bpy.context.scene.collection.objects.link(o)
    if m is not None: o.data.materials.append(m)
    return o
def text(s,size,font='ArchivoX6',depth=.0,bevel=.0,m=None,align='CENTER',at=(0,0,0),seg=3,parent=None,track=1.):
    c=bpy.data.curves.new('t','FONT'); c.body=s; c.font=bpy.data.fonts[font]; c.size=size; c.extrude=depth/2; c.bevel_depth=bevel; c.bevel_resolution=seg; c.align_x=align; c.align_y='CENTER'; c.space_character=track; c.resolution_u=10
    o=link(bpy.data.objects.new('t',c),m); o.rotation_euler=(math.pi/2,0,0); o.location=at; o.parent=parent; return o
def as_mesh(o):
    bpy.context.view_layer.update(); dg=bpy.context.evaluated_depsgraph_get(); me=bpy.data.meshes.new_from_object(o.evaluated_get(dg)); me.transform(o.matrix_world); n=bpy.data.objects.new(o.name+'m',me); bpy.context.scene.collection.objects.link(n); bpy.data.objects.remove(o); bpy.context.view_layer.update(); return n
def box(sx,sy,sz,m=None,at=(0,0,0),bevel=.03,seg=3,parent=None):
    me=bpy.data.meshes.new('b'); v=[(x*sx/2,y*sy/2,z*sz/2) for x in(-1,1) for y in(-1,1) for z in(-1,1)]; me.from_pydata(v,[],[(0,1,3,2),(4,6,7,5),(0,4,5,1),(2,3,7,6),(0,2,6,4),(1,5,7,3)])
    o=link(bpy.data.objects.new('b',me),m); o.location=at; o.parent=parent
    if bevel: b=o.modifiers.new('b','BEVEL'); b.width=bevel; b.segments=seg; b.limit_method='NONE'
    for p in me.polygons: p.use_smooth=True
    w=o.modifiers.new('n','WEIGHTED_NORMAL'); w.keep_sharp=True
    return o
def empty(at=(0,0,0),parent=None): o=bpy.data.objects.new('e',None); bpy.context.scene.collection.objects.link(o); o.location=at; o.parent=parent; return o
ROWS=[('rcp-1295a0-05-a57d','05','500'),('rcp-1295a0-06-5bf5','03','300'),('rcp-1295a0-07-4708','06','600'),('rcp-1295a0-08-a47c','07','700'),('rcp-1295a0-09-6495','08','800'),('rcp-1295a0-10-af7e','08','800'),('rcp-1295a0-11-11da','09','900'),('rcp-1295a0-12-547e','10','1000')]
BAR=(4.9,.15,.40); SIZE=.212; BAR_TEXT=36*.6*SIZE
# the deliveries of the run with the real model (seed 305)
ROWS305=[('rcp-ae92a6-05-4e2a','05','500'),('rcp-ae92a6-06-3d3e','03','300'),('rcp-ae92a6-07-0930','06','600'),('rcp-ae92a6-08-e34d','07','700'),('rcp-ae92a6-09-74ea','08','800'),('rcp-ae92a6-10-c53a','08','800'),('rcp-ae92a6-11-3fdd','09','900'),('rcp-ae92a6-12-bfde','10','1000')]
def bar(M,row,at=(0,0,0),parent=None,lit=True,s=1.):
    """one delivery: a bar of glass with the same words as its row on the live screen, in the same type"""
    e=empty(at,parent); box(*BAR,M['glass'],bevel=.045,seg=4,parent=e); r,i,u=row; y=-BAR[1]/2-.004
    k=.6*SIZE; x0=-18*k; T=lambda w,col,m: text(w,SIZE*s,'GeistMono-500',m=m,align='LEFT',at=(x0+col*k,y,-.004),parent=e); T(r,0,M['text'] if lit else M['etch']); T(f'item {i}',22,M['white']); T(u.rjust(5).strip(),36-len(u),M['white'])
    return e
def area(at,to,size,power,color=(1,1,1),shape='RECTANGLE',spread=math.pi):
    l=bpy.data.lights.new('a','AREA'); l.shape=shape; l.size,l.size_y=size; l.energy=power; l.color=color; l.spread=spread; o=bpy.data.objects.new('a',l); bpy.context.scene.collection.objects.link(o); o.location=at; o.rotation_euler=(Vector(to)-Vector(at)).to_track_quat('-Z','Y').to_euler(); o.visible_camera=False; o.visible_transmission=False; return o
def camera(at,to,lens=50,fstop=None,focus=None):
    c=bpy.data.cameras.new('c'); c.lens=lens; c.sensor_width=36; o=bpy.data.objects.new('c',c); bpy.context.scene.collection.objects.link(o); aim(o,at,to); bpy.context.scene.camera=o
    if fstop: c.dof.use_dof=True; c.dof.aperture_fstop=fstop; c.dof.focus_distance=focus or (Vector(to)-Vector(at)).length
    return o
def aim(o,at,to,roll=0): o.location=at; q=(Vector(to)-Vector(at)).to_track_quat('-Z','Y'); o.rotation_euler=(q.to_matrix()@Matrix.Rotation(roll,3,'Z')).to_euler()
# ---------- movement
def ease(t,a,b,p=3):  # slow at both ends
    x=min(1,max(0,(t-a)/(b-a))); return x**p/(x**p+(1-x)**p)
def out(t,a,b,p=4): x=min(1,max(0,(t-a)/(b-a))); return 1-(1-x)**p
def settle(t,a,b,over=.06):  # arrives with weight: a short overshoot, then rest
    x=max(0,(t-a)/(b-a)); 
    if x>=2.2: return 1.
    return 1-math.exp(-5.2*x)*(math.cos(4.4*x)+.55*math.sin(4.4*x)*(1+over)) if x>0 else 0.
def key(o,f,*paths):
    for p in paths: o.keyframe_insert(p,frame=f)
# ---------- rendering
def setup(w=1920,h=1080,spp=32,blur=True,threads=0):
    s=bpy.context.scene; s.render.engine='CYCLES'; s.render.resolution_x=w; s.render.resolution_y=h; s.render.resolution_percentage=100; s.render.fps=FPS
    c=s.cycles; c.device='CPU'; c.samples=spp; c.use_adaptive_sampling=True; c.adaptive_threshold=.03; c.use_denoising=True; c.denoiser='OPENIMAGEDENOISE'; c.denoising_input_passes='RGB_ALBEDO_NORMAL'; c.denoising_prefilter='FAST'
    c.max_bounces=8; c.glossy_bounces=4; c.transmission_bounces=7; c.diffuse_bounces=1; c.transparent_max_bounces=12; c.caustics_reflective=False; c.caustics_refractive=False; c.sample_clamp_indirect=4.; c.blur_glossy=.6
    s.render.use_persistent_data=True; s.render.use_motion_blur=blur; s.render.motion_blur_shutter=.45
    if threads: s.render.threads_mode='FIXED'; s.render.threads=threads
    w_=bpy.data.worlds.new('w'); s.world=w_; w_.use_nodes=True; w_.node_tree.nodes['Background'].inputs[0].default_value=(.10,.125,.118,1); w_.node_tree.nodes['Background'].inputs[1].default_value=.035
    s.view_settings.view_transform='Raw'; s.render.image_settings.file_format='OPEN_EXR'; s.render.image_settings.color_depth='16'; s.render.image_settings.exr_codec='ZIP'
def grade(exr,jpg,seed=0,bloom=.55):
    """film curve, bloom, vignette """
    import OpenEXR; from PIL import Image
    f=OpenEXR.File(exr); ch=f.channels(); k=next(iter(ch)); a=ch[k].pixels if ch[k].pixels.ndim==3 else np.stack([ch[c].pixels for c in 'RGB'],-1); a=np.nan_to_num(a[...,:3].astype(np.float32)).clip(0,60); h,w,_=a.shape
    def down(x): return (x[0::2,0::2]+x[1::2,0::2]+x[0::2,1::2]+x[1::2,1::2])/4
    def blur(x,n):
        g=np.exp(-np.linspace(-2.2,2.2,2*n+1)**2/2); g/=g.sum()
        for ax in(0,1): x=np.apply_along_axis(lambda v:np.convolve(np.pad(v,n,mode='edge'),g,'valid'),ax,x) if False else conv(x,g,ax)
        return x
    def conv(x,g,ax):
        n=len(g)//2; p=np.pad(x,[(n,n) if i==ax else (0,0) for i in range(3)],mode='edge'); o=np.zeros_like(x); L=x.shape[ax]
        for i,c in enumerate(g): o+=c*np.take(p,range(i,i+L),axis=ax) if False else c*(p[i:i+L] if ax==0 else p[:,i:i+L])
        return o
    H=h//8*8; W=w//8*8; b=np.maximum(a[:H,:W]-.85,0); d=down(down(b)); s1=blur(d,6); s2=blur(down(d),14); up=lambda x,k: np.asarray([np.asarray(Image.fromarray(x[...,i]).resize((w,h),Image.BICUBIC)) for i in range(3)]).transpose(1,2,0)
    a=a+bloom*(.38*up(s1,4)+.62*up(s2,8)).clip(0)
    y,x=np.mgrid[0:h,0:w]; r=((x/w-.5)**2+(y/h-.5)**2*.7)*4; a*=(1-.20*r.clip(0,1.4))[...,None]
    l=a.max(-1,keepdims=True); a=a+(l-a)*(.55*np.clip((l-1.2)/6,0,1)); a=a*1.12  # only the very brightest goes towards white
    t=lambda x:(x*(2.51*x+.03))/(x*(2.43*x+.59)+.14); a=t(a*.72).clip(0,1); a=np.where(a<=.0031308,12.92*a,1.055*np.power(a,1/2.4)-.055)
    if jpg.endswith('.rgb48'): (a.clip(0,1)*65535+.5).astype('<u2').tofile(jpg); return   # for the film: 16 bits, the grain comes last
    a=a+np.random.default_rng(seed).normal(0,1,(h,w,1)).astype(np.float32)*.008
    Image.fromarray((a.clip(0,1)*255+.5).astype(np.uint8)).save(jpg,quality=96,subsampling=0)
def shoot(frame,jpg):
    s=bpy.context.scene; s.frame_set(frame); t=jpg.rsplit('.',1)[0]+'.exr'; s.render.filepath=t; bpy.ops.render.render(write_still=True); grade(t,jpg,seed=frame); os.remove(t)
