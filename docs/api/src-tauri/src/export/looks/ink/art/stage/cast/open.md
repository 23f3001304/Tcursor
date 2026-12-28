# src-tauri/src/export/looks/ink/art/stage/cast/open.rs

Cuts bodies open. The meshes are cut in `export/looks/solid/cut`.

## Blade

```rust
pub struct Blade {
    planes: Vec<Plane>,
    tone: Option<([f32; 3], f32)>,
}
```

What is taken away of everything that comes now, and the colour of what that opens.

## Blade::of

```rust
pub fn of(c: &Cut, l: &Live, on: &Place, around: Option<Blade>) -> Option<Blade>
```

The cut of a part. Without a place it keeps the one around it, and only its colour counts.

## Blade::cut

```rust
pub fn cut(&self, t: &Thing) -> [Option<Thing>; 2]
```

What is left of a thing, and the faces that were opened. They look nearly the same in any light, so that they read as one flat colour.

## Blade::way

```rust
pub fn way(&self) -> P3
```

The way in which the open faces look.

## laid

```rust
pub fn laid(things: &mut [Thing], all: &[(usize, P3)])
```

Of open faces that lie in each other the smaller one is put a hair in front, so that a chip shows in its board and both in their case.
