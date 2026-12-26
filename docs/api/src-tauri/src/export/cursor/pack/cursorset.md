# src-tauri/src/export/cursor/pack/cursorset.rs

Manages the per-type cursor sprite set for Enhanced export: decodes each cursor shape once at prep time (from the compile-time embedded built-in PNGs, or an imported pack's files via `pack::sprite_sources` - see `export/cursor/pack.rs`), looks up the active type per frame via the cursor type track, inverts RGB channels for dark themes so a single asset set serves both light and dark backgrounds, and drives the per-frame draw call. The drawing primitives live in `cursordraw`, `cursormorph` and `stamp`; this file is the sprite-management and call-site seam.

## SPRITES

```rust
const SPRITES: &[(CursorType, &[u8], (f32, f32))]
```

Compile-time table mapping each supported `CursorType` to its embedded PNG bytes and canvas-fraction hotspot `(x, y)`. Each row is `(type, include_bytes!(...), (hx, hy))`. Currently includes Arrow, Hand, IBeam, ResizeNs, ResizeEw, ResizeNwse, ResizeNesw, Move, and Busy. Adding a new cursor shape requires one new row here and a PNG asset in `assets/cursors/`. This is the built-in pack (`pack::DEFAULT_PACK_ID`) and also the per-kind fallback `pack::sprite_sources` uses for any kind an imported pack doesn't provide.

- *Why `include_bytes!`:* embeds all cursor PNGs in the compiled binary so the export path has no runtime file I/O dependency for the built-in sprites.
- *Why hotspot as canvas fraction:* authors define hotspots relative to the full canvas (before content-cropping); `ffio::decode_cursor` converts these to content-region fractions.
- *Why `pub(crate)` rather than private:* `pack.rs` (`sprite_sources`) and `pack_import.rs` (`collect_valid_sprites`) both iterate it - for the built-in fallback rows and to know every recognized cursor kind + its expected filename.

## CursorPrep

```rust
pub struct CursorPrep {
    pub set: HashMap<CursorType, CursorSprite>,
    pub track: CursorTrack,
    pub click_ms: Vec<u32>,
    pub recent: Trail,
    pub busy: Option<BusySpec>,
    pub busy_frames: Vec<CursorSprite>,
    pub glass: bool,
    pub masks: HashMap<CursorType, std::sync::Arc<crate::export::fx::fx_lens::LensMask>>,
    pub drags: Vec<crate::export::fx::fx_lens::DragSpan>,
}
```

Synthetic cursor state, built once by `prep` and updated each frame by `draw`.

- `set` - one decoded sprite per `CursorType`; missing kinds fall back to Arrow.
- `track` - which cursor type was active when.
- `click_ms` - sorted `Down` times, for the click bounce.
- `recent` - the pointer's last tenth of a second, for the motion streak (`trail.md`). It is history, so `FrameRenderer::reset_camera` clears it before a seek.
- `busy`, `busy_frames` - the pack's busy animation and its explicit frames, if any.

### CursorPrep::glass

True for a `material: "glass"` pack, resolved once because it reads `pack.json`. A glass pack draws through `cursormorph::draw_glass` at `fx_lens::SPRITE_ALPHA`.

### CursorPrep::masks

Each kind's lens silhouette; empty unless glass.

### CursorPrep::drags

Every left press paired with its release, for the cursor back's text-selection stretch. Built for any pack.

## draws_synthetic

```rust
pub fn draws_synthetic(cursor: &CursorSettings, os_cursor_in_video: bool) -> bool
```

Whether a synthetic cursor is drawn at all for these settings: `Enhanced` always, `System` only as the plain-OS stand-in for a video with no baked cursor (`CursorSettings::plain_os`), `Hidden` never.

*Why it is split out of `prep`:* `prep`'s remaining work decodes PNGs through `ffio`, which shells out to ffmpeg - so the gate itself would only be testable on a machine with ffmpeg installed. As a pure predicate it is covered exhaustively (`draws_synthetic_covers_every_style_and_bake_combination`) with no environment dependency.

*Why `os_cursor_in_video` is a parameter rather than read here:* it is RECORD-time truth, derived from the immutable `settings.json` snapshot by `settings::store::os_cursor_in_video`. It must never be inferred from `cursor.style`, which is the editable doc's value and is exactly what the user changes to trigger this path.

## prep

```rust
pub fn prep(cursor: &CursorSettings, events: &[MouseEvent], track: CursorTrack, dark: bool,
            os_cursor_in_video: bool) -> Option<CursorPrep>
```

Decodes all cursor sprites and assembles the `CursorPrep` for an export run. Sprite bytes come from `cursor.pack` via `pack::sprite_sources` (see `export/cursor/pack.rs`) - the built-in set for `pack == "default"`, or an imported pack folder falling back to the built-in sprite for any kind it doesn't provide.

### Inputs

- `cursor: &CursorSettings` - the user's cursor settings; the `draws_synthetic` gate is checked first, then `cursor.pack` selects the sprite source. *Why:* `Hidden` (and `System` on a video that already has the OS cursor baked in) returns `None` immediately, skipping all decode work.
- `os_cursor_in_video: bool` - whether the recorded video already contains a baked OS cursor. *Why:* it is what distinguishes the two meanings of `System` - "the cursor is already in the pixels, draw nothing" from "nothing is in the pixels, re-create it from the recorded path".
- `events: &[MouseEvent]` - the full mouse event log. *Why:* used only to extract `Down` timestamps into `click_ms` for the bounce animation.
- `track: CursorTrack` - the per-frame cursor type sequence from the recorder. *Why:* stored in `CursorPrep` for per-frame sprite lookup.
- `dark: bool` - whether the user's theme is dark. *Why:* cursor sprites are authored for a light background; on a dark background `CursorSprite::invert` is applied to each decoded sprite so the cursor remains visible.

### Returns

`Some(CursorPrep)` when `draws_synthetic` passes and the Arrow sprite decodes successfully. `None` in all other cases. Non-Arrow decode failures are silently skipped (the Arrow sprite covers them as a fallback); an Arrow failure means no cursor can be drawn at all.

### Implementation

1. Return `None` immediately if `!draws_synthetic(cursor, os_cursor_in_video)`.
2. Decode the `pack::sprite_sources(&cursor.pack)` rows in parallel with `decode_sprite`, calling `CursorSprite::invert` when the theme is dark and `pack::theme_inverts` allows it. Busy frames go the same way.
3. Verify `set.get(&CursorType::Arrow)` is `Some`; if not, return `None` (the universal fallback is required).
4. Extract `click_ms` from `events` filtered to `EventKind::Down`.
5. Return `Some(CursorPrep { set, track, ..., recent: Trail::default(), ... })`.

### Behaviors

- `prep_is_none_for_system_and_hidden_when_the_video_has_the_os_cursor` - returns `None` for `System` (with a baked cursor) and for `Hidden` (either way) without attempting any decode.
- `draws_synthetic_covers_every_style_and_bake_combination` - all six style x baked pairs. The row that changed is `System` + no baked cursor, which now draws instead of rendering nothing at all.

## posed

```rust
fn posed<'a>(set: &'a HashMap<CursorType, CursorSprite>, track: &CursorTrack,
             busy: Option<BusySpec>, frames: &'a [CursorSprite], ev_t: u32, out_t: u32)
             -> (Option<&'a CursorSprite>, BusyPose)
```

The sprite and transform for this frame: normally the type track's own sprite, still. For the **Busy** type on a v2 pack it is `busy_pose`'s answer - an explicit frame when the pack ships them (drawn untransformed), otherwise the single busy sprite plus a rotation or scale.

*Why OUTPUT time and not `ev_t`:* the animation belongs to the rendered timeline, so one instant always yields one pose. Deterministic per exported frame, and a paused preview shows exactly the frame for where the playhead sits rather than something that depends on how the user scrubbed there. The SPRITE choice still comes from `ev_t`, because the cursor-type track is a raw event stream.

*Why it takes the prep's fields separately* (like `sprite_for`, and for the same reason): the caller updates `cp.recent` while holding this sprite, which only works as disjoint field borrows.


## sprite_for

```rust
pub fn sprite_for<'a>(set: &'a HashMap<CursorType, CursorSprite>, track: &CursorTrack, ev_t: u32) -> Option<&'a CursorSprite>
```

Returns the sprite for the cursor type active at `ev_t`, falling back to Arrow if the specific type is absent from `set`.

### Inputs

- `set: &'a HashMap<CursorType, CursorSprite>` - the decoded sprite set. *Why passed separately from `CursorPrep`:* the caller holds other fields of the prep mutably.
- `track: &CursorTrack` - the cursor type sequence. 
- `ev_t: u32` - current frame event-time. *Why:* forwarded to `track.type_at` to determine which `CursorType` was active at this moment in the recording.

### Returns

`Some(&CursorSprite)` for the active type if present, or for `CursorType::Arrow` if not. `None` only when Arrow is also absent - this cannot happen in practice because `prep` verifies Arrow before returning `Some`.

### Behaviors

- `sprite_for_empty_track_falls_back_to_arrow` - on an empty `CursorTrack`, `type_at` returns Arrow, and the Arrow sprite is found in `set`.

## Shown

```rust
pub struct Shown<'a> { pub cur: FramePoint, pub cam: Camera, pub screen: &'a Panel, pub inset_w: f32, pub ev_t: u32, pub out_t: u32, pub tilt_deg: f32 }
```

What this frame shows: the cursor in base coordinates, the camera, the screen panel, the full inset width (the cursor size reference), both clocks and the motion lean.

## draw

```rust
pub fn draw(cp: &mut CursorPrep, out: &mut Canvas, s: Shown, c: &CursorSettings, plain_os: bool)
```

Stamps this frame's synthetic cursor onto `out`, clipped to the screen panel. Does nothing when `frame_placement` returns `None`.

1. A glass pack goes through `cursormorph::draw_glass` with `morph_at`'s angle plus the lean; its alpha is `SPRITE_ALPHA` times the panel's.
2. Otherwise the position is added to the trail, `posed` picks the sprite and busy pose, the lean is added to the pose angle, and `cursordraw::draw_cursor` stamps it.

In plain-OS mode (`System` over a video with no baked cursor) it draws the Arrow with no busy animation, lean, bounce or streak, because that is what a real pointer looks like. The mode is passed per frame, so switching style updates a warm preview at once. The busy animation runs on `out_t`, so one instant always gives one pose; the sprite choice and the bounce use `ev_t`, the clock the streams were recorded on.

## Place

```rust
pub struct Place { pub pos: (f32, f32), pub panel: f32, pub clip: Clip, pub alpha: f32 }
```

- `pos` - the hotspot's output position, projected through the camera.
- `panel` - `screen.rect.w / inset_w`, clamped to 0.1..1.0. A layout factor: zoom does not grow the cursor.
- `clip` - the screen panel projected into output pixels, clamped to the frame.
- `alpha` - the screen panel's alpha, so the cursor fades with it.

## frame_placement

```rust
pub fn frame_placement(cur: FramePoint, cam: Camera, ow: u32, oh: u32, screen: &Panel, inset_w: f32) -> Option<Place>
```

Where the cursor goes this frame. Shared with the captured-cursor path and the glass lens so all of them agree on position, scale and clip. `None` when the screen panel's alpha is 0.01 or less.
