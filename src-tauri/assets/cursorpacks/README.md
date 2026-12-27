# Bundled cursor packs

One folder per pack, in the same shape an imported pack uses (`export/cursor/pack.rs`): nine
sprites named by `CursorType` wire name (`arrow`, `ibeam`, `hand`, `resize_ns`, `resize_ew`,
`resize_nwse`, `resize_nesw`, `move`, `busy`), `hotspots.json` (`{kind: [hx, hy]}` as canvas
fractions) and `pack.json`. Sprites are 384x384 PNGs with straight alpha, sharp at every pointer size
up to 300% in a 4K export. Every picture has a palette of 256 colours of its own, which keeps the
whole set under 10 MB.

`pack.json` `category` is the STYLE section the editor's pack picker lists the pack under, and the
only thing that decides where it appears: `Classic` (plain system arrows), `Glass and glow`,
`Playful`, `Drawn`, `Retro`. A pack that names none - which is every pack a user imports, since
`pack_import` writes a v1 manifest - lists under `Imported`, and a category outside that list gets
a section of its own after the curated ones. The embedded "default" set has no manifest at all, so
its category is stated in `packlist::DEFAULT_PACK_CATEGORY` instead. Adding a pack to a section is
therefore a one-line edit here, never a change in the frontend.

`pack.json` `material` says how the renderer TREATS the sprites, as opposed to what they depict.
Absent (every pack but one) is a plain alpha blit. `"glass"` makes each sprite a LENS: the FX pass
refracts the recorded frame through the sprite's own alpha - a radial displacement toward its
centre, a four-tap frost, a brightness lift and a cool cast, with a soft drop shadow underneath -
and the sprite's pixels are then blitted at 65% so its baked highlights and rim sit ON the live
refraction instead of hiding it. Artwork for a glass pack should therefore be a CLEAR lens with
highlights and a rim, not a picture of glass: whatever it paints opaquely, the frame cannot bend
through. See `export/fx/fx_lens.rs` and `fx_lens.wgsl`. The glass DISC behind the cursor is a
separate, pack-independent setting (`CursorSettings.back`), not a manifest key.

`pack.json` `version: 2` adds `busy: { anim, fps }`, the animation of the waiting state. A pack with one
`busy.png` has it turned by the renderer: `spin` rotates a full turn per cycle, `flip` holds then turns
180 degrees, `pulse` breathes 1.0 -> 1.06 -> 1.0. A pack may instead ship its own `busy_00.png ...
busy_NN.png`, played at `fps`; they take precedence. Every bundled pack ships them, at 192x192: 30
pictures for one turn a second, or 40 at 20 a second for the hourglasses of the two pixel packs. The
light then stays where it is while the ring turns under it.

A hotspot lies just inside the visible tip for `arrow` and `hand` and in the middle of the shape
otherwise. The same shape sits at the same place in every pack, so changing the pack never moves the
pointer.

All packs are drawn by the scripts in `tools/cursors`, from one set of master shapes: the flat ones and
the glass lens with numpy, the pixel ones cell by cell, the rest as solids lit in Blender. Nothing in
them comes from another cursor set, and they are part of this repository under its MIT license.
"Classic 2001" and "Aero Glass" are period-*inspired* designs, not copies of any vendor's cursors.
