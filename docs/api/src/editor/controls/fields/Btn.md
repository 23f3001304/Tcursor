# src/editor/controls/fields/Btn.tsx

The one push button of the editor's controls.

## Btn

```tsx
export function Btn({ icon, children, kind = "", label, title, pressed, disabled, onClick }): JSX.Element
```

A `button` of class `e-btn` plus `kind` (the look, such as `soft` or `solid`). Without children it also gets `sq`, the square icon button. `label` is the accessible name and the tooltip when `title` is not given. `pressed` sets `aria-pressed`.

It shrinks a little while held. It does not when it is disabled or the system asks for reduced motion.
