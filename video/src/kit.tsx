import React from "react";
import { Easing, useCurrentFrame } from "remotion";
import data from "./timeline.json";

export const FPS = 30;
export const C = { page: "#dfe6db", panel: "#f3f6f0", ink: "#17211e", soft: "#55625c", line: "#c3cdbf", blue: "#257de0", deep: "#1a5cab", orange: "#f47230", yellow: "#f5c531", amber: "#c9971a", good: "#0a7d1c", bad: "#c22f30", night: "#111a17", dusk: "#1d2925", chalk: "#c9d3c5" };
export const MONO = "'Overpass Mono', monospace";

type Line = { s: number; e: number; who: string; parts: { s: number; e: number; t: string }[] };
const lines = data.lines as unknown as Record<string, Line>;
export const L = (id: string) => lines[id];
export const ALL = Object.values(lines);
export const cue = (name: string) => (data.cues as Record<string, number>)[name];
export const TOTAL = data.total;
export const useT = () => useCurrentFrame() / FPS;

const out = Easing.bezier(0.16, 0.84, 0.3, 1);
const back = Easing.out(Easing.back(1.8));
/** How far something that begins at `from` and takes `long` seconds has come: 0 to 1. */
export const p = (t: number, from: number, long = 0.5, ease: (x: number) => number = out) => ease(Math.min(1, Math.max(0, (t - from) / long)));
export const pop = (t: number, from: number, long = 0.35) => (t < from ? 0 : p(t, from, long, back));
export const go = (a: number, b: number, x: number) => a + (b - a) * x;
export const steps = (x: number) => x;

export const T: React.FC<React.SVGProps<SVGTextElement> & { size?: number; w?: number; mono?: boolean; mid?: boolean; right?: boolean }> = ({ size = 32, w = 400, mono, mid, right, ...rest }) => (
  <text fontSize={size} fontWeight={w} fontFamily={mono ? MONO : "Overpass"} textAnchor={mid ? "middle" : right ? "end" : "start"} fill={C.ink} xmlSpace="preserve" style={mono ? { fontVariantLigatures: "none" } : undefined} {...rest} />
);

/** Something at a place, with a size and a turn. */
export const At: React.FC<{ x: number; y: number; s?: number; r?: number; o?: number; children: React.ReactNode }> = ({ x, y, s = 1, r = 0, o = 1, children }) =>
  o <= 0 || s <= 0 ? null : <g transform={`translate(${x} ${y}) rotate(${r}) scale(${s})`} opacity={o}>{children}</g>;

/** A delivery. Lost ones are only a chalk outline. 100 wide, its middle at 0 0. */
export const Parcel: React.FC<{ lost?: boolean; chalk?: string; eyes?: "open" | "shut"; look?: number; n?: number; done?: boolean }> = ({ lost, chalk = C.soft, eyes, look = 0, n, done }) =>
  lost ? (
    <g fill="none" stroke={chalk} strokeWidth={5} strokeDasharray="13 9" strokeLinecap="round">
      <rect x={-46} y={-40} width={92} height={80} rx={4} />
      <path d="M-46 -14H46" />
    </g>
  ) : (
    <g stroke={C.ink} strokeWidth={5} strokeLinejoin="round">
      <rect x={-46} y={-40} width={92} height={80} rx={4} fill={C.yellow} />
      <path d="M-14 -40V-10L-5 -17L5 -10L14 -17V-40Z" fill={C.panel} strokeWidth={4} />
      {eyes === "open" && [-20, 20].map((x) => <g key={x}><circle cx={x} cy={8} r={11} fill="#fff" strokeWidth={4} /><circle cx={x + look * 5} cy={9} r={4} fill={C.ink} stroke="none" /></g>)}
      {eyes === "shut" && [-20, 20].map((x) => <path key={x} d={`M${x - 11} 9h22`} />)}
      {eyes && <path d="M-9 28h18" strokeWidth={4} />}
      {n !== undefined && !eyes && <T size={34} w={800} mid y={27} stroke="none">{n}</T>}
      {done && <path d="M-22 6l15 16l30 -36" fill="none" stroke={C.good} strokeWidth={13} strokeLinecap="round" />}
    </g>
  );

