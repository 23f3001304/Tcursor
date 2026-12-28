# src-tauri/src/edit/made/check.rs

Reads every formula of an effect and says what is wrong in words a person or a model can act on.

## steps

```rust
pub fn steps(text: &str) -> Result<Vec<(String, String)>, String>
```

Splits `a = x * 2; b = a + 1` into (name, formula) pairs. A piece without `=` is an error; empty pieces are ignored.

## Read

```rust
pub struct Read { pub key: &'static str, pub f: Formula, pub stage: Stage }
```

One formula that was read, with its key in the part.

## ReadPart

```rust
pub struct ReadPart { pub place: Vec<String>, pub colour: Vec<String>, pub given: [usize; 2], pub steps: Vec<(String, Formula, Stage)>, pub all: Vec<Read> }
```

All formulas of one part. `place` and `colour` are the name lists for the two stages; a formula refers to a name by its index there. `given` is how many names of each come before the own steps.

## ReadPart::get

The formula with this key. Empty formulas are not stored.

## ReadPart::shown_by_ink

Whether `show` depends on where the words are (`ink`), directly or through colour steps.

## ReadPart::uses

Whether any formula or step of the part reads this name.

## read_part

```rust
pub fn read_part(m: &Made, nth: usize) -> Result<ReadPart, String>
```

Reads part `nth` (0-based; `nth` must exist). Rules:

- At most 40 `with` steps. A step name is up to 20 letters, digits and `_`, begins with a letter, and must not already mean something (a name, a knob, a function, `pi`, `tau`).
- A step that needs what is seen becomes a colour step, and only colour formulas and later colour steps know it.
- Sheets cannot look at the letters of a word (`letter_at`, `word_hole`, and `word` when the effect has one), because those lie on a sheet of ink that only pixels read.
- For sheets, the frame formulas are read a second time with only the everywhere names and knobs, because no sheet or corner exists then. A `with` step is not allowed in them.

## read_frame

```rust
pub fn read_frame(m: &Made, nth: usize) -> Vec<Option<Formula>>
```

The frame formulas of a sheets part in the order of `Sheets::frame`, `None` for empty or faulty ones. A pixels part gives an empty list.

## check_word

```rust
fn check_word(m: &Made) -> Result<(), String>
```

`letter_at` and `word_hole` need a word, a word needs letters, and an effect on the words of a text cannot have one of its own.

## check

```rust
pub fn check(m: &Made) -> Result<(), String>
```

The whole effect: at least one part, at most `MAX_PASSES` parts and `MAX_KNOBS` knobs, every knob key a free name (not one of any name list, not a function, not another knob), and every part readable. The message names the part and the formula.

## read_flash

```rust
pub fn read_flash(m: &Made) -> Option<Result<Formula, String>>
```

The formula of the flashes, read with the names of `FLASH_KNOWS` and the sliders. `None` when the effect has none.
