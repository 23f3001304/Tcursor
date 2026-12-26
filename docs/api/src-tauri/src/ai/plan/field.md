# src-tauri/src/ai/plan/field.rs

The values an edit can carry in the model's answer: their names, what they may hold, and how they are explained. The schema and the prompt are both written from here, so they cannot disagree.

## Field

```rust
pub enum Field { From, To, Rect, Scale, Glide, Layout, Factor, Style, Words, Sub, Place, Size, Strength }
```

## Field::name

The key in the answer, also the field's name in `mapping::RawEdit`.

## Field::schema

What the value may be: a number, a string, one of a list, or four numbers for a box. Bounds are not put in the schema, because the server does not enforce them on numbers; `plan::ops` holds every value to its range.

## Field::hint

The line that explains it in the prompt.

## LAYOUTS

The layouts worth proposing: the ones that show the webcam large.

## STYLES

The text styles, by their wire names.

## SIZES

The text sizes, smallest first, by their wire names.

## PLACES

The nine places a text can sit, by their wire names.
