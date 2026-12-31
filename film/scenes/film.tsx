import React from 'react';
import {AbsoluteFill, Composition, Easing, Img, staticFile} from 'remotion';
import {C, Captions, FPS, Fonts, Log, Mark, O, Pictures, Text, Win, clock, ramp, show, tl, useT} from './parts';

const at = (id: string) => tl.scenes.find((s: any) => s.id === id), A = (id: string) => at(id).from, B = (id: string) => at(id).to;
const LEFT = {x: 64, y: 84, w: 940, h: 800};

const House: React.FC = () => {
	const t = useT(), past = (l: number[]) => l.filter((d) => t >= d), n = past(O.lit).length - past(O.dark).length, last = Math.max(0, ...past(O.lit), ...past(O.dark)), k = ramp(t, last, 0.16, Easing.out(Easing.cubic)), end = B('house');
	return <><div style={{position: 'absolute', left: 1290, top: 96, width: 520, height: 300, opacity: show(t, 0.5, end), font: '700 330px/300px Bri', letterSpacing: '-.03em', color: t > O.dark[7] ? C.bad : C.warm, overflow: 'hidden'}}><div style={{transform: `translateY(${(1 - k) * -26}px)`}}>{n}</div></div>
		<Text x={1300} y={420} size={44} from={0.7} to={end}>{'deliveries waiting\nin memory'}</Text></>;
};

const Point: React.FC = () => {
	const p = O.point, cut = p.title - 0.4, end = B('point'), t = useT();
	const item = (x: number, when: number, a: string, b: string) => <><Text x={x} y={58} size={54} bold align="center" from={when} to={cut}>{a}</Text><Text x={x} y={126} size={36} align="center" color="#c9d8ea" from={when + 0.25} to={cut}>{b}</Text></>;
	const only = ramp(t, p.only, 0.5);
	return <>{item(354, p.git - 0.1, 'Git', 'the files')}{item(960, p.disk - 0.1, 'Disk snapshot', 'the files and the disk')}{item(1552, p.virtax - 0.1, 'Virtax Point', 'the files, the disk\nand the memory')}
		<Text x={1270} y={84} size={118} bold from={p.title} to={end}>{'Turning\nPoint'}</Text>
		<svg width="1920" height="1080" style={{position: 'absolute', left: 0, top: 0, opacity: 1 - ramp(t, end - 0.4, 0.4)}}><g fill="none" strokeWidth="3" strokeLinecap="round">
			<path d="M1262 474H1168" stroke={C.warm} pathLength="1" strokeDasharray="1" strokeDashoffset={1 - ramp(t, p.machine - 0.1, 0.4)} opacity={t > p.machine - 0.1 ? 1 : 0}/>
			<path d="M1560 640V738" stroke={C.talk} pathLength="1" strokeDasharray="1" strokeDashoffset={1 - ramp(t, p.thinking - 0.1, 0.4)} opacity={t > p.thinking - 0.1 ? 1 : 0}/></g></svg>
		<Text x={1282} y={424} size={48} bold color={C.warm} from={p.machine - 0.1} to={end}>the machine</Text><Text x={1282} y={482} size={34} color="#c9d8ea" from={p.machine + 0.1} to={end}>files, disk, memory</Text>
		<Text x={1400} y={540} size={48} bold color={C.talk} from={p.thinking - 0.1} to={end}>the thinking</Text><Text x={1400} y={598} size={34} color="#c9d8ea" from={p.thinking + 0.1} to={end}>the conversation</Text></>;
};

