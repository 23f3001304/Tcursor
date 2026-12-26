# src/editor/shell/settings/projectDefaults.ts

What "Reset project settings" writes.

## DEFAULT_ZOOM

```ts
export const DEFAULT_ZOOM: ZoomSettings
```

`ZoomSettings::default()` of `settings/model.rs`, field for field. The reset replaces the whole object, so the fields with no control (`enabled`, `smart_follow`, `cam_zoom_default`) are here too.

## DEFAULT_MOTION

```ts
export const DEFAULT_MOTION: MotionSettings
```

`MotionSettings::default()` of `settings/motion.rs`: the Smooth movement (`soft`).

## DEFAULT_EXTRAS

```ts
export const DEFAULT_EXTRAS: Pick<InterfaceSettings, "accent" | "ai_choreography">
```

The two fields of `settings.ui` the sheet shows besides the theme. The rest of `ui` is left alone by a reset.
