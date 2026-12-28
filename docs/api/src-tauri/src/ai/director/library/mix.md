# src-tauri/src/ai/director/library/mix.rs

Makes one drawing of a form, a layout, a treatment and a movement.

## MAIN

The id of the place in every layout that the form goes into.

## HEAD

The id of the headline in forms and layouts.

## part

```rust
fn part<'a>(of: &'a mut Value, id: &str) -> Option<&'a mut Value>
```

A part by its id, in the drawing or in its groups. What lies in a drawing within it is not its own.

## without

Takes a part of the drawing away, also out of its groups.

## fits

```rust
fn fits(form: &Entry, layout: &Entry) -> Result<(), String>
```

Whether the main place of the layout takes the form (`Takes` in `mod.md`). The message names what it takes instead.

## inner

```rust
fn inner(form: &Entry, layout: &Entry, all: &mut Value) -> Value
```

The form as it lies in a layout: without its own ground, style and camera, and with letters that fit the font of the layout. Its headline goes up into the headline of the layout (`said`), and the beats of `room` let the drawing fill what is free then. A form that `keeps` its headline stays whole. In a layout that takes `own` the headline of the layout goes instead.

## filled

```rust
fn filled(layout: &Entry, form: &Entry) -> Value
```

The layout with the form in its main place, as a part of kind `graphic` that is cut at its box. The form takes the shape of the box, because it is a page.

## over

```rust
fn over(art: &mut Value, change: &Value)
```

Lays a change over a drawing, part by part. What it says about a part that is not there is left out.

## dealt

```rust
fn dealt(art: &mut Value, each: &Value)
```

Lets the parts come one after the other, all in the way of a movement.

## aimed

```rust
fn aimed(art: &mut Value, form: Option<&&Entry>)
```

Points the camera of a movement at parts that are there. A movement speaks of `main` and `head`. In a form alone `main` is the part it carries, and a stop at something that is missing shows the whole page.

## mixed

```rust
pub fn mixed(of: &[&Entry]) -> Result<Value, String>
```

The mix, in any order of the entries. It needs a form or a layout, takes at most one of each kind, and refuses a movement that is a complete picture of its own. The treatment comes last, so that its paper and dust do not wait for the movement.
