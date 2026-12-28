# src-tauri/src/shoot/page/thing.rs

What is on a page or in a window, in the few words the rest needs.

## Sort

```rust
pub enum Sort { Button, Link, Field, Check, Picture, Heading, Part, Words }
```

What kind of thing it is.

## Sort::say

```rust
pub fn say(self) -> &'static str
```

The kind as a word for people and models.

## Field

```rust
pub struct Field { pub sort: String, pub auto: String, pub called: String, pub holds: String }
```

What is known about a field: its kind, what browsers should fill in, all its names and what it holds.

## Form

```rust
pub struct Form { pub secret: bool, pub mail: bool, pub button: String }
```

The form a thing stands in: whether it asks for something private or for an address, and its button.

## Thing

```rust
pub struct Thing { pub id: u32, pub name: String, pub sort: Sort, pub at: [f32; 4], pub leads: String, pub field: Option<Field>, pub form: Option<Form>, pub sends: bool, pub pointer: String }
```

One thing with its name, its box in points of the picture, where it leads and the shape of the pointer on it.

## Thing::middle

```rust
pub fn middle(&self) -> [f32; 2]
```

The middle of its box.

## Thing::holds

```rust
pub fn holds(&self, [px, py]: [f32; 2]) -> bool
```

Whether a point lies in its box.

## Thing::shown

```rust
pub fn shown(&self, [w, h]: [f32; 2]) -> f32
```

How much of it lies in the picture, from 0 to 1.

## Thing::usable

```rust
pub fn usable(&self) -> bool
```

Whether somebody can press it or type into it.
