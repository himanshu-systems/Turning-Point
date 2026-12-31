"""One save of the whole machine, as a thing you can hold: a milled block. In its window the memory, in its slot the program."""
from opening import *
W,D,H=1.62,1.5,1.9; POWER_KEY=2300
class Block:
    def __init__(s,M,name,x,lit=True,plate=None,ok=True,rows=ROWS):
        s.e=empty((x,0,0)); s.x=x; b=-H/2
        s.body=box(W,D,H,M['shell'],bevel=.07,seg=5,parent=s.e)
        cut=box(1.30,.5,1.00,None,at=(0,-D/2,-.13),bevel=.05,seg=4,parent=s.e); cut.hide_render=True; cut.display_type='WIRE'; k=s.body.modifiers.new('win','BOOLEAN'); k.object=cut; k.operation='DIFFERENCE'; k.solver='EXACT'
        slot=box(1.24,.24,.9,None,at=(0,0,H/2-.05),bevel=0,parent=s.e); slot.hide_render=True; k=s.body.modifiers.new('slot','BOOLEAN'); k.object=slot; k.operation='DIFFERENCE'; k.solver='EXACT'
        frame=box(1.36,.03,1.06,M['steel'],at=(0,-D/2+.004,-.13),bevel=.012,parent=s.e); hole=box(1.27,.2,.97,None,at=(0,-D/2,-.13),bevel=.04,parent=s.e); hole.hide_render=True; k=frame.modifiers.new('h','BOOLEAN'); k.object=hole; k.operation='DIFFERENCE'; k.solver='EXACT'
        text(name,.30,'ArchivoX8',depth=.012,m=glow('name',(.80,.88,.84),.72),at=(-.42,-D/2-.012,.62),parent=s.e)
        s.dot=glow('dot',EMERALD if lit else RED,3.); d=box(.10,.03,.10,s.dot,at=(.55,-D/2-.006,.62),bevel=.012,parent=s.e)
        s.rows=[]; k=.6*.0545; x0=-18*k
        for i,(r,it,u) in enumerate(rows):
            g=glow('row',EMERALD,0.); w=glow('rw',(.75,.85,.80),0.); y=-D/2+.10; z=.255-.110*i-.0
            for body,col,m in((r,0,g),(f'item {it}',22,w),(u,36-len(u),w)): text(body,.0545,'GeistMono-600',m=m,align='LEFT',at=(x0+col*k,y,z),parent=s.e)
            box(1.24,.03,.086,M['smoke'],at=(0,y+.05,z),bevel=.012,seg=2,parent=s.e); s.rows.append((g.node_tree.nodes['Principled BSDF'].inputs['Emission Strength'],w.node_tree.nodes['Principled BSDF'].inputs['Emission Strength']))
        s.lit=lit; s.plate=Plate(M,plate,ok,s.e) if plate is not None else None
        l=bpy.data.lights.new('in','AREA'); l.shape='RECTANGLE'; l.size=1.1; l.size_y=.1; l.color=EMERALD; l.energy=0; o=bpy.data.objects.new('in',l); bpy.context.scene.collection.objects.link(o); o.parent=s.e; o.location=(0,-D/2+.17,.33); o.rotation_euler=(0,0,0); o.visible_camera=False; s.inner=l
    def light(s,f,power,wave=None,least=0.):
        """power 0..1 of the memory; wave: a number 0..8 for how many rows have come on"""
        for i,(g,w) in enumerate(s.rows):
            p=power if wave is None else max(least,power*min(1,max(0,wave-i))); g.default_value=4.6*p; w.default_value=1.5*p; g.keyframe_insert('default_value',frame=f); w.keyframe_insert('default_value',frame=f)
        s.inner.energy=5*power; s.inner.keyframe_insert('energy',frame=f)
class Plate:
    """the program of that moment, a steel plate with its test result on it"""
    def __init__(s,M,label,ok,parent=None):
        s.e=empty((0,0,H/2+.10),parent); box(1.14,.15,.86,M['shell'],bevel=.025,seg=3,parent=s.e); s.g=glow('pl',EMERALD if ok else RED,2.6)
        text('main.rs',.115,'GeistMono-600',m=M['white'],align='LEFT',at=(-.48,-.079,.30),parent=s.e); label and text(label,.26,'ArchivoX8',depth=.01,m=s.g,align='RIGHT',at=(.49,-.080,.265),parent=s.e)
def stage(M):
    box(80,80,.1,M['floor'],at=(0,20,-H/2-.05),bevel=0)
    return {'key':area((-6,-15,7.5),(0,0,.4),(12,5),POWER_KEY,(1,.975,.94)),'side':area((15,-9,3.),(0,0,.3),(2.2,5),260,(.9,1,.96)),'top':area((0,-1.5,8),(0,0,0),(15,1.2),620,(.95,1,.98)),'rimR':area((10,5,4),(0,0,0),(.5,8),700,(.88,1,.94)),'rimL':area((-17,6,3),(0,0,0),(.5,8),300),'back':area((0,9,3.2),(0,0,.4),(18,.5),190,(.6,1,.8))}
