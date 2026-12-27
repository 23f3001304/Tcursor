# setup/src-tauri/src/main.rs

The entry point of the setup, and of the uninstaller, which is the same program without a payload. Registers
the commands `setup/ui/app.js` calls and the guard that asks before the window closes.

The window is described in `setup/src-tauri/tauri.conf.json` (no decorations, transparent, not resizable) and
made in the setup hook, because its web view data goes to `handover::temp` instead of the default folder.

Windows conventions in a frameless shell, and where each is handled:

- **Alt-Tab and Task Manager name.** `productName` and the window `title` are both `TCursor Setup`.
  Task Manager shows the exe's `FileDescription`, which `tauri_build` takes from the crate's
  Cargo `description` - which is why that field is the product name and not a sentence about it.
- **Drag.** The header carries `data-tauri-drag-region`; the capability grants
  `core:window:allow-start-dragging`.
- **Esc and Alt+F4.** Esc is a `keydown` handler in `app.js` that calls `window.close()`; Alt+F4
  reaches the same place through the OS. Both therefore arrive as `CloseRequested`, and the guard
  below is the only place that decides.

## main

```rust
fn main()
```

First two ways to be done before any window opens: `handover::elsewhere` when something else does the work,
and `single::is_first` when a window is open already. Then it logs the start and builds the Tauri app.

The hook is the close guard. A `CloseRequested` while an install is running is refused with
`api.prevent_close()` and answered by emitting `setup://close-request`, which the UI turns into a
one-line "Installing. Close anyway?" strip with Yes and No. Once the user picks Yes,
`commands::allow_close` sets the flag this guard reads and closes for real.

*Why the question is asked in the window rather than by `MessageDialog`:* an OS dialog in front of
a frameless, branded, undecorated window is the exact seam that makes an installer look assembled
from parts. It is also an extra Tauri plugin for a single yes/no.

*Why `may_close` reads two flags.* "A job is running" alone would stop the close that the person just
approved, so the answer is kept and lets it through.

When no install is running, `CloseRequested` is not touched at all, which is what makes the Done
screen's auto-close and the plain X button work with no special case.
