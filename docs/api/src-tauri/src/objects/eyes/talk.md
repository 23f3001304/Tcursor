# src-tauri/src/objects/eyes/talk.rs

What the two programs say to each other: the question as one line of JSON, then a picture one way and an answer the other, as plain bytes.

## number

```rust
fn number(from: &mut impl Read) -> Result<u32>
```

A number of four bytes.

## many

```rust
fn many(from: &mut impl Read, n: u32) -> Result<Vec<u8>>
```

So many bytes. A size that cannot be right is turned down before any memory is taken for it.

## ask

```rust
pub fn ask(to: &mut impl Write, ask: &Ask) -> Result<()>
```

Writes the question.

## asked

```rust
pub fn asked(from: &mut impl BufRead) -> Result<Ask>
```

Reads the question.

## hello

```rust
pub fn hello(to: &mut impl Write) -> Result<()>
```

Says that the model is loaded.

## begun

```rust
pub fn begun(from: &mut impl BufRead) -> Result<()>
```

Waits for that word. Anything else means that it is another program.

## picture

```rust
pub fn picture(to: &mut impl Write, rgb: &[u8], first: bool) -> Result<()>
```

Writes a picture, and whether to look anew.

## seen

```rust
pub fn seen(from: &mut impl Read, rgb: &mut [u8]) -> Result<Option<bool>>
```

Reads a picture. None when there are no more.

## tell

```rust
pub fn tell(to: &mut impl Write, told: &std::result::Result<Told, String>) -> Result<()>
```

Writes an answer.

## told

```rust
pub fn told(from: &mut impl Read) -> Result<std::result::Result<Told, String>>
```

Reads an answer.
