# src-tauri/src/platform/windows/capture/gpu/watch.rs

Notices when the Media Foundation encoder has stopped taking frames. An encoder that cannot write its file any more (disk full, file locked) can stop asking for pictures without saying so. `Encoder::send` gives up on it after a while, but the user should hear about it sooner, and Stop must not wait for it.

## ENCODER_STUCK

```rust
pub const ENCODER_STUCK: &str
```

What the user is told.

## SendWatch

```rust
pub struct SendWatch {
    seq: AtomicU64,
    stuck: AtomicBool,
    stuck_polls: u32,
    give_up_polls: u32,
}
```

`seq` goes up by one when a send begins and by one when it returns, so an odd value that does not move is a send that never came back. One per take, carried across a display switch. `stuck_polls` (16) and `give_up_polls` (40) are how patient `guard` and `finish_or_give_up` are; only one test uses less.

## SendWatch::sending

```rust
pub fn sending(&self) -> Sending<'_>
```

Marks a send as running until the returned guard is dropped. Every caller holds the `Cap` lock, so sends never overlap.

## Sending

```rust
pub struct Sending<'a>(&'a SendWatch);
```

The guard `sending` returns.

## SendWatch::is_stuck

```rust
pub fn is_stuck(&self) -> bool
```

True once `guard` has given up on a send.

## every

```rust
pub fn every(gap: Duration, again: impl FnMut() -> bool + Send + 'static)
```

A small thread that calls `again` every `gap` until it returns `false`. Both users hold only a `Weak`, so the thread ends by itself with the take.

## guard

```rust
pub fn guard(watch: &Arc<SendWatch>, ended: Notify)
```

Calls `ended(ENCODER_STUCK)` when the same send has been running for `stuck_polls` polls in a row (8 s). *Why count polls and not time:* the clock keeps running while the computer sleeps, and waking up must not look like a hang.

## finish_or_give_up

```rust
pub fn finish_or_give_up(video: &Path, watch: &SendWatch, finish: impl FnOnce() -> Option<String> + Send + 'static) -> Option<String>
```

Runs the Stop on its own thread and waits for its error, if any. Gives up with `ENCODER_STUCK` when `guard` already has, or when neither the sends nor the length of the file have moved for `give_up_polls` polls (20 s); the hung thread is then left behind. *Why progress and not a deadline:* finishing a long take can take a while, and as long as the file grows it is working.

Test: `a_file_that_can_no_longer_be_written_cannot_hang_the_stop` (`cap_tests.rs`) locks the output file under a running recorder.
