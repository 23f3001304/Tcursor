# src-tauri/src/platform/windows/capture/picture.rs

One small still of a display or window, for the target picker, taken with GDI.

## Part

```rust
type Part = (i32, i32, i32, i32);
```

The part of a drawing surface to copy: x, y, width, height.

## Screen

```rust
struct Screen(HDC);
```

The screen's device context, released on drop.

## Sheet

```rust
struct Sheet { dc: HDC, bitmap: HBITMAP, before: HGDIOBJ }
```

A memory drawing surface, deleted on drop.

## Sheet::new

```rust
unsafe fn new(like: HDC, w: i32, h: i32) -> Option<Self>
```

A `w` by `h` surface compatible with `like`.

## Sheet::drop

```rust
fn drop(&mut self)
```

Selects the old bitmap back, then deletes the bitmap and the context.

## of

```rust
pub fn of(target: &TargetId, max_w: u32) -> Option<TargetPicture>
```

A display is copied from the screen at its bounds. A window is drawn by `PrintWindow` with `PW_RENDERFULLCONTENT` and cropped to its visible rectangle. `None` for a window that is missing, minimized or hung. `PrintWindow` waits for the window's own thread, for ever if it hangs, so hung windows are turned away first.

## shrunk

```rust
unsafe fn shrunk(like: HDC, from: HDC, part: Part, max_w: u32) -> Option<TargetPicture>
```

Scales `part` to at most `max_w` wide (kept within 16 to 1920) in its own shape and reads it back as top-down BGRA. A window the system will not show (protected video, a password box) comes out pure black and gives `None`.
