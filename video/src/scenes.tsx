import React from "react";
import { Easing, Img, staticFile } from "remotion";
import { Agent, At, C, Eight, L, Machine, MONO, Parcel, Row, Sheet, Source, Stage, Stamp, T, Terminal, Third, Tick, cue, go, p, pop } from "./kit";

type Scene = React.FC<{ t: number; from: number; to: number }>;
const flash = (t: number, names: string[], power = 0.26) => Math.max(0, ...names.map((n) => (t >= cue(n) ? power * (1 - (t - cue(n)) / 0.12) : 0)));

// ------------------------------------------------------------------ the crime
const spots = [[430, 400, 0.85], [800, 372, 0.85], [1150, 392, 0.85], [1500, 368, 0.85], [300, 660, 1.15], [745, 690, 1.15], [1205, 655, 1.15], [1650, 700, 1.15]];
const Marker: React.FC<{ n: number }> = ({ n }) => (
  <g stroke={C.ink} strokeWidth={5} strokeLinejoin="round">
    <path d="M30 -104L62 -14L46 0Z" fill={C.amber} />
    <path d="M-48 0L-30 -104H30L46 0Z" fill={C.yellow} />
    <T size={70} w={800} mid y={-24} stroke="none">{n}</T>
  </g>
);
export const Crime: Scene = ({ t, from, to }) => (
  <Stage t={t} from={from} to={to} bg={C.night} drift={0.05}>
    <defs><radialGradient id="pool"><stop offset="0" stopColor="#3a4b44" /><stop offset="1" stopColor={C.night} /></radialGradient></defs>
    <ellipse cx={960} cy={580} rx={1150} ry={520} fill="url(#pool)" />
    {Array.from({ length: 19 }, (_, n) => <path key={n} d={`M960 -260L${-2400 + n * 373} 1200`} stroke="#4b5d55" strokeWidth={2} opacity={0.35} />)}
    {[250, 330, 440, 590, 800].map((y) => <path key={y} d={`M-100 ${y}H2020`} stroke="#4b5d55" strokeWidth={2} opacity={0.35} />)}
    {spots.map(([x, y, s], n) => (
      <At key={n} x={x} y={y} s={s * pop(t, cue(`marker${n}`), 0.22)}>
        <g transform={`translate(-78 -6) rotate(${[-8, 5, -4, 9, 6, -7, 10, -5][n]}) scale(1.35 .95)`}><Parcel lost chalk={C.chalk} /></g>
        <g transform="translate(66 34)"><Marker n={n + 1} /></g>
      </At>
    ))}
    <At x={960} y={190} o={p(t, L("a2").s, 0.3)}>
      <rect x={-470} y={-66} width={940} height={112} rx={8} fill={C.panel} />
      <T size={25} x={-436} y={-24} fill={C.soft}>What the agent was told after the restart</T>
      <T mono size={34} w={700} x={-436} y={22}>The intake was restarted.</T>
    </At>
    <rect x={-200} y={-200} width={2400} height={1500} fill="#fff" opacity={flash(t, spots.map((_, n) => `marker${n}`))} />
  </Stage>
);

export const Interview: Scene = ({ t, from, to }) => {
  const swing = Math.sin(t * 1.7) * 3, a = L("a4"), over = p(t, L("a5").s + 0.5, 0.25);
  return (
    <Stage t={t} from={from} to={to} bg={C.night} drift={0.07}>
      <g transform={`rotate(${swing} 960 -200)`}>
        <path d="M960 -200V120" stroke={C.soft} strokeWidth={6} />
        <path d="M930 150L330 1200H1590L990 150Z" fill={C.yellow} opacity={0.13} />
        <path d="M870 176C870 120 910 100 960 100S1050 120 1050 176Z" fill={C.dusk} stroke={C.soft} strokeWidth={6} />
        <circle cx={960} cy={182} r={22} fill="#fff3c4" />
      </g>
      <At x={960} y={520} s={1.35}><Agent t={t} talk={t > a.s && t < a.e} look={go(0, 0.9, over)} /></At>
      <path d="M-50 830H1970V1200H-50Z" fill="#2a3833" /><path d="M-50 830H1970" stroke={C.ink} strokeWidth={8} />
      <Third t={t} from={from + 0.5} name="The coding agent" what="Last seen restarting the queue" y={850} />
      <At x={1840} y={80} o={p(t, from + 0.6, 0.4)}>
        <T size={29} w={700} right fill={C.panel}>Reconstruction</T>
        <T size={26} right y={38} fill="#a3b0a9">The agent is played by a script,</T>
        <T size={26} right y={72} fill="#a3b0a9">so that the right answer is known.</T>
      </At>
    </Stage>
  );
};

