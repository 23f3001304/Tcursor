# src/hud/parts/SourceRow.tsx

One source: a coloured tile, its name, the device in use, and a switch.

## RowMenu

```ts
export interface RowMenu { options: Choice[]; value: string | null; onPick: (id: string) => void }
```

The devices a row offers.

## SourceRow

```ts
export function SourceRow({ hue, icon, name, note, menu, onOpen, on, onSwitch }: {
  hue: "blue" | "green" | "cyan" | "amber"; icon: ReactNode; name: string; note: string;
  menu?: RowMenu; onOpen?: () => void; on?: boolean; onSwitch?: (on: boolean) => void;
}): JSX.Element
```

- `menu` makes the words open a list under the row (a small arrow down after the device). `onOpen` makes them go to
  another page (an arrow at the right). With neither, the words are plain text and cannot be pressed.
- `on` false drains the colour out of the tile. `onSwitch` is the switch; without it there is none.

### Used by

- `src/hud/home/HomePage.tsx`, `src/hud/take/SourceSheet.tsx`.
