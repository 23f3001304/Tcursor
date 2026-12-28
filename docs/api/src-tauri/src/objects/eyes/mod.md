# src-tauri/src/objects/eyes/mod.rs

Looks at the pictures of a recording and says where an object is. The model runs in a second program, so that its memory is free afterwards and a crash of it stops nothing else.

## WORD

```rust
pub const WORD: &str = "finder"
```

The argument that makes `tcursor` this program.

## Ask

```rust
pub struct Ask { pub kind: Kind, pub size: (u32, u32), pub points: Vec<[f32; 3]>, pub rect: Option<[f32; 4]> }
```

What is looked for. It is the same for all pictures.

## Ask::of

```rust
pub fn of(o: &Object, size: (u32, u32)) -> Ask
```

The question for an object.

## Ask::bytes

```rust
pub fn bytes(&self) -> usize
```

The size of one picture.

## Told

```rust
pub enum Told { Nothing, There(Mask) }
```

The answer for one picture.

## Eyes

```rust
pub trait Eyes
```

Anything that can look at pictures one after the other. Tests have a simple one.

## Program

```rust
pub struct Program { child: Child, to: BufWriter<ChildStdin>, from: BufReader<ChildStdout> }
```

The second program and the pipes to it. It ends when its input does.

## Program::start

```rust
pub fn start(mut c: Command, ask: &Ask) -> Result<Program, String>
```

Starts it and waits until its model is loaded.

## Program::own

```rust
pub fn own(models: &Path, ask: &Ask) -> Result<Program, String>
```

Starts TCursor itself as that program.

## Program::look

```rust
fn look(&mut self, rgb: &[u8], first: bool) -> Result<Told, String>
```

Sends a picture and waits for the answer.
