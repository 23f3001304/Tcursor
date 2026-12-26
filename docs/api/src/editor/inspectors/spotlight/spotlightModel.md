# src/editor/inspectors/spotlight/spotlightModel.ts

A spotlight's look: where each value comes from, and how it goes back to the project's.

## SpotlightLook

```ts
export interface SpotlightLook { mode: SpotlightMode; dim: number; radius: number; feather: number }
```

The four values as the video uses them.

## LOOKS

The six looks, the common three first.

## GLOWS

The five glow colours. The colour picker on the row offers any other.

## hasGlow

Whether a look uses the glow colour: Halo and Nebula.

## usualLook

The project's look.

## lookOf

```ts
export function lookOf(e: EffectRegion, fx: ClickFxSettings): SpotlightLook
```

The look of one spotlight. Whatever it does not set comes from the project, and so does a mode this version does not know.

## sameLook

Whether two looks are the same to the eye (0.002 apart at most).

## USE_USUAL

The patch that clears a spotlight's own values. The core reads `global` and `-1` as "not set".

## asUsual

A look as project settings.