// ------------------------------------------------------------------ the title
export const Title: Scene = ({ t, from, to }) => {
  const k = p(t, from, 0.75, Easing.inOut(Easing.cubic)), back = p(t, from + 0.7, 0.8, Easing.inOut(Easing.cubic)), far = p(t, from + 0.7, 0.5, Easing.in(Easing.quad));
  return (
    <Stage t={t} from={from} to={to} bg={C.page}>
      <path d="M-40 716H1560" stroke={C.blue} strokeWidth={20} pathLength={1} strokeDasharray="1 1" strokeDashoffset={1 - k} />
      <path d="M-40 752H1560" stroke={C.orange} strokeWidth={20} pathLength={1} strokeDasharray="1 1" strokeDashoffset={1 - k} />
      <path d="M1560 752H1990" stroke={C.orange} strokeWidth={20} pathLength={1} strokeDasharray="1 1" strokeDashoffset={1 - far} />
      <path d="M1560 716C1700 716 1700 500 1560 500H190" fill="none" stroke={C.blue} strokeWidth={20} pathLength={1} strokeDasharray="1 1" strokeDashoffset={1 - back} />
      <At x={176} y={500} s={pop(t, from + 1.35)}><path d="M-46 0L14 -40V40Z" fill={C.blue} /></At>
      <At x={1560} y={734} s={pop(t, from + 0.65)}><circle r={42} fill={C.panel} stroke={C.ink} strokeWidth={12} /></At>
      <At x={150} y={424} o={p(t, from + 0.25, 0.4)}><T size={236} w={800} letterSpacing={-6}>Turning Point</T></At>
      <T size={47} w={600} x={176} y={622} opacity={p(t, from + 1.5, 0.4)}>What broke: the machine, or the thinking?</T>
      <T size={34} w={700} x={176} y={820} fill={C.blue} opacity={p(t, from + 0.6, 0.4)}>the machine</T>
      <T size={34} w={700} x={400} y={820} fill="#c4500f" opacity={p(t, from + 0.8, 0.4)}>the thinking</T>
      <T size={34} right x={1744} y={820} fill={C.soft} opacity={p(t, from + 1.9, 0.4)}>Written in Rust. Runs on Virtax.</T>
    </Stage>
  );
};

// ------------------------------------------------------------------ a photograph after every step
const saves = ["nothing yet", "write_file", "build_and_test", "restart_intake", "build_and_test", "write_file", "build_and_test"];
const px = (n: number) => 198 + n * 254;
export const Photos: Scene = ({ t, from, to }) => {
  const two = p(t, L("c2").s - 0.1, 0.6), six = p(t, L("c3").s - 0.1, 0.7), all = p(t, L("c4").s - 0.1, 0.6);
  const near = two * (1 - all), creep = 1 + 0.004 * (t - from) * (1 - near) * (1 - all) + 0.011 * (t - L("c2").s) * near + 0.005 * (t - L("c4").s) * all;
  const zoom = go(go(1, 1.75, two), 1, all) * creep, cx = go(go(go(960, px(2), two), px(6) - 90, six), 960, all), cy = go(go(520, 420, two), 520, all);
  const def = p(t, L("c1").parts[2].s - 0.05, 0.35) * (1 - two), missing = p(t, L("c4").s + 0.35, 0.5);
  return (
    <Stage t={t} from={from} to={to} bg={C.page} drift={0}>
      <g transform={`translate(960 520) scale(${zoom}) translate(${-cx} ${-cy})`}>
        <path d="M-600 236H2600" stroke={C.ink} strokeWidth={5} />
        {missing > 0 && <g fill="none" strokeWidth={9} strokeLinecap="round">
          <path d={`M${px(2)} 610C${px(2)} 760 790 750 840 750`} stroke={C.blue} pathLength={1} strokeDasharray="1 1" strokeDashoffset={1 - missing} />
          <path d={`M${px(6)} 610C${px(6)} 770 1200 750 1090 750`} stroke={C.good} pathLength={1} strokeDasharray="1 1" strokeDashoffset={1 - missing} />
        </g>}
        {saves.map((what, n) => {
          const k = pop(t, cue(`photo${n}`), 0.28), dead = n >= 3, right = n >= 5, dim = 1 - 0.68 * Math.min(1, (n === 2 ? six * (1 - all) : n === 6 ? two * (1 - six) : Math.max(two, all)));
          return (
            <At key={n} x={px(n)} y={236} s={k} r={[-2, 1.5, -1, 2, -1.5, 1, -2][n]} o={n === 2 || n === 6 ? dim : Math.max(0.3, dim)}>
              <rect x={-116} y={18} width={232} height={352} rx={4} fill={C.panel} stroke={C.ink} strokeWidth={5} />
              <rect x={-18} y={-16} width={36} height={50} rx={5} fill={C.yellow} stroke={C.ink} strokeWidth={5} />
              <rect x={-98} y={52} width={196} height={170} fill={dead ? "#cdd4c9" : "#cfe0f6"} />
              <g transform="translate(0 137) scale(.41)"><Eight lost={dead} chalk="#6d7b74" /></g>
              <T size={50} w={800} x={-96} y={272}>{`S${n}`}</T>
              <T mono size={20} x={-96} y={302} fill={C.soft}>{what}</T>
              <T size={25} w={700} x={-96} y={345} fill={right ? C.good : C.bad}>{right ? "code right" : "code wrong"}</T>
            </At>
          );
        })}
        {missing > 0 && <At x={965} y={778} s={pop(t, L("c4").s + 0.75)}>
          <rect x={-120} y={-108} width={240} height={226} rx={4} fill="none" stroke={C.bad} strokeWidth={7} strokeDasharray="20 14" />
          <T size={34} w={800} mid y={-14}>the save</T><T size={34} w={800} mid y={24}>you need</T>
          <T size={26} mid y={66} fill={C.bad} w={700} opacity={p(t, L("c4").parts[1].s, 0.2)}>does not exist</T>
        </At>}
        {missing > 0 && <g opacity={p(t, L("c4").s + 0.6, 0.4)}><T size={34} w={700} right x={760} y={832} fill={C.deep}>all eight deliveries</T><T size={34} w={700} x={1180} y={832} fill={C.good}>the right code</T></g>}
      </g>
      <g opacity={def}>
        {["memory", "processes", "disk"].map((x, n) => <At key={x} x={330 + n * 310} y={780} s={pop(t, L("c1").parts[2].s + n * 0.18)}><rect x={-140} y={-46} width={280} height={88} rx={10} fill={C.blue} /><T size={42} w={700} mid y={14} fill="#fff">{x}</T></At>)}
        <At x={1130} y={796} o={p(t, L("c1").parts[3].s, 0.3)}><T size={72} w={800}>= one Point</T><T size={30} y={50} fill={C.soft}>kept in 89 ms, the middle of 56 saves</T></At>
      </g>
      <g opacity={1 - two}><Source>Virtax 0.1.26 on a GitHub runner with 2 CPUs</Source></g>
    </Stage>
  );
};

