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

- `eula.rtf` — the license shown during install (a starter EULA; review before public release).
- `SIGNING.md` / `sign-dev.ps1` — how to remove the "Unknown Publisher" warning (code signing).
