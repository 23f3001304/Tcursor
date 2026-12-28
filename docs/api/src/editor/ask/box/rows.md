# src/editor/ask/box/rows.tsx

Builds the rows under the ask field: ideas, things to add, settings and the AI request.

## AskRow

```ts
export interface AskRow { id: string; label: string; more?: string; icon: ReactNode; run: () => void }
```

One row of the list.

## askRows

```ts
export function askRows(p: ShellProps, query: string): AskRow[]
```

With an empty query it returns ideas that fit what is picked (`ideasFor`).

With words it returns up to 3 things to add, ready-made effects, texts, mixes, graphics, sounds, music and what the user brought included (a leading "add" is ignored; names that start with the words go first), up to 4 settings and one "Ask for" row:

- Things whose name starts with the words come before settings. Other matches come after.
- The AI row goes first when there are more than two words or nothing else matched, since a longer phrase is likely a request. Otherwise it goes last, so Enter finds the thing.
- Adding a text, ready-made or not, or an effect with words, also moves focus to them.

### Used by

- `src/editor/ask/box/AskBox.tsx`.
