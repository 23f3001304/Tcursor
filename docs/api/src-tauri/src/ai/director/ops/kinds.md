# src-tauri/src/ai/director/ops/kinds.rs

What a field of an op or of a tool may hold. The schema the AI is given and the check its answer goes through are both made from this, so they cannot say different things.

## Kind

A time, a number in a range, a whole number, yes or no, one of a list, words up to a length, several texts, a spot, several spots, a shift, a box, several boxes, several moments, an id, several ids, the settings of an effect, a colour (`Tone`), a small object with fields of its own (`Part`), a list of ops, the steps of a demo, or the main frames of a sketch.

## Field

A key, its kind, whether it must be there, and a sentence about it.

## OpSpec

The name of an op, what it does, and its fields.

## must

A field that must be there.

## may

A field that may be left out.

## list

The schema of a list.

## schema

The JSON schema of a kind, and of a whole op. An op carries its name in `do`. `change` takes the fields of any op, so its schema does not close the list.

## round

Three decimals, so that a limit such as 0.1 is not written as 0.10000000149.

## object

```rust
pub fn object(fields: &[Field]) -> Value
```

The schema of an object with these fields and no others. Also used for the tools themselves.
