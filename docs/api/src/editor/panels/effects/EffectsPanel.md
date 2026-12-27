# src/editor/panels/effects/EffectsPanel.tsx

The Effects page: everything there is on one long page, with a search field and a way to jump, and what is on for the whole video.

## EffectsPanel

```tsx
export function EffectsPanel({ p, picture }: { p: ShellProps; picture: string }): JSX.Element
```

- **One page** (`shelves/shelves.md`): every effect stands on it, under the heading of its group. The plain effects that one of your own begins with are no cards.
- **The bar** stays at the top: the search field, and "Go to", a picker that names the shelf in view and jumps to another one (`shelves/useShelves.md`).
- **Search** (`timeline/add/findThings.ts`), which finds ready-made and kept ones too: while there are words in the field, the page makes way for what was found, and each card says which shelf it stands on.
- **On for the whole video** (`pages/WholeList.tsx`) is at the top, since those effects have no block on the timeline.
- A click adds at the playhead, and a card can also be dragged onto the timeline. An effect that belongs to the whole video is turned on at once.
- A new text, or an effect with words, moves the keyboard to its words.
- "Cut silence" removes every quiet part.
- The older four effects are under Point out. "Spotlight all the time" is there too: it is a project setting, not a block.
- The shelf Colour is `LookFields`.

### Behaviours

- `keeps the four older effects with the ones that point something out`
- `shows every effect there is on one page, under the name of its group`
- `shows the ready texts by kind, and the older word effects after them`
- `names every shelf with how much is on it, and rolls there`
- `begins at the shelf that another page asked for, once`
- `looks on every shelf at once and says where each one lives`
- `finds a ready text by its name and by what it says`
- `finds the tools for time, and says so when there is nothing`
- `is listed at the top, can be picked and turned off`
- `is marked on its card`
- `is not there while nothing is on`
- `adds a new effect with a click`
- `adds the one you click at the playhead`
- `speeds up or cuts out the part at the playhead`
- `keeps the spotlight on for the whole video`
- `shows the nine colour looks without opening anything, and sets a look whole`
