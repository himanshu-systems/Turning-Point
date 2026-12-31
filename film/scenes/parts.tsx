import React from 'react';
import {AbsoluteFill, Easing, Img, interpolate, staticFile, useCurrentFrame} from 'remotion';
import T from './timeline.json';
import L from './light.json';

export const C = {night: '#0b1626', panel: '#0d1a29', bar: '#16273b', text: '#d5e0ec', soft: '#93a9c1', white: '#ffffff', bad: '#ff8f70', good: '#8fd694', warm: '#ffc56e', talk: '#ff8a4c'};
export const tl: any = T;
export const O = tl.out;
export const FPS = T.fps;
export const useT = () => useCurrentFrame() / FPS;
const io = Easing.bezier(0.45, 0, 0.2, 1);
/** 0 before `at`, 1 after `at + d` */
export const ramp = (t: number, at: number, d = 0.5, e: (x: number) => number = io) => interpolate(t, [at, at + d], [0, 1], {extrapolateLeft: 'clamp', extrapolateRight: 'clamp', easing: e});
/** arrives in `a` seconds, leaves in `z` */
export const show = (t: number, from: number, to = 1e9, a = 0.5, z = 0.35) => Math.min(ramp(t, from, a, Easing.out(Easing.cubic)), 1 - ramp(t, to - z, z, Easing.in(Easing.cubic)));

export const Fonts: React.FC = () => <style>{`
@font-face{font-family:Bri;src:url(${staticFile('fonts/bri.woff2')});font-weight:200 800}
@font-face{font-family:Jet;src:url(${staticFile('fonts/jet4.woff2')});font-weight:400}
@font-face{font-family:Jet;src:url(${staticFile('fonts/jet7.woff2')});font-weight:700}
@font-face{font-family:JetX;src:url(${staticFile('fonts/jetx.woff2')});font-weight:400}`}</style>;

/** The 3D pictures: light mixed to each frame, or a camera move; a slow push in; one picture melts into the next */
export const Pictures: React.FC = () => {
	const f = useCurrentFrame(), t = f / FPS, shots: any[] = tl.shots;
	return <AbsoluteFill style={{background: C.night}}>{shots.map((s, n) => {
		const next = shots[n + 1]?.fade ?? 0, a = s.from - s.fade / 2, b = s.to + next / 2;
		if (t < a - 1 / FPS || t > b) return null;
		const u = Math.min(1, Math.max(0, (t - a) / (b - a))), z = s.zoom[0] + (s.zoom[1] - s.zoom[0]) * u;
		let src: string;
		if (s.movie) {
			const [t0, d, k] = s.movie, i = Math.round(Math.min(1, Math.max(0, (t - t0) / d)) * (k - 1));
			src = staticFile(`${s.view}/${String(i).padStart(4, '0')}.jpg`);
		} else {
			const list = (L as any).frames[n]; src = staticFile(`light/${list[f] ?? list[f - 1] ?? list[f + 1]}.jpg`);
		}
		const soft = s.dim ? ramp(t, s.from - 0.2, 0.6) : 0;
		return <AbsoluteFill key={n} style={{opacity: n === 0 ? 1 : ramp(t, a, s.fade, Easing.linear)}}>
			<Img src={src} style={{width: '100%', height: '100%', objectFit: 'cover', transform: `scale(${z})`, transformOrigin: s.origin, filter: soft ? `blur(${soft * 12}px)` : undefined}}/>
			{s.dim ? <AbsoluteFill style={{background: C.night, opacity: soft * s.dim}}/> : null}
		</AbsoluteFill>;
	})}</AbsoluteFill>;
};

export const Captions: React.FC = () => {
	const t = useT(), c = tl.captions.find((x: any) => t >= x.from && t < x.to);
	if (!c) return null;
	return <div style={{position: 'absolute', left: 0, right: 0, bottom: 50, textAlign: 'center'}}><span style={{display: 'inline-block', background: 'rgba(6,12,21,.88)', borderRadius: 14, padding: '12px 28px 15px', font: '500 40px/1.2 Bri', color: C.white, whiteSpace: 'pre'}}>{c.text}</span></div>;
};

export const Win: React.FC<{title: string; right?: string; x: number; y: number; w: number; h: number; from: number; to?: number; grow?: number; children: React.ReactNode}> = ({title, right, x, y, w, h, from, to = 1e9, grow = 0, children}) => {
	const t = useT(), i = ramp(t, from, 0.85, Easing.out(Easing.cubic)), o = ramp(t, to - 0.45, 0.45, Easing.in(Easing.cubic));
	if (t < from || t > to) return null;
	return <div style={{position: 'absolute', left: x, top: y, width: w, height: h, borderRadius: 18, background: C.panel, boxShadow: '0 40px 90px rgba(0,0,0,.45), 0 0 0 1.5px rgba(160,190,225,.18)', overflow: 'hidden', opacity: Math.min(i * 1.6, 1 - o), transform: `translateY(${(1 - i) * 60 + o * 24}px) scale(${0.97 + 0.03 * i + grow})`, transformOrigin: '50% 60%'}}>
		<div style={{height: 58, background: C.bar, display: 'flex', alignItems: 'center', justifyContent: 'space-between', padding: '0 24px', font: '500 28px Bri', color: '#c6d6e8', whiteSpace: 'pre'}}><span>{title}</span><span style={{color: C.soft, fontWeight: 500, fontVariantNumeric: 'tabular-nums'}}>{right}</span></div>
		{children}
	</div>;
};