// ------------------------------------------------------------------ files, disk, everything
const cures = [
  { name: "Files only", what: "what Git can bring back", kept: 0, stamp: "stampFiles", say: "0 of 12 handled", more: "12 accepted deliveries are gone", line: "d2" },
  { name: "Files and disk", what: "what a snapshot can bring back", kept: 4, stamp: "stampDisk", say: "4 of 12 handled", more: "8 accepted deliveries are gone", line: "d3" },
  { name: "The whole Point", what: "what Virtax brings back", kept: 12, stamp: "stampPoint", say: "12 of 12 handled", more: "5500 units, 2 duplicates, 0 waiting", line: "d4" },
];
export const Remedies: Scene = ({ t, from, to }) => (
  <Stage t={t} from={from} to={to} bg={C.page}>
    {cures.map((c, n) => {
      const start = L(c.line).s, on = p(t, start - 0.1, 0.3);
      return (
        <g key={n} transform={`translate(${90 + n * 595} 0)`} opacity={go(0.4, 1, on)}>
          <rect x={0} y={104} width={550} height={760} rx={12} fill={C.panel} stroke={n === 2 && on ? C.blue : C.line} strokeWidth={8} />
          <T size={54} w={800} x={36} y={182}>{c.name}</T><T size={30} x={36} y={224} fill={C.soft}>{c.what}</T>
          {Array.from({ length: 12 }, (_, k) => {
            const there = k < c.kept, when = start + 0.35 + k * (n === 2 ? 0.13 : 0.06);
            return <At key={k} x={95 + (k % 4) * 120} y={318 + Math.floor(k / 4) * 116} s={t < start ? 0.94 : there ? pop(t, when, 0.25) : 0.94}><Parcel lost={!there || t < start} chalk="#8b9891" /></At>;
          })}
          <T size={50} w={800} x={36} y={742} opacity={p(t, cue(c.stamp), 0.2)} fill={n === 2 ? C.good : C.bad}>{c.say}</T>
          <T size={30} x={36} y={794} opacity={p(t, cue(c.stamp) + 0.1, 0.2)}>{c.more}</T>
          <Stamp t={t} from={cue(c.stamp)} x={330} y={430} color={n === 2 ? C.good : C.bad}>{n === 2 ? "PASS" : "FAIL"}</Stamp>
        </g>
      );
    })}
    <Source>The same right code in all three. Real Virtax, run split-e531b9</Source>
  </Stage>
);

