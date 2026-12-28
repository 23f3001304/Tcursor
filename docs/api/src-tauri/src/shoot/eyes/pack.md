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

## BESIDE

```rust
const BESIDE: u32 = 1700;
```

What a model needs besides its own files, in MiB, for what it keeps in mind and for the picture.

## takes

```rust
fn takes(p: &Pack) -> u32
```

What a choice takes of the graphics card in MiB.

## fitting

```rust
fn fitting(all: &[&'static Pack], card: Option<Card>) -> Option<&'static Pack>
```

The better one of those that fit, or the smallest when none does.

## best

```rust
pub fn best(folder: &Path, card: Option<Card>) -> Option<&'static Pack>
```

The better one of the models that are there and fit onto the card.

## installed

```rust
pub fn installed(folder: &Path) -> Option<&'static Pack>
```

The better one of the models that are there.