/** Four by two of them. */
export const Eight: React.FC<{ lost?: boolean; step?: number; chalk?: string; done?: number; each?: (n: number) => React.ReactNode }> = ({ lost, step = 116, chalk, done = 0, each }) => (
  <g>{Array.from({ length: 8 }, (_, n) => <g key={n} transform={`translate(${(n % 4 - 1.5) * step} ${(Math.floor(n / 4) - 0.5) * step * 0.93})`}>{each ? each(n) : <Parcel lost={lost} chalk={chalk} done={n < done} />}</g>)}</g>
);

/** The coding agent. 260 wide, its middle at 0 0. */
export const Agent: React.FC<{ t: number; talk?: boolean; look?: number; eyes?: "on" | "sure" | "blank"; mask?: boolean; color?: string }> = ({ t, talk, look = 0, eyes = "on", mask, color = C.orange }) => {
  const shut = t % 3.7 > 3.58 && eyes !== "sure";
  const mouth = talk ? 6 + 20 * Math.abs(Math.sin(t * 17)) * Math.abs(Math.cos(t * 5.3)) : 5;
  return (
    <g stroke={C.ink} strokeWidth={8} strokeLinejoin="round" strokeLinecap="round">
      <path d="M-150 250C-150 150 -80 128 0 128S150 150 150 250Z" fill={C.panel} />
      <path d="M-26 118h52v26h-52z" fill={C.line} />
      <path d="M0 -112v-38" /><circle cx={0} cy={-160} r={13} fill={color} />
      <rect x={-134} y={-112} width={268} height={222} rx={26} fill={C.panel} />
      <rect x={-104} y={-82} width={208} height={162} rx={12} fill={C.ink} stroke="none" />
      {mask && <path d="M-134 -56h268v56h-268z" fill="#33403b" strokeWidth={6} />}
      <g stroke="none" fill={eyes === "blank" ? C.chalk : color}>
        {[-46, 46].map((x) => eyes === "sure" ? <path key={x} d={`M${x - 26} ${x < 0 ? -46 : -34}L${x + 26} ${x < 0 ? -34 : -46}V-6H${x - 26}Z`} /> : <rect key={x} x={x - 17 + look * 16} y={shut ? -24 : -50} width={34} height={shut ? 7 : 46} rx={3} />)}
        <rect x={-32 + look * 10} y={44 - mouth / 2} width={64} height={mouth} rx={3} />
      </g>
    </g>
  );
};

/** A running machine, with its memory in the window. 560 by 520, its middle at 0 0. */
export const Machine: React.FC<{ name: string; lost?: boolean; code?: "wrong" | "right" | "none"; done?: number; on?: boolean }> = ({ name, lost, code = "none", done, on = true }) => (
  <g strokeLinejoin="round">
    <rect x={-280} y={-260} width={560} height={520} rx={22} fill={C.blue} stroke={C.ink} strokeWidth={8} />
    <T size={36} w={700} x={-248} y={-204} fill="#fff">{name}</T>
    <circle cx={236} cy={-217} r={15} fill={on ? "#8ff0a0" : C.deep} stroke={C.ink} strokeWidth={6} />
    <rect x={-250} y={-178} width={500} height={258} rx={12} fill="#cfe0f6" stroke={C.ink} strokeWidth={7} />
    <g transform="translate(0 -44)"><Eight lost={lost} done={done} /></g>
    <T size={26} w={600} x={-236} y={-150} fill={C.deep}>memory</T>
    <rect x={-250} y={106} width={500} height={124} rx={12} fill={C.deep} stroke={C.ink} strokeWidth={7} />
    {code === "none" ? <T size={26} w={600} mid y={176} fill="#bcd6f5">no code in it yet</T> : <Sheet right={code === "right"} />}
  </g>
);

/** The program: src/main.rs. */
export const Sheet: React.FC<{ right: boolean; from?: string }> = ({ right, from }) => (
  <g transform="translate(0 168)">
    <rect x={-222} y={-45} width={444} height={90} rx={6} fill={C.panel} stroke={C.ink} strokeWidth={6} />
    <T mono size={28} w={700} x={-200} y={from ? -4 : 9}>src/main.rs</T>
    {from && <T size={22} x={-200} y={28} fill={C.soft}>{from}</T>}
    <T size={30} w={800} right x={200} y={11} fill={right ? C.good : C.bad}>{right ? "right" : "wrong"}</T>
  </g>
);

