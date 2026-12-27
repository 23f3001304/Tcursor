# cursors - how the bundled cursor packs are made

    python build.py ../../src-tauri/assets <work folder> [pack ...]

writes the pictures, `hotspots.json` and `pack.json` of the named packs, or of all of them. It needs
Python with numpy, scipy, scikit-image, opencv and Pillow, and Blender 5 (`blender-launcher.exe` on the
path) for the photographed packs. The whole set takes about ten minutes, nearly all of it in Blender.
The default set is written to `assets/cursors`; its hotspots are printed and belong in
`cursorset.rs::SPRITES`.

- `shapes.py` - the master shapes on a sheet of 128 units: two arrows, the hand, the text bar, resize,
  move and the waiting ring. Every pack starts from these, so all of them have the same size and weight.
- `flat.py`, `drawn.py` - flat colour with a ring and a shadow, Outline, Ink and Crystal.
- `pixels.py` - Pixel and Classic 2001, cell by cell, with their hourglass.
- `characters.py` - the paws and the ball of yarn, the glove and its watch.
- `solid.py` - turns a shape into a solid: a slab, a blown-up body, or a band of thread around a ball.
- `studio.py` - runs inside Blender: materials, lights and the camera.
- `packs.py` - what each photographed pack is made of. A new entry in `PHOTO` is a new pack.
- `photo.py` - has Blender take the pictures, then adds the shadow, the glow and the glass.
- `small.py` - gives each picture a palette of its own.
- `build.py` - all of the above, and the hotspots, measured from the finished picture.

`shapes.WORKERS` limits how many pictures are drawn at once. Each worker holds about half a gigabyte.
