# src/editor/controls/springs.ts

The springs shared by the editor's and the HUD's motion, so things move alike.

## QUICK

```ts
export const QUICK = { type: "spring", stiffness: 520, damping: 36 }
```

For presses and small turns.

## SOFT

```ts
export const SOFT = { type: "spring", stiffness: 300, damping: 26 }
```

For things that slide, grow or appear.

## NONE

```ts
export const NONE = { duration: 0 }
```

The transition used under reduced motion.
