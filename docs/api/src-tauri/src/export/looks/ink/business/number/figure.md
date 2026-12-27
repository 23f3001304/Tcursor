# src-tauri/src/export/looks/ink/business/number/figure.rs

A number the way somebody typed it: `38`, `1,250,000`, `38,5`, `$4.2`.

## Figure

```rust
pub struct Figure<'a> {
    pub before: &'a str,
    pub after: &'a str,
    typed: &'a str,
    pub value: f64,
    digits: usize,
    point: char,
    comma: Option<char>,
}
```

What stands before and after the number, its value, and how it is written.

## read

```rust
pub fn read(text: &str) -> Option<Figure<'_>>
```

Finds the number in a text. The last point or comma parts the digits, unless it parts thousands: when there is more than one of it, or a comma stands before exactly three digits. `None` without a number.

## at

```rust
pub fn at(&self, run: f32) -> String
```

The number at `run` of its way up from zero, in the same writing. At the end it is exactly what was typed.
