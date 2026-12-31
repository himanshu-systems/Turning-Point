"""The edit, in one place: when every line is said and which picture is shown when. Seconds."""
import json,os
H=os.path.dirname(os.path.abspath(__file__)); WORK=H+'/work'; T=180.0      # work/ holds what the tools make, and the raw recordings, which are not published
SAY=dict(a1=.70,a2=4.05,a3=6.80,b1=11.45,b2=16.45,c1=28.3,c2=32.6,c3=37.0,c4=41.2,c5=46.35,c6=50.85,d1=55.0,d2=61.0,e1=70.5,e2=74.2,f1=83.7,f2=89.2,f3=95.6,f4=101.35,g1=110.2,g2=116.4,g3=127.9,g4=137.7,g5=144.9,h1=152.1,i1=164.35,i2=167.1,i3=174.5)
THREE=dict(a=(0.,330),b=(70.2,396),c=(127.6,285),d=(164.0,290),e=(164.0+290/30,190))
if __name__=='__main__':
    w=json.load(open(H+'/voice/words.json')); e=0
    for k,t in SAY.items():
        gap=t-e; print(f"{k} {t:7.2f} - {t+w[k]['dur']:7.2f}  gap {gap:5.2f}{'  <-- tight' if gap<.45 and k!='a1' else ''}"); e=t+w[k]['dur']
    print('speech',round(sum(x['dur'] for x in w.values()),1),'drawn',sum(n for _,n in THREE.values())/30)
