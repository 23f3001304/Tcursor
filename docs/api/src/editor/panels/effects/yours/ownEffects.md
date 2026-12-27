# src/editor/panels/effects/yours/ownEffects.ts

The effects a person kept, in the app's settings (`own_effects`). Each function gives back new settings, or the same ones when there is nothing to do.

## addOwn

```ts
export function addOwn<S extends WithOwn>(s: S, name: string, k: Look): S
```

Keeps what is on the block, with what its sliders are set to, so it comes back just like this.

## renameOwn

```ts
export function renameOwn<S extends WithOwn>(s: S, id: string, name: string): S
```

## removeOwn

```ts
export const removeOwn = <S extends WithOwn>(s: S, id: string): S
```

### Behaviours

- `hold everything, with the sliders where they stand, the length and the new name`
- `each have a name and an id of their own`
- `can be renamed, but not to a name that is taken`