export const Stamp: React.FC<{ t: number; from: number; x: number; y: number; r?: number; size?: number; color: string; on?: string; children: string }> = ({ t, from, x, y, r = -9, size = 96, color, on = C.panel, children }) => {
  if (t < from) return null;
  const k = p(t, from, 0.16, Easing.in(Easing.quad)), wide = children.length * size * 0.62 + size * 0.7;
  return (
    <At x={x} y={y} r={r} s={go(2.4, 1, k)} o={Math.min(1, k * 2)}>
      <rect x={-wide / 2} y={-size * 0.72} width={wide} height={size * 1.36} rx={10} fill={on} stroke={color} strokeWidth={size * 0.09} />
      <T size={size} w={800} mid y={size * 0.34} fill={color}>{children}</T>
    </At>
  );
};

export const Tick: React.FC<{ ok?: boolean; s?: number }> = ({ ok = true, s = 1 }) => (
  <path transform={`scale(${s})`} d={ok ? "M-20 2l14 15l28 -34" : "M-17 -17l34 34M17 -17l-34 34"} fill="none" stroke={ok ? C.good : C.bad} strokeWidth={11} strokeLinecap="round" strokeLinejoin="round" />
);

/** The name of who is speaking, as in a documentary. */
export const Third: React.FC<{ t: number; from: number; name: string; what: string; color?: string; y?: number }> = ({ t, from, name, what, color = C.orange, y = 800 }) => {
  const k = p(t, from, 0.45);
  return k <= 0 ? null : (
    <g transform={`translate(${go(-900, 0, k)} 0)`}>
      <rect x={0} y={y - 62} width={Math.max(name.length * 29, what.length * 17) + 170} height={132} fill={C.panel} />
      <rect x={0} y={y - 62} width={26} height={132} fill={color} />
      <T size={52} w={800} x={104} y={y}>{name}</T>
      <T size={32} x={104} y={y + 44} fill={C.soft}>{what}</T>
    </g>
  );
};

export type Row = { from: number; text: string; color?: string; w?: number };
export const Terminal: React.FC<{ t: number; x: number; y: number; w: number; h: number; size?: number; rows: Row[]; title: string; note: string }> = ({ t, x, y, w, h, size = 25, rows, title, note }) => (
  <foreignObject x={x} y={y} width={w} height={h}>
    <div style={{ boxSizing: "border-box", width: w, height: h, background: C.ink, borderRadius: 14, overflow: "hidden", fontFamily: MONO, fontSize: size, lineHeight: 1.42, color: "#e8eee9" }}>
      <div style={{ background: "#33403b", padding: "12px 26px 8px", fontSize: 24, color: "#c9d3c5", fontFamily: "Overpass", fontWeight: 600, display: "flex", justifyContent: "space-between" }}><span>{title}</span><span style={{ fontWeight: 400 }}>{note}</span></div>
      <div style={{ padding: "18px 26px" }}>
        {rows.filter((r) => t >= r.from).map((r, n) => <div key={n} style={{ whiteSpace: "pre-wrap", color: r.color, fontWeight: r.w ?? 400, minHeight: size * 1.42 }}>{r.text.slice(0, Math.ceil((t - r.from) * 140))}</div>)}
      </div>
    </div>
  </foreignObject>
);

/** Where the words on the screen come from. */
export const Source: React.FC<{ dark?: boolean; children: string }> = ({ dark, children }) => <T size={25} x={1840} y={62} right fill={dark ? "#a3b0a9" : C.soft}>{children}</T>;

export const Stage: React.FC<{ t: number; from: number; to: number; bg: string; drift?: number; children: React.ReactNode }> = ({ t, from, to, bg, drift = 0.02, children }) => {
  const s = 1 + 0.035 * (1 - p(t, from, 0.4)) + drift * ((t - from) / (to - from));
  return (
    <svg viewBox="0 0 1920 1080" width={1920} height={1080} style={{ position: "absolute", inset: 0, background: bg }}>
      <g transform={`translate(960 500) scale(${s}) translate(-960 -500)`}>{children}</g>
    </svg>
  );
};
