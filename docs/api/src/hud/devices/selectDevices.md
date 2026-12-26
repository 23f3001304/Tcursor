# src/hud/devices/selectDevices.ts

Pure helpers for the lists of screens, windows, microphones and cameras: which one is meant, and how to say it in plain words.

## DisplayInfo

```ts
export interface DisplayInfo { id: string; label: string; kind?: string }
```

One thing that can be recorded, from `list_displays`. `id` is `"display:N"` or `"window:0x…"` and goes back to Rust
untouched. `label` looks like `"Display 1: \\.\DISPLAY1 (2560x1440, Primary)"` or `"App: Notepad"`; `parseTarget`
reads it. `kind` is `"display"` or `"window"`; a missing one counts as a display.

## AudioInfo

```ts
export interface AudioInfo { id: string; label: string }
```

One microphone, from `list_audio_inputs`.

## resolveId

```ts
export function resolveId(list: readonly { id: string }[], wanted: string | null): string | null
```

`wanted` while it is in the list, else the first, else `null`. A device that was unplugged falls back by itself and comes back when it returns, because the wish itself is kept.

## wantedId

```ts
export function wantedId(list: readonly { id: string }[] | null, wanted: string | null): string | null
```

The camera to ask the webview for. `wanted`, or `null` (any camera) when the list is known and the camera is not in
it. The webview gives cameras empty ids until one was opened once; until then the wish is trusted, so the right
camera opens first and the preview does not start twice.

## Target

```ts
export interface Target { name: string; size: string | null; primary: boolean; window: boolean }
```

A `DisplayInfo` in words. `size` is `"2560 by 1440"`, or `null` for a window or an unmeasured screen.

## parseTarget

```ts
export function parseTarget(t: DisplayInfo, index: number): Target
```

`index` is the place in the whole list. The first entry is the main screen even when its label does not say so. A
screen Windows only knows as `\\.\DISPLAY2` becomes "Screen 2"; a real monitor name is kept. A window takes its
title through `windowName`.

### Used by

- `src/hud/home/sources.tsx`, `src/hud/pages/ScreensPage.tsx`, `src/hud/take/SourceSheet.tsx`.

## windowName

```ts
export function windowName(label: string): string
```

A window's title without the `App: ` in front. A title that is really a program's path becomes the program's name without its extension.

## cleanDeviceLabel

```ts
export function cleanDeviceLabel(raw: string): string
```

The product's own name out of the wrapping Windows puts around it: `"Microphone (3- Insta360 Link 2C)"` becomes
`"Insta360 Link 2C"`. It drops the category (Microphone, Microphone Array, Headset, Headset Microphone, Headset
Earphone, Headphones, Speakers, Line In), the counting prefix, and the `(Windows Virtual Camera)` ending. Only the
words change; the id is what is sent.

### Used by

- `src/hud/home/sources.tsx`.

## isOwnProcessWindow

```ts
export function isOwnProcessWindow(t: DisplayInfo): boolean
```

True for TCursor's own window when Windows reports it by its program path. Rust already leaves out the one titled
"TCursor"; this catches the moment before a window has its title.

### Used by

- `src/hud/devices/useDevices.ts` - drops it from the list.
