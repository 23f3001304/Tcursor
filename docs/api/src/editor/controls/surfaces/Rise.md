# src/editor/controls/surfaces/Rise.tsx

How the content of a page arrives: group after group, from a little below.

## Rise

```tsx
export function Rise({ id, children, className }): JSX.Element
```

When `id` changes, the old content fades out and the new content's `Item` groups rise in one after another. Nothing animates on first mount. Under reduced motion the change is instant.

## Item

```tsx
export const Item: ({ children, className }) => JSX.Element
```

One group (`e-group`) of a page. The blur filter is removed when it has arrived.
