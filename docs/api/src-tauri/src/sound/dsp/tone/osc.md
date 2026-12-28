# src-tauri/src/sound/dsp/tone/osc.rs

Waves that run on. Saw, pulse and triangle have their corners rounded (polyBLEP), so high notes do not whistle.

## sine

```rust
pub fn sine(turns: f32) -> f32
```

The height of a sine after so many turns.

## hz

```rust
pub fn hz(note: f32) -> f32
```

The pitch of a note, 69 being the A at 440 Hz.

## cents

```rust
pub fn cents(c: f32) -> f32
```

The factor of so many hundredths of a half tone.

## blep

```rust
fn blep(t: f32, step: f32) -> f32
```

The rounding beside a jump.

## Osc

```rust
pub struct Osc {
    at: f32,
    step: f32,
}
```

One wave and where it stands.

## Osc::new

```rust
pub fn new(hz: f32, from: f32) -> Self
```

At a pitch, starting anywhere in its turn.

## Osc::tune

```rust
pub fn tune(&mut self, hz: f32)
```

Another pitch from now on.

## Osc::go

```rust
fn go(&mut self) -> f32
```

One sample further.

## Osc::sine

```rust
pub fn sine(&mut self) -> f32
```

The next sample of a sine.

## Osc::pushed

```rust
pub fn pushed(&mut self, push: f32) -> f32
```

A sine that is pushed by another wave, for bells and electric pianos.

## Osc::saw

```rust
pub fn saw(&mut self) -> f32
```

The next sample of a saw.

## Osc::pulse

```rust
pub fn pulse(&mut self, width: f32) -> f32
```

The next sample of a pulse of this width.

## Osc::triangle

```rust
pub fn triangle(&mut self) -> f32
```

The next sample of a triangle.
