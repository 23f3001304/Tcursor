# src/editor/inspectors/made/MadeInspector.tsx

The page of a picked effect that somebody made. Its name is written over in the title of the page (`ItemPanel`).

## MadePageProps

```tsx
export interface MadePageProps extends LookPageProps { picked: readonly Look[]; plan: Asker; pics: Stills }
```

## MadeInspector

```tsx
export function MadeInspector(p: MadePageProps): JSX.Element | null
```

From the top: what it does, a line to describe a change, its word if it has one (`fields/OwnWord.md`), its sliders and colours, the flat colour behind it (`parts/behind/Background.md`), its place, how it comes and goes, on for the whole video or its times, another one to start from, its formulas, and keep, reset and remove.

- Only what its formulas listen to is there: the strength with `s`, the place with `ax` or `near`, coming and going with `p`.
- With several picked, a change reaches all of them. The sliders stay when they are the same ones. What belongs to one alone is hidden.

### Behaviours

- `says what it does and shows its sliders with the values they have`
- `shows only what its formulas listen to`
- `writes the word of an effect in letters of its own`
- `has no whole video and no times for a change-over`
- `asks the AI for a change`
- `starts from another one, or goes back to how it was`
- `is kept for every video, under a name of its own`
- `changes several of one kind at once, without the formulas`

### Used by

`ItemPage`