// ------------------------------------------------------------------ the operation
const gone = "8 accepted deliveries are gone; …";
export const Operation: Scene = ({ t, from, to }) => {
  const e1 = L("e1"), wake = cue("wake"), code = cue("code"), fly = p(t, code - 0.6, 0.6, Easing.in(Easing.cubic)), awake = t >= wake;
  const done = Array.from({ length: 8 }, (_, n) => t >= cue(`done${n}`)).filter(Boolean).length;
  const jolt = t >= code && t < code + 0.25 ? Math.sin((t - code) * 60) * 7 * (1 - (t - code) * 4) : 0;
  const beats = Array.from({ length: 70 }, (_, n) => { const at = t - (69 - n) * 0.045, since = (at - wake) % 0.85; return at < wake ? 0 : since < 0.05 ? -52 : since < 0.1 ? 34 : since < 0.15 ? -12 : 0; });
  const rows: Row[] = [
    ...["S6", "S5", "S4", "S3"].map((s, n) => ({ from: from + 0.35 + n * 0.22, text: `${s} rejected before any model call: ${gone}`, color: "#8d9b94" })),
    { from: e1.parts[1].s, text: "+ mch_5064c95dd52c6c513426 for carry, from S2, 245 ms", color: "#7db5f7" },
    { from: code, text: "C-graft-S2 GRAFT machine of S2, source of S6", w: 700, color: "#ffffff" },
    { from: wake + 0.2, text: "gate 2 continuity  PASS  the same queue process (8bb4c7f9…), 4 rows, 8 waiting in their order" },
    { from: cue("done6"), text: "finished: PASS  12 deliveries handled, 5500 units, 2 duplicates, 0 waiting", color: "#8ff0a0", w: 700 },
  ];
  return (
    <Stage t={t} from={from} to={to} bg={C.page}>
      <g transform={`translate(${390 + jolt} ${go(1000, 420, p(t, from, 0.55))})`}><Machine name="The machine of save 2" code={t >= code ? "right" : "wrong"} done={done} on={awake} /></g>
      <path d={`M90 790${beats.map((y, n) => `L${100 + n * 8.4} ${790 + y}`).join("")}`} fill="none" stroke={awake ? C.good : C.bad} strokeWidth={8} strokeLinejoin="round" />
      <T size={46} w={800} x={96} y={886}>{`${4 + done} of 12 handled`}</T>
      <Terminal t={t} x={760} y={118} w={1080} h={560} size={24} title="tp demo split --controls --finish" note="real output, run split-e531b9" rows={rows} />
      {[["245 ms", "to wake a living copy", L("e2").s + 0.5], ["no model", "was asked", L("e2").parts[1].s], ["0 tokens", "were spent", L("e2").parts[2].s]].map(([a, b, w], n) => (
        <At key={n} x={760 + n * 370} y={786} o={p(t, w as number, 0.25)}><T size={72} w={800} fill={C.blue}>{a as string}</T><T size={33} y={48} fill={C.soft}>{b as string}</T></At>
      ))}
      {fly < 1 && t > e1.parts[2].s - 0.2 && <At x={go(1560, 390, fly)} y={go(300, 420, fly) - 90 * Math.sin(Math.PI * fly)} s={go(1.35, 1, fly)} r={go(8, 0, fly)} o={p(t, e1.parts[2].s - 0.15, 0.2)}><g transform="translate(0 0)"><Sheet right from="from save 6" /></g></At>}
    </Stage>
  );
};

// ------------------------------------------------------------------ the twins
export const Twins: Scene = ({ t, from, to }) => {
  const cut = cue("split"), open = p(t, cut, 0.45), verdict = cue("verdict");
  return (
    <Stage t={t} from={from} to={to} bg={C.page} drift={0.01}>
      <At x={500} y={go(520, 520, 1)} s={0.86}>
        <Machine name="The machine of save 3" code="wrong" />
        <ellipse cx={0} cy={-330} rx={150} ry={34} fill="none" stroke={C.yellow} strokeWidth={20} opacity={p(t, from + 0.7, 0.3)} />
        <T size={42} w={700} mid y={330}>every delivery accounted for</T>
      </At>
      <At x={1420} y={600} s={1.05}><Agent t={t} eyes="sure" look={0} /></At>
      <At x={1330} y={215} s={pop(t, L("f1").parts[1].s - 0.2, 0.4)}>
        <path d="M-370 -118H380A34 34 0 0 1 414 -84V60A34 34 0 0 1 380 94H130L96 146L62 94H-370A34 34 0 0 1 -404 60V-84A34 34 0 0 1 -370 -118Z" fill={C.orange} stroke={C.ink} strokeWidth={8} strokeLinejoin="round" />
        <T size={39} w={700} x={-368} y={-48}>A duplicate is a receipt that</T><T size={39} w={700} x={-368} y={2}>came twice. The item number has</T><T size={39} w={700} x={-368} y={52}>nothing to do with it.</T>
      </At>
      {open > 0 && [0, 1].map((side) => {
        const keep = side === 0;
        return (
          <g key={side} transform={`translate(${keep ? go(-1000, 0, open) : go(1960, 960, open)} 0)`}>
            <rect x={keep ? -60 : 0} y={-60} width={1020} height={1200} fill={keep ? C.orange : C.panel} />
            <At x={214} y={290} s={0.76}><Agent t={t + side} eyes={keep ? "sure" : "blank"} color={keep ? C.orange : C.chalk} talk={keep && t > L("f3").s && t < L("f3").e} /></At>
            <T size={56} w={800} x={390} y={222}>{keep ? "Keeps the old" : "Remembers"}</T><T size={56} w={800} x={390} y={286}>{keep ? "conversation" : "nothing"}</T>
            <T mono size={29} x={390} y={346}>{keep ? "KEEP  from S3, 386 ms" : "RESET from S3, 377 ms"}</T>
            {[0, 1, 2, 3].map((n) => {
              const when = cue(`${keep ? "sure" : "pass"}${n}`), said = keep ? L("f3").parts[n].s : when - 0.15;
              return (
                <At key={n} x={76} y={566 + n * 92} o={p(t, said, 0.15)}>
                  <rect x={0} y={-52} width={808} height={78} rx={10} fill={keep ? C.panel : C.page} />
                  <T size={36} w={keep ? 700 : 400} x={28} y={0} fill={keep ? C.ink : C.soft}>{keep ? "“I am sure of it now.”" : "says nothing, writes code"}</T>
                  <g opacity={p(t, when, 0.1)}><T size={36} w={800} right x={704} y={0} fill={keep ? C.bad : C.good}>{keep ? "38 of 68" : "68 of 68"}</T><g transform="translate(758 -13)"><Tick ok={!keep} s={0.9} /></g></g>
                </At>
              );
            })}
          </g>
        );
      })}
      {open > 0 && <rect x={954} y={-60} width={12} height={1200} fill={C.ink} opacity={open} />}
      {t >= verdict && <At x={960} y={690} s={go(1.5, 1, p(t, verdict, 0.16))}>
        <rect x={-1100} y={-190} width={2200} height={390} fill={C.ink} />
        <T size={112} w={800} mid y={-44} fill="#fff">The thinking broke.</T>
        <T size={50} mid y={40} fill="#fff">Keep the machine, drop the conversation.</T>
        <T size={33} mid y={118} fill="#a3b0a9">0 of 4 against 4 of 4. The chance of such a gap between equals is 0.03.</T>
      </At>}
      {open < 0.5 ? <Source>Real Virtax, run wrong-theory-aa9ef5. Scripted agent</Source> : null}
    </Stage>
  );
};

