# src-tauri/src/ai/director/ops/read.rs

Reads what the AI sent. Nothing is corrected in silence: a wrong field is refused with the reason, and with the nearest right word if there is one, because the AI can fix what it is told.

## Args

The fields of one op or tool after every check.

## END_SLACK_MS

A time may lie this far past the end, as a rounded length does. It then means the end.

## SHORTEST_MS

The shortest stretch.

## near

```rust
pub fn near<'a>(word: &str, all: impl Iterator<Item = &'a str>) -> Vec<&'a str>
```

Up to three names that look like a word that does not exist.

## or_near

The same as the end of a sentence: ` Did you mean a or b?`, or nothing.

## at

Checks a time against the length of the recording.

## numbers

Whether a value is a list of so many numbers in a range.

## area

Whether a value is a box that lies on the screen and has a size.

## AREA

The words for such a box.

## check

One field against its kind.

## inside

A time that is a hair past the end becomes the end.

## op_of

The op named by `do`.

## fields

```rust
pub fn fields(v: &Value, what: &str, known: &'static [Field], change: bool, dur_ms: u32) -> Result<Args, String>
```

Reads an object against the fields it may have: no unknown ones, every needed one, each of the right kind, and `to` after `from`. With `change` no field is needed, but at least one must be there. A `null` counts as left out.

## read

```rust
pub fn read(v: &Value, dur_ms: u32) -> Result<(&'static OpSpec, Args), String>
```

One op. Of a `change` only the id is read here; its fields depend on what kind of block that is.

## has

Whether a field was given.

## ms

A time in milliseconds.

## num

A number.

## get

Anything else, straight into the type the edit wants.

## text

Words.

## moments

Several times in milliseconds.

## some

```rust
fn some(v: &Value, most: usize, each: impl Fn(&Value) -> bool) -> bool
```

Whether a value is a list that is not empty, not too long, and fine in each of its items.

## words

```rust
fn words(v: &Value, most: usize) -> bool
```

Whether a value is a text that is not empty and not too long.
