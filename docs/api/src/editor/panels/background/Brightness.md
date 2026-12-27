# src/editor/panels/background/Brightness.tsx

A brightness for every layer of the picture by itself.

## Brightness

```tsx
export function Brightness({ settings, webcam, save }): JSX.Element
```

Video and background, and the webcam when there is one: 0% is black, 100% as it came, 200% twice as bright. A double click puts one back. The background's is `background.dim` the other way round, the other two are `settings.light`. Words have theirs on their own page, and the whole picture has one under Colour on the Effects page.
