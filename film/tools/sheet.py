"""sheet.py <out.jpg> <columns> <width of one> <pictures...>"""
import sys; from PIL import Image
o,c,w,*p=sys.argv[1:]; c=int(c); w=int(w); h=w*9//16; W=Image.new('RGB',(c*w,-(-len(p)//c)*h))
for i,f in enumerate(p): W.paste(Image.open(f).convert('RGB').resize((w,h),Image.LANCZOS),(i%c*w,i//c*h))
W.save(o,quality=90)
