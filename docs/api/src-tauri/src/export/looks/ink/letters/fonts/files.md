# src-tauri/src/export/looks/ink/letters/fonts/files.rs

The list of font files. Bundled fonts are built in; Windows fonts are read from the Windows fonts folder the first time a letter in their range is asked for, and then kept. A font that is missing is skipped.

The first seven are the faces of `Font`. After them come the helpers for missing letters, in order, then the variable font and its extension. The last four are an italic and a hand, each light and heavy, which never help out.

## From

```rust
pub enum From {
    Kit(&'static [u8]),
    Windows(&'static str, u32),
}
```

Built in bytes, or a Windows file name and the number of the font inside it.

## File

```rust
pub struct File {
    pub from: From,
    pub holds: RangeInclusive<u32>,
}
```

A font and the code points it is asked for.

## kit

```rust
const fn kit(bytes: &'static [u8]) -> File
```

A bundled font, asked for any code point.

## windows

```rust
const fn windows(name: &'static str, index: u32, from: u32, to: u32) -> File
```

A Windows font for a range.

## BOLD

```rust
pub const BOLD: usize = 0;
```

Google Sans Flex bold.

## MEDIUM

```rust
pub const MEDIUM: usize = 1;
```

Google Sans Flex medium.

## OWN

```rust
pub const OWN: usize = 7;
```

The first helper, the app's own glyph font.

## EMOJI

```rust
pub const EMOJI: usize = 17;
```

The emoji font.

## FLEX

```rust
pub const FLEX: usize = 26;
```

The variable font.

## FLEX_MORE

```rust
pub const FLEX_MORE: usize = 27;
```

The extension of the variable font with more letters.

## ITALIC

```rust
pub const ITALIC: usize = 28;
```

Palatino's italic, and its bold one after it.

## HAND

```rust
pub const HAND: usize = 30;
```

Segoe Print, and its bold one after it.

## FILES

```rust
pub static FILES: [File; 32] = ..;
```

The list. Numbers into it are part of every `Glyph`.

## folder

```rust
fn folder() -> PathBuf
```

`%WINDIR%/Fonts`, with `C:/Windows` when the variable is missing.

## Opened

```rust
type Opened = (&'static [u8], FontRef<'static>);
```

The bytes and the parsed font.

## open

```rust
fn open(file: &File) -> Option<Opened>
```

Reads and parses one file. The bytes are leaked, since the font stays for the life of the app.

## opened

```rust
pub fn opened(i: usize) -> Option<&'static Opened>
```

Font `i`, read at the first call.

## file

```rust
pub fn file(i: usize) -> Option<&'static FontRef<'static>>
```

The parsed font `i`. `None` when the computer does not have it.

## place

```rust
pub fn place(i: usize) -> Option<(PathBuf, u32)>
```

Where a Windows font lies and which font of its file it is. `None` for bundled ones.

## has

```rust
pub fn has(i: usize, c: char) -> bool
```

Whether font `i` has this letter.
