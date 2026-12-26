# src-tauri/src/export/fx/mask/veil.rs

The pixel half of the privacy path: blurs or pixelates rounded rectangles of a decoded NV12 screen frame, in place. It runs on the CPU, once for each screen layer of an output frame that has a live mask (the current frame and, inside a dissolve, the latched or held one), on the recording itself and before the compositor sees it (`render/composite.rs`). The masks come from `privacy::privacy_at` in source pixels, so nothing here knows about layouts, cameras or the output size. See `privacy.md` for why the masks are applied to the recording rather than to the finished frame.

**One implementation, not two.** The old effects-pass blur existed twice, as a shader and as a CPU fallback, and the two were documented approximations of each other. This file is the only code that blurs or pixelates a recording: the GPU compositor and the CPU compositor both receive the buffer it has already changed.

**Two planes, one geometry.** NV12 holds luma (`Y`) at full resolution, one byte per pixel, followed by the chroma plane at half resolution in both directions with `U` and `V` interleaved. A blur that only touched luma would leave the colour of every stroke behind as a faint fringe, so both planes are processed, from the same mask, in source pixels: a chroma sample `(x, y)` is placed at the centre of the two-by-two block of source pixels it covers, the point `((x + 0.5) * 2, (y + 0.5) * 2)`, and the radius or cell size is halved for it. `Plane::scale` (1 for luma, 2 for chroma) carries that difference and nothing else does.

**The blur is three passes of a box blur** (each pass horizontal, then vertical) of radius `r`, which is a Gaussian in effect: the same variance as a Gaussian of sigma `sqrt(((2r + 1)^2 - 1) / 4)`, which is what the preview's `blurSigmaFor` computes. It runs on a copy of the working window downsampled by `f = max(1, r / 4)` with radius `r / f`, and is read back with bilinear sampling. That gives the same look at a cost that stays roughly flat as the radius grows.

**The pixelate takes each cell's true average**, not a sample of it, with the cells anchored at the mask's top-left corner. Every pixel is attributed to a cell by the one function the write pass also uses, so a masked pixel can never read an empty cell.

**The soft edge is OUTWARD.** Coverage is 1 on and inside the rounded rect and falls linearly to 0 over one `feather_px` OUTSIDE it (`clamp(1 - sd / feather_px, 0, 1)`), so every pixel of the rect is fully covered and nothing inside it stays sharp. That differs from a Highlight's edge (`maskdraw::cov`), which is centred on the outline with 0.5 there: a highlight only dims, but a redaction that left a band just inside its own rect half-covered would leave that band half readable.

**Masks apply in order, each on the plane as the previous one left it.** The old effects pass snapshotted the frame once and had every mask read the snapshot. Here a later mask that overlaps an earlier one works on the earlier one's result, so overlapping masks compound.

## apply_nv12

```rust
pub fn apply_nv12(buf: &mut [u8], sw: u32, sh: u32, masks: &[PrivacyMask])
```

Applies every mask in `masks` to the NV12 frame `buf`, in place.

### Inputs

- `buf` - the frame: `sw * sh` luma bytes, then `(sw / 2) * (sh / 2)` interleaved `U V` pairs. `FrameRenderer` guarantees even dimensions (`meta::even_screen`), which is what makes the half-resolution plane an exact half.
- `sw`, `sh` - the frame's size in pixels.
- `masks` - `privacy::privacy_at`'s list, already in layer order.

### Returns

`()`. An empty `masks`, or a `buf` shorter than `sw * sh * 3 / 2`, returns at once without touching anything: a truncated frame is left alone rather than indexed out of range.

### Implementation

1. Split `buf` into the luma slice and the chroma slice.
2. For each mask, build the two `Plane` views (luma: `ch` 1, `scale` 1; chroma: half size, `ch` 2, `scale` 2) and run `pixelate` or `blur` on each, luma first.

### Behaviors

