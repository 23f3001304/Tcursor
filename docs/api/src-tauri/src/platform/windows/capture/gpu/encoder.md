# src-tauri/src/platform/windows/capture/gpu/encoder.rs

The video encoder of the default recording path: Windows' own `MediaTranscoder`, fed one picture at a time from a `MediaStreamSource`, writing `video.mp4`.

*Why our own and not `windows_capture::encoder::VideoEncoder`:* that one waits for the encoder without a limit. A card lets only so many programs encode at once, and when it says no it does so AFTER the encoder has been opened. The library noted that on another thread and went on waiting, so the first frame never came back. Twenty recordings started at the same moment showed it: seven failed and one never returned. With this file all twenty record (`twenty_recordings_at_once_all_work`).

## FIRST_ANSWER

```rust
const FIRST_ANSWER: Duration
```

6 s: how long a freshly opened encoder may take to accept its first picture. Shorter than the 8 s after which `watch::guard` calls a send stuck, so a slow start leads to the next kind of encoder and not to the end of the take.

## ANSWER

```rust
const ANSWER: Duration
```

30 s: how long any later picture may take. `watch::guard` has told the user long before that; this only makes sure the thread comes back.

## Sent

```rust
type Sent = Option<(Arc<Picture>, i64)>;
```

What goes to the encoder's thread: a picture and its time in units of 100 ns, or `None` for the end of the video.

## Progress

```rust
struct Progress {
    taken: u64,
    ended: Option<String>,
}
```

How many pictures the encoder has accepted, and why it ended, if it has.

## Desk

```rust
struct Desk {
    progress: Mutex<Progress>,
    news: Condvar,
}
```

Where the encoder's threads leave their news and the capture thread waits for it. An encoder that ends is news just like an accepted picture; that is what the library's version lacked.

## Desk::open

```rust
fn open(&self) -> MutexGuard<'_, Progress>
```

The current progress.

## Desk::tell

```rust
fn tell(&self, change: impl FnOnce(&mut Progress))
```

Changes the progress and wakes whoever waits.

## Encoder

```rust
pub struct Encoder {
    pictures: Sender<Sent>,
    desk: Arc<Desk>,
    worker: Option<JoinHandle<Result<(), String>>>,
    sent: u64,
}
```

One open video file. `worker` is the thread the transcode runs on and gives its result; `sent` counts the pictures handed over.

## give

```rust
fn give(request: &MediaStreamSourceSampleRequest, picture: Arc<Picture>, at: i64) -> WinResult<()>
```

Answers one request with a picture, without copying it to the processor. The picture is kept alive until the sample's `Processed` event, so it is not drawn over while the encoder still reads it.

## source

```rust
fn source(dims: (u32, u32), pictures: Receiver<Sent>, desk: Arc<Desk>) -> WinResult<MediaStreamSource>
```

The stream the transcoder pulls from. Each request waits for the next picture and tells `desk` once it is handed over. After the end of the video, and when the `Encoder` is gone, every further request gets an end of stream at once.

## prepare

```rust
fn prepare(
    kind: Kind,
    spec: &EncoderSpec,
    dims: (u32, u32),
    source: &MediaStreamSource,
) -> anyhow::Result<PrepareTranscodeResult>
```

Creates the file (`output::create`) and sets up the transcoder. Checks `CanTranscode`, which is where a card that supports the codec but has no free encoder often says so.

## Encoder::open

```rust
pub fn open(
    spec: &EncoderSpec,
    dims: (u32, u32),
    first: &Arc<Picture>,
    watch: &SendWatch,
) -> anyhow::Result<Self>
```

Opens the first of `KINDS` that really accepts the `first` picture, which is then in the file at time 0. *Why the picture is part of opening:* most refusals only come once the encoder is running. If none works, the error is the first one, since that is about the encoder the take should have had.

## Encoder::start

```rust
pub fn start(kind: Kind, spec: &EncoderSpec, dims: (u32, u32)) -> anyhow::Result<Self>
```

Opens one kind and starts its thread. When that thread ends, for whatever reason, `desk` is told.

## Encoder::send

```rust
pub fn send(&mut self, picture: Arc<Picture>, pts_100ns: i64) -> anyhow::Result<()>
```

Hands over one picture and returns once the encoder has accepted it. An error if the encoder has ended, with its reason.

## Encoder::hand_over

```rust
fn hand_over(&mut self, picture: Arc<Picture>, at: i64, wait: Duration) -> anyhow::Result<()>
```

`send` with a time limit. `ENCODER_STUCK` when it runs out.

### Behaviors

- `an_encoder_that_quits_before_taking_a_picture_is_an_error_not_a_wait`
- `an_encoder_that_never_answers_is_given_up`
- `an_encoder_that_quits_later_is_told_on_the_next_picture`
- `a_long_take_reuses_its_pictures_and_loses_none`: 600 frames in, 600 frames in the file.

## Encoder::finish

```rust
pub fn finish(mut self) -> Result<(), String>
```

Ends the video and waits until the file is complete. Can take as long as the encoder needs, so Stop runs it inside `watch::finish_or_give_up`.

## Encoder::drop

```rust
fn drop(&mut self)
```

For an encoder nobody finished, which happens when a switch to another display fails. Waits up to `ANSWER` for the file to be completed, so that it is whole when Stop reads it. An encoder that never took a picture is not waited for. Test: `an_encoder_that_is_only_dropped_still_finishes_its_file_first`.
