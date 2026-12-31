"""shotlist.py <out.md>: the script with its times; the words and the times come from the edit, only the descriptions are written here"""
import sys; from edit import *
w=json.load(open(H+'/voice/words.json')); D='drawn, 3D (Blender)'; R='live recording on real Virtax, 31 December 2026'; P='browser recording of the page that this run wrote'; A='browser recording of the page of [run natural-000131](../evidence/natural/natural-000131/report.html)'
S=[(0,'a1','A heavy metal figure comes up to the lens: 5/5, tests passed',D,'one forward push, the figure settles','low impact, metal ring'),
('a2','a2','The figure breaks into chips of metal; behind smoked glass a green question mark lights',D,'the camera goes through the chips','chips, one bell'),
('a3','a3','Glass receipts fall past, out of focus. One stays whole and comes to rest: rcp-1295a0-05-a57d, item 05, 500',D,'the camera follows the one receipt','soft air, one note'),
(11.0,'b1','Match cut: the same row in the live queue. Then all eight waiting deliveries',R,'hold on the row, then draw back','eight notes for eight deliveries'),
(16.3,'b2','`tp break` is typed; the machine starts; save S0 is kept, "8 waiting, alive"',R,'from the whole display to the line','real key times'),
(27.95,'c1','The prompt "You are the agent"; `wrong 2` is typed',R,'slow push','keys'),
('c2','c2','`test`: 4 of 5 pass, with the case that fails',R,'light on the result','keys, pulse'),
(36.4,'c3','`restart` is typed. In the right window the queue turns from 8 to empty',R,'draw back, so both windows are seen','the music stops at the moment the queue is empty'),
('c4','c4','"0 waiting"; then the answer the agent gets: "The intake was restarted."',R,'hold','silence, one low note'),
('c5','c5','`right`, then `test`: 5 of 5 pass',R,'push to the prompt','keys, the music comes back'),
('c6','c6','`submit` is typed',R,'hold','keys'),
('d1','d1','S5, S4 and S3 "rejected before any model call"',R+' (paused, as the clock says)','light on the three lines','pulse'),
('d2','d2','Table "Every save": S2 has 8 waiting and is alive, S5 has the right code and 0 waiting',P,'the pointer goes from S2 to S5','pulse'),
(70.2,'e1','Two metal blocks: S2 with its lit queue and a wrong program, S5 with a dark window and the right one',D+', values of this run','slow slide','low impact, eight notes'),
('e2','e2','The right program leaves S5 and goes into S2',D,'the camera follows the program','heavy lock'),
(83.4,'f1','Gates 1 to 5 PASS, one after the other. The queue is back in the right window',R,'push, then draw back to both windows','eight notes'),
('f2','f2','The eight receipts, the row of 05 lit as in the opening',R+' (paused)','to the right window','pulse'),
(93.2,'f3','`tp finish` is typed: PASS, 12 deliveries, 5500 units. Then row 5 of the finished ledger: APPLY 5 500',R+'; then '+P,'light on the result','keys, bell'),
(101.25,'f4','Table "What the memory was worth": only the files 0, only the disk 4, the whole save 12',P,'the pointer goes down the rows','pulse'),
(110.1,'g1','The page of a real model\'s run, with the badges "Live on Virtax" and "Natural run"',A,'push to the badges, then to save S2','the beat is lighter'),
('g2','g2','Its test: 5 of 5. Its submit. Then "Unseen cases its code passes: 59 of 68", and the rule about `+5` that it missed',A,'three cuts, one fact each','pulse'),
(127.6,'g3','The save is copied; one copy keeps the old conversation, one gets a clean one',D+', from the records of this run','slow slide','five soft notes'),
(137.1,'g4','The tree of tries. The pointer passes the red ones and stops on T03: "every row right"',A,'push','bell'),
(144.0,'g5','The page of the study: every run, rescued or not','browser recording of the page of the study','slow push','pulse'),
(151.1,'h1','`python3 evidence/check.py --tamper` is typed and runs in real time: 17 falsifications, every one noticed','live recording of the terminal','push, light on the last line','keys, pulse'),
(164.0,'i1','The question mark of the opening',D,'the opening, again','bell'),
('i2','i2','The chips fly back and become 12/12. The eight receipts take their places',D,'the camera draws back','the chips backwards, impact'),
(173.67,'i3','The name',D,'light runs along the metal','last chord')]
t0=lambda x: x if isinstance(x,(int,float)) else SAY[x]; m=lambda s: f'{int(s//60)}:{s%60:04.1f}'; O=[]
for i,(a,k,see,src,mo,snd) in enumerate(S): b=t0(S[i+1][0]) if i+1<len(S) else T; O.append(f"| {m(t0(a))}–{m(b)} | {w[k]['text']} | {see} | {src} | {mo} | {snd} |")
open(sys.argv[1],'w').write('| Time | Words | Seen | Where it is from | Camera | Sound |\n|---|---|---|---|---|---|\n'+'\n'.join(O)+'\n'); print(len(O),'rows, drawn',round(sum(c for _,c in THREE.values())/30,1),'s of 180 =',round(sum(c for _,c in THREE.values())/54,1),'%')
