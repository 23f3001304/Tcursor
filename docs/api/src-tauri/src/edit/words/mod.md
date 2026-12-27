# src-tauri/src/edit/words/mod.rs

Free text: one look (`free-text`) whose words, letters, place and movement can all be chosen. `Words` is its whole recipe and is stored in `Look::words`.

**Parts of a `Words`.** The letters (`face`, `ink`, `accent`, `back`), where it stands (`spot`, `behind`, `show`), how it moves (`from` pose, `steps` to further poses, endless `waves`, formula `play`), shapes that go with the words (`marks`), and extras (`warp`, `air`, `finish`, `trail`, `echo`). In `text`, a new line starts a new line, words in `*stars*` take the accent and `{0>128}` counts up.

**Formulas.** `ink.stuff` and `accent.stuff` (names in `STUFF`), `play` (`PLAY`), `marks` (`MARK` in `marks.md`), `warp` (`WARP`) and `air` (`AIR`) are formulas, listed in `own.md`.

**Changes, `like`, `style`, `motion`.** A change is a JSON object laid over the text (`patch.md`): objects merge, `null` removes a value, lists replace. Ready-made parts come from `recipes/mod.md`:

- `like` starts from a whole ready-made text; nothing of the old one stays.
- `style` (letters and ground) replaces the earlier style. `ink`, `back` and `accent` are cleared whole. Other settings the earlier style brought are removed only where nobody changed them since.
- `motion` does the same for movement: `show`, `from`, `steps`, `waves`, `play` and `marks` are cleared whole, and other settings the earlier motion brought are removed only if unchanged.
- `ink.stuff.look` (or `accent.stuff.look`) names a ready-made texture, which brings its formulas and colours.

The same keys are described for the AI in `ai/director/prompt/how/text.md`, `movement.md`, `marks.md` and `texture.md`.

## FREE_TEXT

The catalogue key of a free text, `free-text`.

## MAX_CHARS

The longest text (300 characters).

## MAX_STEPS

The most steps (12).

## MAX_WAVES

The most waves (6).

## MAX_FINISHES

The most finishes (4), for the text and again for the ink.

## MAX_PLAYS

The most `play` entries (12).

## MAX_MARKS

The most `marks` (8).

## MAX_ECHOES

The most echo copies (8).

## usual

Whether a value is its default. Used to leave such fields out of the saved file.

## Words

```rust
pub struct Words { pub text: String, pub face: Face, pub ink: Ink, pub accent: Accent, pub back: Back, pub spot: Spot, pub show: Show, pub from: Pose, pub steps: Vec<Step>, pub waves: Vec<Wave>, pub play: Vec<Play>, pub marks: Vec<Mark>, pub warp: Warp, pub air: Air, pub finish: Vec<Finish>, pub trail: f32, pub echo: Echo, pub behind: Behind, pub style: String, pub motion: String }
```

Only fields that differ from the default are written, so a plain text is saved as its words only. `from` is where every letter is before the first step. `trail` (0 to 1) is the strength of fading copies that follow the letters. `style` and `motion` are the keys last applied, for the editor's labels and so that the next one can remove what they brought.

## commands

IPC commands to measure and try a text. See `commands.md`.

## finish

Effects on the finished letters. See `finish.md`.

## ink

Typeface, fill and plate. See `ink.md`.

## marks

Shapes that go with the words. See `marks.md`.

## motion

Poses, steps and waves. See `motion.md`.

## own

Formula parts and echo. See `own.md`.

## place

Position and what happens behind. See `place.md`.

## recipes

Ready-made styles, textures, motions and texts. See `recipes/mod.md`.
