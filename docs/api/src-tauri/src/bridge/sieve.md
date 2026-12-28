# src-tauri/src/bridge/sieve.rs

Turns down scripts that want more than their program. It is a sieve and no wall, so a person also reads the first script of a project.

## LONGEST

```rust
const LONGEST: usize = 60_000;
```

The most letters of a script.

## letter

```rust
fn letter(c: Option<char>) -> bool
```

Whether a letter belongs to a name.

## has

```rust
fn has(text: &str, word: &str) -> bool
```

Whether a word stands in the script by itself.

## elsewhere

```rust
fn elsewhere(text: &str) -> bool
```

Whether the script names a place on the disk or in the network.

## allowed

```rust
pub fn allowed(b: &dyn Bridge, script: &str) -> Result<(), String>
```

Whether the script may run. The error names the word that is in the way.
