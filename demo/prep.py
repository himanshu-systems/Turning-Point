"""prep.py <clip.mp4> <name>...   every different picture of a recording once, and which one was on the screen at which frame"""
import sys,subprocess,numpy as np,cv2,os; from edit import WORK
def prep(p,name,W=2560,H_=1440):
    d=f'{WORK}/clips/{name}'; os.makedirs(d,exist_ok=True); q=subprocess.Popen(['ffmpeg','-v','error','-i',p,'-vf','fps=30','-f','rawvideo','-pix_fmt','bgr24','-'],stdout=subprocess.PIPE,bufsize=W*H_*3); last=None; idx=[]; k=-1; n=W*H_*3
    while True:
        b=q.stdout.read(n)
        if len(b)<n: break
        a=np.frombuffer(b,np.uint8).reshape(H_,W,3)
        if last is None or cv2.absdiff(a,last).max()>14: k+=1; cv2.imwrite(f'{d}/{k:05d}.png',a,[cv2.IMWRITE_PNG_COMPRESSION,1]); last=a
        idx.append(k)
    np.save(f'{d}/idx.npy',np.array(idx)); print(name,len(idx),'frames',k+1,'different',flush=True)
if __name__=='__main__': prep(*sys.argv[1:3])
