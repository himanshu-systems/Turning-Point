"""Puts the spoken lines on a timeline, and writes the music and the sounds around them.

    mix.py <directory of lines> <out.wav>      also writes src/timeline.json, which the pictures follow

Nothing here is a recording or a sample: the band is a few plucked strings, bars and brushes, computed."""
import json, pathlib, sys
import numpy as np, soundfile as sf
from scipy.signal import butter, fftconvolve, lfilter, resample_poly, sosfilt

RATE = 48000
here = pathlib.Path(__file__).parent
lines, out = pathlib.Path(sys.argv[1]), sys.argv[2]
rng = np.random.default_rng(8)
script = json.loads((here / "script.json").read_text())

# ---------------------------------------------------------------- the timeline
now, said, voice_at = 2.0, {}, []
for line in script:
    sound, rate = sf.read(lines / f"{line['id']}.wav")
    sound = resample_poly(sound, RATE, rate)
    sound[-1920:] *= np.linspace(1, 0, 1920)
    long, times = len(sound) / RATE, line.get("times", 1)
    # Sentences begin after the longest silences of the line.
    texts = [s.strip() for s in line["t"].replace("? ", "?|").replace(". ", ".|").split("|")]  # a | is a cut in the captions only
    level = np.sqrt(np.maximum(0, fftconvolve(sound**2, np.ones(1200) / 1200, "same")))
    quiet, gaps, start = level < 0.012, [], None
    for i in range(0, len(quiet), 48):
        if quiet[i] and start is None: start = i
        if not quiet[i] and start is not None:
            if start > 4800: gaps.append((i - start, i))
            start = None
    cuts = sorted(i / RATE for _, i in sorted(gaps, reverse=True)[: len(texts) - 1])
    assert len(cuts) == len(texts) - 1, line
    edges = [0, *cuts, long]
    parts = [{"s": round(now + a, 3), "e": round(now + b, 3), "t": t} for a, b, t in zip(edges, edges[1:], texts)]
    if times > 1:
        parts = [{"s": round(now + n * (long + .12), 3), "e": round(now + n * (long + .12) + long, 3), "t": line["t"]} for n in range(times)]
    for n in range(times): voice_at.append((now + n * (long + .12), sound * (1 + .06 * n)))
    end = now + times * long + (times - 1) * .12
    said[line["id"]] = {"s": round(now, 3), "e": round(end, 3), "who": line.get("who", "narrator"), "parts": parts}
    now = end + line["after"]
total = round(now, 2)
at = lambda id, part=0: said[id]["parts"][part]["s"]
end = lambda id, part=-1: said[id]["parts"][part]["e"]

cues = {
    **{f"marker{n}": .25 + n * .42 for n in range(8)},
    **{f"photo{n}": at("c1") + .15 + n * .62 for n in range(7)},
    "title": at("b1") - .25,
    "stampFiles": end("d2") - .75, "stampDisk": at("d3", 1) + .55, "stampPoint": at("d4", 1) + .1,
    "code": at("e1", 2) + .75, "wake": at("e2") + .5,
    **{f"done{n}": at("e3") + .15 + n * .26 for n in range(8)},
    "split": at("f2") + 1.9,
    **{f"sure{n}": said["f3"]["parts"][n]["e"] - .12 for n in range(4)},
    **{f"pass{n}": at("f5") + .5 + n * .55 for n in range(4)},
    "verdict": at("f6") + .15,
    **{f"gate{n}": at("g1", 1) + .15 + n * .3 for n in range(5)},
    "print": at("g2") + 1.4, "trap": at("g2", 2) - .15,
    "staged": at("h1", 1), "seal": at("h2") + 3.3, "names": at("h3") + .2, "open": at("h3", 1) + .1, "match": at("h3", 2) + .1,
    "row0": at("i1", 0) + .9, "row1": at("i1", 1) + .5, "row2": end("i1") - .25, "row3": end("i1") + .05, "row4": at("i2") + .5,
    "git": at("j1", 1), "grave": at("j1", 2),
    **{f"key{n}": at("k1", 1) + .05 + n * .55 for n in range(5)},
    "found": at("l1") + .4, "blink": end("l1") + .45, "card": end("l2") + .55,
}
cues = {k: round(v, 3) for k, v in cues.items()}
(here.parent / "src" / "timeline.json").write_text(json.dumps({"total": total, "lines": said, "cues": cues}, indent=1))

