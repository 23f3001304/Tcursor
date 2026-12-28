# src-tauri/src/shoot/eyes/mod.rs

How things are found. The names on the page come first, the model on this computer second.

## Next

```rust
pub enum Next { Do(Step), Done }
```

What to do now: a step, or nothing more.

## Ask

```rust
pub struct Ask<'a> { pub show: &'a str, pub done: &'a [String], pub things: &'a [Thing] }
```

What the model is told when it plans: what to show, what was done, what is there.

## Eyes

```rust
pub trait Eyes: Send
```

A model that finds a thing in a picture and proposes the next step. It never decides what is allowed.

## Eyes::see

```rust
fn see(&self) -> bool
```

Whether there is a model.

## Eyes::find

```rust
fn find(&mut self, view: &View, what: &str) -> Result<Option<[f32; 2]>, String>
```

Where something is in the picture, from 0 to 1.

## Eyes::next

```rust
fn next(&mut self, view: &View, ask: &Ask) -> Result<Next, String>
```

The next step towards what is to be shown.

## Blind

```rust
pub struct Blind;
```

Stands in when there is no model. Only names are found then.

## NO_EYES

```rust
pub const NO_EYES: &str;
```

Said when a plan is wanted without a model.

## Blind::see

```rust
fn see(&self) -> bool
```

There is none.

## Blind::find

```rust
fn find(&mut self, _: &View, _: &str) -> Result<Option<[f32; 2]>, String>
```

Finds nothing.

## Blind::next

```rust
fn next(&mut self, _: &View, _: &Ask) -> Result<Next, String>
```

Says that there is no model.
