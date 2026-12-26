# src/editor/shell/side/Sidebar.tsx

The tool sidebar: the rail, the section's page and the width grip.

## Sidebar

```tsx
export function Sidebar({ section, hasWebcam, wallpaper, shut, openSection, grip, children }): JSX.Element
```

`shut` leaves only the rail. The page heading can move the window. What is picked on the timeline or the picture does not change this sidebar; that has its own panel.
