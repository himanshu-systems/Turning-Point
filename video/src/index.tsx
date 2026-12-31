import React from "react";
import { Composition, registerRoot } from "remotion";
import { FPS, TOTAL } from "./kit";
import { Film } from "./film";
registerRoot(() => <Composition id="film" component={Film} width={1920} height={1080} fps={FPS} durationInFrames={Math.ceil(TOTAL * FPS)} />);
