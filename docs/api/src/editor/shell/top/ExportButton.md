# src/editor/shell/top/ExportButton.tsx

The Export button, which grows into a small sheet for the choices, the progress and the result.

## ExportButton

```tsx
export function ExportButton({ folder, state }): JSX.Element
```

- Starting an export saves the choices and closes the sheet, so editing can go on. The button then shows a ring and the percentage.
- When the export finishes or fails, the sheet opens by itself. Closing it clears the result.
- A press outside or Escape closes it. Escape is stopped here so it does not also act on the editor, and keys typed in the sheet do not reach the shortcuts.
