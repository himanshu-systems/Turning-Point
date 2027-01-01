# The demo film

**[Watch it on YouTube](https://youtu.be/iAjloCT_qpo)**: 3 minutes. The film itself is not in this folder. [The script](script.md) has every line with its time, and says for each picture
where it comes from; the [captions](Turning-Point.srt) are here too.

Eight deliveries wait in the memory of a running machine. An agent restarts the service, repairs the code, and all tests pass. The film follows one of the eight,
receipt 05, from the queue to the finished ledger.

## What is recorded, and what is drawn

**Recorded**, as moving pictures at 2560 × 1440:

- The terminal: `tp break` and `tp finish` on real Virtax, on a public build machine, 31 December 2026 ([`record/take.sh`](record/take.sh), [workflow](../.github/workflows/film.yml)). The agent
  is played by a person's commands; a script presses the keys, one by one. The right window lists what waits in the memory of that machine.
- The pages: the report that this same run wrote, the report of [a real model's run](../evidence/natural/natural-000131/report.html), and [the study](../evidence/natural/tally.html), in a
  real Chromium. A script moves the pointer and the wheel ([`record/page.sh`](record/page.sh)).
- `evidence/check.py --tamper`, in real time ([`record/check.sh`](record/check.sh)).

Waiting is cut out, and some pictures are held longer than they lasted. The clock in the corner is the clock of the recording: it jumps where something was cut and says "paused" where
a picture is held.

**Drawn:** the metal, glass and light of the 3D shots (their numbers and receipt ids are those of the runs), the display around the recordings, the light that points at a line, the
green lines at row 05, the labels, the music and the sounds.

The mistake in the first run is made on purpose, and the film says so. The second run is a real model's own mistake.

## How it is made

`edit.py` has the time of every line and shot, and `cut.py` says which second of which recording is seen when, where the camera is and where the light falls. The voice, the captions,
the script and the sound take their times from there.

| Folder or file | What it does |
|---|---|
| `record/` | makes the recordings |
| `three/` | the 3D shots, in Blender's Cycles; [`film-3d.yml`](../.github/workflows/film-3d.yml) renders them on build machines, and `shots.py <run id>...` takes them out of the logs |
| `voice/` | the words, the voice, and when each word is said (a second program listens to it) |
| `sound/` | the music and all sounds, computed in numpy, and the mix |
| `compose.py` | puts recordings on the display, with camera, light, labels and clock |
| `thumb.py` | renders [the thumbnail](thumbnail.jpg), a drawn picture, in Blender: `thumb.py thumbnail.jpg 1920 72` |
| `make.sh` | everything after the recordings and the 3D shots, in order |
| `peek.py`, `check.py`, `heard.py` | look at single seconds; measure the finished film (length, loudness, black or still pictures); listen to it and compare it with the script |

The raw recordings are not published. `make.sh` names what it expects to find in `work/`, and writes `Turning-Point.mp4`.

## Rights

Fonts: Archivo and Geist Mono, SIL Open Font License. Voice: Kokoro, Apache 2.0, a computer voice. Music, sounds, 3D shots: made here. No stock pictures.
