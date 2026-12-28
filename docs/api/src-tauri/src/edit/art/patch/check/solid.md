# src-tauri/src/edit/art/patch/check/solid.rs

What a stage and a model can take.

## DEEP

```rust
const DEEP: u8 = 4;
```

How deep drawings lie in drawings at most, so that the look into them ends.

## paper

```rust
pub fn paper(p: &Part, deep: u8) -> Option<String>
```

The first part that cannot stand in a stage: a chart, a link, patterned paper or another stage. It looks into drawings from the shelf too, and then names both: the picture and the part in it. A stage in such a drawing is fine, its things stand in the outer one. `deep` is 0 for the parts of the stage itself.

## space

```rust
pub fn space(sheet: &Sheet, p: &Part) -> Result<(), String>
```

Whether everything exists that the space around a part speaks of: the colours of a cut and a pin, the stage of a pin, the way of a stream, and what the eye looks at.

## brought

```rust
pub fn brought(asset: &str) -> Result<(), String>
```

Whether a name that begins with `@` stands for something: a moment of the recording or a photo that comes with TCursor. The error lists what there is.

## figure

```rust
pub fn figure(p: &Part) -> Result<(), String>
```

For a picture with `act` or `joints`: its asset must have a movement whose name holds `act`, without the spaces around it, and a part of each joint's name. An asset that does not exist passes.
