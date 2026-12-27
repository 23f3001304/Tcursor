# src/shared/art/swap.ts

Another ready-made graphic in place of one.

## swapChange

```ts
export function swapChange(art: Art, key: string): ArtChange | null
```

What the person wrote goes along where the other one has a place for it: texts by the name of their part when they are not the example any more, and a table when it has enough values. Style, letters, colours and a background that was changed stay. `null` for a name that is not known.

### Behaviours

- `takes the own words along where the other one has a place for them`
- `leaves out what was never changed, so the other one shows its own example`
- `takes a table along when it has enough values`
- `keeps a background that was changed by hand`
- `does nothing for a name that is not known`