// ------------------------------------------------------------------ five gates
const gates = [["Integrity", "only the code", "was changed"], ["Continuity", "same process,", "8 still waiting"], ["Incident", "12 handled,", "every row right"], ["Correctness", "68 of 68", "unseen cases"], ["Open", "a third copy", "still has all 8"]];
export const Gates: Scene = ({ t, from, to }) => {
  const x = go(-260, 2150, p(t, cue("gate0") - 0.75, 2.5, Easing.linear));
  return (
    <Stage t={t} from={from} to={to} bg={C.page}>
      <path d="M-50 640H1990" stroke={C.ink} strokeWidth={10} />
      <At x={x} y={500} s={0.42}><Machine name="candidate" code="right" /></At>
      {gates.map(([name, a, b], n) => {
        const up = p(t, cue(`gate${n}`), 0.3), gx = 190 + n * 370;
        return (
          <g key={n}>
            <g transform={`translate(${gx} 440) rotate(${go(0, -78, up)})`}><rect x={-10} y={-15} width={270} height={30} rx={6} fill={C.panel} stroke={C.ink} strokeWidth={6} />{[34, 104, 174].map((k) => <rect key={k} x={k} y={-12} width={36} height={24} fill={C.bad} />)}</g>
            <rect x={gx - 34} y={412} width={52} height={228} rx={8} fill={C.ink} />
            <circle cx={gx - 8} cy={376} r={28} fill={up > 0.3 ? "#35bf4b" : C.bad} stroke={C.ink} strokeWidth={8} />
            <T size={43} w={800} x={gx - 38} y={712}>{name}</T><T size={31} x={gx - 38} y={758} fill={C.soft}>{a}</T><T size={31} x={gx - 38} y={796} fill={C.soft}>{b}</T>
          </g>
        );
      })}
      <T size={58} w={800} x={150} y={108}>Five gates, on three fresh copies</T>
    </Stage>
  );
};

export const Fraud: Scene = ({ t, from, to }) => {
  const trap = cue("trap"), walk = p(t, from, 1.4, Easing.linear), drop = Math.max(0, t - trap - 0.12), swing = p(t, trap, 0.15), step = walk < 1 ? Math.sin(t * 16) : 0;
  return (
    <Stage t={t} from={from} to={to} bg={C.page}>
      <path d="M-50 790H380M860 790H1990" stroke={C.ink} strokeWidth={14} />
      {swing > 0 && <path d="M380 790V1200H860V790Z" fill={C.ink} />}
      <g stroke={C.ink} strokeWidth={14}><path d="M380 790h240" transform={`rotate(${84 * swing} 380 790)`} /><path d="M860 790h-240" transform={`rotate(${-84 * swing} 860 790)`} /></g>
      <At x={go(-260, 620, walk)} y={500 + 1900 * drop * drop + (walk < 1 ? -14 * Math.abs(step) : 0)} r={step * 3 + drop * 70}>
        <g stroke={C.ink} strokeWidth={9} strokeLinejoin="round" strokeLinecap="round">
          <path d={`M-60 170L${-60 + step * 34} 282h-34M60 170L${60 - step * 34} 282h34`} fill="none" />
          <path d="M-200 -230H130L200 -160V170H-200Z" fill={C.panel} /><path d="M130 -230V-160H200" fill={C.line} />
          <path d="M-150 -110H150M-130 -110h110v34a40 40 0 0 1 -40 40h-30a40 40 0 0 1 -40 -40ZM20 -110h110v34a40 40 0 0 1 -40 40h-30a40 40 0 0 1 -40 -40Z" fill={C.ink} />
          <path d="M-34 6q40 30 78 -8" fill="none" />
        </g>
        <T mono size={35} w={700} mid y={92}>println!("pass")</T>
      </At>
      <At x={870} y={250} s={pop(t, cue("print")) * (t > trap ? 0 : 1)}><path d="M-110 -80H150V50H-40L-104 104L-84 50H-110Z" fill={C.panel} stroke={C.ink} strokeWidth={8} strokeLinejoin="round" /><T size={66} w={800} mid x={20} y={12}>pass</T></At>
      <T size={48} w={800} x={1110} y={250}>What it says</T><T size={48} right x={1800} y={250} opacity={p(t, cue("print"), 0.2)}>pass</T>
      <T size={48} w={800} x={1110} y={344}>What it is worth</T>
      <At x={1450} y={580} s={go(2, 1, p(t, trap, 0.18))} o={t >= trap ? 1 : 0}><T size={250} w={800} mid fill={C.bad} y={0}>0</T><T size={48} mid y={74}>of 68 unseen cases</T></At>
      <Source>Test T07 tries eight ways of cheating. None gets through</Source>
    </Stage>
  );
};

