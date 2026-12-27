# src/editor/stage/reel/player.ts

Keeps the engine's pictures a little ahead of the playhead. It talks to the engine only through a `ReelPort`, so it is tested without one.

## AHEAD

```ts
export const AHEAD = 20;
```

How many frames ahead of the playhead are fetched.

## LATE

```ts
export const LATE = 30;
```

How old a picture may be, in frames, before the stage draws its own instead.

## JUMP

```ts
const JUMP = 90;
```

A playhead further than this past what was fetched is a jump, not a slow player.

## RETRY_MS

```ts
const RETRY_MS = 3000;
```

How long a failed run is left alone before a new one is tried.

## PULLERS

```ts
const PULLERS = 2;
```

How many requests run at once.

## ReelPort

```ts
export interface ReelPort<P> { open, next, stop, decode }
```

The engine as the player sees it: start a run, take the next picture, stop, and turn a JPEG into a picture.

## Roll

```ts
interface Roll<P> { id, gen, low, high, pics, live, failed, wake }
```

One run: its edit generation, the frames it still holds, and the pullers waiting for the playhead to move.

## freshest

```ts
const freshest = <P>(r: Roll<P>, frame: number): number | null
```

The newest held frame at or before `frame`, not older than `LATE`.

## Player

```ts
export class Player<P extends { close: () => void }>
```

Holds the current run and the one before the last edit, which shows until the new one has caught up.

### Player::start

```ts
start(folder: string, gen: number, outMs: number)
```

Starts a new run. The one before stops fetching and is kept while it has pictures.

### Player::covers

```ts
covers(gen: number, frame: number): boolean
```

Whether the current run will reach this frame by itself. A run that failed counts as covering for `RETRY_MS`.

### Player::aim

```ts
aim(outMs: number)
```

Tells the pullers where a resting playhead is, so its pictures are there when the video starts. Pictures far behind it are closed. After a jump past the last picture everything before the playhead goes, because the engine leaves out what lies in between.

### Player::at

```ts
at(outMs: number, sticks = false): P | null
```

The picture to show while the video runs, and the playhead the pullers follow. Older pictures are closed. `sticks` keeps the last one up when there is none.

### Player::still

```ts
still(gen: number, frame: number): P | null
```

Exactly this picture of this edit, or none.

### Player::ready

```ts
ready(gen: number, frame: number): boolean
```

Whether there is no point in waiting any longer: the picture is there, the engine is already past it and a slightly older one can stand in, or the run has failed.

### Player::close

```ts
close()
```

Closes every picture and stops the engine's run.

### Player::wake

```ts
private wake()
```

Lets pullers that have enough look again at how far ahead they are.

### Player::prune

```ts
private prune(r: Roll<P>, from: number)
```

Closes pictures before `from`.

### Player::drop

```ts
private drop(r: Roll<P> | null): null
```

Stops a run and closes its pictures.

### Player::roll

```ts
private async roll(r: Roll<P>, folder: string)
```

Opens the run and pulls with `PULLERS` requests. An error marks it failed.

### Player::pull

```ts
private async pull(r: Roll<P>)
```

Takes the next picture until there are none, waiting while it is `AHEAD` frames in front. Each answer is the frame number as 4 little-endian bytes and a JPEG. A picture older than what is shown is closed. A run that brought nothing is marked failed.
