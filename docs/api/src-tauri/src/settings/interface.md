# src-tauri/src/settings/interface.rs

The editor and HUD interface settings (`ThemeMode`, `InterfaceSettings`), moved out of `settings/model.rs` verbatim for headroom (2026-09-15). `settings::model` re-exports both, so every existing path still resolves; `Settings.ui` is the field that carries them.

## ThemeMode

```rust
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum ThemeMode { Light, Dark, System }
```

UI color theme selection.

- `Light` - light theme regardless of OS setting. Default (via `InterfaceSettings`). *Why default:* most tutorial recordings are made on light-themed desktops; light default avoids an unexpected dark HUD on first launch.
- `Dark` - dark theme regardless of OS setting.
- `System` - defers to the OS dark-mode preference via `platform::os_prefers_dark`.

Serialises as lowercase.

### Used by

- `src-tauri/src/platform/mod.rs` (`resolve_dark`) - maps `System` to the platform adapter's OS read (a registry query on Windows); used to decide whether to invert cursor sprites and apply dark-theme coloring
- `src-tauri/src/export/pipeline/exporter.rs` - calls `resolve_dark(settings.ui.theme)` to determine sprite inversion during export

## InterfaceSettings

```rust
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct InterfaceSettings {
    pub theme: ThemeMode,
    pub accent: [u8; 3],
    pub animated_brand: bool,
    #[serde(default = "default_true")]
    pub interface_effects: bool,
    #[serde(default)]
    pub ai_choreography: bool,
}
```

UI theming configuration.

Fields:

- `theme: ThemeMode` - which color theme to apply to the HUD. Default `ThemeMode::Light`.
- `accent: [u8; 3]` - RGB accent color used for interactive elements throughout the UI. Default `[239, 68, 68]` (red). *Why red:* vivid, on-brand default that reads well against both light and dark backgrounds.
- `animated_brand: bool` - default `true`. It is kept in the config, but no code reads it.

- `interface_effects: bool` - the click ripple under every press in the editor's own interface (`src/editor/effects/`). Default `true`. Off unmounts the ripple overlay, listeners included. `prefers-reduced-motion` stops the ripple growing regardless of the flag. It never touches the export.

  *Why the explicit `#[serde(default = "default_true")]`* when the container already carries `#[serde(default)]`: belt-and-suspenders, the same pattern `Settings::audio_mic_volume` uses. It is what makes a `config.json` written before this field existed load `true` rather than `bool::default()` - which would silently ship the feature turned off to every existing install. `model_tests.rs::interface_effects_defaults_on_and_round_trips` pins all three halves (the default is on, field-less JSON loads on, an explicit `false` survives a full `Settings` round-trip).

- `ai_choreography: bool` - default `false`. It is kept in the config, but no code reads it. `model_tests.rs::the_pointer_replay_is_off_until_the_user_asks_for_it` and `a_config_written_before_this_setting_existed_loads_with_it_off` pin the default.

### Used by

- `src-tauri/src/settings/model.rs` (`Settings.ui`) - persisted in `config.json`
- `src-tauri/src/export/pipeline/exporter.rs` - reads `ui.theme` to resolve dark mode for cursor sprite inversion
- `src/editor/effects/InterfaceEffects.tsx` - reads the global `ui.interface_effects` (via `getSettings`, on mount and on every window focus) and publishes it to the rest of the effects folder

