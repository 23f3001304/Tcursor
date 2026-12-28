# src/editor/inspectors/made/fields/Knobs.tsx

The sliders and colours of an effect.

## hasKnobs

```tsx
export const hasKnobs = (look: Look, alike: boolean): boolean
```

Whether there is anything to show. `alike` says whether everything that is picked has the same sliders.

## Knobs

```tsx
export function Knobs({ look, made, alike, send }): JSX.Element
```

A double click puts a slider back. The value it begins with is never written down, so a change of the effect still reaches it. The strength is only there when a formula asks for it. The slider `ground` and the colour it belongs to are left out: they have their own control (`parts/behind/ground.md`).

### Behaviours

- `moves a slider, and puts it back with a double click`

## KnobChoice

```tsx
function KnobChoice({ k, look, send }: Row): JSX.Element
```

A slider with names is a list to choose from. Its usual choice is not written down.
