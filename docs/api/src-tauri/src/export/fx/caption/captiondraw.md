# src-tauri/src/export/fx/caption/captiondraw.rs

The spoken-caption blit: a scrim pill, a centred glyph run, and a highlight on the word being spoken. `render/words.rs` asks `shown_at` for the look of one instant and calls `draw` only when the words layer is repainted. Every number it positions against comes from `captionlayout`, which the preview mirrors, so this file only decides how the pixels land - never where the caption sits, and never how far into an animation the caption is.

It is a CPU `ab_glyph` blit, and it draws with the tree's one embedded face and its one BGRA blend, `export/fx/glyph.rs`'s `font()` and `put` (which `hotkeycap.rs` used to own and which moved out when a third overlay, the animated text items, needed them too). What it deliberately does NOT share is `glyph::draw_run`: the word reveal and the spoken-word highlight give individual glyphs different colours and different alphas inside one line, and a single-colour single-alpha run cannot express that, so `draw_line` keeps its own loop over `put`. It is drawn by `FrameRenderer::write_words` into the words layer, so every output format gets captions.

Ordering: after the FX passes, before the cursor, and the last thing painted into the words layer. A caption sits over the picture and its effects, but never over the pointer.

## Shown

```rust
#[derive(PartialEq)]
pub struct Shown { /* laid, pill, text, lit, hi, cut */ }
```

The caption as it looks at one instant: its layout, the pill colour and alpha, the two text colours, the lit word's character range and the reveal cut. Two equal values draw the same pixels, which is how the words layer knows nothing changed.

## shown_at

```rust
pub fn shown_at(caps: &[Caption], style: &CaptionStyle, accent: [u8; 3], (ow, oh): (u32, u32), t_ms: u32) -> Option<Shown>
```

### Inputs

- `caps` - the caption track on the output clock.
- `style` - `Settings::captions`.
- `accent` - `Settings::ui::accent`, used for the lit word only when `style.highlight_color` is `None`, and then made readable on the box (`lit.md`).
- `(ow, oh)` - output size, for `captionlayout::layout`.
- `t_ms` - output time.

### Returns

`None` when captions are off, no caption covers `t_ms`, or the layout has no lines or zero alpha.

## draw

```rust
pub fn draw(out: &mut [u8], ow: u32, oh: u32, s: &Shown)
```

Paints the pill (alpha times `pill_alpha / 100`) and then each line with `draw_line`, advancing the character base by the line length plus one for the space `wrap_lines` swallowed. `out` is the transparent words layer. Does nothing if the font does not load.

### Behaviors

- `a_caption_paints_in_the_bottom_band_and_leaves_the_top_alone`.
- `top_position_moves_the_paint_to_the_top_band`.
- `nothing_is_drawn_when_disabled_between_captions_or_with_an_empty_track` - all three no-op paths leave the buffer byte-identical.
- `turning_the_pill_off_paints_strictly_fewer_pixels_than_leaving_it_on`.
- `the_highlighted_word_carries_the_accent` - with a saturated blue accent and `highlight_color: None`, some pixel comes back blue-dominant.
- `the_style_can_override_the_text_and_highlight_colours_and_then_the_accent_is_unused` - green body, red highlight, and NOT ONE blue pixel though a blue accent was passed.
- `the_pill_takes_its_own_colour_and_its_own_alpha` - an opaque white pill shows white; `pill_alpha: 0` paints nothing at all.
- `the_words_animation_reveals_one_word_at_a_time_inside_a_pill_that_never_moves` - ink grows from the first word to the second while the scrim's pixel count is identical, which is the "the pill does not jump" guarantee measured rather than asserted.
- `the_none_animation_is_already_at_full_strength_on_the_caption_s_first_frame` - at `t = start`, `fade` paints zero pixels and `none` paints many.

### Used by

- `src-tauri/src/export/render/words.rs` - `FrameRenderer::write_words`.

### Private helpers

#### Pen

`struct Pen { px, alpha, text, lit, hi, cut, word_alpha }` - everything a line needs that is not its own text or baseline, bundled so `draw_line` keeps a readable arity as the look grows. `hi` and `cut` are half-open CHARACTER ranges over the caption's joined text, not per-line indices.

*Why `hi_range` is gone:* it became `captionlayout::word_span`, because the `words` reveal needs the same walk and the two must agree exactly.

#### cut_at

`fn cut_at(cap: &Caption, shown: usize) -> (usize, usize)` - the reveal boundary for `words`: the newest revealed word's character range, or `(0, 0)` when no word has started (which hides the whole caption while the pill is already at full size). Characters before the range paint at full `alpha`, characters inside it at `alpha * word_alpha`, characters after it not at all.

#### scrim

`fn scrim(out: &mut [u8], ow: u32, oh: u32, r: [f32; 4], a: f32, col: [u8; 3])` - fills the rounded pill with `col` at `a`, coverage-antialiased at the corners by one signed-distance expression that covers all four (distance outside the corner-inset box, zero anywhere in the straight part).

The alpha byte is written too (`glyph::put`), because the layer is composited over the frame by its alpha.

#### draw_line

`fn draw_line(...)` - one line of glyphs, centred on the pill's centre x and sitting on its baseline. `ab_glyph`'s own measured advances place the run, so the export uses REAL Inter metrics inside the character-count pill `captionlayout` handed it - that split is the whole of ADDED-5. Characters inside the highlight range take `pen.lit`, the rest `pen.text`; both get the same 1 px dark shadow at 0.6 coverage that `glyph::draw_run` lays down, which is what keeps text legible when the pill is off.

Under a `words` reveal each glyph's alpha is decided by `pen.cut` before it is rasterised, and an unrevealed glyph STILL ADVANCES `x`. That is the invariant worth keeping: the run is centred on the whole caption's width from the first frame, so a word appearing never reflows the words already on screen.