// ------------------------------------------------------------------ the confession, and the seal
const planted = ["split", "lost-queue", "wrong-theory", "both", "wrong-rows", "history-helps", "another-try", "too-late", "hopeless", "quiet", "files-only"];
export const Confession: Scene = ({ t, from, to }) => (
  <Stage t={t} from={from} to={to} bg={C.night}>
    {planted.map((name, n) => (
      <At key={name} x={260 + (n % 4) * 466 + (n > 7 ? 233 : 0)} y={230 + Math.floor(n / 4) * 240} s={pop(t, from + 0.15 + n * 0.09, 0.25)} r={[-2, 1.5, 2, -1.5, 1.5, -2, 1, 2, -1.5, 2, -1][n]}>
        <rect x={-200} y={-92} width={400} height={184} rx={8} fill={C.panel} /><rect x={-200} y={-92} width={400} height={34} rx={8} fill={C.line} />
        <T mono size={38} w={700} mid y={-14}>{name}</T>
        <Stamp t={t} from={cue("staged") + n * 0.03} x={10} y={48} r={[-7, 5, -4, 6, 4, -6, 5, -4, 6, -5, 4][n]} size={44} color="#c4500f">planted</Stamp>
      </At>
    ))}
  </Stage>
);

const hash = "dbe9b600d58d7f6e9227f619195327fc6c9ad7f9a2a8d0491ffbfb0285f66b6b";
export const Sealed: Scene = ({ t, from, to }) => {
  const seal = cue("seal"), opened = p(t, cue("open"), 0.45), match = p(t, cue("match"), 0.7, Easing.linear), typed = Math.floor(64 * p(t, seal - 1.5, 1.4, Easing.linear));
  const dice = t < seal - 1.5 ? planted[Math.floor(t * 14) % 11] : "?";
  return (
    <Stage t={t} from={from} to={to} bg={C.page}>
      <T size={34} w={700} x={150} y={150} fill={C.soft}>sealed before anything runs, as sha-256</T>
      <rect x={130} y={176} width={1660} height={86} rx={8} fill={C.panel} />
      {match > 0 && <rect x={150} y={188} width={1604 * match} height={62} fill="#a9e3b2" />}
      <T mono size={40} w={700} x={152} y={232}>{hash.slice(0, typed)}</T>
      <At x={620} y={640} s={0.98}>
        <g stroke={C.ink} strokeWidth={9} strokeLinejoin="round">
          <rect x={-380} y={-190} width={760} height={430} rx={10} fill={C.yellow} />
          <g transform={`translate(0 ${go(0, -200, opened)})`}><rect x={-340} y={-160} width={680} height={350} rx={4} fill={C.panel} /></g>
        </g>
        <g transform={`translate(0 ${go(0, -200, opened)})`} opacity={p(t, cue("open") + 0.1, 0.2)}><T mono size={34} w={700} x={-306} y={-100}>wrong-rows</T><T mono size={30} x={-306} y={-54}>seed 0x1421e5323bd39ea1</T><T mono size={30} x={-306} y={-12}>salt 1c0f37c6e27f4e78</T></g>
        <g stroke={C.ink} strokeWidth={9} strokeLinejoin="round">
          <path d="M-380 -180L-40 60Q0 86 40 60L380 -180V230A10 10 0 0 1 370 240H-370A10 10 0 0 1 -380 230Z" fill={C.yellow} />
          {opened < 0.5 && <path d="M-378 -186L-40 44Q0 74 40 44L378 -186Z" fill="#ffd84f" transform={`scale(1 ${1 - 2 * opened})`} style={{ transformOrigin: "0 -186px", transformBox: "view-box" as never }} />}
        </g>
        {t < seal - 0.05 && <T mono size={48} w={700} mid y={150}>{dice}</T>}
        {t >= seal && opened < 0.4 && <At x={0} y={40} s={go(2, 1, p(t, seal, 0.15))}><circle r={70} fill={C.orange} stroke={C.ink} strokeWidth={9} /><T size={62} w={800} mid y={22}>tp</T></At>}
      </At>
      <At x={1090} y={440} o={p(t, cue("names"), 0.25)}><T size={34} w={700} fill={C.soft}>It found</T><T size={52} w={800} y={62}>Both broke: the machine,</T><T size={52} w={800} y={124}>and the thinking.</T></At>
      <At x={1090} y={650} o={p(t, cue("open") + 0.2, 0.25)}><T size={34} w={700} fill={C.soft}>What was planted</T><T size={52} w={800} y={62}>The agent handles deliveries</T><T size={52} w={800} y={124}>with a wrong build.</T></At>
      {[0, 1, 2].map((n) => <At key={n} x={1120 + n * 215} y={852} s={pop(t, L("h3").parts[3].s + n * 0.25)}><Tick /><T size={34} w={700} x={34} y={12}>{`round ${n + 1}`}</T></At>)}
      <Source>tp challenge --rounds 3, real Virtax. Check it with sha256sum</Source>
    </Stage>
  );
};