const ROW = 37, COL: Record<string, string> = {' ': C.text, d: '#8298ae', b: C.white, g: C.good, r: C.bad, y: C.warm};
const MARK: Record<string, string> = {r: C.bad, g: C.good, w: C.warm};
/** Lines of the real log, each at its moment, in the program's own colours */
export const Log: React.FC<{rows: any[]; cap: number; upto?: number}> = ({rows, cap}) => {
	const t = useT(); let off = 0;
	rows.forEach((r, i) => { if (i >= cap) off += ramp(t, r.at - 0.02, 0.24); });
	const top = Math.max(0, Math.floor(off) - 1);
	return <div style={{position: 'relative', height: cap * ROW + 34, overflow: 'hidden', maskImage: `linear-gradient(180deg, rgba(0,0,0,${1 - Math.min(1, off)}) 0, #000 38px)`}}>{rows.slice(top, top + cap + 4).map((r, j) => {
		const i = top + j; if (t < r.at) return null;
		const m = r.mark ? ramp(t, r.markAt, 0.3) : 0, first = r.mark && rows[i - 1]?.at !== r.at, last = r.mark && rows[i + 1]?.at !== r.at;
		return <div key={i} style={{position: 'absolute', left: 0, right: 0, top: 18 + (i - off) * ROW, height: ROW, opacity: ramp(t, r.at, 0.12)}}>
			{m ? <div style={{position: 'absolute', left: 12, right: 12, top: 0, bottom: 0, opacity: m, background: MARK[r.mark] + '22', borderLeft: `5px solid ${MARK[r.mark]}`, borderRadius: `${first ? 8 : 0}px ${first ? 8 : 0}px ${last ? 8 : 0}px ${last ? 8 : 0}px`}}/> : null}
			<div style={{position: 'absolute', left: 30, top: 0, font: `400 25px/${ROW}px Jet, JetX`, whiteSpace: 'pre', fontVariantLigatures: 'none'}}>{' '.repeat(r.pad)}{r.s.map(([x, c]: string[], k: number) => {
				const typed = r.typed && k === r.s.length - 1, n = typed ? Math.floor(ramp(t, r.at, x.length * 0.05, Easing.linear) * x.length) : x.length;
				return <span key={k} style={{color: c === 'd' && m > 0.5 ? C.text : COL[c] ?? C.text, fontWeight: c === 'b' ? 700 : 400}}>{x.slice(0, n)}</span>;
			})}</div>
		</div>;
	})}</div>;
};

/** the clock of the real run, as far as the window has got */
export const clock = (rows: any[], t: number) => {
	const i = Math.max(0, rows.findLastIndex((r) => r.at <= t));
	const a = rows[i], b = rows[i + 1], s = b && b.at > a.at && t > a.at ? a.log + ((b.log - a.log) * (t - a.at)) / (b.at - a.at) : a.log;
	return [s / 3600, (s / 60) % 60, s % 60].map((x) => String(Math.floor(x)).padStart(2, '0')).join(':');
};

export const Text: React.FC<{x: number; y: number; size: number; bold?: boolean; color?: string; from: number; to?: number; w?: number; align?: 'left' | 'center'; mono?: boolean; children: React.ReactNode}> = ({x, y, size, bold, color = C.white, from, to, w, align = 'left', mono, children}) => {
	const t = useT(), o = show(t, from, to); if (o <= 0) return null;
	return <div style={{position: 'absolute', left: align === 'center' ? x - (w ?? 800) / 2 : x, top: y, width: w ?? (align === 'center' ? 800 : undefined), textAlign: align, font: `${bold ? 700 : 500} ${size}px/1.1 ${mono ? 'Jet' : 'Bri'}`, letterSpacing: size > 80 && !mono ? '-.02em' : undefined, color, opacity: o, transform: `translateY(${(1 - ramp(t, from, 0.55, Easing.out(Easing.cubic))) * 18}px)`, whiteSpace: 'pre'}}>{children}</div>;
};

export const Mark: React.FC<{ok: boolean; size: number}> = ({ok, size}) => <svg width={size} height={size} viewBox="0 0 40 40" style={{display: 'block'}}><circle cx="20" cy="20" r="19" fill={ok ? C.good : C.bad}/><path d={ok ? 'M11.5 21l6 6 11.5-13' : 'M13 13l14 14M27 13L13 27'} fill="none" stroke="#10202f" strokeWidth="4.4" strokeLinecap="round" strokeLinejoin="round"/></svg>;
