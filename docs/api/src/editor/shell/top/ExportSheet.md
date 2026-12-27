# src/editor/shell/top/ExportSheet.tsx

The four contents of the export sheet.

## ExportOptions

```tsx
export function ExportOptions({ value, onChange, onStart }): JSX.Element
```

Format and size, with frame rate and quality under Fine-tune. GIF has no quality slider.

## ExportRunning

```tsx
export function ExportRunning({ pct, startedAt, onCancel }): JSX.Element
```

The sun that rises with the export, the percentage, the time left (updated every second) and Cancel.

## ExportDone

```tsx
export function ExportDone({ path, onAgain }): JSX.Element
```

The sun at full day, which hops once, the file name, "Show file" and "Export again".

## ExportFailed

```tsx
export function ExportFailed({ error, onAgain }): JSX.Element
```
