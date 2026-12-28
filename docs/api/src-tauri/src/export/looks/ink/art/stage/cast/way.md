# src-tauri/src/export/looks/ink/art/stage/cast/way.rs

Things that ride along a line through space.

## Ride

```rust
pub struct Ride {
    pub place: Place,
    pub lap: u64,
}
```

Where a part is on its way, and how often it has begun again.

## ride

```rust
pub fn ride(p: &Part, l: &Live, places: &Places) -> Option<Ride>
```

A part with `stream`, or one on a line whose points have a z. Its front looks where it goes and its upper side stays up. At both ends of a stream it grows and shrinks. All others ride as on the sheet.
