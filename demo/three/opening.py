"""Shot A, the opening, and shot D, the ending: the same metal figure breaks into particles, and comes back.
A (0-330): 5/5 comes at the lens, breaks up, a question mark lights behind smoked glass, one delivery stays whole.
D (0-420): the question mark once more, the particles come home as 12/12, eight deliveries light up, the name."""
from world import *
import random
def field(p,seed=0):
    """a smooth noise without a library: a few crossed waves"""
    r=np.random.default_rng(seed); o=np.zeros(len(p))
    for k in range(9):
        w=r.normal(size=3); w/=np.linalg.norm(w); f=1.1+.75*k; o+=np.sin(p@w*f+r.uniform(0,6.28))/(1+.55*k)
    return o/2.6
def curl(p,t,seed):
    r=np.random.default_rng(seed); o=np.zeros_like(p)
    for k in range(6):
        w=r.normal(size=3); w=w/np.linalg.norm(w)*(.5+.42*k); a=np.cross(w,r.normal(size=3)); o+=np.outer(np.cos(p@w+t*(.25+.1*k)+r.uniform(0,6.28)),a)/(1+k*.6)
    return o
def dissolving(m,color=EMERALD,way=1):
    """a copy of a metal that is there only behind a moving front; `front` is keyframed"""
    m=m.copy(); t=m.node_tree; b=t.nodes['Principled BSDF']; g=node(m,'NewGeometry'); s=node(m,'SeparateXYZ'); n=node(m,'TexNoise'); n.inputs['Scale'].default_value=2.4; n.inputs['Detail'].default_value=7; n.inputs['Roughness'].default_value=.62
    t.links.new(g.outputs['Position'],s.inputs[0]); t.links.new(g.outputs['Position'],n.inputs['Vector'])
    def math_(op,a,b_): k=node(m,'Math',operation=op); [t.links.new(v,k.inputs[i]) if not isinstance(v,(int,float)) else setattr(k.inputs[i],'default_value',v) for i,v in enumerate((a,b_))]; return k.outputs[0]
    f=node(m,'Value'); f.name='front'; d=math_('SUBTRACT',math_('ADD',math_('MULTIPLY',s.outputs['X'],way),math_('MULTIPLY',n.outputs[0],2.6)),f.outputs[0])   # >0: still whole
    t.links.new(math_('GREATER_THAN',d,0.),b.inputs['Alpha']); e=math_('LESS_THAN',d,.05); b.inputs['Emission Color'].default_value=(*color,1); t.links.new(math_('MULTIPLY',e,7.),b.inputs['Emission Strength']); return m,f
CUBE=np.array([(x,y,z) for x in(-1,1) for y in(-1,1) for z in(-1,1)],float); FACES=np.array([(0,1,3,2),(4,6,7,5),(0,4,5,1),(2,3,7,6),(0,2,6,4),(1,5,7,3)])
class Dust:
    """the particles: small milled chips. Where each one is, is a function of time, so any picture can be rendered on its own"""
    def __init__(s,src,count,mat_,seed=3,size=(.007,.021)):
        me=src.data; me.calc_loop_triangles(); M_=np.array(src.matrix_world); v=np.empty(len(me.vertices)*3); me.vertices.foreach_get('co',v); v=v.reshape(-1,3)@M_[:3,:3].T+M_[:3,3]; tri=np.array([t.vertices[:] for t in me.loop_triangles])
        a,b,c=v[tri[:,0]],v[tri[:,1]],v[tri[:,2]]; ar=np.linalg.norm(np.cross(b-a,c-a),axis=1); r=np.random.default_rng(seed); i=r.choice(len(tri),count,p=ar/ar.sum()); u=r.random((count,2)); q=u.sum(1)>1; u[q]=1-u[q]
        s.home=a[i]+(b-a)[i]*u[:,:1]+(c-a)[i]*u[:,1:]; s.home[:,1]+=r.uniform(-.04,.04,count); s.size=r.uniform(*size,count)*np.where(r.random(count)<.04,2.1,1.); s.r=r; s.n=count
        s.spin=r.normal(size=(count,3)); s.rate=r.uniform(1.5,7,count); s.push=r.normal(size=(count,3))*np.array([.35,.5,.42])+np.array([.25,-.55,.12]); s.noise=field(s.home,5); s.off=r.uniform(0,.10,count)
        o=bpy.data.objects.new('dust',bpy.data.meshes.new('dust')); bpy.context.scene.collection.objects.link(o); o.data.materials.append(mat_); s.o=o; m=o.data; m.vertices.add(8*count); m.loops.add(24*count); m.polygons.add(6*count)
        m.loops.foreach_set('vertex_index',(FACES[None]+8*np.arange(count)[:,None,None]).ravel()); m.polygons.foreach_set('loop_start',np.arange(0,24*count,4)); m.polygons.foreach_set('use_smooth',np.zeros(6*count,bool)); m.update(calc_edges=True); s.v=m.attributes.new('velocity','FLOAT_VECTOR','POINT')
    def at(s,t,when):
        """t seconds; when(home,noise) -> the second each chip lets go"""
        a=np.maximum(0,t-when(s.home,s.noise)-s.off); k=(1-np.exp(-1.15*a))/1.15; p=s.home+s.push*(k*1.9)[:,None]+curl(s.home*.55,0,8)*(.30*a**1.6/(1+.25*a))[:,None]; p[:,2]+=.10*a**1.7*np.sin(s.home[:,0]*1.3); p[:,0]+=.85*a**2; p[:,1]-=.55*a**2
        return p,a
    def pose(s,t,when,shrink=lambda a:1.,fps=FPS):
        p,a=s.at(t,when); p2,_=s.at(t+1/fps,when); th=s.rate*np.minimum(a,3)+s.off*60; ax=s.spin/np.linalg.norm(s.spin,axis=1)[:,None]; c,n=np.cos(th),np.sin(th)
        size=s.size*np.where(a>0,1,0)*shrink(a); cu=CUBE*np.array([1,.55,.8]); x=cu[None]*size[:,None,None]; cr=np.cross(ax[:,None],x); dt=(x*ax[:,None]).sum(-1,keepdims=True); v=x*c[:,None,None]+cr*n[:,None,None]+ax[:,None]*dt*(1-c)[:,None,None]+p[:,None]
        s.o.data.vertices.foreach_set('co',v.ravel().astype(np.float32)); s.v.data.foreach_set('vector',np.repeat((p2-p)*FPS,8,axis=0).ravel().astype(np.float32)); s.o.data.update()
