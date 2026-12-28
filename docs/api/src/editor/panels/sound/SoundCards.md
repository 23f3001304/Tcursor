# src/editor/panels/sound/SoundCards.tsx

The cards of the Sound page.

## SoundCards

```ts
export function SoundCards({ label, things, says, trials, carry, onAdd, }: { label: string; things: readonly Thing[]; says?: (t: Thing) => string; trials: Trials; carry: Carry; onAdd: (t: Thing) => void; })
```

A press on a card plays the sound and another press stops it. Moving over it does nothing. The plus adds it at the playhead, and a card can be dragged onto the timeline.
