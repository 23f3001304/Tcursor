# src-tauri/src/events/remap.rs

Where a point on the display a take switched TO lands on the display the take STARTED on. It is the input half of mid-take display switching (`docs/superpowers/specs/2026-09-14-mid-take-source-switching-design.md`), and `events::follow` uses it to track a recorded window that moves or is resized.

A switch (`session::record::switch_display`) restarts the WGC capture on another monitor but keeps the encoder, so every later frame is fitted into the first display's canvas by `frame_scaler` / `frame_fit::letterbox`: aspect preserved, centred, black bars where the aspects differ. The input streams get no such treatment for free. The mouse, click and typing trackers record raw `WH_MOUSE_LL` desktop coordinates, and the export turns those into frame pixels by subtracting the take's ONE `ScreenInfo` origin (`export::coordmap::to_frame`). Left alone they would describe the second monitor's desktop rectangle against the first monitor's picture, so the drawn cursor, the click ripples and every auto-zoom anchor would land somewhere else entirely - typically a whole screen width away.

So the samples are mapped where the pixels are, at capture time (`events::follow::Follow`), and `events.json` keeps one screen and one `ScreenInfo`. Nothing downstream of the hook changes.

Integer arithmetic throughout, like `letterbox` itself, so a same-sized second display maps exactly - identity plus the origin shift - rather than accumulating a float rounding drift across a take.

## Remap

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Remap {
    from_origin: (i32, i32),
    from_size: (u32, u32),
    canvas_origin: (i32, i32),
    fit: (i32, i32, i32, i32),
}
```

The mapping in force while the pointer's source is not where the canvas is. `Copy`, so `Follow` can hold it inside the hook's sink without an allocation on the hot path.

- `from_origin` / `from_size` - the desktop origin and the size of the source now being captured. Sizes are floored at 1 so a target that reports zero cannot divide by zero. When the source is only one row or column bigger than the even canvas (`frame_fit::only_trims`), `from_size` is the canvas size, so nothing is rescaled.
- `canvas_origin` - the origin of the take's own `ScreenInfo`, the one written into `events.json`.
- `fit` - `letterbox(from_size, canvas_size)` as `(left, top, right, bottom)`: where the new display's picture actually sits inside that canvas. Computed once, at the switch, not per sample.

## Remap::for_switch

```rust
pub fn for_switch(
    new_origin: (i32, i32),
    new_size: (u32, u32),
    canvas_origin: (i32, i32),
    canvas_size: (u32, u32),
) -> Self
```

The mapping for a source at `new_origin` sized `new_size`, for a take whose canvas is at `canvas_origin` sized `canvas_size`. It fits the picture the way `letterbox` fits the pixels. Test: `an_odd_sized_window_keeps_every_pixel_where_it_was`.

*Why the canvas is passed rather than assumed:* a take can start on a monitor that is not the primary one, so its `ScreenInfo` origin is often non-zero (and negative for a monitor left of the primary). The result has to be in that display's absolute coordinates, because `to_frame` subtracts that origin.

## Remap::shifted

```rust
pub fn shifted(new_origin: (i32, i32), canvas_origin: (i32, i32)) -> Self
```

Only the origin moves, with no scaling. For the compatibility recorder, which crops a resized window instead of scaling it.

## Remap::apply

```rust
pub fn apply(&self, x: i32, y: i32) -> (i32, i32)
```

Maps one desktop point on the source to the desktop point on the canvas that shows the same pixel:

```
(x - from_origin.x) * fit_w / from_w + fit_x + canvas_origin.x
```

and the same for y. The result stays absolute, and the export subtracts the take's origin afterwards. Nothing is clamped: a point outside the source stays outside the picture, and `EventLog::load` turns a click there into a movement.

## axis

```rust
fn axis(v: i32, origin: i32, size: u32, fit: (i32, i32), canvas_origin: i32) -> i32
```

One axis of `apply`: the local offset on the source, scaled into the fit rect, then shifted by the rect's offset and the canvas origin. `i64` inside because `offset * fit_len` can overflow `i32`; the result saturates at the `i32` range. Division rounds down (`div_euclid`), so points left of or above the source do not fold onto the edge.

### Behaviors

- `a_same_size_display_is_the_identity_plus_the_origin_shift`: a 1920x1080 second monitor at `(1920, 0)` maps `(1920, 0)` to `(0, 0)`, with no scaling and no bars.
- `the_canvas_origin_is_carried_into_the_result`: with the canvas at `(-1920, 0)`, `(300, 200)` maps to `(-1620, 200)`.
- `a_smaller_sixteen_ten_display_is_scaled_and_barred`: a 1280x800 panel into a 1920x1080 canvas sits in `(96, 0, 1824, 1080)`.
- `a_point_off_the_new_display_stays_off_the_picture`: points left of, past and above the source stay outside the fit rect.
- `a_bigger_display_scales_down_with_no_bars`: a 3840x2160 monitor into 1920x1080 halves every coordinate.
