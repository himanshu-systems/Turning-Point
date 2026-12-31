"""Adds the lights of a still up, each as bright as asked, and develops the picture like Blender does (AgX)."""
import os, numpy as np, PyOpenColorIO as ocio
from PIL import Image
BLENDER=os.path.join(os.path.dirname(os.path.abspath(__file__)),'../../bpy/env/lib/python3.11/site-packages/bpy/5.0/datafiles/colormanagement/config.ocio')
_cpu=None
def develop(lin,ev=.6):
    global _cpu
    if _cpu is None:
        c=ocio.Config.CreateFromFile(BLENDER); t=ocio.LegacyViewingPipeline(); d=ocio.DisplayViewTransform(src='Linear Rec.709',display='sRGB',view='AgX'); t.setDisplayViewTransform(d); t.setLooksOverrideEnabled(True); t.setLooksOverride('AgX - Medium High Contrast'); _cpu=t.getProcessor(c).getDefaultCPUProcessor()
    x=np.ascontiguousarray(lin.astype(np.float32)*2**ev); _cpu.applyRGB(x); return x
def load(folder): return {k:v.astype(np.float32) for k,v in np.load(folder+'/layers.npz').items()}
def add(layers,**on):
    """add(L, sky=1, g=1, w=1): a letter alone stands for all of its kind, w0 for one."""
    s=0
    for k,v in layers.items():
        if k=='alpha': continue
        f=on.get(k,on.get(k.rstrip('0123456789'),0)); s=s+v*f if f else s
    return s
def save(img,path): Image.fromarray((np.clip(img,0,1)*255+.5).astype(np.uint8)).save(path,quality=95,subsampling=0)
