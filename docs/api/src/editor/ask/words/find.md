# src/editor/ask/words/find.ts

The list of settings the ask field can find, and the search over it.

## Setting

```ts
export interface Setting { name: string; section: Section; words: string; deep?: boolean }
```

`name` must match the `data-name` on the page. `words` are extra search words. `deep` means it is inside the section's fold.

## SETTINGS

```ts
export const SETTINGS: readonly Setting[]
```

One entry for each findable setting. A new setting must be added here to be findable.

## findSettings

```ts
export function findSettings(query: string, hasWebcam: boolean): Setting[]
```

Every word must appear in the name, section or extra words. Settings whose name holds all the words come first. Without a webcam the camera section and the layout settings about the camera are hidden.

### Behaviours

`words.test.ts`: a name match comes first, and the camera is hidden without a webcam.
