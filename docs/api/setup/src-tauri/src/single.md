# setup/src-tauri/src/single.rs

One setup window at a time. The setup and the uninstaller share the name, because they would work on the same
folder.

## is_first

False when a window is open already, which then comes to the front. Windows frees the name when the program
ends, also after a crash.
