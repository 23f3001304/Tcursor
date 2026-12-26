# src/editor/hooks/input/keyJobs.ts

Says what each editor shortcut does.

## keyJobs

```ts
export function keyJobs(a: {
  editing: Editing; picks: Picks; dur: number; timeRef: RefObject<number>;
  onSeek: (ms: number) => void; onPlayToggle: () => void; onOverlay: () => void;
  setAimOn: Dispatch<SetStateAction<boolean>>; escOwned: boolean;
}): KeyJobs
```

- Arrows step one thirtieth of a second, or one second with Shift, and keep the playhead in view.
- Escape undoes one thing at a time: a drag in progress, then nothing more if `escOwned` (something else wants the key), then AI suggestions, then the pick and aiming.
- Adding a title also focuses its words.

### Used by

- `src/editor/Editor.tsx`.