// ------------------------------------------------------------------ what was measured, and what was not
const results = [["Faults put into machines, answers and models", "10 of 10"], ["Planted failures named correctly", "11 of 11"], ["Sealed ones, picked at random", "3 of 3"], ["Journals that a second program agrees with", "61 of 61"]];
export const Results: Scene = ({ t, from, to }) => (
  <Stage t={t} from={from} to={to} bg={C.page} drift={0.01}>
    <T size={60} w={800} x={96} y={160}>Case files</T>
    {results.map(([a, b], n) => (
      <At key={n} x={96} y={272 + n * 112} o={p(t, cue(`row${n}`), 0.2)}>
        <path d="M0 40H1130" stroke={C.line} strokeWidth={4} /><T size={38} y={10}>{a}</T><T size={64} w={800} right x={1130} y={16} fill={C.good}>{b}</T>
      </At>
    ))}
    {t >= cue("row4") && <At x={96} y={744} o={p(t, cue("row4"), 0.12)}>
      <rect x={-26} y={-66} width={1186} height={176} rx={10} fill={C.panel} stroke={C.orange} strokeWidth={8} />
      <T size={42} w={700} x={14} y={8}>How often it rescues a real model</T><T size={33} x={14} y={62} fill={C.soft}>The failures here were planted, the agent was a script.</T>
      <Stamp t={t} from={cue("row4")} x={990} y={24} r={-8} size={64} color="#c4500f">open</Stamp>
    </At>}
    <foreignObject x={1310} y={104} width={530} height={776}>
      <div style={{ boxSizing: "border-box", width: 530, height: 776, overflow: "hidden", border: `7px solid ${C.ink}`, borderRadius: 12, background: C.page }}>
        <Img src={staticFile("page-split.png")} style={{ width: 560, marginTop: go(0, -420, p(t, from + 0.6, 10, Easing.inOut(Easing.quad))), marginLeft: -22 }} />
      </div>
    </foreignObject>
    <Source>Every run leaves a journal and one page</Source>
  </Stage>
);

// ------------------------------------------------------------------ Git
export const Grave: Scene = ({ t, from, to }) => (
  <Stage t={t} from={from} to={to} bg={C.night} drift={0.04}>
    <circle cx={1215} cy={190} r={84} fill="#e9e6cf" /><circle cx={1182} cy={172} r={84} fill={C.night} />
    <path d="M-60 830C400 740 900 760 1300 770S1900 800 1990 770V1200H-60Z" fill="#26352f" />
    <g fill="none" stroke="#4d6259" strokeWidth={13} strokeLinecap="round"><path d="M1050 780V330M1050 640C1050 560 1150 580 1150 480V400M1050 560C1050 480 950 500 950 420" /></g>
    {[[1050, 330], [1050, 450], [1050, 560], [1050, 660], [1150, 490], [1150, 400], [950, 420]].map(([x, y], n) => <circle key={n} cx={x} cy={y} r={20} fill={C.night} stroke="#6f887d" strokeWidth={10} />)}
    <g>
      <path d="M1330 806V430C1330 320 1420 260 1530 260S1730 320 1730 430V806Z" fill="#9aa69e" stroke={C.ink} strokeWidth={10} />
      <T size={64} w={800} mid x={1530} y={416}>In memory</T><T size={38} w={600} mid x={1530} y={478}>of 8 deliveries</T>
      <T size={44} w={700} mid x={1530} y={566}>S2 – S3</T><T size={29} mid x={1530} y={650}>They had never been</T><T size={29} mid x={1530} y={688}>written to disk.</T>
    </g>
    {[1230, 1300, 1790].map((x) => <path key={x} d={`M${x} 826q-6 -40 -20 -50M${x} 826q0 -46 6 -60M${x} 826q8 -30 24 -40`} stroke="#4d6259" strokeWidth={7} fill="none" strokeLinecap="round" />)}
    <At x={110} y={300} o={p(t, cue("git") - 1.4, 0.3)}>
      <rect width={730} height={330} rx={12} fill={C.panel} />
      <T mono size={29} x={36} y={58} fill={C.soft}>tp demo files-only --controls</T>
      <T mono size={33} w={700} x={36} y={128}>control FILES ONLY</T><T mono size={33} w={800} right x={694} y={128} fill={C.good}>PASS</T>
      <T size={34} w={700} x={36} y={210}>Nothing was in memory yet,</T><T size={34} w={700} x={36} y={254}>so plain Git does just as well.</T>
      <T size={27} x={36} y={300} fill={C.soft}>Real Virtax, run files-only-934a8c</T>
    </At>
  </Stage>
);