def lights():
    """a broad soft key behind the lens that the metal mirrors as a gradient, narrow rims from behind"""
    L={}; L['key']=area((-4.5,-14.5,6.2),(0,0,.2),(10,4.6),1500,(1,.975,.94)); L['top']=area((3.5,-12,8.5),(0,0,.5),(9,1.6),420,(.95,.98,1)); L['rimR']=area((7,3.4,3.6),(0,0,0),(.4,7),520,(.90,1,.95)); L['rimL']=area((-7.2,4,1.5),(0,0,.4),(.3,7),420); L['edge']=area((0,5.5,6.5),(0,0,0),(11,.5),420); return L
POWER={'key':1500,'top':420,'rimR':520,'rimL':420,'edge':420}
def faces(o,front,side):
    """the front of a letter gets one material, its flanks another"""
    me=o.data; me.materials.clear(); me.materials.append(front); me.materials.append(side)
    for p in me.polygons: p.material_index=0 if p.normal.y<-.97 else 1
def neon(name):
    """light behind frosted glass: brightest in the middle, a little uneven"""
    m=glow(name,EMERALD,0.); t=m.node_tree; b=t.nodes['Principled BSDF']; v=node(m,'Value'); g=node(m,'NewGeometry'); s=node(m,'SeparateXYZ'); t.links.new(g.outputs['Position'],s.inputs[0]); r=node(m,'MapRange'); r.inputs['From Min'].default_value=-2.2; r.inputs['From Max'].default_value=2.6; r.inputs['To Min'].default_value=.45; r.inputs['To Max'].default_value=1.35; t.links.new(s.outputs['Z'],r.inputs['Value']); k=node(m,'Math',operation='MULTIPLY'); t.links.new(r.outputs[0],k.inputs[0]); t.links.new(v.outputs[0],k.inputs[1]); t.links.new(k.outputs[0],b.inputs['Emission Strength']); return m,v.outputs[0]
def question(M,at,scale=1.):
    """a pane of smoked glass, and behind it the question"""
    e=empty(at); pane=box(5.4*scale,.14,6.2*scale,M['smoke'],bevel=.05,seg=4,parent=e); pane.rotation_euler=(math.radians(9),0,0); q=as_mesh(text('?',4.2*scale,'ArchivoX8',depth=.55,bevel=.035)); q.parent=e; q.location=(0,1.25,.22); m,v=neon('ask'); faces(q,m,M['steel'])
    back=area((at[0],at[1]+3.4,at[2]),(at[0],at[1],at[2]),(3.4*scale,4.2*scale),0,EMERALD); back.visible_glossy=False; return e,q,v,back.data