- `a_blur_flattens_one_pixel_stripes_to_their_mean` - 16/235 stripes of one pixel each inside an 8 px blur come out as the mean, 126, throughout the interior of the rect (within 1), so no stroke survives.
- `a_wide_blur_still_flattens_stripes` - the same at a 30 px radius, which runs on the downsampled grid.
- `a_wide_blur_is_smooth_not_blocky` - a slow ramp through a 30 px blur, probed along the mask's left part, stays within 2 of the ramp and rises by 0 to 2 between neighbouring pixels, so the downsample leaves no blocks.
- `the_whole_rect_is_covered_up_to_its_edge` - with an 8 px feather, the four columns just inside each of the rect's left and right edges (x 40 to 43 and 156 to 159) are flattened to 126 (within 1), so the soft edge does not reach inside the rect; and a mask whose rect starts at the frame's corner leaves no stripe at the frame edge (neighbouring pixels in x 0 to 6 differ by at most 3).
- `nothing_beyond_the_soft_edge_changes` - luma and chroma samples one feather or more outside the rect (probed 2.5 px out for a 2 px feather; chroma 3 px out) are byte for byte the input.
- `a_blur_flattens_the_chroma_plane_too` - alternating `U` values 60 and 200 come out at 130 (within 1) and `V` stays 128: the colour fringes go.
- `pixelate_fills_each_cell_with_its_average_not_a_sample` - an 8 px cell of a one-pixel checker of 16 and 235 comes out 126, the average, in every pixel.
- `pixel_cells_start_at_the_masks_corner` - with the rect at x 43 and a 10 px cell, a ramp through the mask steps at x 53, 63 and so on, and each cell holds its own average.
- `a_zero_amount_blur_is_a_byte_identical_no_op` - a mask with `amount_px` 0 leaves the whole buffer, both planes, exactly as it was.
- `a_pixel_is_never_averaged_over_an_empty_cell` - a 1920 px wide frame with a uniform chroma of `[100, 150]` and a one-pixel-cell pixelate whose left edge is `(987 / 1920) * 1920`, which is 987.00006 in f32 (the kind of position a real rect fraction times a width gives). That puts each chroma sample's centre within 0.00003 of a cell boundary, the place where two float expressions for "which cell" can disagree. Every chroma sample in the mask (cx 480 to 709, cy 10 to 39) still comes out `[100, 150]`: no cell was left empty, which used to write a zero chroma sample, a green line.
- `src-tauri/tests/privacy_masks.rs` renders real frames from FFmpeg-generated takes and skips when `ffmpeg` is not on `PATH`. `a_privacy_blur_flattens_the_recording_and_leaves_the_webcam_alone` renders a frame through `render_preview` at `PreviewAt::Clip(1000)` from a take with two-pixel stripes and a red webcam bubble, and checks two things: a whole-frame blur takes the stripes' contrast at the centre from more than 150 to under 12, and no interior pixel of the red webcam bubble changes. `a_clip_dissolve_keeps_the_latched_frame_masked_after_the_region_ends` is the per-layer instant (see `composite.md`): a take that is striped until 1.5 s and flat grey after it, cut into a clip of 0 to 1000 ms and a clip from 1500 ms with a 400 ms dissolve. At output 1200 ms, inside the dissolve, the frame still shows the first clip's striped last frame (contrast above 40); with a whole-frame Blur that ended at 1000 ms (no fade in, 100 ms fade out) it is blurred (contrast under 12), because the frozen frame comes from inside the blurred range. It checks both the paused preview (`PreviewAt::Out(1200)`) and a real export decoded at 1.2 s.

### Used by

- `src-tauri/src/export/render/composite.rs` (`veiled`, called by `FrameRenderer::render_at`) - on a copy of each screen layer, before the blends and the engine draws them.

## Plane

```rust
struct Plane<'a> { px: &'a mut [u8], w: usize, h: usize, ch: usize, scale: f32 }
```

One plane of the frame as `blur` and `pixelate` see it: its bytes, its size in samples, the channels interleaved per sample (1 for luma, 2 for chroma) and `scale`, how many SOURCE pixels one sample spans along each axis (1 for luma, 2 for chroma). Everything that arrives from a `PrivacyMask` is in source pixels, so it is divided by `scale` on the way in (`amount_px / scale`) and multiplied by it on the way out (`Cover::at`).

## Span

```rust
type Span = [usize; 4];
```

A rectangle of plane samples, `[x0, y0, x1, y1]`, half open. Used for the samples a mask may change (`span`) and for the working window a blur reads (`blur`).

## Tap

```rust
type Tap = (usize, usize, f32);
```

A bilinear read position on a downsampled grid: the lower cell, the upper cell and the weight of the upper one. Built by `tap`.

## Cover

```rust
struct Cover { m: PrivacyMask, scale: f32, inner: [f32; 4] }
```

