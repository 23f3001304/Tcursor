# src/shared/made/types.ts

The shape of an effect that somebody wrote: a person, the AI, or a ready-made one that was opened. It is all data. The Rust twin is `src-tauri/src/edit/made/`, which leaves out what is as usual.

## On

```ts
export type On = "picture" | "window" | "cut" | "space";
```

What it works on. It decides which look of the catalogue it is (`made-picture`, `made-cut`, ...).

## Beyond

```ts
export type Beyond = "stretch" | "mirror" | "repeat" | "nothing";
```

What is seen past the edge of the picture.

## Of

```ts
export type Of = "window" | "picture" | "next" | "stills" | "words" | "tones";
```

What lies on the sheets.

## Under

```ts
export type Under = "picture" | "next" | "tone";
```

What is seen behind the sheets.

## PixelKey

```ts
export type PixelKey
```

The formulas of a part that works on every point.

## SheetKey

```ts
export type SheetKey
```

The formulas of a part that makes sheets in space.

## FormulaKey

```ts
export type FormulaKey = PixelKey | SheetKey;
```

## Pixels

```ts
export type Pixels = Partial<Record<PixelKey, string>> & { words?: boolean; beyond?: Beyond };
```

`words` means only the letters of the text, not the picture behind them.

## Sheets

```ts
export type Sheets = Partial<Record<SheetKey, string>> & {
  of?: Of; under?: Under; many?: number; cells?: [across: number, down: number];
  wrap?: boolean; glass?: boolean; eye?: number;
};
```

`cells` is how finely a sheet is divided, so that it can bend. `eye` is how wide the camera sees, in degrees.

## Part

```ts
export type Part = { pixels: Pixels } | { sheets: Sheets };
```

## Knob

```ts
export interface Knob { key: string; name: string; from: number; to: number; at: number; names?: string[] }
```

A slider. The formulas know its value by `key`. With `names` it is a choice, and the value is 0 for the first.

## Word

```ts
export interface Word { text: string; font: string; weight: number }
```

A word whose letters the formulas of an effect use as shapes.

## Made

```ts
export interface Made {
  like?: string; name: string; say?: string; on: On; knobs?: Knob[]; tones?: string[];
  come: number; go: number; ease: Ease; fps?: number; ground?: number;
  word?: Word | null; past?: number; flash?: string; parts: Part[];
}
```

`like` is the ready-made one it began with. `come` and `go` are in seconds. `fps` 0 or missing is as smooth as the video. `past` is how many seconds it looks back, `flash` the formula of how bright it flashes.

## MadeChange

```ts
export type MadeChange = { [K in keyof Omit<Made, "word">]?: Made[K] | null } & { word?: Partial<Word> | null };
```

A list takes the place of the old one, `null` puts something back, a part of the word leaves the rest of it as it is, and another `like` begins again from that one. The same `like` changes nothing.
