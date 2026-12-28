# src-tauri/src/packs/commands.rs

What the page of the models calls. Every answer is how everything is afterwards. Two events go on telling: `models-now` with all of it, `models-far` with how far one is.

## Far

```rust
struct Far { key: &'static str, far: f32 }
```

What the second event carries.

## desk

```rust
fn desk(app: AppHandle) -> Arc<Desk>
```

The one desk of this program.

## at_desk

```rust
async fn at_desk(app: AppHandle, f: impl FnOnce(&Arc<Desk>) -> Result<(), String>) -> Result<All, String>
```

Does something there away from the window.

## models_all

```rust
pub async fn models_all(app: AppHandle) -> Result<All, String>
```

How everything is.

## models_fetch

```rust
pub async fn models_fetch(app: AppHandle, key: String) -> Result<All, String>
```

Asks for one. Only the button that names the size calls this; no AI has a tool for it.

## models_stop

```rust
pub async fn models_stop(app: AppHandle, key: String) -> Result<All, String>
```

Stops one, or the moving with the key `folder`.

## models_remove

```rust
pub async fn models_remove(app: AppHandle, key: String) -> Result<All, String>
```

Takes one away.

## models_move

```rust
pub async fn models_move(app: AppHandle, folder: PathBuf) -> Result<All, String>
```

Moves everything.
