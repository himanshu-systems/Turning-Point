"""check.py <film.mp4> <folder>   measures the finished film, and puts one picture a second on sheets to look at"""
import sys,subprocess,json,re,numpy as np,cv2; f,o=sys.argv[1:3]; run=lambda *a: subprocess.run(a,capture_output=True,text=True)
j=json.loads(run('ffprobe','-v','error','-count_frames','-show_streams','-show_format','-of','json',f).stdout); v,a=j['streams'][:2]
print('picture',v['codec_name'],v['profile'],f"{v['width']}x{v['height']}",v['r_frame_rate'],v['pix_fmt'],v.get('color_space'),v['nb_read_frames'],'frames',v['duration'],'s'); print('sound',a['codec_name'],a['sample_rate'],a['channels'],'channels',a['duration'],'s; file',j['format']['duration'],'s',round(int(j['format']['size'])/1e6,1),'MB')
assert int(v['nb_read_frames'])==5400 and abs(float(j['format']['duration'])-180)<1/30
e=run('ffmpeg','-hide_banner','-nostats','-i',f,'-vf','blackdetect=d=0.1:pix_th=0.04,freezedetect=n=-70dB:d=3','-af','ebur128=peak=true,silencedetect=n=-50dB:d=1.2','-f','null','-').stderr
print(*re.findall(r'(?:I|Peak|LRA): +-?[\d.]+ \w+',e[e.rindex('Summary'):]),sep='  '); print('black:',re.findall(r'black_start:(\S+) black_end:(\S+)',e),'still:',list(zip(re.findall(r'freeze_start: (\S+)',e),re.findall(r'freeze_end: (\S+)',e))),'silent:',list(zip(re.findall(r'silence_start: (\S+)',e),re.findall(r'silence_end: (\S+)',e))))
p=subprocess.Popen(['ffmpeg','-v','error','-i',f,'-vf','fps=1:start_time=0:round=down,scale=480:270:flags=area','-f','rawvideo','-pix_fmt','bgr24','-'],stdout=subprocess.PIPE); I=np.frombuffer(p.stdout.read(),np.uint8).reshape(-1,270,480,3); print(len(I),'pictures on',-(-len(I)//36),'sheets')
for n in range(0,len(I),36):
    g=[cv2.putText(q.copy(),str(n+i),(8,262),0,.6,(90,220,255),2) for i,q in enumerate(I[n:n+36])]; g+=[g[0]*0]*(36-len(g)); cv2.imwrite(f'{o}/film-{n//36}.jpg',np.vstack([np.hstack(g[r*4:r*4+4]) for r in range(9)]))
