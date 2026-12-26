# src/editor/shell/top/TopBar.tsx

The editor's title bar.

## TopBar

```tsx
export function TopBar({ name, onBack, onUndo, onRedo, canUndo, canRedo, aspect, onAspect, locked, more, onSettings, children }): JSX.Element
```

Back, name, undo, redo, the video shape, Settings, More, then `children` (the Export button) and the window buttons. The empty space moves the window. `locked` disables the shape menu.
