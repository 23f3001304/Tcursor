# src-tauri/src/export/cursor/draw/mod.rs

The DRAWING half of `export/cursor`: given a point and a cursor type, put the pixels on the frame. The other half - what a cursor pack is and where its sprites come from - is `cursor/pack.rs` and the `cursor/pack/` folder beside it. This file is the module list only; every symbol lives on the pages below.

## busy

Submodule (`cursor/draw/busy.rs`). Pack format v2's animated busy cursor: pure math turning an output-clock timestamp into "which frame, rotated how far, scaled how much". Key items: `BusyAnim` (spin/flip/pulse), `BusySpec` (a pack's declared animation plus its explicit frame count), `BusyPose`, `busy_pose` - full per-symbol docs in `cursor/draw/busy.md`. Mirrored in TS by `src/editor/stage/cursorBusy.ts`.

## captured

Submodule (`cursor/draw/captured.rs`). The REAL OS cursor, composited from the layer the recorder captured (`events::track::cursorlayer`) - what "System" means on any recording made since screen capture went cursor-free. Draws the actual recorded bitmap at the raw recorded point, with none of the Enhanced polish. Key items: `draws_captured` (the single gate that picks captured over synthetic), `CapturedCursors`, `CapturedCursors::load`, `CapturedCursors::sprite_at`, `CapturedCursors::draw` - full per-symbol docs in `cursor/draw/captured.md`.

## cursordraw

Submodule (`cursor/draw/cursordraw.rs`). Click bounce, cursor size, and the stamps of the streak and the sprite. Key items: `bounce_scale`, `cursor_px`, `Look`, `draw_cursor` (`cursordraw.md`).

## cursormorph

Submodule (`cursor/draw/cursormorph.rs`). Cross-fading one cursor STATE into the next, for a `material: "glass"` pack only - the arrow does not cut to the I-beam, it dissolves through a moving box between the two poses. Key items: `morph_box`, `MorphState` - full per-symbol docs in `cursor/draw/cursormorph.md`.

## face

Submodule (`cursor/draw/face.rs`). The picture of a shape at one instant, and the short hand-over from one shape to the next. Key items: `Face`, `face`, `Share`, `shares` (`face.md`).

## sprite

Submodule (`cursor/draw/sprite.rs`). The decoded sprite and its filtered sampling: `Art`, `CursorSprite`, `decode_sprite` (`sprite.md`).

## stamp

Submodule (`cursor/draw/stamp.rs`). The sprite copies of one frame and their rasterizer: `Clip`, `Stamp`, `Canvas` (`stamp.md`).

## trail

Submodule (`cursor/draw/trail.rs`). The pointer's last tenth of a second and its motion streak: `TRAIL_MS`, `Trail` (`trail.md`).

## tilt

Submodule (`cursor/draw/tilt.rs`). The motion lean: a low-pass on the drawn cursor's velocity feeding a lightly under-damped spring, on a fixed 1 ms substep grid so a 30 fps export matches a 60 fps one. Key items: `REF_W`, `MAX_DEG`, `Tilt`, `Tilt::step`, `target_deg`, `max_deg`, `ref_scale` - full per-symbol docs in `cursor/draw/tilt.md`. Mirrored in TS by `src/editor/stage/cursorTilt.ts`, pinned against the same five instants.
