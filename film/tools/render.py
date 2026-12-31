# python render.py view=side out=<folder> size=2016x1134 spp=96      one still: every light in a layer of its own (layers.npz)
# python render.py view=fake out=<folder> size=1920x1080 spp=24      a camera move: finished frames
import sys, os, time
exec(open(os.path.join(os.path.dirname(os.path.abspath(__file__)),'model.py')).read())
os.makedirs(out,exist_ok=True); sc.render.engine='CYCLES'; cy_=sc.cycles; cy_.device='CPU'; cy_.samples=samples; cy_.use_adaptive_sampling=True; cy_.adaptive_threshold=.02; cy_.max_bounces=7; cy_.sample_clamp_indirect=4
sc.render.resolution_x=W; sc.render.resolution_y=H; sc.view_settings.view_transform='AgX'; sc.view_settings.look='AgX - Medium High Contrast'; sc.view_settings.exposure=.6; sc.render.use_persistent_data=True; t0=time.time()
if animate:
    cy_.use_denoising=True; cy_.denoiser='OPENIMAGEDENOISE'; sc.render.image_settings.file_format='JPEG'; sc.render.image_settings.quality=96
    part,of=map(int,a.get('part','1/1').split('/'))
    for f in range(part-1,frames,of):
        p=f'{out}/{f:04d}.jpg'
        if os.path.exists(p): continue
        animate(f/(frames-1)); sc.render.filepath=p; bpy.ops.render.render(write_still=True); print('frame',f,round(time.time()-t0),'s',flush=True)
else:
    import numpy as np, OpenEXR, pyoidn
    vl=sc.view_layers[0]; [vl.lightgroups.add(name=g) for g in GROUPS]; cy_.use_denoising=False; vl.cycles.denoising_store_passes=True
    im=sc.render.image_settings
    if hasattr(im,'media_type'): im.media_type='MULTI_LAYER_IMAGE'
    im.file_format='OPEN_EXR_MULTILAYER'; im.color_depth='32'; sc.render.filepath=out+'/raw.exr'; bpy.ops.render.render(write_still=True); print('rendered',round(time.time()-t0),'s',flush=True)
    ch={n:c for part in OpenEXR.File(out+'/raw.exr',separate_channels=True).parts for n,c in part.channels.items()}; names=list(ch)
    def get(n,k): return np.dstack([ch[next(c for c in names if c.endswith(n+'.'+x))].pixels for x in k]).astype(np.float32)
    alb,nor=get('Denoising Albedo','RGB'),get('Denoising Normal','XYZ'); layers={}
    for g in GROUPS: layers[g]=pyoidn.denoise(get('Combined_'+g,'RGB'),albedo=alb,normal=nor,hdr=True).astype(np.float16)
    if view=='box': layers['alpha']=get('Combined','A').astype(np.float16)
    np.savez(out+'/layers.npz',**layers); os.remove(out+'/raw.exr'); print('groups',GROUPS,round(time.time()-t0),'s')
