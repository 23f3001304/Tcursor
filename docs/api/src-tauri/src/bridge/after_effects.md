# src-tauri/src/bridge/after_effects.rs

After Effects: a script builds a composition, then its own renderer makes a film with a see-through ground of it.

## AfterEffects

```rust
pub struct AfterEffects;
```

The program.

## OPEN

```rust
const OPEN: &str = "After Effects is open, and a script would run in the project that is open there. Save your work, close After Effects and try again.";
```

Said when the person has it open.

## newest

```rust
fn newest(home: &Path) -> Option<PathBuf>
```

The newest version in the folder of Adobe.

## running

```rust
fn running(name: &str) -> bool
```

Whether a program with this name runs.

## AfterEffects::key

```rust
fn key(&self) -> &'static str
```

`after_effects`.

## AfterEffects::name

```rust
fn name(&self) -> &'static str
```

The name for people.

## AfterEffects::find

```rust
fn find(&self) -> Option<PathBuf>
```

The newest installed one.

## AfterEffects::busy

```rust
fn busy(&self) -> Option<String>
```

Never while it is open, because scripts run in the window that is there.

## AfterEffects::ending

```rust
fn ending(&self) -> &'static str
```

`jsx`.

## AfterEffects::frame

```rust
fn frame(&self) -> &'static str
```

`frame.jsx`.

## AfterEffects::refused

```rust
fn refused(&self) -> &'static str
```

Words that lead out of the composition: files, the system, sockets, settings.

## AfterEffects::orders

```rust
fn orders(&self, program: &Path, folder: &Path) -> Vec<Command>
```

Two orders: the script, then the rendering of its project.
