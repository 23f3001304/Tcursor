# src-tauri/src/export/fx/text/textdraw.rs

The animated text blit: the plate, the rule and the two glyph runs, painted into the words layer from the boxes `textlayout` produced.

Everything about WHERE a text item sits and HOW FAR into its animation it is comes from `textlayout::texts_at`; this file only decides how the pixels land. That is the same split `captiondraw` has against `captionlayout`, and it is what lets the preview mirror the layout without mirroring the rasteriser.

`src/editor/stage/text/textDraw.ts` is its twin on the 2D canvas, drawing the same four things in the same order.

## draw

```rust
pub fn draw(out: &mut [u8], ow: u32, oh: u32, laid: &[LaidText])
```

Draws the items `textlayout::texts_at` laid out for one instant. `out` is the premultiplied words layer; `ow`, `oh` its size. Does nothing when the font does not load; an item with no alpha draws nothing.

### Where it is called from

`FrameRenderer::write_words` (`render/words.rs`), after the hotkey caption and before the spoken caption:

- The words layer goes over the finished frame after the effect passes, so a grade or a spotlight does not tint a title whose colour the user chose.
- The spoken caption is drawn after the titles so nothing covers it. A title placed bottom centre collides with it, and the Text inspector warns about that; nothing moves a title.
- The pointer has its own layer above, so it stays on top of both.

### The paint order, per item

1. **The plate** - a rounded scrim at `plate_alpha * alpha`, radius `font_px * PLATE_RADIUS`.
2. **The rule** - the `bar` style's bar, in `rule_rgb` (the document accent) at the item's full alpha, square-cornered.
3. **The main run** - the revealed characters only, at the item's alpha.
4. **The sub run** - at `alpha * 0.82`.

The runs go last so the glyphs sit over their own background rather than being dimmed by it.

### Centring, and why each side measures its own run

`run_x` is the ADDED-5 idiom. `textlayout` produced a BOX from character counts at the fixed advance `ADV`, which both Rust and TypeScript can compute identically without sharing font metrics. Inside that box, each side centres its OWN truly measured run: here `glyph::run_width` on real Inter advances, in the preview `ctx.measureText`. So the two sides agree exactly on the box, each is exactly correct about its own glyphs, and neither has to know anything about the other's text stack.

A non-centred anchor skips all of it and starts at the box's left edge, which is what a left or right anchor means.

### The sub line's 0.82

The second line draws at `0.82` of the item's alpha. It is the one look constant this file owns rather than inheriting from the layout, and it is here rather than beside `SUB_RATIO` because it is a rendering decision, not a measurement: the sub is already smaller, and dropping it slightly in weight as well is what makes a lower third read as a name with a role under it rather than as two lines of equal importance. `src/editor/stage/text/textDraw.ts` names the same number `SUB_ALPHA`.

### Behaviors

- `a_title_paints_in_the_band_its_anchor_names_and_leaves_the_others_alone` - all nine anchors, each checked to paint into its own third of a 3x3 grid and to leave the diagonally opposite third completely untouched.
- `alpha_zero_is_a_byte_identical_no_op` - an item whose span has passed leaves a patterned buffer byte for byte identical, plate style included.
- `the_plate_style_paints_a_scrim_and_the_bar_style_paints_a_rule_in_the_accent` - the plate darkens a white frame; the bar leaves a red-dominant pixel on a black one, which is the accent and not the white glyph fill.
- `a_typewriter_draws_only_the_revealed_characters` - strictly more lit pixels later in the reveal than earlier.
- `the_pass_order_is_text_over_the_effects_and_under_the_captions` - checks the paint order in the source of the renderer.

## PLATE_RADIUS

```rust
const PLATE_RADIUS: f32 = 0.35;
```

The plate's corner radius as a fraction of the MAIN font size, clamped in `fill_rect` to half the plate's width and half its height so a short plate cannot invert its own corners.

A fraction of the font size rather than of the plate: the radius then reads as a property of the type, so a two-line plate and a one-line plate have the same corner and look like the same component at different heights.

**The rounded corner is the app's one rounded corner.** The plate is shaped by `crate::export::fx::mask::rrect_sd`, imported at the top of this file rather than defined in it: the signed distance to a rounded rectangle, negative inside, zero on the edge, positive outside, which `fill_rect` turns into coverage as `clamp01(0.5 - sd)` and so antialiases the corners over roughly one pixel. See `../mask/rrect.md`.

Track 2c wrote a private copy of that body while the three Batch 2 tracks ran in parallel worktrees, where neither could see the other's module; the Shared file ledger's last row made the controller delete it at integration and import this one. Every test in this file passed unchanged across that deletion, which is the proof the two bodies had never drifted.