# ---------------------------------------------------------------- the sounds
size = int((total + .5) * RATE)
voice, music, effects = np.zeros(size), np.zeros(size), np.zeros(size)
def put(track, when, sound, gain=1.0):
    a = max(0, int(when * RATE)); b = min(len(track), a + len(sound))
    if b > a: track[a:b] += gain * sound[: b - a]
t = lambda seconds: np.arange(int(seconds * RATE)) / RATE
noise = lambda seconds: rng.standard_normal(int(seconds * RATE))
def band(sound, low, high): return sosfilt(butter(2, [low, high], "band", fs=RATE, output="sos"), sound)
def fall(seconds, speed): return np.exp(-t(seconds) * speed)

def shutter():
    s = np.zeros(int(.22 * RATE))
    for when, gain in ((0, 1), (.075, .7)):
        click = band(noise(.05), 1500, 7000) * fall(.05, 90); put(s, when, click, gain)
    return s
def stamp(): return np.sin(2 * np.pi * 62 * t(.35) * (1 + .5 * fall(.35, 30))) * fall(.35, 13) + .5 * band(noise(.35), 300, 2500) * fall(.35, 45)
def whoosh(seconds=.45):
    x = t(seconds) / seconds
    return band(noise(seconds), 400, 3000) * np.sin(np.pi * x) ** 2
def key(): return band(noise(.03), 2000, 6000) * fall(.03, 160)
def wrong(): return np.sign(np.sin(2 * np.pi * 131 * t(.2))) * .3 * np.minimum(1, (0.2 - t(.2)) * 60)
def beep(pitch=880, seconds=.09): return np.sin(2 * np.pi * pitch * t(seconds)) * np.minimum(1, (seconds - t(seconds)) * 90)
def slide(): x = t(.7); return np.sin(2 * np.pi * (520 * x - 300 * x**2)) * np.minimum(1, (.7 - x) * 8)
def bar(pitch, seconds=1.6):
    x = t(seconds)
    return (np.sin(2 * np.pi * pitch * x) * fall(seconds, 2.6) + .28 * np.sin(2 * np.pi * 4 * pitch * x) * fall(seconds, 9)) * (1 + .25 * np.sin(2 * np.pi * 5.2 * x)) * np.minimum(1, x * 300)

plucks = {}
def pluck(pitch, seconds=.72):
    if pitch not in plucks:
        n = int(RATE / pitch); x = np.zeros(int(seconds * RATE)); x[:n] = band(noise(n / RATE + .001)[:n], 60, 1400)
        feed = np.zeros(n + 2); feed[0] = 1; feed[n] = feed[n + 1] = -.4975
        y = lfilter([1], feed, x); y = sosfilt(butter(2, 1100, fs=RATE, output="sos"), y)
        plucks[pitch] = y / np.abs(y).max() * np.minimum(1, (seconds - t(seconds)) * 14)
    return plucks[pitch]

for n in range(8): put(effects, cues[f"marker{n}"], shutter(), .30)
for n in range(7): put(effects, cues[f"photo{n}"], shutter(), .26)
for name in ("stampFiles", "stampDisk", "stampPoint", "verdict", "staged", "row4", "grave"): put(effects, cues[name], stamp(), .5)
for n in range(4): put(effects, cues[f"row{n}"], stamp(), .32)
for name in ("title", "code", "split", "seal", "card"): put(effects, cues[name] - .25, whoosh(), .16)
put(effects, cues["code"] + .1, stamp(), .3)
for n in range(8): put(effects, cues[f"done{n}"], beep(660 + 40 * n), .08)
for n in range(5): put(effects, cues["wake"] + n * .85, beep(), .09)
for n in range(4): put(effects, cues[f"sure{n}"], wrong(), .12); put(effects, cues[f"pass{n}"], bar(587 * 2 ** (n * 2 / 12)), .10)
for n in range(5): put(effects, cues[f"gate{n}"], bar([294, 349, 440, 523, 587][n]), .10); put(effects, cues[f"key{n}"], key(), .3)
for n in range(6): put(effects, cues["print"] + n * .06, key(), .3)
put(effects, cues["trap"], slide(), .10); put(effects, cues["trap"] + .75, stamp(), .35)
for n in range(26): put(effects, cues["seal"] - 1.5 + n * .055, key(), .16)
put(effects, cues["open"], band(noise(.12), 800, 5000) * fall(.12, 40), .28)
put(effects, cues["match"] + .15, bar(587), .12); put(effects, cues["match"] + .3, bar(880), .12)
for n in range(4): put(effects, cues["found"] + [0, .5, .8, 1.6][n], shutter(), .22)

