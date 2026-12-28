# src/editor/stage/StageNotice.tsx

The one card that says something could not be opened or saved, over the stage: a warning sign, a title, a sentence and a button ("Try again" unless it is told another name). Taken out of `StageMedia` so that a video that does not open and an edit file that cannot be read look the same.

## Notice

```ts
export interface Notice { title: string; text: string; onRetry: () => void; button?: string }
```

`title` says what did not work, in plain words; `text` is the reason, Rust's own sentence where there is one. `button` names the button when there is nothing to try again: "Continue" after edits that could not be read.

## StageNotice

```ts
export function StageNotice(notice: Notice): JSX.Element
```

It fills the nearest positioned parent (`.e-media-err` in `stage.css`), so it stands on the stage or, before a recording has opened, in the empty editor.

### Used by

- `src/editor/stage/StageMedia.tsx` - the video did not open.
- `src/editor/stage/Stage.tsx` - `StageProps.notice`, from `useEditorSession`.
