# src/editor/menu/types.ts

The shapes of a menu and the small functions over its items.

## MenuRow

```ts
export interface MenuRow {
  label: string; icon?: ReactNode; keys?: string; more?: string; on?: boolean;
  bad?: boolean; off?: boolean; picture?: string; sub?: MenuItem[]; rest?: MenuRow[]; run?: () => void;
}
```

`keys` shows the shortcut, `more` the current value, `on` a tick, `bad` a destructive row, `off` a disabled one, `picture` a CSS background image. `rest` are rows of the submenu that are only found by typing, for a list too long to show.

## MenuItem

```ts
export type MenuItem = "-" | MenuRow
```

`"-"` is a separator line.

## MenuSpec

```ts
export interface MenuSpec { title: string; hint: string; items: MenuItem[]; ask?: (text: string) => void }
```

`hint` is the search field's placeholder. `ask` adds the AI row.

## MenuPoint

```ts
export interface MenuPoint { x: number; y: number }
```

## isRow

```ts
export const isRow = (i: MenuItem | undefined): i is MenuRow
```

## tidy

```ts
export function tidy(items: (MenuItem | false | null | undefined)[]): MenuItem[]
```

Drops false entries and separators that would be first, last or doubled. So callers can write `condition && row`.

## searchMenu

```ts
export function searchMenu(items: MenuItem[], query: string): MenuRow[]
```

A flat list of matches. Submenu rows, and those in `rest`, are searched with their parent's label and are shown as "Parent: child".

## stepRow

```ts
export function stepRow(items: MenuItem[], from: number, by: 1 | -1): number
```

The next row that can be picked, wrapping round. `-1` when none can.
