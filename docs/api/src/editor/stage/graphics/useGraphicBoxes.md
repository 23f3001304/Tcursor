# src/editor/stage/graphics/useGraphicBoxes.ts

The room of every graphic of this moment.

## useGraphicBoxes

```ts
export function useGraphicBoxes(looks: readonly Look[], frame: MaskFrame, canvasW: number, canvasH: number, t: number): GraphicBox[]
```

The engine is asked again only when the drawing itself changes, because where it stands is known here.

### Behaviours

- `has the room of every graphic of this moment`
- `asks the engine again when the drawing changes, not when it is moved`
