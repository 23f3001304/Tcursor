# src/editor/panels/graphics/yours/make/MakeBox.tsx

The field "Make a picture" on the shelf Yours.

## KINDS

```tsx
const KINDS: { value: Making; label: string; title: string }[] = [
```

The kinds of pictures.

## SOLID

```tsx
const SOLID: (typeof KINDS)[number]
```

The kind that is offered only when 3D models are set up.

## SHOW

```tsx
const SHOW: Record<Making, string>
```

An example for each kind, shown in the empty field.

## MakeBox

```tsx
export function MakeBox({ openSettings }: { openSettings: ()
```

Leads to the settings as long as nothing is set up.

## Fields

```tsx
function Fields({ setup }: { setup: MakeStatus })
```

The kind, what it should look like, the words, and how far it is.
