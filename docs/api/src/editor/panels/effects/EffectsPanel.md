# src/editor/panels/effects/EffectsPanel.tsx

The Effects page: things to add, time effects, the whole video switch and colour.

## EffectsPanel

```tsx
export function EffectsPanel({ p, picture }: { p: ShellProps; picture: string }): JSX.Element
```

- A click adds at the playhead; a card can also be dragged onto the timeline. The second click of a double click is ignored, so one thing is not added twice.
- A new text moves the keyboard to its words.
- "Cut silence" removes every quiet part.
- "Spotlight all the time" is a project setting, not a block.
- The colour settings are `LookFields`.

### Behaviours

- `shows every effect by name`
- `adds the one you click at the playhead`
- `speeds up or cuts out the part at the playhead`
- `keeps the spotlight on for the whole video`
- `shows the nine colour looks without opening anything, and sets a look whole`
