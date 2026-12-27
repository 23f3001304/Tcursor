# src/editor/inspectors/parts/itemFixture.tsx

The shared setup for the page tests. Every test opens `ItemPage` with a small document and some picked ids, then checks which ops were sent. That way the tests cover the fan-out, the free room and the page together, and say nothing about markup.

## ZOOM

A zoom from 1.0 to 3.6 s at 2.2 times.

## FX

A spotlight that sets nothing of its own.

## TEXT

A title in the middle of the picture.

## CLICKFX

The project's spotlight settings.

## docWith

```ts
export const docWith = (over: Partial<EditDoc>) => EditDoc
```

An empty document with `CLICKFX` and the given lists.

## PRESETS

The five layouts, with a hidden camera in Screen only and a hidden screen in Camera only.

## ops

Every op sent since the test began.

## DUR

The length of the recording, 10 seconds.

## useItemPage

```ts
export function useItemPage(): void
```

Mounts and removes the React root around each test, clears `ops`, and opens every Fine-tune and every fold of the free text.

## open

```ts
export function open(
  over: Partial<EditDoc>,
  ids: string[],
  more?: More,
  Around?: ComponentType<{ children: ReactNode }>,
): void
```

Shows the page for these picks. `more` overrides any of the editor's props. `Around` is what the page needs around it, such as the app's dialogs.

## text

The page's text.

## named

The control with this `data-name`.

## slider

The slider with this name.

## shownAt

The number a slider shows.

## lit

The names of the lit options in a group of cards, segments or colours.

## button

The button with this text.

## press

Clicks that button.

## choose

Clicks an option in a group.

## flip

Clicks a switch.

## key

Presses a key on a slider. A key commits at once, without the delay of a drag.

## type

Types into a field, and leaves it unless told not to.

## setTime

Types into a time field.

## fromPicker

Opens a picker and clicks one of its rows.
