# src-tauri/src/export/render/composite.rs

The per-frame half of `FrameRenderer`: prepare the effects and layers, mask the screen pictures, and hand one `FrameIn` to the frame engine. The export loop (`pipeline/frame_loop.rs`) and the paused editor frame (`preview/compose.rs`) both draw through `render_at`.

## Shot

```rust
pub struct Shot<'a> {
    pub screen: &'a [u8],
    pub held: Option<&'a [u8]>,
    pub latched: Option<&'a [u8]>,
    pub webcam: Option<&'a [u8]>,
}
```

The decoded pictures of one frame, all NV12 and raw (no mask, no dissolve).

- `screen` - the current screen frame (`sw x sh`).
- `held` - the screen frame latched before the display switch this frame is inside (`FramePose::hold`, `FramePose::mix`). Read only while `pose.mix` is set.
- `latched` - the last frame of the outgoing clip of a clip dissolve. Read only while `pose.clip_mix` is set.
- `webcam` - the webcam frame at the size in `RenderMeta`, or `None`.

## Shot::of

```rust
pub fn of(screen: &'a [u8]) -> Shot<'a>
```

A shot with only the screen.

## veiled

```rust
fn veiled<'a>(buf: &'a mut Vec<u8>, src: &'a [u8], effects: &[EffectRegion], (sw, sh): (u32, u32), t: u32) -> &'a [u8]
```

`src` with the Blur and Pixelate regions live at output time `t` applied. With none live, or with an empty `src`, it returns `src` itself and copies nothing. Otherwise it copies into `buf` and runs `veil::apply_nv12` there.

*Why a copy:* the caller reuses decoded frames for later output frames and keeps raw copies for dissolves. Masking in place would blur a frame twice or carry one frame's mask into another.

## FrameRenderer::with_frame

```rust
pub(super) fn with_frame<T>(&mut self, pose: &FramePose, shot: Shot, before: bool, draw: impl FnOnce(&mut dyn FrameEngine, &FrameIn) -> Result<T>) -> Result<T>
```

Prepares one frame and hands the engine and the `FrameIn` to `draw`. `render_at` draws it; `hold` keeps it. `before` asks the looks for the picture a change-over leaves instead of the finished frame.

## FrameRenderer::render_at

```rust
pub fn render_at(&mut self, pose: &FramePose, shot: Shot, want: Pixels) -> Result<Rendered>
```

Composites one output frame.

### Inputs

- `pose` - from `step_camera`.
- `shot` - the decoded pictures.
- `want` - `Nv12` for video, `Bgra` for GIF and the preview.

### Returns

`Rendered`: bytes, or a GPU frame still on its way (`gpu/frame.md`).

### Implementation

1. `ready` plans the looks, `fx_passes` builds the effect passes (and the grade apart when there are looks), and `write_words` and `draw_pointer` repaint their layers if they changed.
2. The screen is masked at `pose.out_t`.
3. With `clip_mix` and `latched`, and no change-over (`pose.cut`, which already joins the two clips), the outgoing clip is masked at `clip_mix.prev_out_ms` and passed as `FrameIn::clip` with weight `alpha`, shown rect `scene.src`.
4. With `mix` and `held`, the held frame is masked at `mix.hold_ms` and passed as `FrameIn::span` with rect `mix.prev_src`.
5. The engine composites: background, screen (dissolves blended there), webcam, effect passes, words layer, pointer layer. With looks, `FrameIn::looks` carries the plan, the window effects, the grade and the stills.

*Why each picture is masked at its own instant:* a dissolve mixes pictures from different moments. Masking the mix with the masks of the current instant would show a frozen outgoing frame unmasked once its region had ended. `a_clip_dissolve_keeps_the_latched_frame_masked_after_the_region_ends` pins it.

*Why the masks go on the recording before compositing:* they are then part of the picture. The webcam and overlays are never under them, a zoom scales them with the content, and both engines receive the same masked buffer. A mask ignores the layout and camera: it sits on the recording's canvas.
