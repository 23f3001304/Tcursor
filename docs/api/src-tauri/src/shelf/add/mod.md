# src-tauri/src/shelf/add/mod.rs

Puts a file of the user, or a graphic, on a shelf. An asset is made in a hidden folder beside its place and renamed when it is whole, so a half made one is never seen. When the id is already there, the asset that exists is returned and nothing is made.

## dropped

Files dropped onto the window. See `dropped.md`.

## files

Pictures and videos, through ffmpeg. See `files.md`.

## made

What TCursor made itself. See `made.md`.

## own

Listing, renaming and removing. See `own.md`.

## solid

3D files. See `solid.md`.

## STILL

```rust
pub const STILL: [&str; 5] = ["png", "jpg", "jpeg", "webp", "bmp"];
```

The endings that become a picture.

## MOVING

```rust
pub const MOVING: [&str; 5] = ["gif", "apng", "webm", "mov", "mp4"];
```

The endings that become a moving picture.

## SOLID

```rust
pub const SOLID: [&str; 3] = ["glb", "gltf", "obj"];
```

The endings that become a model. `fbx`, `blend`, `usdz`, `stl` and `dae` are refused with advice to export as `.glb`.

## MOST_BYTES

The largest file, 400 MB.

## number

```rust
pub fn number(bytes: &[u8]) -> u32
```

A 32 bit hash of content, the end of an id.

## slug

A name as the begin of an id: lower case letters and digits joined by `-`, about 28 characters at most, `asset` when nothing is left.

## now_ms

Milliseconds since 1970.

## write_art

Writes a drawing and sets the kind, size and parts of its asset.

## put

```rust
fn put(root: &Path, mut a: Asset, fill: impl FnOnce(&Path, &mut Asset) -> Result<(), String>) -> Result<Asset, String>
```

Makes one asset folder. `fill` writes its files.

## stem

A file name without its ending.

## add

```rust
pub fn add(root: &Path, src: &Path) -> Result<Asset, String>
```

A file of the user onto the shelf in `root`. An SVG becomes a drawing (`edit/art/svg/mod.md`), the other endings a picture, a moving picture or a model. The id comes from the name and the bytes of this one file. Other files are refused with the endings that can be added.

## keep

```rust
pub fn keep(root: &Path, art: &Art, name: &str) -> Result<Asset, String>
```

A graphic onto the shelf, together with what it uses. An empty name takes what the graphic `say`s. Names are cut at 60 characters.

## added

```rust
fn added(root: &Path, src: &Path) -> Result<(Asset, Vec<String>), String>
```

What `add` does, and also the names of the files beside a model that it took along, without folders.
