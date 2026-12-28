# src-tauri/src/export/looks/ink/art/part/due.rs

When each part comes and goes: the order of parts that follow one another, the copies of a part, and how far a part has come at one moment. The sheet and the stage both use it, so a part moves the same on paper and in a room.

## GROWS

```rust
pub const GROWS: f32 = 1.4;
```

The seconds in which bars grow and numbers count when the part does not come by `draw`.

## Stays

```rust
pub enum Stays { Leaves, Within, Whole }
```

Whether a part leaves at the end of its drawing, stays because the next one goes on with it (`Whole`), or stays because of something in its group (`Within`). Then the others in the group leave by themselves.

## Over

```rust
pub struct Over<'a> { pub come: Option<&'a Move>, pub go: Option<&'a Move>, pub late: f32, pub soon: f32, pub since: f32, pub stays: Stays, pub led: bool }
```

What a part takes over from the group around it: the handed ways, how much later it comes (`late`) and earlier it goes (`soon`), when the group set off, whether it stays at the end, and whether somebody else takes it from place to place (`led`).

## step

The `each` of a way, 0 without a way.

## queue

```rust
pub fn queue<'a>(parts: &'a [Part], over: Over<'a>) -> impl Iterator<Item = (&'a Part, Over<'a>)>
```

The parts of a list, each with its delays: the first comes first and leaves first.

## laid

```rust
pub fn laid(m: &Many, i: usize, n: usize, [_, _, w, h]: Frame) -> [f32; 2]
```

How far copy `i` stands from the first. A ring begins at the top and goes clockwise around the part's own place.

## rowed

```rust
pub fn rowed<'a>(m: &'a Many, rows: &'a [Row]) -> impl Iterator<Item = Option<&'a Row>> + 'a
```

The row of every copy, one after the other. Without rows there are `n` copies without one.

## copies

```rust
pub fn copies<'a>(p: &'a Part, l: &Live<'a>, over: Over<'a>, each: impl FnMut(&Live<'a>, Over<'a>, [f32; 2]))
```

Calls `each` once for a part without `many`, else once for each copy, with what the copy knows, its delays and its offset.

## lined

```rust
pub fn lined(p: &Part) -> bool
```

Whether a part has a line that can be drawn bit by bit: a line, a link, an icon that is not filled, or a box, oval or path with a `line` colour. A part without one fades in when it comes by `draw`.

## Due

```rust
pub struct Due<'a> { pub moved: Moved, pub live: Live<'a>, pub inner: Over<'a> }
```

How far a part has come, what its values know of that, and what its own parts take over.

## due

```rust
pub fn due<'a>(p: &'a Part, l: &Live<'a>, over: Over<'a>) -> Due<'a>
```

A group or stage without `many` hands a way with `each` on to its parts and does not move by it itself. A text hands it on to its words in the same way, but not `draw` or `type`, which are one movement. A part that the next drawing takes over does not leave, and neither does the group it is in; the others in that group take over its way out. What goes on from another drawing has grown and counted already.
