# src-tauri/src/platform/windows/input/pointer.rs

Windows low-level mouse hook that captures global cursor movements and button clicks on a dedicated message-loop thread and funnels them into an `EventCollector` via a process-global `Mutex`. Dropping `Win32Pointer` without calling `stop` is safe - the `Drop` impl posts `WM_QUIT` and joins the thread.

This is the `PointerPort` implementation for Windows (the trait impl itself is in `mod.rs`). `events::track::tracker::MouseTracker` is an alias for `Win32Pointer` so the recorder's call sites keep their spelling until the composition root is wired.

*Why the global lives here.* `static SINK` is private to this file, reachable only through the handle. It is contained, not removed: `SetWindowsHookExW` takes a bare `unsafe extern "system" fn` with no user pointer, so the callback has no way to reach a captured collector, and the alternatives (a thread-local, a channel drain, a handle registry) each either need a channel anyway for `follow` and `stop`, or move the timestamp off the sink's own clock and break the one-stamp-site invariant `push_polled_move` depends on.

## Sink

```rust
struct Sink {
    start: Instant,
    collector: EventCollector,
    ledger: Arc<PauseTotals>,
    follow: Option<Follow>,
}
```

The process-global the hook reaches the recording through, held in `static SINK: Mutex<Option<Sink>>`. *Why a global:* `hook_proc` is an `unsafe extern "system"` function that cannot capture a closure or hold a reference.

- `start` / `ledger` - the two halves of a sample's timestamp: raw elapsed ms since the hook was installed, pause-compressed by the recorder's shared `PauseTotals`.
- `follow` - `None` until `Win32Pointer::follow`, then where the recorded source is and how points map onto the picture (`events::follow::Follow`).

## Heard

```rust
#[derive(Clone, Copy, PartialEq)]
enum Heard {
    Hook,
    Poll,
}
```

Which of the two sources saw a sample. Hook moves are treated differently while the window is moving.

## stamp_push

```rust
fn stamp_push(
    sink: &mut Sink,
    heard: Heard,
    kind: EventKind,
    (x, y): (i32, i32),
    button: Option<Button>,
)
```

The ONE stamp site. Every sample takes its time off the sink's own clock while the sink's lock is held, so push order is time order across the two threads. It is mapped through `follow`, stamped through the pause ledger and handed to the collector.

A `Move` from the hook is dropped while `follow.moving` is true. *Why:* the hook runs before the window under the pointer has followed it, so its moves would shake a pointer that drags a window. The poll reads the window and the pointer together.

## push_seen

```rust
fn push_seen(x: i32, y: i32, seen: Option<(TargetId, CaptureGeometry)>)
```

Under the sink's lock: hands `follow` the target's fresh rectangle, if it is still the followed target, then pushes the polled point as a `Move`. The target check drops a rectangle asked for just before a switch.

## push_polled_move

```rust
pub(crate) fn push_polled_move(x: i32, y: i32, nth: u32)
```

A pointer position seen by a POLL rather than by the hook, pushed as a `Move`. `cursor.rs` reads `GetCursorInfo` every 16 ms for the cursor shape and hands the `ptScreenPos` it got for free to this function, with the poll's count `nth`.

It also asks where the recorded target is (`target::live_bounds`) and passes that to `push_seen`. The bounds are asked with the sink's lock free, because the mouse hook waits for that lock. Displays are only asked every 32nd poll.

*Why it exists (2026-09-15).* `WH_MOUSE_LL` only runs for motion that goes through the input stack. A cursor warped with `SetCursorPos` (automation and macro tools, remote desktop, eye trackers, some pen and VM drivers) moves on screen without a single hook callback, while clicks sent with `mouse_event`/`SendInput` still arrive. A take made that way held its four clicks and not one move, so the editor drew the cursor parked at the previous click while the site under it showed the pointer somewhere else entirely. The poll is the position source of truth that works however the cursor got there; the hook stays the high-rate source and the click source.

*Cost.* `EventCollector::push` drops a `Move` whose coordinates equal the last one, so with a real mouse the poll adds nothing the hook did not already deliver, and the 8 ms move throttle still applies. The poll runs at the shape tracker's 60 Hz, which is above the 30 to 60 fps the export samples the path at.

*Safety.* A silent no-op before the hook thread has filled the sink and after `stop` has taken it, and poison-tolerant like `hook_proc`: the poller can never panic the recording path. Coordinates are physical desktop pixels, the same space the hook reports, because the process is per-monitor DPI aware.

### Used by

- `src-tauri/src/platform/windows/input/cursor.rs` - once per `GetCursorInfo` poll.

## Win32Pointer

```rust
pub struct Win32Pointer {
    thread: Option<JoinHandle<()>>,
    thread_id: u32,
}
```

RAII handle for the mouse hook thread. `thread` is `Option` so `stop` and `Drop` can both `take` it without a double-join.

