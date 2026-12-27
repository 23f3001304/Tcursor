# src/editor/ask/box/AskBox.tsx

The one field for asking for a change or finding anything. It sits in the timeline's tool row and has the id `e-ask`, which `Ctrl K` focuses.

## AskBox

```tsx
export function AskBox({ p }: { p: ShellProps }): JSX.Element
```

The bar has two faces. While the AI has suggestions waiting (`plan.rows`) it shows their count, **Discard** and **Keep**. Otherwise it is the input.

- Focused, it lists rows from `askRows`. Arrows move, Enter runs the lit row, Escape leaves and quietens the AI's message. Keys stop here so editor shortcuts do not also fire.
- While words are typed an **Ask** button sends them to the AI. While the AI looks, the field is disabled and shows **Looking** with a **Stop** button, and `DoingCard` tells what it does.
- The placeholder names the picked thing ("Change this zoom") so the person knows a short request applies to it. An effect of the catalogue is called "this effect", because its own name reads badly there (`nounOf`). Cuts and clips do not get this.
- The foot of the list names the AI and leads to its settings (`WayLine`).
- `NeedsCard` opens when something is missing before the AI can start.
- `useAskStart` lets other pages put the beginning of a sentence into the field, for the person to finish (`ask/startAsk.md`).
- The list itself is `cards/RowsCard.tsx`.
- An error or a note with no suggestions shows as a card above the bar (`SaidCard`), only while the field is closed.
- `PlanCard` opens when there is more than one suggestion, or a note.
- Rows are pressed with `preventDefault` so the input does not blur and close the list before the click lands.
- The text stays after choosing an idea or "Ask for", so it can be read while the AI looks. It is cleared when the AI's phase returns to idle with nothing to say.

### Used by

- `src/editor/timeline/bar/Tools.tsx`.
