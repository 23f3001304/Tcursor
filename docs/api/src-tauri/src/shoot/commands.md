# src-tauri/src/shoot/commands.rs

What the window of TCursor asks for. One demo at a time; the event `demo-now` tells what is being done.

## RECORDING

```rust
const RECORDING: &str = "A recording is running. Stop it first.";
```

Said when a recording runs.

## RUNNING

```rust
static RUNNING: Mutex<Option<Arc<AtomicBool>>> = Mutex::new(None);
```

The way to stop the demo that is being made.

## OPEN

```rust
static OPEN: Mutex<Option<Browser>> = Mutex::new(None);
```

The browser window the person has open.

## held

```rust
fn held<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T>
```

A lock, also after a crash of another holder.

## begin

```rust
fn begin(app: AppHandle) -> Watch
```

Ends the demo before and starts to tell about a new one.

## aside

```rust
async fn aside<T: Send + 'static>(f: impl FnOnce() -> Result<T, Stop> + Send + 'static) -> Result<T, Stop>
```

Does the work beside the window.

## Ready

```rust
pub struct Ready { eyes: bool, open: bool }
```

What is there: the model, an open browser window.

## window

```rust
fn window(at: &str) -> bool
```

Whether a place is an open window and not an address.

## demo_ready

```rust
pub fn demo_ready() -> Ready
```

Says what is there.

## demo_plan

```rust
pub async fn demo_plan(app: AppHandle, at: String, show: String, tall: bool) -> Result<Vec<Step>, Stop>
```

Proposes steps.

## demo_film

```rust
pub async fn demo_film(app: AppHandle, recorder: State<'_, Recorder>, shot: Shot) -> Result<String, Stop>
```

Films a list, in the open browser window if there is one, and gives the folder of the recording.

## demo_stop

```rust
pub fn demo_stop()
```

Ends what is being done.

## demo_open

```rust
pub async fn demo_open(at: String) -> Result<(), Stop>
```

Opens the page in a window for the person, to sign in there. Nothing is read or held while it is open.

## demo_close

```rust
pub fn demo_close()
```

Closes that window.