The mask's coverage at one plane sample: 1 on and inside the rounded rect, 0 one feather outside it, a linear ramp between. It carries no fade - the strength went into `amount_px` already - so it is the geometry only.

### Cover::new

```rust
fn new(m: &PrivacyMask, scale: f32) -> Cover
```

Copies the mask and precomputes `inner`: the rect shrunk on every side by `r + 1`. A sample centre strictly inside `inner` is more than the corner radius plus a pixel from every edge, so it is inside the rounded rect, where the coverage is exactly 1, and `at` can answer without the distance maths for the great majority of a large mask.

### Cover::at

```rust
fn at(&self, x: usize, y: usize) -> f32
```

Coverage of the plane sample `(x, y)`. It maps the sample's centre into source pixels, `((x + 0.5) * scale, (y + 0.5) * scale)`, returns 1.0 inside `inner`, and otherwise `clamp(1 - rrect_sd(sx, sy, mn, mx, r) / max(feather_px, 1), 0, 1)`. The signed distance is negative or zero on and inside the outline, so coverage is 1 there, and it reaches 0 at a distance of one feather outside. The edge is therefore OUTWARD: the rect's outline is where coverage STARTS to fall, not where it is 0.5, so the whole rect is covered.

*Why not the Highlight's formula.* `maskdraw::cov` computes `clamp(0.5 - sd / feather, 0, 1)`, centred on the outline, which is right for a dim but would leave the band of `feather_px / 2` just inside the rect of a blur only half covered, half of the sharp picture showing through. `the_whole_rect_is_covered_up_to_its_edge` pins the difference.

*Why the sample centre:* it is what puts a chroma sample's coverage at the middle of the two by two luma pixels it colours, so the luma and the chroma edges agree.

## span

```rust
fn span(m: &PrivacyMask, p: &Plane) -> Span
```

The samples of plane `p` that mask `m` can change: the rect grown by `max(feather_px, 1) + 1` source pixels on every side (the soft edge lies wholly outside the rect and reaches a full feather beyond it, and the extra pixel is margin for the sample-centre rounding), divided by `p.scale`, rounded outward and clamped to the plane. Empty when the mask lies wholly off the plane, which `blur` and `pixelate` check.

## rows

```rust
fn rows<'a>(p: &'a mut Plane, s: Span) -> impl IndexedParallelIterator<Item = (usize, &'a mut [u8])>
```

The rows of a span with their row numbers, spread over the processor's cores. `blur`, `shrink` and `pixelate` all work row by row this way: a blur over a 1200x600 part of a 1440p recording went from 8.5 ms to 1.8 ms a frame, and a pixelated one from 6.5 ms to 0.6 ms.

## blend

```rust
fn blend(px: &mut u8, v: f32, k: f32)
```

Mixes the new value `v` into one byte at coverage `k`. At `k >= 1` it writes `v` directly (rounded); below, it is the linear mix `px + (v - px) * k`, rounded. Bytes only, no clamping needed: `v` is a mean of bytes.

## tap

```rust
fn tap(off: usize, f: usize, n: usize) -> Tap
```

