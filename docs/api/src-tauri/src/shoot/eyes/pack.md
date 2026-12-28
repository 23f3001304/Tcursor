# src-tauri/src/shoot/eyes/pack.rs

The files the eyes need, with address, size and hash. TCursor does not fetch them yet.

## File

```rust
pub struct File { pub url: &'static str, pub to: &'static str, pub bytes: u64, pub sha256: &'static str }
```

One file from the internet in one fixed version.

## Pack

```rust
pub struct Pack { pub key: &'static str, pub files: &'static [File] }
```

All files of one choice.

## LLAMA

```rust
pub const LLAMA: &str = "llama";
```

The folder of the program.

## PROGRAM

```rust
const PROGRAM: File;
```

The program that runs the model.

## SMALL

```rust
pub static SMALL: Pack;
```

The model for graphics cards with 8 GB.

## LARGE

```rust
pub static LARGE: Pack;
```

The model for graphics cards with 16 GB.

## folder

```rust
pub fn folder() -> PathBuf
```

Where fetched models lie.

## there

```rust
fn there(folder: &Path, f: &File) -> bool
```

Whether a file is there completely.

## installed

```rust
pub fn installed(folder: &Path) -> Option<&'static Pack>
```

The better one of the models that are there.
