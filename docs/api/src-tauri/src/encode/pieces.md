# src-tauri/src/encode/pieces.rs

Reads how far a video written in pieces got.

An MP4 is a row of boxes, each with a size and a name. In an ordinary one the index (`moov`) comes last, so a file that was cut off cannot be read. Written in pieces it is an empty index followed by `moof` (the index of one piece) and `mdat` (its pictures), again and again.

## box_at

```rust
fn box_at(file: &mut File, at: u64) -> io::Result<Option<(u64, [u8; 4])>>
```

The size and name of the box at `at`. `None` at the end, or where the bytes are not a box: after a power cut the end of a file can be zeros.

## complete

```rust
fn complete(file: &mut File) -> io::Result<Option<u64>>
```

Where the last whole piece ends. An index whose pictures are missing does not count. `None` for a video that is not in pieces.

## drop_broken_end

```rust
pub fn drop_broken_end(video: &Path) -> io::Result<()>
```

Cuts the file there. *Why:* a half written piece decodes to broken pictures at the end of the recording. An ordinary video is not touched.

### Used by

- `src-tauri/src/encode/vfr_segments.rs` - `join_left`.
