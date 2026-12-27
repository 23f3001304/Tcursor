# src/editor/panels/effects/yours/MakeOwn.tsx

The card "Make your own" on the Yours page.

## MakeOwn

```tsx
export function MakeOwn({ p }: { p: Pick<ShellProps, "plan" | "edits"> }): JSX.Element
```

Two ways to begin. In words: the AI writes the effect, and what it did is shown like every other answer. By hand: a simple effect on the picture, on the window, as a change or in space is added at the playhead, with the fold of its formulas open.

### Behaviours

- `asks the AI for an effect in plain words`
- `begins with a simple one by hand, with its formulas open`
