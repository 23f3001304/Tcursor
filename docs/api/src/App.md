# src/App.tsx

Top-level view controller for TCursor's Tauri webview. Owns the single discriminated-union `view` state that switches the window between the floating HUD recorder and the windowed post-record editor. The window resize/move between the two modes is driven here so neither child has to know about the Tauri window API.

## View

```ts
type View = { v: "hud" } | { v: "editor"; folder: string }
```

Internal union describing which screen is active. When `v` is `"editor"`, `folder` carries the project path passed down to `Editor`.

## App

```tsx
export function App(): JSX.Element
```

Renders either `<Hud>` or `<Editor>` based on `view`, and manages the window size transition between them.

### Props

None. `App` is the application root mounted by `main.tsx`.

### Behavior

**State.** `view` starts as `{ v: "hud" }`. It transitions to `{ v: "editor", folder }` in `openEditor` and back to `{ v: "hud" }` in `closeEditor`. No other state lives here; recording state belongs to `Hud` and edit state belongs to `Editor`.

**`openEditor(folder)`.** It calls `openEditorWindow` (resizable, not always on top, smallest size 880 by 560, placed where it was last time; see `editor/shell/window/editorWindow.md`), then `setCapturable(true)` so the editor can be screen captured, then switches the view. Each step runs through `safe()`, so one failure does not stop the rest.

**`closeEditor()`.** `setCapturable(false)`, always on top again, not resizable, no smallest size (the editor's minimum would stop the window shrinking), the size of the recorder card (`hudSize("idle")`), centred. Then the view switches to the recorder.

**Startup (`useEffect` on `[]`, runs once).**
First applies the stored theme: `getSettings()` then `applyTheme(s.ui.theme, s.ui.accent)`, which stamps `data-theme` on the document root and sets `--accent`. `Hud` re-applies the theme on every settings change and OS theme flip, but a launch that goes straight to the editor never mounts the HUD, so without this line an "always light" or "always dark" preference would only take effect once the HUD had been shown. Failures are swallowed; the stylesheet's `prefers-color-scheme` fallback stands until the settings arrive.
Then the cold-start file association: calls `getLaunchProject()`; a non-null folder means this process was launched by double-clicking a `.tcursor` file, and calls `openEditor(folder)` to route straight to the editor instead of the HUD. A normal launch resolves `null` and nothing happens - the effect runs after the initial render, so the HUD still mounts first and is briefly visible before the switch on a `.tcursor` launch. Failures (rejected promise) are swallowed; there is nothing useful to show if this fails. *Warm-launch is not covered:* if TCursor is already running when another `.tcursor` is opened, the OS starts a second process rather than notifying this one - see the Rust `LaunchProject` doc comment.

**Render.**
A ternary -- no `AnimatePresence` here. `Editor` receives `folder` and `onClose`. `Hud` receives `onEdit`, which is `openEditor`. When `view.v` is `"hud"` the `Editor` is fully unmounted; its local state (playback position, selection, doc) is discarded when the user goes back to the HUD.

The editor branch renders a fragment: `<Editor>`, `<InterfaceEffects />` (`src/editor/effects/InterfaceEffects.tsx`), the editor's click-ripple overlay, and `<Asks />` (`src/shared/asks/Asks.tsx`), the questions of an AI.

*Why it mounts here and not inside the editor.* It is separate from the editor's tree and portals itself into the `.editor` element, so it gets the editor's colour variables; see [InterfaceEffects](editor/effects/InterfaceEffects.md).

*Why only on the editor branch.* The HUD has its own motion language and no ripples, and rendering the overlay there would leave a window-wide `pointerdown` listener attached across every recording. Unmounting with the view is what guarantees it costs nothing while the app is doing its actual job.

### Notes

- `getCurrentWindow()` is called once per render inside the component; for a single-window Tauri app this is cheap and avoids a hook.
- Within `openEditor` itself, `setView` DOES wait for the whole resize/center/capturable sequence above (each step is `await`ed in order, `safe()`-wrapped so one failing op cannot block the rest) - it is the last line, run only once every prior step has settled.
- `Hud`'s own "Open Project" button reaches `openEditor` through the identical `onEdit` prop, not through `getLaunchProject` - the two entry points (double-click vs. in-app button) converge on the same `openEditor(folder)` call.
- **`onEdit` returns a promise and callers must await it.** The recorder waits for `openEditor` to finish before it resets its own window size, or the two resizes of the same window would race.
