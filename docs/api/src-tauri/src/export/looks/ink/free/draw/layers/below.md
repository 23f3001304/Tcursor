# src-tauri/src/export/looks/ink/free/draw/layers/below.rs

The layers of a group of letters, drawn lowest first for all of them: shadow, glow, depth, rim, face, shine.

## WHITE

```rust
const WHITE: Rgb = hex(0xffffff);
```

The colour of the shine.

## DEEP

```rust
const DEEP: f32 = 0.5;
```

Depth of thick letters for a setting of 1, as a share of the letter height.

## GLOW

```rust
const GLOW: [(f32, f32); 2] = [(0.17, 0.6), (0.06, 0.8)];
```

The two glow passes as reach and strength.

## sharp

```rust
fn sharp(r: &Ready) -> f32
```

How sharp a letter is. A blurred one has no rim and no shine.

## Brush::whole

```rust
pub fn whole(&self, pen: &mut Pen, all: &[&Ready])
```

Draws all layers for these letters. There is no letter shadow when the text has a plate of the kind all, line or word.

## Brush::first

```rust
fn first(&self, r: &Ready) -> Rgb
```

The lightest of the letter's colours, from which shadow, glow and rim are taken.

## Brush::shadow

```rust
fn shadow(&self, pen: &mut Pen, r: &Ready)
```

A soft shadow below.

## Brush::glow

```rust
fn glow(&self, pen: &mut Pen, r: &Ready, (far, much): (f32, f32))
```

One glow pass around.

## Brush::deep

```rust
fn deep(&self, pen: &mut Pen, r: &Ready)
```

Thickness: the letter drawn again and again, each copy farther back and darker.

## Brush::rim

```rust
fn rim(&self, pen: &mut Pen, r: &Ready)
```

A border around the letter. Hollow letters have none.

## Brush::shine

```rust
fn shine(&self, pen: &mut Pen, r: &Ready)
```

A band of light that crosses the whole text about every 3.2 s.
