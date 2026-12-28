# src/hud/demo/DemoPage.tsx

The page "Let TCursor record a demo": where, what it should show, the planned steps, and one Record button.

## DemoPage

```ts
export function DemoPage({ targets, findTargets, onDone }: {
  targets: DisplayInfo[]; findTargets: () => void; onDone: (folder: string) => Promise<void>;
}): JSX.Element
```

- The place is a website, by its address, or an open window. Only a website has a shape to choose, because a window has
  its own.
- "Plan the steps" fills the list. Without the local model it can only plan a walk down a website, not a window, and a
  line says so. Each step can be changed, moved and removed, and "Add a step" puts one below.
- Record is off until there is a place and every step is complete.
- While TCursor works, the button is a bar with what it does now and Stop. A step that failed says why under itself,
  any other trouble stands above the button.
- When only the person can go on, such as signing in, there is a button that opens the page in TCursor's own browser
  window. That window is used for the recording afterwards.
- With a window chosen, a line says that TCursor uses the real mouse and how to stop it. It stays while it works.
- `onDone` gets the folder of the finished recording and opens it in the editor.

### Used by

- `src/hud/Hud.tsx` - the `demo` page.
