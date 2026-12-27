# src-tauri/src/edit/art/patch/mod.rs

A change of a graphic is a JSON object laid over an `Art`. This is the one way an `Art` is changed, so what is wrong is found here and said in words that a person or a model can act on.

The order in which a change is applied:

1. Unknown keys are refused. `full.json` holds every key a graphic may have. `tones` and `data` are not looked at, since their names are free.
2. `like` replaces the whole drawing with a ready-made one (`ready/graphics/mod.md`) or with one from the shelf (`shelf/look.md`). `svg`, a string with an SVG file, then replaces `size` and `parts` (`svg/mod.md`).
3. The other keys are laid over it: objects merge key by key, `null` puts a value back to its default, lists replace.
4. `parts` is applied (`within.md`): a list replaces all parts, an object changes parts by their id.
5. The result is read, tidied (`tidy.md`), rid of focus names that are gone (`focus.md`) and checked (`check/mod.md`).

The same keys are described for the AI in `ai/director/prompt/how/drawing.md`.

## full

```rust
fn full() -> &'static Value
```

`full.json`, an example with every top level key. It is only used to name unknown keys. A new field of `Art` must be added there, or changes that name it are refused.

## begun

```rust
fn begun(now: &Art, with: &Value) -> Result<Value, String>
```

The drawing that the rest of the change is laid over, as JSON.

## patched

```rust
pub fn patched(now: &Art, with: &Value) -> Result<Art, String>
```

The drawing with the change, or the reason it is refused. `now` is not changed.
