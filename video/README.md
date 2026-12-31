# The film

2 minutes 46. A true-crime documentary: eight deliveries vanish, a coding agent was the last one near them, and Turning Point
investigates. Like the rest of this repository it is code, so everything in it can be checked against its source.

**What is real.** Every number, every quote of the agent and every line in a terminal comes from the runs in
[`evidence/live`](../evidence/README.md), on real Virtax. Lines are shown shortened, and faster than they came.

| In the film | From |
|---|---|
| the crime, the remedies, the operation | `split-e531b9` |
| the twins, 0 of 4 against 4 of 4 | `wrong-theory-aa9ef5` |
| the program that prints "pass" | T07 in `selftest.json` |
| the seal | the first round of `challenge.json`, `sealed-d39ea1` |
| "you only need Git" | `files-only-934a8c` |
| `tp break` | `by-hand-49ded8` |
| 61 of 61 journals | `python3 evidence/check.py` |

**What is not.** The pictures are drawings. The agent in these runs is a script, and the failures are planted; the film says both. The
voices are synthetic. How often this rescues a real model has not been measured, and the film says that too.

## Make it again

```sh
cd video && npm install
python3 -m venv voice && voice/bin/pip install kokoro-onnx soundfile scipy
base=https://github.com/thewh1teagle/kokoro-onnx/releases/download/model-files-v1.0
curl -fL -o voice/kokoro.onnx $base/kokoro-v1.0.onnx && curl -fL -o voice/voices.bin $base/voices-v1.0.bin

mkdir -p out/lines
voice/bin/python audio/speak.py voice/kokoro.onnx voice/voices.bin out/lines    # the voices
voice/bin/python audio/mix.py out/lines out/mix.wav                            # the band, the sounds, and src/timeline.json
npm run render -- --muted --color-space=bt709                                                      # the pictures, which follow the timeline
ffmpeg -i out/film.mp4 -i out/mix.wav -c:v copy -af loudnorm=I=-16:TP=-1.5 -c:a aac -b:a 192k -shortest out/turning-point.mp4
```

| File | What it is |
|---|---|
| `audio/script.json` | every word that is said, and the pauses |
| `audio/mix.py` | puts the words on a timeline and computes the music and the sounds: no recording, no sample |
| `src/scenes.tsx`, `src/kit.tsx` | sixteen scenes, drawn as SVG |

Made with [Remotion](https://www.remotion.dev) (free for individuals and small teams, see its license), the voices of
[Kokoro](https://github.com/thewh1teagle/kokoro-onnx) (Apache-2.0), and the typeface Overpass (OFL).
