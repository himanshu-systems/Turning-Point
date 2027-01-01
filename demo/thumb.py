"""thumb.py <out.jpg> <width> <samples>   the picture in front of the film: 5/5 passed, 8 gone. Same metal, same chips, same type as the 3D shots."""
import sys,os; HERE=os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0,HERE+'/three'); from opening import *
out_,w,spp=sys.argv[1],int(sys.argv[2]),int(sys.argv[3]); HOT=(1.,.055,.03)
def fit(s,width=None,height=None,at=(0,0,0),m=None,depth=.5,bevel=.03,font='ArchivoX8',track=1.):
    """a word as a solid, exactly as wide or as high as asked, its middle at `at`"""
    o=as_mesh(text(s,1.,font,depth=.0001,bevel=0,m=m,track=track)); v=np.array([p.co[:] for p in o.data.vertices]); k=width/np.ptp(v[:,0]) if width else height/np.ptp(v[:,2]); bpy.data.objects.remove(o)
    o=as_mesh(text(s,k,font,depth=depth,bevel=bevel,m=m,track=track,seg=4)); v=np.array([p.co[:] for p in o.data.vertices]); c=(v.min(0)+v.max(0))/2; o.data.transform(Matrix.Translation(Vector(at)-Vector(c))); print(s,np.round(v.max(0)-v.min(0),2)); return o
clear(); M=materials()
floor=box(80,80,.1,M['floor'],at=(0,20,-1.70),bevel=0); wall=mat('wall',Base_Color=(.010,.011,.011),Roughness=.75); box(60,.2,30,wall,at=(0,9,0),bevel=0)
steel=brushed('bright',(.80,.84,.82),rough=.20,scale=(2.2,2.2,160),strength=.03,aniso=.7); red=brushed('hot',(.95,.075,.045),rough=.24,scale=(2.2,2.2,160),strength=.03,aniso=.6)
D=11.; near=lambda x,z,y: (x*(D+y)/D,y,z*(D+y)/D)   # where a thing at depth y must stand to be seen at (x,z)
# left: whole and polished
LX,LW=-2.17,4.10; B=-1.02   # the middle of both words: above the corner where YouTube puts the length of the film
five=fit('5/5',width=LW*.97,at=near(LX,.43,.1),m=steel,depth=.9,bevel=.045)
ok=fit('PASSED',width=LW,at=near(LX,B,-.1),m=glow('ok',(.012,1.,.36),1.7),depth=.10,bevel=.008)
fit('TURNING POINT',width=LW,at=near(LX,2.0,-.1),m=glow('name',(.78,.90,.85),.62),depth=.04,bevel=.006,font='ArchivoX6',track=1.06)
# right: larger, nearer, and coming apart
X=2.20; H=2.74; C=X+.62; met,front=dissolving(red,color=HOT,way=-1); eight=fit('8',height=H,at=(X,-.35,.80),m=met,depth=.95,bevel=.05); eight.data.materials.clear(); eight.data.materials.append(met)
gone=fit('GONE',width=3.02*(D-4.2)/D,at=near(X+.06,B,-4.2),m=glow('gone',(1.,1.,1.),1.7),depth=.05,bevel=.004)
front.outputs[0].default_value=-C+1.3   # left of about x=C the metal is still whole
when=lambda h,n: (X+1.75-h[:,0])*.95+n*.20; T=(X+1.75-C)*.95
def chips(n,size,seed,t=T,k=1.,lift=0.):
    d=Dust(eight,n,red,seed=seed,size=size); d.push=d.push*k+np.array([.35,0,lift]); d.pose(t+.12,when,shrink=lambda a:np.clip(1.25-a/1.5,0,1)**.6); return d
chips(15000,(.007,.022),4,T,1.7,.3); chips(1100,(.026,.058),5,T+.15,2.6,.5); chips(110,(.06,.11),6,T+.3,3.6,.8)
area((-4.2,-14,5.15),(-2,0,.3),(8,4.2),1500,(1,.985,.96)); area((5.4,-13,5.7),(2.4,0,.6),(5,4.4),330,(1,.72,.64)); area((0,5.5,6.5),(0,0,0),(11,.5),600)
area((-7.4,3.6,1.6),(-2,0,.4),(.5,7),1100,EMERALD); area((-2.3,6.6,-.5),(-2.3,9,.5),(3.0,1.5),1250,EMERALD)
area((7.2,2.6,2.6),(2.4,0,.4),(.6,7),1500,HOT); area((2.3,6.6,-.2),(2.3,9,1.),(2.0,1.4),520,HOT)
cam=camera((0,-D,0),(0,0,0),lens=44,fstop=2.0,focus=10.5)
setup(w,w*9//16,spp,blur=True); shoot(1,out_)
