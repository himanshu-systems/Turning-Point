"""mix.py <out.wav>: the voice, the music under it and the sounds; -16 LUFS, true peak below -1 dBTP"""
import numpy as np,soundfile as sf,sys,os,re,subprocess
sys.path.insert(0,os.path.dirname(os.path.abspath(__file__))+'/..'); from edit import *
from scipy.signal import resample_poly,butter,sosfilt,sosfiltfilt
from scipy.ndimage import maximum_filter1d,uniform_filter1d
SR=48000; N=int(T*SR); D=WORK+'/sound/'; pk=json.load(open(D+'peaks.json')); mu,_=sf.read(D+'music.wav'); fx,_=sf.read(D+'sound.wav'); mu=mu[:N]/.8*pk['m']; fx=fx[:N]/.8*pk['f']
def rms(x,ms): n=int(ms*SR/1000); return np.sqrt(uniform_filter1d(x*x,n)+1e-12)
vo=np.zeros(N)
for k,t in SAY.items():
    x,r=sf.read(f'{WORK}/lines/{k}.wav'); x=resample_poly(x,SR//100,r//100)
    x=sosfiltfilt(butter(2,70/(SR/2),'high',output='sos'),x); lo=sosfilt(butter(1,[140/(SR/2),300/(SR/2)],'band',output='sos'),x); hi=sosfilt(butter(1,[2500/(SR/2),6500/(SR/2)],'band',output='sos'),x); x=x-.12*lo+.16*hi
    e=rms(x,12); th=np.sqrt(np.mean(x[e>e.max()*.1]**2))*1.05; g=np.where(e>th,(e/th)**(-1+1/2.4),1); x=x*uniform_filter1d(g,int(.008*SR)); x/=np.sqrt(np.mean(x[e>e.max()*.1]**2)); i=int(t*SR); vo[i:i+len(x)]+=x[:N-i]
e=rms(vo,60); talk=np.clip(maximum_filter1d((e>.12).astype(float),int(.5*SR)),0,1); talk=uniform_filter1d(talk,int(.35*SR))
V,M,F=.115,.42,.36; duck=1-talk*(1-10**(-7.5/20)); dfx=1-talk*(1-10**(-3/20))
b=sosfiltfilt(butter(1,[900/(SR/2),3800/(SR/2)],'band',output='sos'),mu,axis=0); mu=mu-b*(talk*.45)[:,None]      # room for the voice in the music
y=np.stack([vo,vo],1)*V+mu*(M*duck)[:,None]+fx*(F*dfx)[:,None]
def loud(x):
    p=subprocess.run(['ffmpeg','-hide_banner','-nostats','-f','f32le','-ar','48000','-ac','2','-i','-','-af','ebur128=peak=true:framelog=quiet','-f','null','-'],input=x.astype(np.float32).tobytes(),stderr=subprocess.PIPE).stderr.decode(); return float(re.findall(r'I:\s+(-?[\d.]+) LUFS',p)[-1]),float(re.findall(r'Peak:\s+(-?[\d.]+) dBFS',p)[-1])
def limit(x,c):
    up=np.abs(resample_poly(x,4,1,axis=0)).max(1).reshape(-1,4).max(1)[:len(x)]; n=int(.004*SR); g=np.minimum(1,c/np.maximum(maximum_filter1d(up,2*n+1),1e-9)); g=uniform_filter1d(uniform_filter1d(g,n),n); return x*np.minimum(g,1)[:,None]
g=1.
for _ in range(4): z=limit(y*g,10**(-1.6/20)); L,P=loud(z); g*=10**((-16-L)/20)
z=limit(y*g,10**(-1.6/20)); print('LUFS, true peak',loud(z)); sf.write(sys.argv[1],z.astype(np.float32),SR,subtype='FLOAT')
s=np.stack([vo,vo],1)*V*g; m=mu*(M*duck)[:,None]*g; q=e>.12; print('voice over music while talking, dB',round(20*np.log10(np.sqrt(np.mean(s[q]**2)/np.mean((m+fx*(F*dfx)[:,None]*g)[q]**2))),1))
