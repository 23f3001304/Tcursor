# src-tauri/src/export/looks/ink/letters/shape/windows/talk.rs

The two small COM objects that DirectWrite talks to: one gives it the text, the other takes what it found. They are written out by hand, since they only live during one call.

## Unit

```rust
pub struct Unit {
    pub script: DWRITE_SCRIPT_ANALYSIS,
    // How deep it lies in texts of the other direction: odd ones run to the left.
    pub level: u8,
    // Whether a line may break in front of it.
    pub breaks: bool,
}
```

What DirectWrite found out about one UTF-16 unit of a text.

## goes_with

```rust
pub fn goes_with(&self, other: &Unit) -> bool
```

Whether two units can be shaped together.

## Asked

```rust
struct Asked<'a> {
    table: &'static IDWriteTextAnalysisSource_Vtbl,
    text: &'a [u16],
    back: bool,
}
```

The object that hands out the text.

## Told

```rust
struct Told {
    table: &'static IDWriteTextAnalysisSink_Vtbl,
    units: Vec<Unit>,
}
```

The object that takes the results.

## analyse

```rust
pub fn analyse(by: &IDWriteTextAnalyzer, text: &[u16], back: bool) -> Option<Vec<Unit>>
```

Asks for scripts, directions and line breaks.
