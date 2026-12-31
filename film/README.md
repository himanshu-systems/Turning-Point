# "It keeps the lights on": the film of Turning Point

**[Watch it](Turning-Point.mp4)**: 2 minutes 57, with [captions](Turning-Point.vtt). It was made on 31 December 2026, before the study of ten runs had a result: the "0 of 3 real runs
rescued" in it are [the three trial runs](../docs/real-recovery.md#what-three-runs-showed), and [the first real rescues](../docs/real-recovery-case-study.md) came after it.

A model house at dusk. A lit window is a delivery that lives only in memory. The windows are switched by the log of a real run.

## What is real, what is drawn
Real: every line in the terminal windows, its colour and its order, from the live test on real Virtax of 30 December 2026 and the run of a real model of 31 December (`facts.md` names the place of each one); the report page. Waiting is cut, and some lines are left out; the clock in the window's corner is the clock of the run.
Drawn: the house and all 3D pictures, the window frames, the typing of `tp break` and of the four commands after it (they were piped in), the titles, the row of saves, the music and the sounds.

## Folders
`voice/script.json` the words; `voice/words.json` when each word is said. `raw/` clips of the log, page pictures, fonts. `scenes/` the film (Remotion). `tools/` one small program a step.

Not in the repository, since the tools make them: the sound files (`voice/lines/`), 1.5 GB of 3D pictures (`raw/`, about an hour and a half on 4 CPUs) and `renders/`. First `npm ci`, and a Python with `bpy`, `numpy` and `pillow` in `BLENDER_PYTHON`, one with `kokoro-onnx`, `soundfile` and `scipy` in `VOICE_PYTHON`.

## Change a line
1. Change its words in `voice/script.json`.
2. `python tools/speak.py kokoro.onnx voices.bin voice/lines warm 3b` says line 3b again.
3. `python tools/words.py <parakeet> voice/lines` listens to every line and times each word.
4. `bash tools/make.sh` puts everything on the new clock and renders the film.

If a word that a movement hangs on is gone, `tools/timeline.py` stops and names it.

## Change a scene
The order, the pauses and what happens on which word: `tools/timeline.py`. How it looks: `scenes/film.tsx`. The model house: `tools/model.py` (Blender), then `bash tools/pictures.sh`. One picture to look at: `node tools/render.mjs stills renders/look 43.7`.

## Rights
Font Bricolage Grotesque and JetBrains Mono: SIL Open Font License. Voice: Kokoro, Apache 2.0. Music, sounds and pictures: made here.
