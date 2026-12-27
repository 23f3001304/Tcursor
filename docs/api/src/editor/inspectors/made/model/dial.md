# src/editor/inspectors/made/model/dial.ts

How the slider of an effect stands in the panel.

## Dial

```ts
export interface Dial { min; max; step; shown: (value) => number; kept: (shown) => number; text: (shown) => string }
```

## dialOf

```ts
export function dialOf({ from, to, at }: Knob): Dial
```

Small numbers are shares and shown in percent. Whole numbers go in steps of one, everything else in steps fine enough for its range.

### Behaviours

- `shows a share in percent and everything else as it is`
- `counts in whole numbers where only those are meant`
- `is fine enough for something tiny`
- `gives back what it was given, for every slider there is`
