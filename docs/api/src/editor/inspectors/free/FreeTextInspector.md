# src/editor/inspectors/free/FreeTextInspector.tsx

The page of a picked free text.

## Tab

```tsx
export type Tab = "words" | "look" | "motion" | "effect";
```

## FreePageProps

```tsx
export interface FreePageProps extends ItemProps {
  look: Look;
  edits: LookEdits;
  plan: Asker;
  pics: Stills;
  now: () => number;
  onRemove: () => void;
}
```

`now` is the playhead, `pics` the pictures the engine draws of ready-made parts.

## FreeTextInspector

```tsx
export function FreeTextInspector(p: FreePageProps): JSX.Element
```

From the top: a line to describe a change, the words, and four parts: Words, Look, Motion and Effect (`inspectors/made/EffectTab.md`). The part that was open last stays open for the next text.

- Every change is one `update_look` with only what changed in `words`, so with several texts picked it reaches all of them.
- What belongs to one text alone is hidden then: the line of words, the times and the single steps.

### Behaviours

- `draws a shape with the words, and changes it`
- `are typed in one field, and wait for a pause`
- `change one thing at a time`
- `bend as soon as they lie on an arc, and say what does nothing yet`
- `cannot be widened in letters that come in one width`
- `takes a ready style and a ready texture, and gives the texture back`
- `shows a formula that does not work, and does not keep it`
- `lies on a flat ground, which can be taken away again`
- `is kept under a name, used again and taken out`
- `takes a ready one, or none`
- `opens a step, changes it and takes it out`
- `is only changed as a whole for more than one text`
- `asks the assistant with what is typed in the line at the top`

### Used by

`ItemPage`