# ---------------------------------------------------------------- the band: 104 beats a minute, swung, in D minor
note = lambda n: 440 * 2 ** ((n - 69) / 12)
beat = 60 / 104
walk = [[38, 41, 45, 44], [43, 46, 50, 47], [46, 45, 43, 41], [45, 43, 40, 37], [38, 45, 41, 40], [43, 41, 40, 39], [38, 36, 34, 33], [45, 49, 52, 49]]
chords = [[65, 69, 71, 76], [65, 70, 74, 76], [62, 65, 68, 72], [61, 67, 70, 77], [65, 69, 71, 76], [65, 70, 74, 76], [65, 69, 74, 76], [61, 67, 70, 77]]
def play(start, stop, bars=True):
    n = 0
    while start + n * beat < stop - .05:
        when, b, m = start + n * beat, n % 4, (n // 4) % 8
        put(music, when, pluck(note(walk[m][b])), .55 if b in (0, 2) else .47)
        ride = band(noise(.16), 5000, 11000) * fall(.16, 26)
        put(music, when, ride, .055)
        if b in (1, 3):
            put(music, when, band(noise(.2), 1500, 6000) * np.sin(np.pi * t(.2) / .2), .035); put(music, when + beat * .66, ride, .04)
        if bars and b == 0 and m % 2 == 0:
            for c in chords[m]: put(music, when + beat * .66, bar(note(c)), .040)
        if bars and b == 3 and m % 4 == 3: put(music, when + beat * .66, bar(note(74)), .05)
        n += 1
def hum(start, stop):
    x = t(stop - start); s = sum(np.sin(2 * np.pi * f * x + p) for f, p in ((73.4, 0), (73.9, 1), (110.2, 2), (146.5, 3))) / 4
    put(music, start, s * np.minimum(1, x / 1.5) * np.minimum(1, (x[-1] - x) * 3), .16)
def button(when, chord=(50, 57, 65, 69, 71, 76)):
    for i, c in enumerate(chord): put(music, when + i * .012, bar(note(c), 2.6), .075)
    put(music, when, pluck(note(38)), .6)

hum(0, at("a5") - .1)
play(cues["title"], cues["trap"] - .1)          # it stops for the program that says "pass"
play(at("h2") - .15, end("i1") + .3)            # ... and for the confession
hum(at("i2") - .2, end("i2") + .3)              # what is not known is said without a band
play(at("j1") - .2, cues["grave"] - .1, bars=False)
play(at("k1") - .35, end("l1") + .1)
button(cues["card"])
for i in range(3): put(music, cues["card"] + 1.1 + i * .3, pluck(note([45, 40, 38][i])), .5)

# ---------------------------------------------------------------- together
for when, sound in voice_at: put(voice, when, sound)
voice *= .11 / np.sqrt((voice[np.abs(voice) > .01] ** 2).mean())
env = np.sqrt(np.maximum(0, fftconvolve(voice**2, np.ones(14400) / 14400, "same"))); duck = 1 - .55 * np.clip(env / .05, 0, 1)
room = np.zeros(int(.5 * RATE)); room[0] = 1
for d, g in ((.031, .22), (.047, .17), (.071, .12), (.113, .08), (.171, .05), (.24, .03)): room[int(d * RATE)] = g
back = fftconvolve(music * .22 + effects * .62, room)[:size]
left = voice + back * duck; right = voice + np.roll(back, 300) * duck
mix = np.stack([left, right], 1); mix = np.tanh(mix * 1.15) / 1.15
sf.write(out, mix, RATE, subtype="PCM_16")
loud = lambda s: round(20 * np.log10(np.sqrt((s**2).mean()) + 1e-9), 1)
talk = env > .03
print(f"{total} s; while somebody speaks: voice {loud(voice[talk])} dB, the rest {loud((back * duck)[talk])} dB; in the pauses {loud(back[~talk])} dB; peak {np.abs(mix).max():.2f}")