- `thread` - *join handle for the message-loop thread; `None` after `stop` or `Drop` has joined it.*
- `thread_id` - *Windows thread id of the hook thread, needed by `PostThreadMessageW` to post `WM_QUIT` from a different thread.*

### Used by

- `src-tauri/src/platform/windows/input/mod.rs` - the `PointerPort` impl and `Win32Input::pointer`
- `src-tauri/src/session/record/recorder.rs` - started at recording begin, under the alias `MouseTracker`; `stop` called at recording end to collect events
- `src-tauri/src/session/record/recorder_threads.rs` - orchestrates tracker lifecycle alongside `CursorTypeTracker`

## Win32Pointer::start

```rust
pub fn start(move_min_interval_ms: u32, ledger: Arc<PauseTotals>) -> Self
```

Spawns the hook thread and returns a handle. Returns immediately after the thread has installed the hook.

### Inputs

- `move_min_interval_ms: u32` - forwarded to `EventCollector::new` inside the hook thread. *Why passed here rather than read from settings inside the thread:* the caller already has the resolved config; threading it in avoids a re-read from disk on the hook thread.*
- `ledger: Arc<PauseTotals>` - the recorder's exact-span paused-time ledger. *Why:* `hook_proc` runs on the hook thread and has no other way to reach the recorder's pause state; every event's raw elapsed-ms reading is pause-adjusted via `ledger.stamp` before being pushed to the collector, so recorded events land in the same pause-compressed timeline as video/audio.

### Returns

`Win32Pointer` with `thread_id` set to the OS thread id of the hook thread. If `spawn` fails, `thread` is `None` and `thread_id` is `0`; `stop` degrades gracefully to an empty event list.

### Implementation

1. Create an `mpsc::channel` to receive the hook thread's OS thread id.
2. Spawn a named thread `"mouse-hook"`.
3. Inside the thread: call `run(move_min_interval_ms, ledger, callback)`:
   a. Initialize `SINK` with a new `Sink { start: Instant::now(), collector: EventCollector::new(...), ledger, follow: None }`.
   b. Get and send the OS thread id via `GetCurrentThreadId` + the channel callback.
   c. Install the low-level mouse hook via `SetWindowsHookExW(WH_MOUSE_LL, hook_proc, ...)`. *Why `WH_MOUSE_LL`:* a low-level hook receives global mouse events regardless of which window has focus, which is required to capture clicks outside the TCursor window during recording.*
   d. Run `GetMessageW` in a loop until `WM_QUIT`. Every OS mouse event triggers `hook_proc`.
   e. On `WM_QUIT`: unhook via `UnhookWindowsHookEx` and return.
4. `hook_proc`: maps the Windows message (`WM_MOUSEMOVE`, `WM_LBUTTONDOWN`, etc.) to `(EventKind, Option<Button>)`, acquires `SINK`, and passes the point to `stamp_push` as `Heard::Hook`. Always calls `CallNextHookEx` to not break the global hook chain.
5. The whole file is Windows-only by its place in the tree: `platform/mod.rs` gates `pub mod windows;`, so there are no inner `#[cfg]` arms left to keep in step.

### Behaviors

Pinned in `pointer_tests.rs`, against the stamp site and the real `SINK`, with no Windows hook.

## Win32Pointer::follow

```rust
pub fn follow(&self, source: Source)
```

Replaces the followed source. `start_take` calls it once the capture has started, and `switch_display` after the capture has moved: until then the pixels are still the old display's. A no-op before the hook thread has filled the sink, and poison-tolerant like every other lock on the recording path.

*Why `&self` and not `&mut self`:* the state lives in the process-global `SINK`, not in the handle.

## Win32Pointer::so_far

```rust
pub fn so_far(&self) -> Vec<MouseEvent>
```

A copy of the events so far. *Why it must be quick:* the mouse hook waits for the same lock, and Windows drops a hook that takes too long. An hour of moving the mouse is a few megabytes, copied in about a millisecond.

## Win32Pointer::stop

```rust
pub fn stop(mut self) -> Vec<MouseEvent>
```

Signals the hook thread to exit, joins it, and returns the collected events.

### Inputs

- `self` - consumed. *Why consuming:* prevents calling `stop` twice or mixing `stop` with `Drop` cleanup.*

### Returns

`Vec<MouseEvent>` - the full, filtered event list from `EventCollector::take`. Empty if the thread was never started or if the hook produced no events.

### Implementation

1. Post `WM_QUIT` to the hook thread via `PostThreadMessageW(thread_id, WM_QUIT, ...)`. *Why post rather than a flag:* the hook thread blocks in `GetMessageW`; posting `WM_QUIT` is the canonical way to unblock it.*
2. `take` the thread handle and join it (discarding the `()` return).
3. Lock `SINK`, take the `Sink`, call `collector.take()`. *Why the global `Mutex<Option<Sink>>`:* `hook_proc` is a `unsafe extern "system"` function that cannot capture a closure or hold a reference, so the only way to reach the collector from the hook is via a process-global.*
