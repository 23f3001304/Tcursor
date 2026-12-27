# src-tauri/src/export/looks/ink/free/set/said.rs

Reads the typed text. Words in `*stars*` are the accent and `{0>128}` is a number that counts from one value to the other. A star or brace without a partner is an ordinary sign.

## Count

```rust
pub struct Count {
    pub from: f64,
    pub to: f64,
    pub places: usize,
    pub groups: bool,
}
```

A counting number: its ends, decimal places (at most 4) and whether thousands are grouped with commas.

## Run

```rust
pub struct Run {
    pub text: String,
    pub accent: bool,
    pub gap: bool,
    pub count: Option<Count>,
}
```

A stretch of a line in one style. `gap` says a space stands before it.

## number

```rust
fn number(s: &str) -> Option<(f64, usize, bool)>
```

A number with its decimal places and whether it was written with commas or spaces.

## Count::of

```rust
fn of(inside: &str) -> Option<Count>
```

Reads `from>to`.

## Count::write

```rust
pub fn write(&self, v: f64) -> String
```

A value in the style of this count.

## Count::longest

```rust
pub fn longest(&self) -> String
```

The longer of both ends. Its place in the line is made for it.

## Count::at

```rust
pub fn at(&self, p: f32) -> String
```

The number at the share `p` of the way.

## cased

```rust
fn cased(text: &str, case: Case) -> String
```

The text in the chosen letter case.

## Line

```rust
struct Line { .. }
```

The line being read.

## Line::end_run

```rust
fn end_run(&mut self, next_gap: bool)
```

Closes the current run and remembers a space for the next one.

## read

```rust
pub fn read(text: &str, case: Case) -> Vec<Vec<Run>>
```

Lines of runs. Empty lines at the start and the end are dropped, inner ones are kept.
