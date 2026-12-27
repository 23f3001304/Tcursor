# src/editor/inspectors/look/fields/Setting.tsx

One setting of an effect, with the control that fits its kind.

## MAX_LETTERS

```ts
export const MAX_LETTERS = 400;
```

The longest text an effect can take. The engine does not accept a longer one (`MAX_WORDS` in `export/looks/catalog.rs`), so the box stops there.

## isShort

```ts
export const isShort = (s: LookSetting): boolean
```

Whether the choices fit on one line next to the name: at most three, and few letters. If not, the setting is a list to open.

## Setting

```tsx
export function Setting({ s, value, onChange }): JSX.Element
```

An amount is a slider in percent, a colour is `LiveColour`, words are a text box, and a choice is a row of segments or a list.
