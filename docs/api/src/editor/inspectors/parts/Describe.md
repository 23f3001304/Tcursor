# src/editor/inspectors/parts/Describe.tsx

One line to say in plain words what should become of the picked thing.

## Asker

```tsx
export type Asker = Pick<Plan, "phase" | "ask" | "stop">;
```

## Describe

```tsx
export function Describe({ plan, label, placeholder, asks }: {
  plan: Asker; label: string; placeholder: string; asks?: (said: string) => string;
}): JSX.Element
```

Return or the arrow asks the assistant, with what is picked as what the request is about. `asks` makes the wish of what was typed, for where nothing is picked. While it works the line waits and has a Stop. What comes back is shown at the ask field like every other answer.

### Behaviours

- `asks the assistant with what is typed in the line at the top`

### Used by

`FreeTextInspector`, `MadeInspector`, `MakeOwn`
