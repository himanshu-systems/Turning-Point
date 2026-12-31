import "@fontsource/overpass/400.css";
import "@fontsource/overpass/600.css";
import "@fontsource/overpass/700.css";
import "@fontsource/overpass/800.css";
import "@fontsource/overpass-mono/400.css";
import "@fontsource/overpass-mono/700.css";
import React from "react";
import { AbsoluteFill, continueRender, delayRender } from "remotion";
import { ALL, C, L, TOTAL, cue, useT } from "./kit";
import * as S from "./scenes";

const fonts = delayRender("fonts");
Promise.all(["400", "600", "700", "800"].map((w) => document.fonts.load(`${w} 40px Overpass`)).concat(["400", "700"].map((w) => document.fonts.load(`${w} 40px 'Overpass Mono'`)))).then(() => continueRender(fonts));

const scenes: [number, React.FC<{ t: number; from: number; to: number }>][] = [
  [0, S.Crime], [L("a3").s - 0.12, S.Interview], [cue("title") - 0.05, S.Title], [L("c1").s - 0.2, S.Photos], [L("d1").s - 0.3, S.Remedies],
  [L("e1").s - 0.35, S.Operation], [L("f1").s - 0.4, S.Twins], [L("g1").s - 0.4, S.Gates], [L("g2").s - 0.2, S.Fraud], [L("h1").s - 0.4, S.Confession],
  [L("h2").s - 0.25, S.Sealed], [L("i1").s - 0.35, S.Results], [L("j1").s - 0.35, S.Grave], [L("k1").s - 0.35, S.Break], [L("l1").s - 0.4, S.Press], [cue("card") - 0.05, S.End],
];

const Words: React.FC<{ t: number; from: number }> = ({ t, from }) => {
  const line = ALL.find((l) => t >= l.s - 0.03 && t < l.e + 0.25), part = line && [...line.parts].reverse().find((x) => t >= x.s - 0.03);
  if (!line || !part || line.e < from) return null; // a cut clears the line before it
  const agent = line.who === "agent";
  return (
    <div style={{ position: "absolute", left: 0, right: 0, bottom: 44, textAlign: "center" }}>
      <span style={{ display: "inline-block", background: agent ? C.orange : C.ink, color: agent ? C.ink : C.panel, font: "600 42px/1.2 Overpass", padding: "15px 28px 9px", borderRadius: 8, outline: agent ? `5px solid ${C.ink}` : undefined, whiteSpace: "nowrap" }}>
        {agent ? `“${part.t}”` : part.t.replace("T P break", "tp break")}
      </span>
    </div>
  );
};

export const Film: React.FC = () => {
  const t = useT();
  const n = scenes.findLastIndex(([from]) => t >= from), [from, Scene] = scenes[n];
  return (
    <AbsoluteFill style={{ background: C.night }}>
      <Scene t={t} from={from} to={scenes[n + 1]?.[0] ?? TOTAL} />
      <Words t={t} from={from} />
    </AbsoluteFill>
  );
};
