# src/editor/controls/surfaces/Disclosure.tsx

A "Fine-tune" row that hides a page's finer controls until asked for.

## readDisclosure

```ts
export function readDisclosure(id: string, start = false): boolean
```

The remembered state from `tcursor.panel.more.<id>`. With nothing stored, or when storage fails, it is `start`.

## writeDisclosure

```ts
export function writeDisclosure(id: string, open: boolean): void
```

Silent when storage fails: forgetting the state is better than a page that throws.

## openDisclosure

```ts
export function openDisclosure(id: string): void
```

Stores open and tells a mounted row with that id to open. It is how the Ask box can show a setting that is folded away (`ask/box/showSetting.ts`).

## Disclosure

```tsx
export function Disclosure({ id, label = "Fine-tune", start = false, note, children }): JSX.Element
```

- Pages keep their open state apart by `id`. `start` is the state before the user has chosen.
- `note` is a quiet word at the end of the row, for what is in use inside.
- While closed the children are not in the tree, so they take no Tab stop.
- After opening, the row is scrolled to the top.
- Under reduced motion it opens at once.

### Behaviours

- `only ever reports open for the exact stored flag`
- `keys panels apart, so one panel's More does not open another's`
- `starts closed, with its content out of the tree (and so out of the tab order)`
- `remembers the state it was left in, per panel`
- `labels itself Fine-tune unless the caller says otherwise`
