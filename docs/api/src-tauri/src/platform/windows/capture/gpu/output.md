# src-tauri/src/platform/windows/capture/gpu/output.rs

What the recorder's encoder writes: the kinds of encoder there are, the settings of the video, and the file.

## IN_PIECES

```rust
const CONTAINER: GUID; const IN_PIECES: GUID;
```

The profile asks for an MP4 in pieces (`MF_TRANSCODE_CONTAINERTYPE` = `MFTranscodeContainerType_FMPEG4`). *Why:* an ordinary MP4 gets its index at the very end, so a crash used to lose the whole recording. In pieces, all but about the last third of a second can be read. The container's own subtype names (`FMPEG4`, `FMP4`) are refused by Windows; the property is the way that works.

Tests: `an_unfinished_recording_can_be_read_and_put_on_the_disk`, and `killed_tests.rs`, where a second program records and is ended without warning.

## Kind

```rust
pub struct Kind {
    pub codec: &'static str,
    pub hardware: bool,
}
```

One way to encode: the codec's Media Foundation name, and whether the graphics card may do it.

## HEVC

```rust
pub const HEVC: Kind
```

HEVC on the card.

## KINDS

```rust
pub const KINDS: [Kind; 3]
```

What `Encoder::open` tries, in this order:

- H.264 on the card.
- HEVC on the card. H.264 encoders stop at 4096 pixels wide, so a 5120x1440 or 8K display needs it. It keeps the full size, which matters because mouse positions are measured in the display's own pixels. Test: `a_display_wider_than_h264_allows_is_still_recorded`.
- H.264 on the processor, for when other programs already use every encoder the card has. Measured at about 60 fps at 4K on the development machine. Its file starts one frame late, because this encoder reorders frames. Test: `the_processor_can_encode_when_the_card_will_not`.

## profile

```rust
pub fn profile(kind: Kind, spec: &EncoderSpec, (w, h): (u32, u32)) -> WinResult<MediaEncodingProfile>
```

The file to write: MPEG-4, `kind.codec`, `record::target_bitrate`, square pixels, no audio track. The microphone and the system sound are recorded to their own files and added at export.

## create

```rust
pub fn create(path: &str) -> anyhow::Result<IRandomAccessStream>
```

Makes `video.mp4` and opens it for the encoder. Others may write to it too, because `session::record::keep::files::settle` forces the growing file to the disk through a handle of its own.
