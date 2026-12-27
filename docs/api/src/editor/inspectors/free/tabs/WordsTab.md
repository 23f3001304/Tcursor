# src/editor/inspectors/free/tabs/WordsTab.tsx

The first part of the page: the letters, how they are shown, their shape and their time.

## WordsTab

```tsx
export function WordsTab({ time, ...p }: FreeProps & { time: ReactNode }): JSX.Element
```

`time` are the times of the block, which belong to one text alone. An arc without a bend gets one, or the choice would do nothing.

### Behaviours

- `change one thing at a time`
- `bend as soon as they lie on an arc, and say what does nothing yet`
- `cannot be widened in letters that come in one width`
