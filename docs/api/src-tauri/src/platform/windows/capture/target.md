# src-tauri/src/platform/windows/capture/target.rs

What there is to capture and where it sits: the enumeration of monitors and application windows, and the size and origin of one of them, in the same absolute coordinates the `WH_MOUSE_LL` hook reports.

Batch C1 put the two halves in one file on purpose. `get_target_bounds` and the capture launchers must resolve the SAME target the same way; they once did not, and `display:N` took another monitor's origin and shifted every cursor point. Enumeration is what names the ids those functions are then handed, so it belongs beside them. The whole module is Windows-only (`platform/windows/` is `#[cfg(windows)]`), which is what got the unguarded `Monitor::enumerate` and `Monitor::primary` calls out of `commands.rs` and `session/record/`.

Every id is a `ports::capture::TargetId`, never a hand-parsed string: `TargetId::from_arg` is the one place `window:0x...` and `display:N` are read, and an unparseable id resolves to `Primary` exactly as the four hand-written parsers used to fall through to `Monitor::primary()`.

## get_target_bounds

```rust
pub(super) fn get_target_bounds(target_id: Option<&str>) -> CaptureGeometry
```

The `ports::capture::CaptureGeometry` (`w`, `h`, `origin_x`, `origin_y`) for `target_id`. It is the port type itself, not a private tuple, so `CapturePort::bounds` returns this value unchanged and no call site can re-order the four numbers:

- `TargetId::Window` - `window_bounds`.
- `TargetId::Display(n)` - `display_bounds(n)`: the monitor `monitor_at(n)` names, correlated to its Win32 rect by GDI device name.
- `TargetId::Primary`, and any branch above that found nothing - `primary_bounds()`.

## primary_bounds

```rust
fn primary_bounds() -> CaptureGeometry
```

The primary display at the origin, and finally a hard `1920x1080` at `(0, 0)` so a caller always gets a usable rectangle. Every other branch of `get_target_bounds` falls through to it rather than failing: a take with a slightly wrong rectangle is recoverable, a take that would not start is not.

## display_bounds

```rust
fn display_bounds(index: usize) -> Option<CaptureGeometry>
```

The Win32 rect of the monitor `monitor_at(index)` names, found by walking `EnumDisplayMonitors` and matching `MONITORINFOEXW::szDevice` against that monitor's device name.

*Why the device name rather than indexing `EnumDisplayMonitors` directly:* the two enumerations are in DIFFERENT orders, so on a multi-monitor desktop `display:N` could take another monitor's origin and shift every cursor point by the delta between them - the "cursor drawn in the wrong place" regression. Matching by device name keeps the video and the origin on the same screen, and keeps this function agreeing with `list_targets` and `gpu::record::start_capture`, which all go through `monitor_at`.

## primary_first

```rust
fn primary_first<T: Copy + PartialEq>(all: Vec<T>, primary: Option<T>) -> Vec<T>
```

Moves the primary to the front and keeps the rest in order. Test: `the_primary_display_is_always_listed_first`.

## monitors

```rust
fn monitors() -> Vec<Monitor>
```

Every monitor, primary first: the one list `display:N` counts in. *Why primary first:* the picker labels entry 0 "Primary" and the HUD records it by default, and Windows does not promise that order.

## monitor_at

```rust
pub(super) fn monitor_at(index: usize) -> Option<Monitor>
```

The monitor behind `display:N`, for the bounds and for both launchers. *Why it exists:* they used `Monitor::from_index`, which counts from ONE, so `display:1` recorded the first monitor, and `display:0` was an error that happened to fall back to the primary. Test: `every_listed_display_is_the_one_that_gets_recorded`.

## Item

```rust
pub(super) enum Item { Window(Window), Display(Monitor) }
```

What a target is captured as.

## item

```rust
pub(super) fn item(target: &TargetId) -> anyhow::Result<Item>
```

The window or the monitor behind a target. A display that is gone gives way to the first one. The recording and the live
picture both ask here, so the card can never show another screen than the one that is recorded.

## exists

```rust
pub(super) fn exists(target_id: Option<&str>) -> bool
```

Whether the window is still open or the display still attached. Asked before a running capture is torn down for a switch. Test: `a_closed_window_or_unplugged_display_does_not_exist`.

## MonCtx

```rust
struct MonCtx { want: Vec<u16>, bounds: Option<CaptureGeometry> }
```

