# src/editor/shell/top/exportChoice.ts

The export choices and how they are remembered.

## FORMATS

```ts
export const FORMATS: readonly { value: "mp4" | "webm" | "gif"; label: string; title: string }[]
```

## SIZES

```ts
export const SIZES: readonly { value; label; title? }[]
```

## RATES

```ts
export const RATES: readonly { value; label }[]
```

## qualityOf

```ts
export const qualityOf: (crf: number) => number
```

The encoder's CRF as a percentage where higher is better. CRF 18 is 100, CRF 28 is 0.

## crfOf

```ts
export const crfOf: (quality: number) => number
```

## readExportChoice

```ts
export function readExportChoice(): ExportSettings
```

The last choice. Each field that is not a known value falls back to its default on its own.

## writeExportChoice

```ts
export function writeExportChoice(s: ExportSettings): void
```

### Behaviours

- `reads as a percentage where higher is better, and survives the round trip`
- `starts from the defaults and keeps what was last used`
- `falls back field by field when the stored value is not one the app knows`
