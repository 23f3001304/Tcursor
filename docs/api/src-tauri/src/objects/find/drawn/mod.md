# src-tauri/src/objects/find/drawn/mod.rs

Follows something that has a shape of its own.

The model needs much longer than there is time between two pictures. So it looks at some of them only, 34 to 200 ms apart, and the shape is carried over the ones between them from both sides (`carry/mod.md`). Where the two sides do not agree, the model looks at the picture in the middle as well, down to every single one: at a cut, or when the thing goes away.

## Shown

```rust
struct Shown { ms: u32, px: Vec<u8>, told: Option<Told> }
```

A picture that is not written down yet, and what the model said when it has looked at it.

## Drawn

```rust
pub struct Drawn<'a> { pub eyes: &'a mut dyn Eyes, pub out: &'a mut Writer, pub watch: &'a Watch, pub size: (usize, usize), pub every: bool, steady: Steady, open: Vec<Shown>, step_ms: u32 }
```

Who looks and who writes. With `every` the model looks at each picture: for a person, whose hairs all move on their own and whose model is fast.

## plain

```rust
fn plain(v: u8) -> u8
```

Fewer steps of grey. They pack much better, and nobody sees the difference.

## carried

```rust
fn carried(open: &[Shown], size: (usize, usize), [from, to]: [usize; 2], nth: usize) -> Option<(Told, f32)>
```

The shape in a picture between two that were looked at, and how far apart the two sides are. None when the thing is in only one of them.

## Drawn::new

```rust
pub fn new(eyes: &'a mut dyn Eyes, out: &'a mut Writer, watch: &'a Watch, size: (usize, usize), every: bool) -> Self
```

Nothing has been looked at yet.

## Drawn::look

```rust
fn look(&mut self, nth: usize, first: bool) -> Result<()>
```

The model looks at one of the open pictures.

## Drawn::fill

```rust
fn fill(&mut self, from: usize, to: usize) -> Result<()>
```

Fills in everything between two that were looked at. Where that is not sure, the model looks at the one in the middle, and the next steps are shorter.

## Drawn::write

```rust
fn write(&mut self, from: usize) -> Result<()>
```

Brings the shapes to the edges of their pictures, keeps the edge still, and writes them down.

## Drawn::close

```rust
fn close(&mut self) -> Result<()>
```

The model looks at the last open picture, and everything up to it is written down.
