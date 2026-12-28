# src-tauri/src/make/commands.rs

What the window can ask for: how making is set up, fetching, and making itself. Progress comes as the events `make-fetch` and `make-now`, each with a `line` and a `part` from 0 to 1.

## Line

```rust
pub struct Line
```

One pack as the settings show it, with sizes in words.

## Status

```rust
pub struct Status {
    pictures: Pictures,
    models: Models,
    voices: Voices,
    folder: PathBuf,
    keys: Vec<Which>,
    packs: Vec<Line>,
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

## FETCHING

```rust
static FETCHING: Mutex<Option<(&'static str, Arc<AtomicBool>)>>
```

Which pack is being fetched, and its flag.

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

`make_choose` changes a choice. The folder can only change while nothing is in it.

## make_set_key

```rust
pub async fn make_set_key(of: Which, key: String) -> Result<Status, String>
```

`make_set_key` keeps a key in the system's own store. An empty one removes it.

## resting

```rust
fn resting(b: &Bench) -> Result<(), String>
```

`Err` while something is fetched or made, so that no file is taken away under it.

## pack

```rust
fn pack(key: &str) -> Result<&'static Pack, String>
```

A pack by its key.

## make_fetch

```rust
pub async fn make_fetch(app: tauri::AppHandle, key: String) -> Result<Status, String>
```

`make_fetch` fetches a pack and answers when it is there or was stopped. Only the button that names the size calls it.

## make_fetch_stop

```rust
pub fn make_fetch_stop()
```

`make_fetch_stop` ends the fetching and keeps what is there.

## make_remove

```rust
pub async fn make_remove(key: String) -> Result<Status, String>
```

`make_remove` takes a pack away.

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
