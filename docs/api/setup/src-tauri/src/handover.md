# setup/src-tauri/src/handover.rs

The small copy of this program that lies beside TCursor, and that Windows starts to uninstall. It is built
without a payload and packed into the NSIS installer by `src-tauri/installer/hooks.nsh`.

Two things keep it from simply opening its window. It cannot delete the folder it runs from. And the plain
NSIS installer starts whatever is registered as the uninstaller with NSIS's own arguments, and waits for it.

## elsewhere

Looks at how it was started. With NSIS arguments it hands over to `uninstall.exe`; from the install folder it
goes on as a copy in the temporary folder; everywhere else it is the window itself and gives nothing back.

## hand_over

With `_?=` NSIS stays until it is done, so its exit code is passed on. Without it NSIS leaves at once.

## go_on_from_temp

Copies this program to `%TEMP%\TCursorSetup` and starts it there, also with that as its working folder.
The right to come to the front goes over with it.

## temp

`%TEMP%\TCursorSetup`. The web view keeps its data here too, so nothing is left beside the program.

## after_program

The arguments exactly as they were written. `std::env::args` would lose the unquoted folder with spaces.

## for_nsis

Any of `/S`, `/P`, `/UPDATE` and `_?=` means that NSIS is meant.
