# src-tauri/src/export/looks/core/formula/read.rs

Turns the text of a formula into a tree. Operators bind from weakest to strongest: `< >`, then `+ -`, then `* / %`, then a leading sign, then `^`, which binds to the right. `<=` and `>=` mean the same as `<` and `>`. A call whose values are all numbers is worked out while reading, unless it reads a picture or a table.

## Token

```rust
enum Token {
    Num(f32),
    Word(String),
    Sign(char),
    End,
}
```

One piece of the text.

## tokens

```rust
fn tokens(text: &str) -> Result<Vec<Token>, String>
```

Cuts the text into numbers, words and signs. Any other character is an error.

## Knows

```rust
pub enum Knows { Sums, Picture, Table }
```

What a formula can ask for besides its names: nothing more, a picture, or the table of a drawing.

## Reader

```rust
struct Reader { .. }
```

The reading position, the names known so far, the work counted so far and what else it may ask for. A name of the caller or a step wins over a word of the table with the same name, so that old formulas stay as they are.

## free

```rust
fn free(name: &str, names: &[String]) -> Result<(), String>
```

Refuses a step name that is already a name, `pi`, `tau` or a function.

## read

```rust
pub fn read(text: &str, names: &[&str], knows: Knows) -> Result<Formula, String>
```

Reads the steps (`name = value;`) and the result. Enforces `MAX_LONG`, `MAX_OWN`, `MAX_DEEP` and `MAX_PARTS`, and reports the first fault as a sentence. A function that looks at the letters around a place counts as 12 parts, as it reads their picture many times.
