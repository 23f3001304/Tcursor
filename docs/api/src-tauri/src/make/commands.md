# src-tauri/src/make/commands.rs

What the window can ask for: how making is set up, and making itself. Progress comes as the event `make-now`, with a `line` and a `part` from 0 to 1. What the engines need is downloaded elsewhere (`packs/commands.md`).

## Status

```rust
pub struct Status {
    pictures: Pictures,
    models: Models,
    voices: Voices,
    keys: Vec<Which>,
    no_picture: Option<String>,
    no_model: Option<String>,
    card: Option<Card>,
}
```

Everything the settings and the graphics page show. Of a key only whether there is one, and of the graphics card what is free of it now.

## Stops

```rust
type Stops
```

The flag that ends a running job.

## MAKING

```rust
static MAKING: Stops
```

The flag of the job that runs.

## status

```rust
fn status(b: &Bench) -> Status
```

The status now.

## aside

```rust
async fn aside<T: Send + 'static>(f: impl FnOnce(&Bench) -> Result<T, String> + Send + 'static) -> Result<T, String>
```

Runs on a thread of its own, away from the window.

## make_status

```rust
pub async fn make_status() -> Result<Status, String>
```

`make_status` gives the status.

## make_choose

```rust
pub async fn make_choose(change: Change) -> Result<Status, String>
```

`make_choose` changes a choice.

## make_set_key

```rust
pub async fn make_set_key(of: Which, key: String) -> Result<Status, String>
```

`make_set_key` keeps a key in the system's own store. An empty one removes it.

## make_start

```rust
pub async fn make_start(app: tauri::AppHandle, ask: Ask) -> Result<Shown, String>
```

`make_start` makes something and answers with the asset, as `asset_add` does.

## make_stop

```rust
pub fn make_stop()
```

`make_stop` ends the job.
