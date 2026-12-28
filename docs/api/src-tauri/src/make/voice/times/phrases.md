# src-tauri/src/make/voice/times/phrases.rs

Finding the words when nobody says when they are: the text is laid over the stretches of sound between the pauses.

## PAUSE_MS

```rust
const PAUSE_MS: u32 = 130;
```

The shortest silence that is a pause.

## ODD_PAUSE

```rust
const ODD_PAUSE: f32 = 0.8;
```

What a pause without a comma costs.

## RUN_OVER

```rust
const RUN_OVER: f32 = 0.05;
```

What a comma without a pause costs.

## phrases

```rust
pub fn phrases(words: &[Token], sound: &Levels) -> Vec<Option<u32>>
```

Which words begin after a pause, and when. Of all ways to lay the words over the sound it takes the one in which every stretch lasts about as long as its words need.
