# src/editor/shell/item/ItemPanel.tsx

The second sidebar: the page of the picked thing.

## ItemPanel

```tsx
export function ItemPanel({ p, atOnce }: { p: ShellProps; atOnce: boolean }): JSX.Element
```

It slides in while something is picked. It remembers the last pick, so the content stays while it slides out. The heading shows the icon, the name, the time span for a single thing, and a close button that lets the pick go. `atOnce` skips the slide in a narrow window.

### Behaviours

- `is not there until something is picked, then says what and when`
- `lets go of the thing when closed`
