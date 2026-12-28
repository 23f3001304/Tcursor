# src/shared/asks/Asks.tsx

The question an AI may have for the person: may it record on this site, may it run a script in this program.

## Asks

```ts
export function Asks(): JSX.Element
```

- It looks for a waiting question every two seconds, because the AI may run in another program.
- A script is shown whole and scrolls. A site is shown with the list of steps.
- Escape and a press beside the sheet mean No. Enter does nothing, so nobody allows something by accident.

### Used by

- `src/App.tsx` - in the editor.
- `src/hud/Hud.tsx` - in the recorder, not during a take.
