# src-tauri/src/settings/light.rs

How bright the recorded window and the webcam are. The background has `background.dim`, words have their own `light`, and the whole picture has `grade.exposure`.

## LightSettings

```rust
pub struct LightSettings { pub window: f32, pub camera: f32 }
```

1 as they were recorded, 0 black, 2 twice as bright. Every colour is multiplied and stops at white, in the export (`composite.wgsl`) and on the stage (a canvas filter) alike.

## LightSettings::both

```rust
pub fn both(&self) -> [f32; 2]
```

The two numbers as the renderer takes them, within 0 to 2.
