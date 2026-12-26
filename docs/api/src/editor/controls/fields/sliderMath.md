# src/editor/controls/fields/sliderMath.ts

The arithmetic of the sliders, apart from the component so it can be tested.

## snapToStep

```ts
export function snapToStep(raw: number, min: number, max: number, step: number): number
```

The nearest step counted from `min`, kept inside `min` to `max`, then rounded to the decimals of `step`. The last rounding removes floating point noise.

## sliderKeyValue

```ts
export function sliderKeyValue(key: string, value: number, min: number, max: number, step: number): number | null
```

The new value for a key press: arrows move one step, PageUp and PageDown ten, Home and End go to the ends. `null` for any other key.

### Used by

- `Slider.tsx` and `SliderValue.tsx`.
