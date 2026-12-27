# src-tauri/src/export/looks/catalog.rs

The list of all looks, their settings and the mixes. It is read once from the bundled `catalog.json`.

## Place

```rust
pub enum Place { Depth, Point, Click, Blur, Cut, Light, Words }
```

What part of the picture a look works on. Only one look per place is live at a time (`plan/live.rs`).

## PLACES

```rust
pub const PLACES: [Place; 7] = ..;
```

All places, in the order `live_at` returns the live looks.

## Kind

```rust
pub enum Kind { Pick, Amount, Colour, Words }
```

The sort of a setting: one of several choices, a number from 0 to 1, a colour or a text.

## Need

```rust
pub enum Need { Rect, Parts, Stills }
```

Something the user has to give a look on the timeline: a box, several boxes or still moments.

## Setting

```rust
pub struct Setting { pub key: String, pub name: String, pub kind: Kind, pub choices: Vec<Named>, pub to: Vec<f32>, pub first: LookValue, pub when: Option<When> }
```

One setting of a look. `first` is the value used until the user chooses. `to`, when given, holds the number the shader gets for each choice of a pick.

## MAX_WORDS

```rust
pub const MAX_WORDS: usize = 400;
```

The longest text a setting takes, in characters.

## Setting::takes

```rust
pub fn takes(&self, v: &LookValue) -> bool
```

Whether a saved value fits this setting. `Opts` ignores a value that does not fit and uses `first`.

## Entry

```rust
pub struct Entry { pub key: String, pub name: String, pub group: String, pub place: Place, pub behind: Option<Behind>, pub say: String, pub secs: f32, pub whole: bool, pub steady: bool, pub needs: Vec<Need>, pub set: Vec<Setting>, pub best: Option<f32> }
```

One look as the catalogue describes it.

## Behind

```rust
pub struct Behind { pub dark: f32, pub soft: f32 }
```

How dark and how soft a look makes the picture behind its words by itself, both 0 to 1. The sliders of a title begin there. `texts_tests.rs` checks the numbers against what the look really does.

## Entry::best_secs

```rust
pub fn best_secs(&self) -> f32
```

The second of a block of `secs` at which the look shows best. Without its own `best`, the share depends on the place.

## Mix

```rust
pub struct Mix { pub key: String, pub name: String, pub say: String, pub parts: Vec<MixPart> }
```

A named set of looks that are used together.

## catalog

```rust
pub fn catalog() -> &'static Catalog
```

The parsed catalogue. It panics if the bundled JSON is wrong, which would be a build mistake.

## entry

```rust
pub fn entry(key: &str) -> Option<&'static Entry>
```

The look with this key.

## mix

```rust
pub fn mix(key: &str) -> Option<&'static Mix>
```

The mix with this key.
