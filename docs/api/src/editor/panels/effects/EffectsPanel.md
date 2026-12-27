# src/editor/panels/effects/EffectsPanel.tsx

The Effects page: a search field, one tab for each kind of effect, and what is on for the whole video.

## EffectsPanel

```tsx
export function EffectsPanel({ p, picture }: { p: ShellProps; picture: string }): JSX.Element
```

- **Tabs** (`tabs.ts`): Studio (the ready-made effects), Yours (`yours/YoursPage.tsx`), Basics (zoom, text, time and colour), the seven groups of the catalogue, and Mixes. The one that was open last opens again, the first time it is Studio.
- **Studio** has its effects under small headings. The plain effects that one of your own begins with are no cards.
- **Words** begins with the ready texts under small headings (`sectionsOf`), then the older word effects.
- **Search** (`timeline/add/findThings.ts`), which finds ready-made and kept ones too: while there are words in the field, the tabs and everything else make way for what was found, and each card says which tab it lives in.
- **On for the whole video** (`pages/WholeList.tsx`) is at the top of every tab, since those effects have no block on the timeline.
- A click adds at the playhead, and a card can also be dragged onto the timeline. An effect that belongs to the whole video is turned on at once.
- A new text, or an effect with words, moves the keyboard to its words.
- "Cut silence" removes every quiet part.
- The older four effects are under Point out. "Spotlight all the time" is there too: it is a project setting, not a block.
- The colour settings are `LookFields`.

### Behaviours

- `is what the page opens on, with every ready-made effect in its group`
- `does not show the plain effects that one of your own begins with`
- `keeps the four older effects with the ones that point something out`
- `has a tab for every group and the mixes, and shows all of each`
- `remembers the tab`
- `looks in every tab at once and says where each one lives`
- `is listed at the top, can be picked and turned off`
- `adds a new effect with a click`
- `adds the one you click at the playhead`
- `speeds up or cuts out the part at the playhead`
- `keeps the spotlight on for the whole video`
- `shows the nine colour looks without opening anything, and sets a look whole`
