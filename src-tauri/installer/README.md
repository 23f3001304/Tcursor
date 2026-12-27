# Installer assets

Branding for the NSIS (`.exe`) and WiX (`.msi`) installers, wired in `tauri.conf.json`
(`bundle.licenseFile` + `bundle.windows.nsis` / `bundle.windows.wix`).

| File          | Size (px) | Config key            | Where it shows |
|---------------|-----------|-----------------------|----------------|
| `sidebar.bmp` | 164×314   | NSIS `sidebarImage`   | Welcome / Finish page left panel |
| `header.bmp`  | 150×57    | NSIS `headerImage`    | Top-right strip on interior pages |
| `dialog.bmp`  | 493×312   | WiX `dialogImagePath` | Welcome / Exit dialog background |
| `banner.bmp`  | 493×58    | WiX `bannerPath`      | Top banner on interior dialogs |

All are **24-bit BMP** (required by both installers). They show the sunrise of the logo. The WiX images keep
the place of their text light, because WiX draws its text in black: beside the picture in `dialog.bmp`, left of
it in `banner.bmp`.

`node tools/brand/build.mjs` draws them, together with every icon, from `src/shared/brand/sunrise`.

- `hooks.nsh` (NSIS `installerHooks`): puts `TCursorUninstall.exe` beside the app and registers it, gives
  projects their icon, cleans up what the generated uninstaller leaves, and tells Explorer about new icons.
  `setup/trial/run.ps1` tries all of it on a stand-in product.
- `project.ico` and `project-icon.nsh`: the icon of a `.tcursor` project and the name it is installed under.
  Explorer keeps a picture for as long as its path stays the same, so the name holds the hash of the file. Both
  are written by `node tools/brand/project-icon.mjs`. The MSI has no hooks and still shows the app's icon.

- `eula.rtf` — the license shown during install (a starter EULA; review before public release).
- `SIGNING.md` / `sign-dev.ps1` — how to remove the "Unknown Publisher" warning (code signing).
