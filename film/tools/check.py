"""check.py <film.mp4> <folder>   a picture from every 2 seconds, and the measured facts of the file"""
import json, os, re, subprocess, sys
f,out=sys.argv[1:3]; os.makedirs(out,exist_ok=True); run=lambda *a: subprocess.run(a,capture_output=True,text=True); p=json.loads(run('ffprobe','-v','error','-show_streams','-show_format','-of','json',f).stdout)
for s in p['streams']: print({k:s.get(k) for k in('codec_name','profile','width','height','r_frame_rate','pix_fmt','color_space','color_range','sample_rate','channels','bit_rate','duration') if s.get(k)})
print('size',round(int(p['format']['size'])/1e6,1),'MB, length',p['format']['duration'],'tags',p['format'].get('tags'))
[os.remove(f'{out}/{x}') for x in os.listdir(out) if x.startswith('s-')]
a=[subprocess.Popen(c,stderr=subprocess.PIPE,stdout=subprocess.DEVNULL,text=True) for c in (['ffmpeg','-y','-hide_banner','-nostats','-i',f,'-vf','fps=1/2:start_time=0,scale=660:-1,tile=6x5','-q:v','3',out+'/s-%d.jpg'],
 ['ffmpeg','-hide_banner','-nostats','-i',f,'-vf','blackdetect=d=0.2:pix_th=0.08,freezedetect=n=0.0004:d=2.5','-af','silencedetect=n=-55dB:d=1.2,ebur128=peak=true:framelog=quiet','-f','null','-'])]
e=[x.communicate()[1] for x in a]; print('\n'.join(l.split('] ')[-1].strip() for l in e[1].split('\n') if re.search(r'black_|freeze_|silence_|  I: |LRA:|Peak:|rror',l))); print('pictures',sorted(os.listdir(out)))
