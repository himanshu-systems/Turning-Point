"""peek.py <out.jpg> <columns> <width> <second>...   some pictures of the film side by side"""
import sys,cv2,numpy as np; from compose import *
o,c,w=sys.argv[1],int(sys.argv[2]),int(sys.argv[3]); I=[cv2.resize(frame(round(float(t)*30)),(w,w*9//16),interpolation=cv2.INTER_AREA) for t in sys.argv[4:]]
while len(I)%c: I.append(I[0]*0)
cv2.imwrite(o,np.vstack([np.hstack(I[i:i+c]) for i in range(0,len(I),c)]),[cv2.IMWRITE_JPEG_QUALITY,90])
