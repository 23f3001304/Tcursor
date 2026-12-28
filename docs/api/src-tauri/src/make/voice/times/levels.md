# src-tauri/src/make/voice/times/levels.rs

How loud a sentence is at each hundredth of a second.

## SLICE_MS

```rust
const SLICE_MS: u32 = 1000 / PER_SEC as u32;
```

The length of one slice.

## BELOW

```rust
const BELOW: f32 = 32.0;
```

How far under the loudest a slice still is speech, in dB.

## FAINTEST

```rust
const FAINTEST: f32 = -58.0;
```

What is under this is never speech, in dB.

## Levels

```rust
pub struct Levels {
    loud: Vec<bool>,
}
```

Which slices are speech.

## Levels::of

```rust
pub fn of(x: &[f32]) -> Self
```

Measures a sentence.

## Levels::span

```rust
pub fn span(&self) -> (u32, u32)
```

Where the first word begins and the last one ends.

## Levels::quiet_before

```rust
pub fn quiet_before(&self, from: u32, to: u32) -> u32
```

When the last sound before a moment ends.

## Levels::stretches

```rust
pub fn stretches(&self, gap: u32) -> Vec<(u32, u32)>
```

The stretches of sound between silences.
