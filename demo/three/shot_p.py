"""the display on which the recordings are shown, square to the lens; the recording itself is put on it in the edit"""
from world import *
N=1; W_=8.0; H_=4.5; FRAC=.76; Z=.36
def build():
    clear(); M=materials(); fl=-H_/2-.30; box(80,80,.1,M['floor'],at=(0,20,fl-.05),bevel=0)
    box(W_+.16,.10,H_+.16,M['shell'],at=(0,.06,0),bevel=.03,seg=4); box(W_+.02,.02,H_+.02,M['black'],at=(0,.0,0),bevel=.004)
    box(2.4,.9,.035,M['shell'],at=(0,.35,fl+.018),bevel=.012); box(.5,.07,.5,M['shell'],at=(0,.32,fl+.2),bevel=.01)
    area((0,4.2,.6),(0,9,.6),(12,3.2),700,EMERALD); area((0,1.0,fl+.9),(0,0,fl),(8,.3),60,EMERALD); area((0,-.4,-.4),(0,-5,fl),(7.6,3.6),60,(.75,1,.9)); area((-6.8,-3.4,4.6),(0,0,0),(2.2,1.2),130,(1,.97,.94)); area((6.8,2.6,3.4),(0,0,0),(.3,5),420,(.88,1,.94)); area((-6.8,2.6,3.4),(0,0,0),(.3,5),420); area((0,1.8,4.6),(0,0,0),(9,.3),170)
    wall=box(40,.1,14,mat('wall',Base_Color=(.012,.014,.014),Roughness=.55),at=(0,9,4),bevel=0); d=W_/FRAC*50/36; c=camera((0,-d,0),(0,0,0),lens=50); c.data.shift_y=-.03
def animate(a,b): pass
def before(f): pass
