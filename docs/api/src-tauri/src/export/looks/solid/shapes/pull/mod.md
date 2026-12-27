# src-tauri/src/export/looks/solid/shapes/pull/mod.rs

Letters, logos and cards: flat outlines pulled to a depth.

## pull

```rust
pub fn pull(edges: &[[P2; 2]], deep: f32, round: f32) -> Arc<Mesh>
```

Closed outlines pulled to a body `deep` thick around z 0, with edges as round as asked for: letters and logos. The outlines are straight pieces in walking order with y down, holes run the other way round; the body has y up. Its picture coordinates go over the room that the outlines take.

The format is the one of `ink/atlas/draw/outline.rs`: an outline ends where a piece does not start at the end of the last one. Outlines that lie on each other become one.

### Behaviors

- `a_front_with_holes_is_filled_exactly_once`
- `every_letter_has_a_clean_front_however_round_its_edges_are`
- `outlines_that_lie_on_each_other_become_one`
- `holes_stay_open_whichever_way_the_outlines_go`
- `the_body_has_y_up`
- `outlines_without_any_sense_never_break_it`

## card

```rust
pub fn card(wide: f32, high: f32, deep: f32, corner: f32, round: f32) -> Arc<Mesh>
```

A flat slab with round corners, `corner` seen from the front and `round` along its edges.
