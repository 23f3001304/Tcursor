# src/shared/art/read/tables.ts

The tables of a drawing, with what each of their rows has, and changes to them. The engine replaces a table as a whole, so every change has all rows.

## MAX_ROWS

```ts
export const MAX_ROWS = 400
```

The most rows the engine takes.

## Table

```ts
export interface Table { key; name; rows; columns; notes; icons; chart }
```

`columns` are the names of the values, empty ones for values without a name, and none for a list of words. `notes` and `icons` say what a row can have. `chart` is the chart that shows it, with the rows it holds up and what stands behind its numbers.

## tablesOf

```ts
export function tablesOf(art: Art): Table[]
```

All tables that a person can change. One whose rows have no names, such as the places of confetti, is left out.

## cellOf

```ts
export const cellOf = (r: Row, at: number): number
```

The value of a row in one column.

## withCell

```ts
export function withCell(r: Row, at: number, v: number): Row
```

The row with another value there.

## moved

```ts
export function moved<T>(all: readonly T[], from: number, to: number): T[]
```

The list with one thing in another place.

## newRow

```ts
export const newRow = (table: Table): Row
```

A row with as many values as the last one, and an icon if the others have one.

## tableChange

```ts
export function tableChange(table: Table, rows: Row[] | null, shown?: { focus?; after?; columns? }): ArtChange
```

The change for new rows, for how the chart shows them, or for both.

## renamed

```ts
export function renamed(t: Table, rows: readonly Row[], at: number, name: string): ArtChange
```

Another name for a row. One that the chart holds up is held up under its new name.

### Behaviours

- `say what each row has`
- `can all be read, for every ready-made graphic`
- `take a new value in any column`
- `move a row, and begin a new one with as many values as the others`
- `keep a row held up under its new name`
