# src/editor/panels/layout/LooksList.tsx

The saved layout looks.

## LooksList

```tsx
export function LooksList({ appearance, onApply }): JSX.Element
```

The built-in look, then the saved ones. A name applies the look to this video. Saved ones can be renamed or deleted. "Save this look" stores the current appearance. "Use for new recordings" writes it to the app's settings. When the current appearance already is that one, the button reads "New recordings start like this" and is disabled.
