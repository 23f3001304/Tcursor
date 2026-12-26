# src/hud/home/sources.tsx

The words and pictures of the source rows, shared by the card and the sheet of the pill.

## SOURCE_ICONS

```ts
export const SOURCE_ICONS: Record<"screen" | "window" | "camera" | "mic" | "sound", JSX.Element>
```

One icon per source, 18px.

## targetWords

```ts
export function targetWords(targets: DisplayInfo[], id: string | null): { name: string; note: string; window: boolean }
```

The two lines of the screen row. With one screen it is just "Screen"; with several it has its number or its name. A window is "Window" with its title under it.

## deviceMenu

```ts
export function deviceMenu(
  list: readonly Device[] | null, value: string | null, onPick: (id: string) => void,
): RowMenu | undefined
```

The list a camera or microphone row opens, or `undefined` when there is nothing to choose from.

## deviceNote

```ts
export function deviceNote(list: readonly Device[] | null, id: string | null, none: string): string
```

The quiet second line of a row: the device in use, "Looking for one" before the first answer, or `none`.
