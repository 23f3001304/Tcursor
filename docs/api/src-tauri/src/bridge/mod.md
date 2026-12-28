# src-tauri/src/bridge/mod.rs

Other programs that TCursor can work with: a script runs in the program, unseen, in a folder of its own, and what it writes comes to the shelf. A further program is one small file with a `Bridge`. `frame.py` and `frame.jsx` are what the programs really run: they call the script, keep it in its folder where the program allows that, and write down how it went.

## Bridge

```rust
pub trait Bridge: Sync
```

What is different from program to program: its name, where it is, whether it may be started now, the ending of its scripts, the frame around them, the words a script may not have, and the orders to run.

## Bridge::key

```rust
fn key(&self) -> &'static str
```

The name an AI calls it by.

## Bridge::name

```rust
fn name(&self) -> &'static str
```

The name for people.

## Bridge::find

```rust
fn find(&self) -> Option<PathBuf>
```

Where the program is, if it is there.

## Bridge::busy

```rust
fn busy(&self) -> Option<String>
```

Why it may not be started right now.

## Bridge::ending

```rust
fn ending(&self) -> &'static str
```

The ending of its scripts.

## Bridge::frame

```rust
fn frame(&self) -> &'static str
```

What it really runs, with the script inside.

## Bridge::kit

```rust
fn kit(&self) -> &'static [(&'static str, &'static [u8])]
```

Files that lie beside the script for it to use. None, unless a program brings some.

## Bridge::refused

```rust
fn refused(&self) -> &'static str
```

Words a script may not have, with commas between them.

## Bridge::orders

```rust
fn orders(&self, program: &Path, folder: &Path) -> Vec<Command>
```

What is started, one after the other, in the folder of the run.

## BRIDGES

```rust
pub static BRIDGES: [&dyn Bridge; 2] = [&blender::Blender, &after_effects::AfterEffects];
```

All programs there are.

## bridge

```rust
pub fn bridge(key: &str) -> Option<&'static dyn Bridge>
```

The program with this key, such as `blender`.
