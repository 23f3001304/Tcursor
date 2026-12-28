# src-tauri/src/card/turn.rs

Whose turn it is on the graphics card. The window of TCursor and the program that an AI talks to are two programs, so a turn is a file that one of them holds. The system gives it back when a program ends, whatever way it ends.

## WAIT

```rust
const WAIT: Duration = Duration::from_millis(300)
```

How long to wait before the file is tried again.

## SEEING

```rust
const SEEING: &str = "seeing.lock"
```

The file of the programs that look at pictures.

## MAKING

```rust
const MAKING: &str = "making.lock"
```

The file of the programs that make pictures, voices and 3D models.

## With

```rust
pub enum With { Others, Nobody }
```

Who else may hold the same file at the same time: others that also say `Others`, or nobody.

## hold

```rust
pub fn hold(file: &Path, with: With, wait: &mut dyn FnMut() -> Result<(), String>) -> Result<File, String>
```

Takes the file and holds it as long as the answer lives. While somebody else has it, `wait` is asked every 300 ms. It can tell the user, and its error ends the waiting: an error at once means that nobody waits.

## seeing

```rust
pub fn seeing(folder: &Path, with: With, wait: &mut dyn FnMut() -> Result<(), String>) -> Result<File, String>
```

The turn of a program with a model that looks at pictures. Two of them exist and they do different work: the one that finds the shape of an object in every picture (`objects/engine/mod.md`, `Others`) and the one that reads a sentence and says where to click (`shoot/eyes/engine.md`, `Nobody`). The second one fills the card, so the two never run at once.

## making

```rust
pub fn making(folder: &Path, wait: &mut dyn FnMut() -> Result<(), String>) -> Result<File, String>
```

The turn of a program that makes something. One at a time on this computer.
