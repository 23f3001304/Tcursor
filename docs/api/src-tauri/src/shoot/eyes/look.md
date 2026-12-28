# src-tauri/src/shoot/eyes/look.rs

Finds what a step names, and checks what the model says against the page.

## Found

```rust
pub struct Found { pub thing: Thing, pub at: Option<[f32; 2]> }
```

A thing, and the exact point on it when the picture led.

## CLOSER

```rust
const CLOSER: f32 = 0.4;
```

How much of the picture the second look takes in.

## point

```rust
fn point(stage: &mut dyn Stage, eyes: &mut dyn Eyes, what: &str) -> Result<Option<[f32; 2]>, String>
```

Asks the model for the place, and again with a cut-out around it for the exact point.

## fits

```rust
fn fits(t: &Thing, want: Want) -> bool
```

Whether a thing can be what a step wants.

## locate

```rust
pub fn locate(stage: &mut dyn Stage, eyes: &mut dyn Eyes, what: &str, want: Want, other: bool) -> Result<Found, String>
```

The thing a step names. One clear name is taken, the picture decides between equal ones and leads where there are no names. The error lists what is there. `other` leaves out the way that did not work.
