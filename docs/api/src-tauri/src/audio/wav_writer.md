# src-tauri/src/audio/wav_writer.rs

Thin wrapper around `hound::WavWriter` that fixes the encoding to 16-bit signed integer PCM and exposes what the audio pipeline needs: create, append samples or silence, and finalize. Hound errors are re-wrapped as `std::io::Error` so callers see a uniform error type. All I/O is buffered by hound's internal `BufWriter`; latency per sample write is negligible. Single-threaded - the owning `Track` sits behind `Arc<Mutex<Option<Track>>>` to share it with audio callbacks.

## WavWriter

```rust
pub struct WavWriter { inner: hound::WavWriter<std::io::BufWriter<std::fs::File>> }
```

Write-only handle to an open WAV file. The `inner` field is private; all interaction goes through the methods below.

- `inner: hound::WavWriter<BufWriter<File>>` - *Buffered hound writer that owns the file handle. Buffers sample writes in memory and leaves the RIFF chunk-size fields at zero until `finalize` is called. Dropping without finalizing leaves those fields incorrect, producing an unreadable or truncated file.*

### Used by

- `audio/track.rs` - `Track` owns one writer per source and is what both capture callbacks write through.

## WavWriter::create

```rust
pub fn create(path: &str, sample_rate: u32, channels: u16) -> std::io::Result<Self>
```

Creates a new WAV file at `path` and returns a writer ready to accept samples.

### Inputs

- `path: &str` - File system path for the output WAV. *Why:* each audio source (microphone, loopback) supplies its own path so the two tracks stay in separate files that can be muxed independently at export.*
- `sample_rate: u32` - Sample rate in Hz (e.g. 48000). *Why:* written into the WAV header so any player knows the correct playback speed without guessing.*
- `channels: u16` - Number of interleaved channels (1 = mono, 2 = stereo). *Why:* the WAV header's channel field drives the player's speaker routing and controls how the muxer interleaves the data at export.*

### Implementation

1. Build a `hound::WavSpec` with `bits_per_sample = 16` and `sample_format = SampleFormat::Int`. *Why fixed 16-bit int:* both capture backends convert to i16 before calling this layer, keeping the WAV format uniform regardless of the device's native format.*
2. Call `hound::WavWriter::create(path, spec)`, mapping any hound error to `std::io::Error` with kind `Other`.
3. Return `Self { inner }`.

### Returns

`std::io::Result<Self>` - fails if the path is not writable or hound cannot write the initial RIFF header.

## WavWriter::write

```rust
pub fn write(&mut self, samples: &[i16])
```

`append` with the error dropped, for callers that check the file afterwards.

## WavWriter::append

```rust
pub fn append(&mut self, samples: &[i16]) -> std::io::Result<()>
```

Appends interleaved i16 PCM samples and stops at the first one that cannot be written. *Why it reports:* on a full disk every later sample fails too, and `Track` passes that on so the user hears about it during the take.

## WavWriter::write_silence

```rust
pub fn write_silence(&mut self, samples: u64) -> std::io::Result<()>
```

Appends `samples` zeros (all channels counted). Used by `Track` for stretches in which the device delivered nothing.

## WavWriter::flush

```rust
pub fn flush(&mut self) -> std::io::Result<()>
```

Writes everything so far and corrects the header, so the file can be read up to here. More can be written after it.

## WavWriter::finalize

```rust
pub fn finalize(self) -> std::io::Result<()>
```

Consumes the writer, flushes the hound buffer, seeks back to the RIFF header, and writes the correct chunk-size fields. Must be called to produce a valid, playable WAV file.

### Implementation

Delegates to `self.inner.finalize()`, mapping any hound error to `std::io::Error` with kind `Other`.

### Returns

`std::io::Result<()>` - fails if the final flush or header-seek fails (e.g. the disk is full, or the file was externally deleted between `create` and `finalize`).

### Behaviors

- `writes_readable_wav` - creates a 48000 Hz mono WAV, writes five i16 samples including boundary values `32767` and `-32768`, calls `finalize`, reopens with `hound::WavReader`, and asserts that sample rate, channel count, and total sample count are all correct.