/** the saves of the run, and the two halves that are put together */
const Saves: React.FC = () => {
	const t = useT(), x = (n: number) => 88 + n * 127, s: any[] = O.saves, p2 = ramp(t, O.pick2, 0.35), p6 = ramp(t, O.pick6, 0.35), arc = ramp(t, O.graft + 0.1, 0.9);
	return <div style={{position: 'absolute', left: 0, right: 0, bottom: 0, height: 142, background: '#101f31', borderTop: '1.5px solid rgba(160,190,225,.16)'}}><svg width="940" height="142" style={{position: 'absolute', overflow: 'visible'}}>
		{s.slice(1).map((v) => <line key={v.n} x1={x(v.n - 1) + 30} x2={x(v.n - 1) + 30 + 67 * ramp(t, v.at - 0.25, 0.3)} y1="70" y2="70" stroke={v.bad ? '#5a7089' : '#6fa8e8'} strokeWidth="4" strokeDasharray={v.bad ? '4 9' : undefined} strokeLinecap="round" opacity={t > v.at - 0.25 ? 1 : 0}/>)}
		<path d={`M${x(6)} 36C${x(6)} -14 ${x(2)} -14 ${x(2)} 32`} fill="none" stroke={C.talk} strokeWidth="5" strokeLinecap="round" pathLength="1" strokeDasharray="1" strokeDashoffset={1 - arc} opacity={arc > 0 ? 1 : 0}/>
		{s.map((v) => { const a = ramp(t, v.at, 0.3, Easing.out(Easing.back(1.4))), no = v.no ? ramp(t, v.no, 0.25) : 0, warm = v.n === 2 ? p2 : 0, code = v.n === 6 ? p6 : 0; return <g key={v.n} transform={`translate(${x(v.n)} 70) scale(${a * (1 + 0.14 * Math.max(warm, code))})`} opacity={a}>
			<circle r="28" fill={warm ? C.warm : v.bad ? '#1b2c40' : '#24548f'} stroke={code ? C.talk : warm ? '#fff3dc' : v.bad ? C.bad : '#9fc6f5'} strokeWidth={code || warm ? 6 : 3}/>
			<text textAnchor="middle" y="10" style={{font: '700 28px Bri'}} fill={warm ? '#33200a' : '#fff'}>S{v.n}</text>{no && !code ? <line x1="-24" y1="24" x2={-24 + 48 * no} y2={24 - 48 * no} stroke={C.bad} strokeWidth="5" strokeLinecap="round"/> : null}</g>; })}
		</svg><div style={{position: 'absolute', left: x(2) - 120, width: 240, textAlign: 'center', bottom: 7, font: '500 28px/1.05 Bri', color: C.warm, opacity: p2}}>its machine</div><div style={{position: 'absolute', left: x(6) - 120, width: 200, textAlign: 'center', bottom: 7, font: '500 28px/1.05 Bri', color: C.talk, opacity: p6}}>its code</div></div>;
};
const Run: React.FC = () => { const t = useT(); return <Win {...LEFT} from={A('run') + 0.1} to={B('rescue')} title="tp demo split" right={`real run on Virtax   ${clock(O.run, t)} UTC`}><Log rows={O.run} cap={15}/><Saves/></Win>; };

const Controls: React.FC = () => {
	const c = O.controls, end = B('controls'), X = [354, 960, 1552], name = ['files only', 'with the disk', 'the whole Point'], n = ['0', '4', '12'], log = ['control FILES ONLY  FAIL', 'control DISK ONLY   FAIL', 'control WHOLE POINT PASS'], t = useT();
	return <>{X.map((x, i) => <React.Fragment key={i}><Text x={x} y={52} size={42} align="center" from={c[i][0] - 0.1} to={end}>{name[i]}</Text>
		<Text x={x} y={104} size={112} bold align="center" color={i < 2 ? C.bad : C.good} from={c[i][1] - 0.05} to={end}>{n[i]}<span style={{font: '500 48px Bri', letterSpacing: 0, color: C.white}}> of 12</span></Text>
		<div style={{position: 'absolute', left: x - 245, top: 836, width: 490, textAlign: 'center', borderRadius: 14, background: C.panel, boxShadow: '0 14px 34px rgba(0,0,0,.4), 0 0 0 1.5px rgba(160,190,225,.18)', padding: '13px 0 14px', font: '400 28px/1.2 Jet', color: C.text, whiteSpace: 'pre', opacity: show(t, c[i][1] + 0.05, end)}}>{log[i].slice(0, -4)}<b style={{color: i < 2 ? C.bad : C.good}}>{log[i].slice(-4)}</b></div></React.Fragment>)}</>;
};

const Page: React.FC<{file: string; h: number; w: number; view: [number, number]; z: number}> = ({file, h, w, view, z}) => <div style={{position: 'relative', height: h - 58, overflow: 'hidden', background: '#141d1a'}}><Img src={staticFile(file)} style={{position: 'absolute', width: w, left: 0, top: 0, transformOrigin: '0 0', transform: `translate(${-view[0] * z}px,${-view[1] * z}px) scale(${z})`}}/></div>;

const Twins: React.FC = () => {
	const t = useT(), w = O.twins, go = ramp(t, w.talk + 0.35, 1.0), cut = tl.shots.find((s: any) => s.view === 'split').from, end = B('twins');
	const tally = (x: number, when: number, ok: boolean) => <div style={{position: 'absolute', left: x - 200, top: 122, width: 400, display: 'flex', gap: 14, justifyContent: 'center', opacity: 1 - ramp(t, w.page - 0.4, 0.4)}}>{[0, 1, 2, 3, 4].map((i) => { const k = ramp(t, when + i * 0.17, 0.25, Easing.out(Easing.back(1.6))); return <div key={i} style={{transform: `scale(${k})`, opacity: Math.min(1, k)}}><Mark ok={ok} size={50}/></div>; })}</div>;
	return <><Win {...LEFT} from={A('twins') + 0.1} to={cut + 0.2} title="tp demo wrong-theory" right={`real run on Virtax   ${clock(O.wrong, t)} UTC`}><Log rows={O.wrong} cap={19}/></Win>
		<Text x={528} y={46} size={54} bold align="center" color={C.talk} from={w.old} to={w.page}>old conversation</Text><Text x={1398} y={46} size={54} bold align="center" from={w.new} to={w.page}>clean page</Text>{tally(528, w.bad, false)}{tally(1398, w.good, true)}
		<Win x={330} y={70} w={1260} h={830} from={w.page} to={end} title="report.html" right="written by the real run"><Page file="page-theory.png" h={830} w={1260} view={[527 * go, 6 + 566 * go]} z={1 + 0.9 * go}/></Win></>;
};

