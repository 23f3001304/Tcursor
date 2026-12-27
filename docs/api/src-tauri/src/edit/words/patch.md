# src-tauri/src/edit/words/patch.rs

Lays a change over a free text. `unknown` and `lay` are shared with written effects.

## unknown

```rust
pub(crate) fn unknown(with: &Value, known: &Value, way: &str) -> Option<String>
```

The first key in `with` that `known` does not have, as a message with its path and the keys allowed there. List items are compared with the first item of the known list. A key `*` in the known object stands for any name, as for `joints`.

## lay

```rust
pub(crate) fn lay(on: &mut Value, with: &Value)
```

Objects merge key by key, `null` removes the key, everything else, lists too, replaces.

## patched

```rust
pub fn patched(words: &Words, with: &Value) -> Result<Words, String>
```

The text with the change applied, its formulas checked and its numbers bounded. In order: unknown keys are refused; `like` resets to a ready-made text; `style` and `motion` take the place of the earlier ones (see `mod.md`), a motion with its shapes (`marks`) too; the rest of the change is laid over that, so it wins over what a recipe brings. An unknown recipe key gives an error that lists the keys there are.
