# src/editor/inspectors/look/fields/CoverNote.tsx

The note on the page of a change-over that another one hides.

## CoverNote

```tsx
export function CoverNote({ look, looks, onFront }): JSX.Element | null
```

Says which one covers it and has a button that brings this one to the front. `null` when nothing does.

### Behaviours

- `says which change-over covers it and brings it to the front`

### Used by

`LookInspector`, `MadeInspector`
