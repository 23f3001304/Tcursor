# setup/src-tauri/src/product.rs

The names TCursor is known by on this computer: the key in "Installed apps", the folders, the program
itself. Everything that installs, looks or deletes takes its names from here.

`TCURSOR_SETUP_PRODUCT`, `TCURSOR_SETUP_BINARY` and `TCURSOR_SETUP_BUNDLE_ID` replace them at build
time. That is how `setup/trial/run.ps1` runs the whole flow for real on "TCursorTrial", on a computer
that has the real TCursor.

## MAKER

The publisher, as the MSI writes it, and the name of the registry key the NSIS installer keeps.

## PRODUCT

`productName` of `src-tauri/tauri.conf.json`.

## MAIN_BINARY

The program in the install folder. Tauri takes this name from the package name of the main crate, not
from `productName`. If that crate is renamed, or `mainBinaryName` is set, this moves with it.

## BUNDLE_ID

`identifier` of `src-tauri/tauri.conf.json`: the folder where the web view of the app keeps its data.

## CLEANER

The uninstaller that NSIS writes. It does the deleting; ours asks the question.

## REMOVER

Our own uninstaller, as `src-tauri/installer/hooks.nsh` names it.

## THUMBS

The pictures of the backgrounds. The app writes this file into its own folder, so no installer knows it.
