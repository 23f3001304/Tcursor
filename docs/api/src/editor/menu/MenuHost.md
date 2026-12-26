# src/editor/menu/MenuHost.tsx

Holds the single open menu for the whole editor.

## useMenu

```ts
export const useMenu: () => { open: (at: MenuPoint, spec: MenuSpec) => void; close: () => void }
```

Outside a `MenuHost` both do nothing.

## below

```ts
export const below = (el: Element): MenuPoint
```

The point just under an element, for a menu opened from a button.

## MenuHost

```tsx
export function MenuHost({ children }: { children: ReactNode }): JSX.Element
```

A menu with no items does not open. A veil behind the menu closes it on a press. Focus goes back to where it was before the menu opened.

### Used by

- `src/editor/shell/EditorShell.tsx`.
