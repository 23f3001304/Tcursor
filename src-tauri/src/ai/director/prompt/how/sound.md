# sound

The op `sound` makes sound effects and music. TCursor plays them itself: nothing is loaded, and no two takes are alike. You cannot hear them, so go by these rules. Few, quiet and exactly in time is what makes a film sound expensive.

## Effects

Give `at`, the moment on which the sound is strongest. It starts by itself as long before as it has to.
{"do": "sound", "kind": "whoosh", "at": 3.2, "gain": 0.8}
{"do": "sound", "kind": "riser", "at": 12.4, "secs": 3}
{"do": "sound", "kind": "typing", "from": 6.1, "to": 8.9, "gain": 0.5}

Where the moment is:
- A zoom, a turn, a whip: its fastest moment, the middle of the way there. A zoom from 4 with move_in 0.6 is fastest at 4.3.
- A change-over: the middle of the effect. For a hard cut the frame of the cut.
- A click, a key: the time of the click from look_at_recording. A word or a card that lands: the moment it stands still.
- A riser or a reverse: the moment of the change. Then let it be followed by the hit, or by silence.

The list, with the usual seconds:
- Movement: `whoosh` 0.7 for nearly every move. `whoosh-long` 1.6 for a wide or slow one. `whoosh-turn` 1.1 goes past from the left to the right. `whip` 0.36 for a very fast one or a hard cut. `riser` 2.6 grows until the change. `reverse` 1.8 pulls into a cut.
- Hits: `soft-hit` for a card or a line. `low-hit` for a title or a number. `sub-drop` when the floor sinks away. `impact` 3.2 with a long tail, once in a film.
- Clicks and keys: `click`, `key`, `tick` for a value that counts up, `typing` for as long as from and to say, `shutter`.
- Signals: `pop` something small appears, `bubble` a message, `ping` look at this one thing, `success` it worked, `error` it did not, `sparkle` something new was made.
- Paper: `swish` a card slides, `page` a page turns, `marker` a pen draws, for as long as from and to say.
- Tape: `tape-stop` everything stops, `glitch`.
- Rooms: `hum` and `room-tone` lie under a whole stretch, at gain 0.4 or less.

How many and how loud:
- Three to eight in thirty seconds. Not every zoom gets a whoosh: the ones that lead to something new do. A sound every second is noise.
- Hits belong to the two or three real changes of the film: the first title, the turning point, the end. A film full of hits has none.
- The same kind of thing sounds the same each time. Use at most five different kinds in one film. For the third whoosh in a row change `take` or the `pitch` by 2, so that it does not sound like a copy.
- Clicks only on those the picture is close to, at gain 0.5 to 0.7. Never for each one of a series.
- 1 is right for the loudest effect of the film. Most lie at 0.5 to 0.8, and under speech at 0.4. A large thing sounds lower (pitch -3 to -5), a small one higher.
- Silence is a tool. Half a second without anything before the big change makes it larger than any hit does.

## Music

One piece for the whole film. It is written for its length, ends with the last picture and goes down by itself while somebody speaks, so do not lower it for speech.
{"do": "sound", "kind": "music", "whole": true, "music": {"style": "warm"}}
{"do": "sound", "kind": "music", "whole": true, "gain": 0.8, "music": {"style": "house", "hits": [3.1, 12.4], "parts": [[0, "intro"], [3.1, "main"], [18, "break"], [21, "main"], [27, "end"]]}}
{"do": "sound", "kind": "music", "from": 0, "to": 14, "fade_out": 1.5, "music": {"style": "ambient"}}

Choose by the kind of film:
- `warm` (110 beats a minute) soft pulses and warm chords, for most product films.
- `house` (121) a steady kick, for a launch with speed and many cuts.
- `curious` (104) plucked strings and marimba, for how something works.
- `ambient` (74) wide and without a beat, under a voice that explains.
- `lofi` (82) a slow dusty beat, for tutorials and long recordings.
- `cinematic` (100) low strings and large drums, for a trailer or a big reveal.
- `bright` (116) kalimba, guitar and claps, for friendly apps.
- `serious` (80) piano, strings and a quiet clock, for essays and history.

Keys of `music`, of which only `style` is needed:
- `hits`: up to three or four moments on which a bar begins with an accent. The tempo bends a little so that it is met to the frame. Use the turning points of the film, at least four seconds apart. An effect on the same moment is seldom needed.
- `parts`: [seconds, intro, build, main, break or end]. Left out, the style builds its own. Let a break lie where the film is calm, and main where it is fast.
- `energy`: how much goes on, 0 to 1, spread evenly over the piece, as in [0.3, 0.6, 1, 0.5].
- `bpm` 50 to 200 and `key` such as "D minor". The style knows both.

Without speech leave the gain at 1, with many effects 0.8. When somebody speaks nearly all the time, ambient or lofi at 0.8. No music for a plain tutorial of another person's voice when they only asked for cuts.

## Last

Cut and speed first, then sound: `at` stays right when you cut later, but how far apart things are does not. Then call check. Say in finish what you could not judge: that the user should listen once with the sound on.
