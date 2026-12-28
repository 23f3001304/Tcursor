# src-tauri/src/make/text/refuse.rs

What is never made: sexual pictures, of real people, of children, of anybody. It knows words and not meanings, so it stops the plain request only. The services check on their own as well.

## NEVER

```rust
const NEVER: [&str; 46]
```

Words that are always refused.

## HINTS

```rust
const HINTS: [&str; 14]
```

Words that are refused only together with somebody who is a child.

## YOUNG

```rust
const YOUNG: [&str; 24]
```

Words for children.

## NO

```rust
const NO: &str
```

The answer.

## plain

```rust
fn plain(word: &str) -> String
```

A word without tricks such as "n.u.d3".

## check

```rust
pub fn check(text: &str) -> Result<(), String>
```

`Err` with the answer when the text asks for it. Ages under 18 count as a child.