The `LPARAM` context `enum_mon_cb` is handed: the UTF-16 device name to match and the slot the match is written into. `EnumDisplayMonitors` takes a bare `extern "system"` callback with one `isize` of user data, so the search state has to be a struct behind a raw pointer.

## enum_mon_cb

```rust
unsafe extern "system" fn enum_mon_cb(hmon: HMONITOR, _: HDC, _: *mut RECT, lparam: LPARAM) -> BOOL
```

The `EnumDisplayMonitors` callback. Reads each monitor's `MONITORINFOEXW`, compares `szDevice` up to its NUL with `MonCtx::want`, and on a match stores `rcMonitor` as a `CaptureGeometry` (`w`, `h`, `origin_x: left`, `origin_y: top`). Always returns `BOOL(1)`: the walk runs to completion rather than stopping at the match, which costs one pass over at most a handful of monitors and keeps the callback free of early-exit state.

## window_bounds

```rust
pub(super) fn window_bounds(handle: u64) -> Option<CaptureGeometry>
```

A window's visible rectangle, width and height floored at 2. `None` for a window that is gone or minimised. The picture of a captured window is exactly this rectangle; the invisible borders `GetWindowRect` counts are not in it. Test: `a_recorded_window_is_exactly_as_big_as_its_bounds_say` (`window_tests.rs`).

## DISPLAY_EVERY

```rust
const DISPLAY_EVERY: u32 = 32;
```

A display rarely moves, so the pointer poll asks its rectangle once in this many polls.

## live_bounds

```rust
pub(in crate::platform::windows) fn live_bounds(
    target: &TargetId,
    nth: u32,
) -> Option<CaptureGeometry>
```

Where the target is now, for the pointer poll. A window is asked every time, a display only when `nth` is a multiple of `DISPLAY_EVERY`. `None` means nothing new to report.

## unminimise

```rust
pub(super) fn unminimise(target_id: Option<&str>)
```

Restores a minimised window before it is recorded, because a minimised window has no picture and no rectangle. Waits up to a second for it. Does nothing for displays. Test: `a_minimised_window_is_brought_back_before_it_is_recorded`.

## visible_rect

```rust
pub(super) fn visible_rect(hwnd: HWND) -> Option<RECT>
```

The rectangle of a window's pixels: `DwmGetWindowAttribute(DWMWA_EXTENDED_FRAME_BOUNDS)`, falling back to `GetWindowRect` when DWM declines or returns an empty rectangle. *Why:* `GetWindowRect` includes invisible resize borders, so a maximized window read 1944x1104 at -12,-12 while WGC delivered 1920x1080, and every cursor point was drawn 12 px off. Also used by `picture::of` to crop a window still.

## list_targets

```rust
pub(super) fn list_targets() -> Vec<CaptureTarget>
```

Everything the user can record, monitors first and then application windows, in the order the HUD's target sheet shows them. When no monitor enumerates at all, one synthetic `Display(0)` "Primary Display" entry stands in so the picker is never empty - the same fallback the old `commands::list_displays` had, in the same position (before the windows are appended).

### Used by

- `platform/windows/capture/mod.rs` - `Win32Capture::list_targets`, verbatim.
- `commands.rs` - `list_displays` converts the result down to the frontend's `DisplayInfo`.

## displays

```rust
fn displays() -> Vec<CaptureTarget>
```

One `CaptureTarget` per `monitors()` entry, `TargetId::Display(i)` by position, so the first is the primary display. The label carries the size and the primary flag on the end as `(WxH, Primary)`, `(Primary)` or `(WxH)`, which is what the HUD's `parseTarget` splits back out to draw each monitor to scale. An enumeration failure is an empty list, not an error: `list_targets` substitutes the fallback entry.

## enum_windows_cb

```rust
unsafe extern "system" fn enum_windows_cb(hwnd: HWND, lparam: LPARAM) -> BOOL
```

The `EnumWindows` callback, appending to the `Vec<CaptureTarget>` behind `lparam`. Keeps a window only if it is visible, has a non-empty title, and is not a `WS_EX_TOOLWINDOW`; then drops the four titles that are always noise (`Program Manager`, `Settings`, `TCursor` itself, and the `MSCTFIME` IME host). The id is `TargetId::Window(hwnd)`, which renders back as `window:0x<hex>` - the exact string the take stores and `TargetId::from_arg` reads.

## app_windows

```rust
fn app_windows() -> Vec<CaptureTarget>
```

Runs `EnumWindows` with `enum_windows_cb` over a local `Vec`, handed in as the callback's `LPARAM`.
