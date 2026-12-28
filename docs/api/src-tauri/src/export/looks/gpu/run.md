# src-tauri/src/export/looks/gpu/run.rs

Runs the passes of a plan one after the other.

## Chain::run

```rust
pub fn run(&mut self, enc: &mut CommandEncoder, plan: &Plan, from: Sources, camera: &mut dyn FnMut(&mut CommandEncoder, &TextureView)) -> Arc<Reg>
```

Draws the frame and gives back the picture. The shapes of objects go through the same steps as the window (`shapes/carry.md`), and what is for one object alone is drawn first and then mixed with the picture as it was (`shapes/part.md`). `camera` lays the webcam on the picture when its turn comes.
