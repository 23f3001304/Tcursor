# src-tauri/src/edit/made/parts/mod.rs

The two kinds of step an effect is built from, and the limits of sheets.

## MOST_SHEETS

The most sheets one part may have (400).

## MOST_CELLS

The most grid cells all sheets of one part may have together (60000).

## Part

```rust
pub enum Part { Pixels(Box<Pixels>), Sheets(Box<Sheets>) }
```

One step of an effect. In JSON it is `{"pixels": {...}}` or `{"sheets": {...}}`.

## Stage

```rust
pub enum Stage { Frame, Place, Colour }
```

When a formula is worked out: once for the frame, for the place before anything is seen, or for the colour after it. This decides which names it may use.

## Given

```rust
pub type Given<'a> = (&'static str, &'a str, Stage);
```

A formula with the key it has in a part.

## for_words

```rust
pub fn for_words(formula: &str) -> bool
```

Whether a formula looks at the letters of the text the effect is on (`word(…)`, one of the `ink_…` functions, or what `of_letters` names).

## of_letters

```rust
pub fn of_letters(formula: &str) -> bool
```

Whether it looks at the single letters of the word the effect has (`letter_at(…)` or `word_hole(…)`).

## Part::formulas

```rust
pub fn formulas(&self) -> Vec<&str>
```

Everything that is worked out for a place or a colour, the own steps too.

## Part::asks_for_words

```rust
pub fn asks_for_words(&self) -> bool
```

Whether any formula of the part does. Such a part gets the picture of the letters, also when it does not show them itself.

## Part::formulas

```rust
pub fn formulas(&self) -> Vec<&str>
```

Everything that is worked out for a place or a colour, the own steps first.

## Part::asks_for_before

```rust
pub fn asks_for_before(&self) -> bool
```

Whether a pixels part asks for the picture the whole effect began with (`was_red` to `was_lum`).

## Part::looks_back

```rust
pub fn looks_back(&self) -> bool
```

Whether it shows the picture from some time ago, by `ago` or by one of the functions `past_red` to `past_lum`.
