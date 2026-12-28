# src/editor/inspectors/graphic/layers/InnerFields.tsx

A graphic that lies in another one.

## InnerFields

```tsx
export function InnerFields({ part, send }: Pick<GraphicProps, "send"> & { part: Part }): JSX.Element
```

Its words, its tables and what else could stand in its place. A change goes into the `art` of its part, and the rest of the outer graphic stays as it is.
