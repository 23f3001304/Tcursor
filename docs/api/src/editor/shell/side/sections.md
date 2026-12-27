# src/editor/shell/side/sections.ts

The sections of the tool sidebar and which one was open.

## Section

```ts
export type Section = "background" | "effects" | "graphics" | "cursor" | "camera" | "layout" | "captions" | "sound";
```

## SECTIONS

```ts
export const SECTIONS: { id: Section; label: string; mark: Mark }[]
```

In the order of the rail.

## sectionsFor

```ts
export const sectionsFor: (hasWebcam: boolean) => typeof SECTIONS
```

Without a webcam there is no Camera section.

## shownSection

```ts
export const shownSection: (id: Section, hasWebcam: boolean) => Section
```

A remembered Camera section shows Background when there is no webcam.

## readSection

```ts
export function readSection(): Section
```

From `tcursor.editor.section`; anything unknown is `background`.

## writeSection

```ts
export function writeSection(id: Section): void
```

### Behaviours

- `is only there when the recording has a webcam`
- `gives way to the background when it was the last page open`
