"""Speaks script.json. Usage: speak.py <kokoro.onnx> <voices.bin> <out dir> [part] [of]

The voices are synthetic: Kokoro 82M (Apache-2.0), https://github.com/thewh1teagle/kokoro-onnx"""
import json, pathlib, sys
import numpy as np, soundfile as sf
from kokoro_onnx import Kokoro

VOICES = {"narrator": ("bm_george", 1.05, "en-gb"), "agent": ("am_puck", 1.12, "en-us")}
model, voices, out = sys.argv[1:4]
part, of = (int(x) for x in sys.argv[4:6]) if len(sys.argv) > 5 else (0, 1)
speaker = Kokoro(model, voices)
for n, line in enumerate(json.loads((pathlib.Path(__file__).parent / "script.json").read_text())):
    if n % of != part:
        continue
    voice, speed, lang = VOICES[line.get("who", "narrator")]
    sound, rate = speaker.create(line["t"].replace("|", ""), voice=voice, speed=speed, lang=lang)
    loud = np.flatnonzero(np.abs(sound) > 0.008)
    sf.write(f"{out}/{line['id']}.wav", sound[max(0, loud[0] - rate // 50): loud[-1] + rate // 16], rate)
