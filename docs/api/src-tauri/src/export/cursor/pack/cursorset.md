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
2. Decode the `pack::sprite_sources(&cursor.pack)` rows in parallel with `decode_sprite`, calling `CursorSprite::invert` when the theme is dark and `pack::theme_inverts` allows it. The pictures of the waiting state go the same way, but are read only when the track has a `Busy` sample: thirty of them take about as much memory as the other nine shapes together.
3. Verify `set.get(&CursorType::Arrow)` is `Some`; if not, return `None` (the universal fallback is required).
4. Extract `click_ms` from `events` filtered to `EventKind::Down`.
5. Return `Some(CursorPrep { set, track, ... })`.

### Behaviors

- `prep_is_none_for_system_and_hidden_when_the_video_has_the_os_cursor` - returns `None` for `System` (with a baked cursor) and for `Hidden` (either way) without attempting any decode.
- `draws_synthetic_covers_every_style_and_bake_combination` - all six style x baked pairs. The row that changed is `System` + no baked cursor, which now draws instead of rendering nothing at all.
- `the_waiting_pictures_are_read_only_for_a_take_that_waits` - no frames for a take that never waits, all thirty for one that does.
- `an_inverted_sprite_keeps_a_dark_shadow` - the white ring turns black, the shadow and the soft edge stay black.

## Shown

```rust
pub struct Shown<'a> { pub cur: FramePoint, pub cam: Camera, pub screen: &'a Panel, pub inset_w: f32, pub ev_t: u32, pub out_t: u32, pub tilt_deg: f32, pub trail: &'a Trail }
```

What this frame shows: the cursor in base coordinates, the camera, the screen panel, the full inset width (the cursor size reference), both clocks, the motion lean and the frame's trail.

## draw

```rust
pub fn draw(cp: &CursorPrep, out: &mut Canvas, s: Shown, c: &CursorSettings, plain_os: bool)
```

Stamps this frame's synthetic cursor onto `out`, clipped to the screen panel. Does nothing when `frame_placement` returns `None`.

1. A glass pack goes through `cursormorph::draw_glass` with `morph_at`'s angle plus the lean; its alpha is `SPRITE_ALPHA` times the panel's.
2. Otherwise `fx_lens::kind_morph` says which shape is on, which was before it and how far the change has come, and `face::shares` splits the opacity between the two. For each, `face::face` gives the picture and the busy pose, the lean is added to the angle, and `cursordraw::draw_cursor` stamps it with the streak from `s.trail`.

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
