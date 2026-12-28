# src-tauri/src/export/looks/ink/art/chart/bars/funnel.rs

## funnel

```rust
pub fn funnel(pen: &mut Pen, s: &Sheet)
```

One centred bar for each row, as wide as its value, with a pale field from each to the next. The first and the last one touch the upper and the lower end of the box, and on the right there is room for the words between them. A number stands inside its bar when it fits, else beside it. Beside each field stands how many go on, such as `41% go on`.

## LEADS

How strong the field between two steps is.
