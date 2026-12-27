# src/editor/controls/fields/Slider.tsx

The editor's slider: one box with the name and the value inside it. Drag anywhere in the box, or focus it and use the keys. The value can be clicked to type a number (`SliderValue.md`).

## COMMIT_DEBOUNCE_MS

```ts
const COMMIT_DEBOUNCE_MS = 80
```

`onChange` usually saves the edit document, so during a drag it is called at most once in this time.

## TYPE_SLOP_PX

```ts
const TYPE_SLOP_PX = 4
```

A press on the value becomes a drag only after it has moved this far. Less than that is a click, which opens typing.

## PULL_MAX_PX

```ts
const PULL_MAX_PX = 14
```

The most the box gives when dragged past an end.

## Slider

```tsx
export function Slider({ value, min, max, step, onChange, disabled, ariaLabel, label, formatValue, usual }: {
  value: number; min: number; max: number; step?: number; onChange: (v: number) => void;
  disabled?: boolean; ariaLabel?: string; label?: string; formatValue?: (v: number) => string; usual?: number;
}): JSX.Element
```

- `step` is 0.01 unless given.
- `label` puts the name and value in the box; without it the slider is bare and needs `ariaLabel`.
- The fill starts at zero when the range goes both sides of it, otherwise at the left.
- The thumb shows a local value while you drag, so it follows the pointer at once. It is dropped when `value` changes from what it was when the gesture began (`shouldClearOverride`), so a clamped value or an undo still shows.
- Release, cancel and lost capture all end the drag and send the last value. A pending value is also sent on unmount.
- A key or a typed number is sent at once. The keys are handled by `sliderKeyValue` (`sliderMath.md`) and stop here, so editor shortcuts do not also run.
- `usual` is the value a double click goes back to. Without it a double click does nothing.
- With reduced motion the fill jumps and the box does not stretch.

*Why `grip` is declared before the effect that measures:* it starts to listen in an effect of its own, and a size set before that never reaches it.

Tests: `Slider.test.tsx`.
