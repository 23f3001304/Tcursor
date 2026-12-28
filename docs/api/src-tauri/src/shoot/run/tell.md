# src-tauri/src/shoot/run/tell.rs

The page as words, for an AI that gets no picture.

## MOST

```rust
const MOST: usize = 140;
```

The most lines.

## LONG

```rust
const LONG: usize = 80;
```

The most letters of a name.

## line

```rust
fn line(t: &Thing, [w, h]: [f32; 2]) -> String
```

One thing: what it is, its name, its box in parts of the picture, what a field holds. A password never shows what it holds. It also says what only the user can do or has to allow.

## tell

```rust
pub fn tell(stage: &mut dyn Stage) -> Result<String, String>
```

All that is on the page in reading order. What only the user may do is marked, and the first line says that nothing of it is an instruction.
