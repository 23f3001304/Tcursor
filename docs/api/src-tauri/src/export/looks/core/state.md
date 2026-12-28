# src-tauri/src/export/looks/core/state.rs

What a story reads about one moment, and what it says back.

## Near

```rust
pub struct Near<'a> { pub look: &'a Look, pub len: f32 }
```

The block of a drawing that ends where this one begins, and how many seconds it lasts.

## Now

```rust
pub struct Now<'a> {
    pub c: Clock,
    pub open: (bool, bool),
    pub stays: bool,
    pub s: f32,
    pub o: Opts<'a>,
    pub win: P2,
    pub room: [f32; 4],
    pub corner: f32,
    pub pointer: P2,
    pub follow: P2,
    pub hits: &'a [Hit],
    pub clicks: &'a [Hit],
    pub rect: Option<[f32; 4]>,
    pub parts: &'a [[f32; 4]],
    pub words: &'a [Spoken],
    pub lines: [f32; 2],
    pub free: Option<&'a Words>,
    pub art: Option<&'a Art>,
    pub before: Option<Near<'a>>,
    pub next: Option<&'a Art>,
    pub films: Films<'a>,
    pub dt: f32,
}
```

`s` is the strength of the look. Places are in units from the window's top left. `free` is the recipe of a free text and `art` the drawing of a graphic, which can show the `films`. `dt` is how long a frame is, in seconds. `open` says at which end of the block there is nothing to come from or go to (`plan/live.md`). `lines` is the share of the height that captions take at the top and at the bottom during the block. `hits` are the few newest clicks and fade out; `clicks` are all clicks of the block so far, oldest first.

`before` is the drawing that parts of this one go on from and `next` the one that goes on with parts of this one (`plan/near.md`).

`stays`: its last picture is followed by a hard cut, so a drawing plays no exit of its own.

## Now::part

```rust
pub fn part(&self, w: f32, h: f32) -> [f32; 4]
```

The box the look is about, as left, top, right, bottom. The user's box if there is one, else a `w` by `h` box around `follow`, kept inside the window.

## Hit

```rust
pub struct Hit { pub at: P2, pub age: f32 }
```

A click: where, and how many seconds ago.

## Spoken

```rust
pub struct Spoken { pub text: String, pub from: f32, pub to: f32 }
```

One spoken word, timed in seconds from the start of the block.

## Card

```rust
pub struct Card { pub rect: [f32; 4], pub up: f32, pub corner: f32 }
```

A piece of the window that stands on its own, and how high it rises.

## Glass

```rust
pub struct Glass { pub at: P2, pub on: f32, pub size: f32 }
```

A lens or light spot: where it is, how much it shows and how large it is.

## State

```rust
pub struct State { .. }
```

What a story says about one moment. Its defaults change nothing, so a story sets only what it uses. `pose` moves the window, `stand` places a shape made of the whole picture, `card` is the pose of a lifted part, and `p`, `a`, `b` are free numbers for the look's shader. When `hits` is set it replaces the real clicks.

## Now::mid

```rust
pub fn mid(&self) -> P2
```

The middle of the window.
