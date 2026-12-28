# src-tauri/src/export/looks/ink/art/carry/mod.rs

Parts that go on from one drawing into the next, or out of the recorded window. The drawing before runs on for as long as something of it travels: once on an empty page to find out where its parts are, and once more to draw the ones that turn into others.

## Spots

```rust
pub type Spots = HashMap<String, Vec<Spot>>;
```

The places of the parts of a drawing by their ids, copy by copy.

## Only

```rust
pub enum Only<'a> { Where(Vec<&'a str>, RefCell<Spots>), Draw(&'a str, Vec<(usize, Spot)>) }
```

What is asked of a drawing of which only some parts matter: where they are, or one of them drawn with its copies in other places.

## Only::asks

```rust
pub fn asks(&self, id: &str) -> bool
```

Whether it is about this part.

## Before

```rust
pub struct Before<'a>
```

The drawing before as it goes on running, how the page lay under it, and the places of the parts that are taken over.

## Ties

```rust
pub struct Ties<'a> { pub kept: Vec<&'a str>, pub before: Option<Before<'a>>, pub window: Option<Spot>, pub home: bool, pub only: Option<&'a Only<'a>> }
```

What ties a drawing to its neighbours: the parts that stay to its end because the next drawing takes them, the drawing before, the recorded window, whether some of it turns into that again, and what is asked of it when it is run for another one. A drawing inside a drawing has none of it.

## Ties::stretched

```rust
pub fn stretched(&self, id: &str) -> bool
```

Whether that part of the old drawing can take any size.

## Ties::trip

```rust
pub fn trip(&self, p: &'a Part, l: &Live, moved: &Moved) -> Option<Trip<'a>>
```

The way that a copy of a part is on now. An object that is cut out of the window comes from the very place it has in there, and goes back to it.

## Ties::old

```rust
pub fn old(&self, pen: &mut Pen, id: &str, copies: Vec<(usize, Spot)>)
```

Draws copies of a part of the old drawing in the places where they are by now.

## Trip

```rust
pub struct Trip<'a> { pub from: Vec<(usize, Spot)>, pub far: f32, pub was: Option<&'a str> }
```

How far a part is between other places, at 0, and its own, at 1. `was` is the part of the old drawing it was, `None` for the window.

## holds

```rust
pub fn holds(p: &Part, is: &impl Fn(&str) -> bool) -> bool
```

Whether a part or something in its group is meant. What stands in a stage is not looked at.

## has

```rust
pub fn has(art: &Art, id: &str) -> bool
```

Whether a drawing has a part that another drawing can go on from: on its sheet or in a group there.

## carried

```rust
fn carried(m: &Option<Move>) -> Option<&Move>
```

A move when it carries something on.

## taken

```rust
fn taken<'a>(p: &'a Part, m: &'a Move) -> &'a str
```

The part that a move takes over: the one it names, or the one with the id of its own part.

## takes

```rust
pub fn takes(art: &Art) -> Vec<&str>
```

The ids of all parts of the drawing before that this one takes over, each once. The window is none of them.

## arrives

```rust
fn arrives(art: &Art) -> f32
```

When the last of them is in its place, in seconds, with room for everything that follows one after the other.

## gives_way

```rust
pub fn gives_way<'a>(n: &Now<'a>) -> Option<(&'a Art, f32)>
```

The drawing before while its ground is still seen, and how far the new ground has taken its place. That lasts as long as the journey, between 0.3 and 1 second.

## going_on

```rust
fn going_on<'a>(n: &Now<'a>) -> Option<Now<'a>>
```

The moment of the old drawing had it not ended: its time runs on past its length, so a movement does not stop when its part is taken.

## before

```rust
fn before<'a>(pen: &Pen, art: &Art, n: &Now<'a>, aside: f32) -> Option<Before<'a>>
```

Runs the old drawing on an empty page and notes the places. `None` when nothing is taken over or everything has arrived.

## ties

```rust
pub fn ties<'a>(pen: &Pen, art: &'a Art, n: &Now<'a>, aside: f32) -> Ties<'a>
```

All that ties a drawing to its neighbours at this moment.

## stretches

```rust
pub fn stretches(p: &Part) -> bool
```

Whether a part can take any size: boxes, whole ovals, pictures, charts, graphics and stages. Letters, signs, outlines, groups and single bodies only grow and shrink as a whole.

## Ties::old_part

```rust
fn old_part(&self, id: &str) -> Option<&'a Part>
```

The part of the old drawing with this name.

## Ties::alike

```rust
pub fn alike(&self, p: &Part, id: &str) -> bool
```

Whether the new part hides the old one where both are, so that the old one can fade on top of it. Of what is cut out that is only so for the same object at the same moment; one object melts into another.
