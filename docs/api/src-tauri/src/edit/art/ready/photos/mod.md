# src-tauri/src/edit/art/ready/photos/mod.rs

Photographs and single things that come with TCursor, so that a ready-made graphic shows something real before the user has put in their own. A picture model made them (FLUX.2 klein), and each file says so in its own data. A graphic names them like an asset, with the sign that also stands for the recording: `@photo-harbour`.

## Photo

```rust
pub struct Photo {
    pub id: &'static str,
    pub name: &'static str,
    pub say: &'static str,
    pub jpeg: &'static [u8],
    pub cut: bool,
}
```

`say` tells the AI what is on it. `cut` is for a thing without its ground: its file has the colour on the left and the outline on the right, because a JPEG with both is a fifth of a PNG.

## PHOTOS

```rust
pub static PHOTOS: [Photo; 35]
```

All of them.

## photo

```rust
pub fn photo(id: &str) -> Option<&'static Photo>
```

The one with this name.
