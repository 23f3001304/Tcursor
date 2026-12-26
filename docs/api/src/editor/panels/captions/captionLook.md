# src/editor/panels/captions/captionLook.ts

The values behind the caption look controls: defaults, ready made looks, ranges and colours. Data only, so it can be tested without drawing.

## DEFAULT_CAPTION_STYLE

```ts
export const DEFAULT_CAPTION_STYLE: CaptionStyle
```

## CaptionLook

```ts
export type CaptionLook = "box" | "plain" | "word";
```

## lookOf

```ts
export const lookOf: (s: CaptionStyle) => CaptionLook
```

`word` when the spoken word is highlighted, else `box` or `plain` by the box switch.

## LOOK_PARTS

```ts
export const LOOK_PARTS: Record<CaptionLook, Pick<CaptionStyle, "pill" | "highlight">>
```

What picking a look sets. `word` also has a box.

## SIZE_RUNG_PCT

```ts
export const SIZE_RUNG_PCT: Record<CaptionSize, number>
```

The line height of small, medium and large, in percent of the frame height. It mirrors the Rust `CaptionSize::height_frac`.

## LINE_PCT_MIN

```ts
export const LINE_PCT_MIN = 2.0;
```

The ends of the text size slider. The range is what a person would want; all three sizes lie inside it.

## LINE_PCT_MAX

```ts
export const LINE_PCT_MAX = 6.0;
```

## LINE_PCT_STEP

```ts
export const LINE_PCT_STEP = 0.1;
```

## ANIM_MS_MAX

```ts
export const ANIM_MS_MAX = 600;
```

The longest time a line takes to appear.

## ANIM_MS_STEP

```ts
export const ANIM_MS_STEP = 20;
```

## captionLinePct

```ts
export const captionLinePct: (s: CaptionStyle) => number
```

`font_pct` when it is above 0, else the value of `size`. `0` means "use the size".

## ANIMATIONS

```ts
export const ANIMATIONS: { value: CaptionAnim; label: string; title: string }[]
```

The ways a line can appear. Each title says what the viewer sees. "Words" says that it fades when a line has no word timings.

## TEXT_COLORS

```ts
export const TEXT_COLORS: NamedColor[]
```

Colours that stay readable over video.

## HIGHLIGHT_COLORS

```ts
export const HIGHLIGHT_COLORS: NamedColor[]
```

## PILL_COLORS

```ts
export const PILL_COLORS: NamedColor[]
```

The box colours.

### Used by

- `CaptionTuning.tsx`, `CaptionsPanel.tsx`, `timeline/menus/captionItems.tsx`.

### Behaviours

- `reads back the look it wrote`
- `reads a project that never touched the slider off its size rung`
- `lights the rung the fine size sits exactly on, and no rung between two`
- `puts every rung inside the slider's own range, so picking one never pins the thumb`