The bilinear read position for the sample `off` (counted in full-resolution samples from the working window's corner) on a grid downsampled by `f` and holding `n` cells. `(off + 0.5) / f - 0.5` puts each grid value at its cell's centre, clamped to `[0, n - 1]`; the result is the two neighbouring cells and the weight of the upper one.

## blur

```rust
fn blur(p: &mut Plane, m: &PrivacyMask)
```

Blurs one plane inside the mask.

1. `r = round(amount_px / scale)`, the box radius in this plane's samples. Chroma gets half of luma's. If `r` is 0, or `span` is empty, nothing is touched: a blur under half a sample is the identity, so the first part of a fade-in changes nothing on luma, and on chroma, which has half the radius, nothing until the amount reaches a whole pixel.
2. The downsample factor `f = max(1, r / 4)` (integer division) and the box radius on the downsampled grid `rd = max(1, round(r / f))`, so `rd * f` stays about `r`.
3. The working window is the span grown by `reach = 3 * r + f` on every side, clamped to the plane. Three box passes of radius `r` each pull samples from up to `r` away, so a span sample depends on samples up to `3r` away, and the extra `f` covers the grid's rounding. *Why a window and not just the span:* the blur at the mask's edge must be a blur of the picture around it, not of a copy cropped at the edge.
4. `shrink` averages the window down to the grid, in floats.
5. Three times: `box_pass` horizontally from `a` into `b`, then vertically from `b` back into `a`, both with radius `rd`.
6. For every sample of the span, `Cover::at` gives the coverage; where it is above 0 the blurred value is read from the grid with bilinear `tap`s (the column taps once per call, the row taps once per row) and `blend`ed into the plane.

*Why three passes:* three box passes approximate a Gaussian, which is the kernel the preview draws and the look a blur is expected to have; `a_wide_blur_is_smooth_not_blocky` checks that the downsampled version leaves no blocks. *Why the grid:* a box blur costs the same at any radius because it uses running sums, but the window it reads grows with the radius (about `6r` samples wider than the mask, 180 at `r = 30`). Running the passes on a grid `f` times coarser in each direction touches `f * f` times fewer samples, which is what keeps the cost roughly flat.

## shrink

```rust
fn shrink(p: &Plane, [x0, y0, x1, y1]: Span, f: usize, lw: usize, lh: usize) -> Vec<f32>
```

Averages the window `[x0, y0, x1, y1]` of plane `p` down by `f` into an `lw` by `lh` grid of floats, `ch` interleaved channels per cell. Each cell is the mean of its `f` by `f` samples; the last row and column of cells can be partial and divide by the count they actually hold (`min(f, samples left)` on each axis), so an edge cell is not darkened by samples that are not there.

## box_pass

```rust
fn box_pass(src: &[f32], dst: &mut [f32], w: usize, h: usize, ch: usize, r: usize, vertical: bool)
```

One box blur of radius `r` along every row (`vertical == false`) or every column (`vertical == true`) of a `w` by `h` grid with `ch` interleaved channels, from `src` into `dst`. A running sum, so the cost is per sample and not per radius. **The window is truncated at the ends and divided by the count it actually holds** (edge-normalised), so at the edge of the working window - which is the frame's own edge whenever the window was clamped there - the value is the mean of the samples that exist, not a mean with black or a copy of the edge mixed in. The preview stands in for this with a stretched-edge margin (`privacyLayer.md`).

## pixelate

```rust
fn pixelate(p: &mut Plane, m: &PrivacyMask)
```

Pixelates one plane inside the mask.

1. `cell = max(1, amount_px / scale)`, a float: the cell is not rounded to whole samples, so grid lines land at fractional positions and each sample joins the cell its centre falls in.
2. The grid lines are at `anchor + i * cell` with `anchor = mn / scale`, the mask's top-left corner. *Why the corner and not the frame's origin:* a grid fixed to the frame makes the cells crawl under the rectangle while it is dragged. And because this runs in source pixels, before any zoom, the cells are part of the picture and stay locked to the content when the camera moves.
3. A sample belongs to the cell its CENTRE falls in: `idx(v) = floor((v + 0.5 - anchor) / cell)`. That one function decides the cell of a sample in BOTH passes below.
4. The cells the span touches form a grid of `ni` by `nj`, from `idx` of the span's first sample to `idx` of its last. The pixel range that is averaged is the span widened to the outer edges of the first and last cells (`edge(i) = ceil(anchor + i * cell - 0.5)`, clamped to the plane), and never narrower than the span, so it covers every masked pixel and the parts of the boundary cells outside the span.
5. Every pixel of that range is attributed to a cell with `idx`, added to that cell's sum and counted in that cell's own tally; a pixel whose cell index falls outside the grid is skipped. Each cell's average is the sum over its tally, taken over ALL of its samples, including any outside the span, clamped to the plane, so a cell straddling the mask's edge has the colour it would have inside a larger mask and only the coverage decides how much of it shows.
6. For every sample of the span, `Cover::at` gives the coverage and, where above 0, the average of the cell `idx` puts that sample in is `blend`ed in.

*Why the average and not a sample:* the old paths read one sample per cell, its centre, so a stroke through that sample survived at full contrast. An average cannot keep a stroke: `pixelate_fills_each_cell_with_its_average_not_a_sample`.

*Why one `idx` for both passes, and a tally per cell:* the averaging used to work out each cell's sample range from `edge` (a `ceil`) while the write pass found a sample's cell with `idx` (a `floor`). The two float expressions can disagree at a tie, which left a cell that samples were written from but none had been averaged into: its average stayed 0, and on the chroma plane a zero sample is green. Attributing every pixel with the function the write pass uses means the cell a masked pixel is written from always holds at least that pixel, so it is never empty (`a_pixel_is_never_averaged_over_an_empty_cell`).
