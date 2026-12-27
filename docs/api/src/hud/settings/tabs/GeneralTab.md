# src/hud/settings/tabs/GeneralTab.tsx

Theme, the colour of titles and captions, and how sound and screen are recorded.

## delayWords

```ts
export const delayWords: (ms: number) => string
```

The microphone delay in words: "In step", "100 ms later", "40 ms earlier".

## GeneralTab

```ts
export function GeneralTab(props: TabProps & { compat: boolean; onCompat: (on: boolean) => void }): JSX.Element
```

Moving taskbar icon is `ui.animated_brand` (`src-tauri/src/shell/brand_icon`). The accent colour is `ui.accent`, which the export uses for titles and captions, so it is named after them. The
microphone slider is `audio_offset_ms`, 300 either way. Compatibility recording is a choice of the recorder
(`Choices.compat`), not a saved setting of the video.