const Gates: React.FC = () => {
	const t = useT(), f = O.fake, cut = tl.shots.find((s: any) => s.view === 'fake').from, end = B('gates');
	return <><Win {...LEFT} from={A('gates') + 0.1} to={cut + 0.2} title="tp demo split" right={`real run on Virtax   ${clock(O.gates, t)} UTC`}><Log rows={O.gates} cap={16}/><div style={{position: 'absolute', left: 0, right: 0, bottom: 0, height: 104, background: '#101f31', borderTop: '1.5px solid rgba(160,190,225,.16)', padding: '14px 30px', font: '500 32px/1.2 Bri', opacity: ramp(t, O.copy - 0.2, 0.3)}}>one more living copy: <b style={{color: C.good}}>about 7 MiB</b> of memory<div style={{fontSize: 28, color: '#c9d8ea'}}>the same disk, booted cold: 135 MiB. Middle of ten rounds.</div></div></Win>
		<Text x={1390} y={150} size={40} color="#c9d8ea" from={cut + 0.3} to={end}>all it ever prints:</Text><Text x={1386} y={206} size={104} mono bold color={C.warm} from={f.says} to={end}>pass</Text>
		<Text x={1390} y={420} size={150} bold color={C.bad} from={f.zero} to={end}>0<span style={{font: '500 56px Bri', letterSpacing: 0, color: C.white}}> of 68</span></Text><Text x={1392} y={586} size={40} color="#c9d8ea" from={f.zero + 0.15} to={end}>unseen cases right</Text></>;
};

const Seal: React.FC = () => {
	const t = useT(), s = O.seal, y = -1150 * (1 - ramp(t, s.down, 0.6, Easing.in(Easing.quad))) - 1150 * ramp(t, s.up, 0.85, Easing.in(Easing.cubic)), W = {x: 64, y: 84, w: 918, h: 800}, end = B('seal');
	return <>{t > s.down && t < s.up + 1 ? <div style={{position: 'absolute', inset: 0, transform: `translateY(${y}px) scale(1.022)`, transformOrigin: '72% 40%'}}><Img src={staticFile('box.png')} style={{width: '100%', height: '100%', objectFit: 'cover'}}/>
		<div style={{position: 'absolute', left: 984, width: 790, top: 676, height: 26, background: C.talk, opacity: 0.92}}/><div style={{position: 'absolute', left: 1160, width: 440, top: 396, padding: '22px 0 26px', textAlign: 'center', background: '#f3ede0', borderRadius: 6, boxShadow: '0 10px 26px rgba(8,16,28,.35)', color: '#1a2a3d', font: '700 72px/1.1 Bri', transform: 'rotate(-1.6deg)'}}>sealed<div style={{font: '700 44px/1.4 Jet', color: '#3c5066'}}>57738d471518…</div></div></div> : null}
		<Win {...W} from={A('seal') + 0.1} to={s.swap + 0.35} title="tp challenge" right={`real run on Virtax   ${clock(O.chal, t)} UTC`}><Log rows={O.chal} cap={19}/></Win>
		<Win {...W} h={430} from={s.swap} to={end} title="tp challenge" right="real run on Virtax   19:18:48 UTC"><Log rows={O.rounds} cap={9}/></Win></>;
};