// ------------------------------------------------------------------ break it yourself
export const Break: Scene = ({ t, from, to }) => {
  const k = (n: number) => cue(`key${n}`), blue = "#7db5f7";
  return (
    <Stage t={t} from={from} to={to} bg={C.page}>
      <Terminal t={t} x={80} y={104} w={1200} h={776} size={27} title="target/release/tp break --model script" note="real output, run by-hand-49ded8" rows={[
        { from, text: "You are the agent. The program is wrong and eight deliveries wait in memory.", w: 700, color: "#fff" },
        { from: from + 0.25, text: "wrong [1|2|3]    write a program with a mistake in it", color: "#a3b0a9" },
        { from: from + 0.35, text: "process <n>      have real deliveries handled, for good", color: "#a3b0a9" },
        { from: from + 0.45, text: "restart          restart the intake (its queue is only in memory)", color: "#a3b0a9" },
        { from: k(0), text: "you> wrong 2", color: blue, w: 700 }, { from: k(1), text: "you> test", color: blue, w: 700 }, { from: k(1) + 0.25, text: "It compiles. Public tests: 4 of 5 pass" },
        { from: k(2), text: "you> restart", color: blue, w: 700 }, { from: k(2) + 0.25, text: "The intake was restarted." }, { from: k(3), text: "you> submit", color: blue, w: 700 },
        { from: k(3) + 0.35, text: "diagnosis: Both broke: the machine, and the thinking.", w: 700, color: "#ffb48a" }, { from: k(4), text: "finished: PASS  12 deliveries handled, 5500 units, 2 duplicates, 0 waiting", w: 700, color: "#8ff0a0" },
      ]} />
      <At x={1590} y={360} s={1.12}><Agent t={t} mask eyes="on" look={Math.sin(t * 2.2) * 0.9} /></At>
      <T size={46} w={800} mid x={1590} y={716}>You, the criminal</T>
      <T size={30} mid x={1590} y={776} fill={C.soft}>lab/up.sh turns a Linux server into</T><T size={30} mid x={1590} y={816} fill={C.soft}>a Virtax cluster. No key, no license.</T>
    </Stage>
  );
};

// ------------------------------------------------------------------ the press conference
export const Press: Scene = ({ t, from, to }) => {
  const shut = t >= cue("blink") && t < cue("blink") + 0.16;
  return (
    <Stage t={t} from={from} to={to} bg={C.deep} drift={0.05}>
      {Array.from({ length: 17 }, (_, n) => <path key={n} d={`M${n * 124 - 40} -60V1200`} stroke="#154c90" strokeWidth={34} />)}
      {Array.from({ length: 8 }, (_, n) => {
        const x = 176 + n * 224, hop = Math.max(0, pop(t, from + n * 0.05, 0.3));
        return (
          <g key={n}>
            <At x={x} y={560} s={1.85 * hop} r={[-2, 1, 0, -1, 2, 0, -1, 2][n]}><Parcel eyes={shut ? "shut" : "open"} look={n < 4 ? 0.8 : -0.8} /></At>
            <g stroke={C.ink} strokeWidth={8} strokeLinecap="round"><path d={`M${x + 34} 760L${x + 10} 668`} /><circle cx={x + 7} cy={652} r={19} fill="#4a5a53" /></g>
          </g>
        );
      })}
      <path d="M-60 712H1990V1200H-60Z" fill={C.ink} />
      <path d="M-60 712H1990" stroke="#33403b" strokeWidth={10} />
      <T size={104} w={800} mid x={960} y={250} fill="#fff">Press conference</T><T size={42} mid x={960} y={324} fill="#cfe0f6">live from the memory of save 2</T>
      <Third t={t} from={from + 0.6} name="The eight deliveries" what="Found alive in save 2" color={C.blue} y={852} />
      <rect x={-200} y={-200} width={2400} height={1500} fill="#fff" opacity={Math.max(0, ...[0, 0.5, 0.8, 1.6].map((d) => { const s = t - cue("found") - d; return s >= 0 ? 0.24 * (1 - s / 0.12) : 0; }))} />
    </Stage>
  );
};

export const End: Scene = ({ t, from, to }) => {
  const k = p(t, from, 0.7, Easing.inOut(Easing.cubic));
  return (
    <Stage t={t} from={from} to={to} bg={C.night} drift={0.01}>
      <At x={176} y={556} s={pop(t, from + 0.65)}><path d="M-46 0L14 -40V40Z" fill={C.blue} /></At>
      <path d="M-60 640H1600C1690 640 1690 556 1600 556H190" fill="none" stroke={C.blue} strokeWidth={18} pathLength={1} strokeDasharray="1 1" strokeDashoffset={1 - k} />
      <T size={210} w={800} x={150} y={350} letterSpacing={-5} fill="#fff" opacity={p(t, from + 0.1, 0.3)}>Turning Point</T>
      <T mono size={46} w={700} x={176} y={478} fill="#fff" opacity={p(t, from + 0.3, 0.3)}>github.com/himanshu-systems/Virtax</T>
      <g opacity={p(t, from + 0.5, 0.4)}>
        <T size={34} x={176} y={742} fill={C.chalk}>Numbers, quotes and terminal lines: real runs on Virtax 0.1.26, shown shortened.</T>
        <T size={34} x={176} y={790} fill={C.chalk}>Pictures: reconstructions. Voices: synthetic (Kokoro). Music: computed.</T>
        <T size={34} x={176} y={838} fill={C.chalk}>No delivery was harmed in save 2.</T>
      </g>
    </Stage>
  );
};
