# src/editor/panels/effects/pages/WholeList.tsx

The effects that are on for the whole video, which have no block on the timeline.

## WholeList

```tsx
export function WholeList({ p, spotlightOff }): JSX.Element | null
```

A press picks the effect, so its page opens on the right. The cross turns it off. "Spotlight all the time" is a project setting and has nothing to pick. `null` when nothing is on.