const Proof: React.FC = () => {
	const t = useT(), p = O.proof, end = B('proof'), found = O.eleven.filter((r: any) => r.at <= t && r.s.some((x: string[]) => x[0].includes('found:'))).length, forged = O.forged.filter((r: any) => r.at <= t && r.s.map((x: string[]) => x[0]).join('').startsWith('ok')).length;
	return <><Win {...LEFT} from={A('proof') + 0.1} to={p.forged + 0.3} title="tp selftest" right={`real run on Virtax   ${clock(O.tests, t)} UTC`}><Log rows={O.tests} cap={19}/></Win>
		<Win x={916} y={170} w={940} h={714} from={p.tally} to={p.forged + 0.35} title="tp demo, each planted failure" right={`real run on Virtax   ${clock(O.eleven, t)} UTC`}><Log rows={O.eleven} cap={14}/><div style={{position: 'absolute', left: 0, right: 0, bottom: 0, height: 104, background: '#101f31', borderTop: '1.5px solid rgba(160,190,225,.16)', padding: '20px 30px', font: '500 44px/1.4 Bri'}}><b style={{color: C.good, fontVariantNumeric: 'tabular-nums'}}>{found} of 11</b> named as planted</div></Win>
		<Win {...LEFT} from={p.forged + 0.1} to={p.plan + 0.3} title="evidence/check.py --tamper" right={`real run   ${clock(O.forged, t)} UTC`}><Log rows={O.forged} cap={16}/><div style={{position: 'absolute', left: 0, right: 0, bottom: 0, height: 104, background: '#101f31', borderTop: '1.5px solid rgba(160,190,225,.16)', padding: '20px 30px', font: '500 44px/1.4 Bri'}}><b style={{color: C.good, fontVariantNumeric: 'tabular-nums'}}>{forged} of 17</b> forgeries caught</div></Win>
		<Win {...LEFT} from={p.plan + 0.1} to={p.git + 0.3} title="tp run --model qwen3.5-4b" right={`real run on Virtax   ${clock(O.natural, t)} UTC`}><Log rows={O.natural} cap={15}/><div style={{position: 'absolute', left: 0, right: 0, bottom: 0, height: 124, background: '#101f31', borderTop: '1.5px solid rgba(160,190,225,.16)', display: 'flex'}}>
			{([['5 of 5', 'public tests', C.good, p.pub], ['52 of 68', 'unseen cases', C.bad, p.hid], ['0 of 3', 'real runs rescued', C.warm, p.none]] as [string, string, string, number][]).map(([a, b, c, when], i) => <div key={a} style={{width: [270, 300, 360][i], padding: '14px 0 0 30px', opacity: ramp(t, when, 0.3)}}><div style={{font: '700 48px/1.1 Bri', color: c}}>{a}</div><div style={{font: '500 28px/1.3 Bri', color: '#c9d8ea'}}>{b}</div></div>)}</div></Win>
		<AbsoluteFill style={{opacity: show(t, p.git, end + 0.3), background: `linear-gradient(90deg, transparent 47%, ${C.night} 60%)`}}/>
		<Text x={1060} y={330} size={60} color="#c9d8ea" from={p.git + 0.3} to={end}>{'Nothing in memory?'}</Text><Text x={1056} y={416} size={104} bold from={p.enough} to={end}>{'Git is enough.'}</Text></>;
};

const You: React.FC = () => {
	const t = useT(), last = tl.shots[tl.shots.length - 1].from, e = O.end, n = Math.floor(ramp(t, O.typed, 0.6, Easing.linear) * 8), cur = Math.floor(t * 2.4) % 2 === 0;
	return <><Win {...LEFT} from={A('you') + 0.1} to={last + 0.25} title="your terminal" right={t > O.hand[0].at ? `real run on Virtax   ${clock(O.hand, t)} UTC` : ''}>{t < O.hand[0].at ? <div style={{padding: '18px 30px', font: '400 34px/1.4 Jet', color: C.text, whiteSpace: 'pre'}}>$ <b style={{color: '#fff'}}>{'tp break'.slice(0, n)}</b><span style={{display: 'inline-block', width: 19, height: 36, verticalAlign: '-6px', background: cur ? C.warm : 'transparent'}}/></div> : <Log rows={O.hand} cap={19}/>}</Win>
		<Text x={1262} y={130} size={132} bold from={e.name}>{'Turning\nPoint'}</Text><Text x={1270} y={444} size={52} color={C.warm} from={e.line}>{'It keeps the lights on.'}</Text><Text x={1270} y={530} size={36} color="#c9d8ea" from={e.line + 1.3}>{'Written in Rust, on Virtax'}</Text></>;
};

const PARTS: [string, React.FC][] = [['house', House], ['point', Point], ['run', Run], ['controls', Controls], ['twins', Twins], ['gates', Gates], ['seal', Seal], ['proof', Proof], ['you', You]];
const Film: React.FC = () => {
	const t = useT(); const to = (id: string) => (id === 'run' ? B('rescue') : B(id));
	return <AbsoluteFill style={{background: C.night, color: C.white}}><Fonts/><Pictures/>{PARTS.map(([id, X]) => (t >= A(id) - 0.05 && t < to(id) + 0.05 ? <X key={id}/> : null))}<Captions/>
		<AbsoluteFill style={{background: '#000', opacity: Math.max(1 - ramp(t, 0, 0.5, Easing.linear), ramp(t, tl.end - 0.7, 0.65, Easing.linear))}}/></AbsoluteFill>;
};
export const Root: React.FC = () => <Composition id="film" component={Film} width={1920} height={1080} fps={FPS} durationInFrames={Math.round(tl.end * FPS)}/>;
