# src-tauri/src/export/looks/solid/mod.rs

3D things as pictures: a software renderer that gives one RGBA picture, which the ink pass then draws like an emoji.

How the parts fit together: `scene` holds what the caller fills in, `shapes` makes bodies from numbers and outlines, `model` reads bodies, characters and movements from a file, `light` says how bright and which colour a point is, `cut` opens bodies with a plane, `ray` finds out what stands in the way, and `draw` finds out what is seen where and writes the pixels. `place` has the few sums that all of them share.

```rust
let s = Scene {
    things: vec![Thing { mesh: cube([1.0, 0.4, 0.4], 0.08), place: Place::turned([0.0, 30.0, 0.0]), ..Thing::default() }],
    ground: Some(Ground { high: -0.2, ..Ground::default() }),
    ..Scene::default()
};
let rgba = picture(&s, 900, 900);
```

x goes to the right, y up and z towards the one who looks. All angles are degrees. Colours are the ones a screen shows, from 0 to 1. No number breaks it: what makes no sense is left out or put right.

`draw_pictures_to_look_at` is an ignored test that draws a few scenes into the folder that `TCURSOR_SHEET` names.
