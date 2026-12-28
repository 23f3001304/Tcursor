# src-tauri/src/shoot/eyes/names.rs

Finds things by their names, the way people say them.

## Want

```rust
pub enum Want { Press, Fill, See }
```

Whether the thing is to be pressed, filled in or only seen.

## Match

```rust
pub enum Match { One(usize), Several(Vec<usize>), None }
```

One thing, several that fit equally well, or none.

## KINDS

```rust
const KINDS: [(&str, Sort); 14];
```

Words that name a kind of thing, such as "button".

## SMALL

```rust
const SMALL: [&str; 9] = ["the", "a", "an", "in", "on", "of", "at", "to", "for"];
```

Words that do not count.

## ENOUGH

```rust
const ENOUGH: f32 = 55.0;
```

How well a name has to fit.

## CLOSE

```rust
const CLOSE: f32 = 6.0;
```

How much better one has to be than the next to be the only one.

## Asked

```rust
struct Asked { whole: String, words: Vec<String>, kind: Option<Sort> }
```

What a step asks for: the whole name, its words, and the kind if it says one.

## asked

```rust
fn asked(what: &str) -> Asked
```

Reads "the button Start a plan" as a button called "start a plan".

## bare

```rust
pub fn bare(what: &str) -> String
```

What is named, without words such as "the" and "button".

## close

```rust
fn close(name: &str, a: &Asked) -> f32
```

How near a name is to what is asked for, from 0 to 100.

## fits

```rust
fn fits(t: &Thing, a: &Asked, want: Want) -> f32
```

How well a thing fits, with its kind and its use counted in.

## find

```rust
pub fn find(things: &[Thing], what: &str, want: Want, size: [f32; 2]) -> Match
```

Looks through all things. What can be seen now comes before what cannot.

## some

```rust
pub fn some(things: &[Thing], want: Want, size: [f32; 2]) -> String
```

The names somebody could have meant, for a message.
