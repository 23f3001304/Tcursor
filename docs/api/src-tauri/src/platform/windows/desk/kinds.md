# src-tauri/src/platform/windows/desk/kinds.rs

Turns the words of UI Automation into those of a page.

## words

```rust
pub fn words(w: windows::core::Result<BSTR>) -> String
```

A text without the space around it, empty when there is none.

## sort

```rust
pub fn sort(kind: UIA_CONTROLTYPE_ID) -> Option<Sort>
```

What a kind of control counts as. Scroll bars and dividers count as nothing.

## rolled_out

```rust
pub fn rolled_out([_, y, _, h]: [f32; 4], [_, top, _, tall]: [f32; 4]) -> bool
```

Whether a hidden part lies above or below the window, so that scrolling brings it in.
