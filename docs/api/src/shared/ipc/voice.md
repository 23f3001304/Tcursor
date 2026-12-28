# src/shared/ipc/voice.ts

The commands of `make/voice/commands.rs`.

## Voice

```ts
export interface Voice {
  name: string;
  about: string;
  language: string;
}
```

A voice.

## Speakers

```ts
export interface Speakers {
  by: string;
  voices: Voice[];
  usual: string;
  told: boolean;
}
```

Who can speak now.

## voiceList

```ts
export const voiceList = () => invoke<Speakers>("voice_list");
```

All voices.

## voiceSay

```ts
export const voiceSay = (folder: string, of: Say) => invoke<Speech>("voice_say", { folder, of });
```

Says something and puts the file into the project.

## voiceStop

```ts
export const voiceStop = () => invoke<void>("voice_stop");
```

Stops it.

## voiceSample

```ts
export const voiceSample = (voice: string) => invoke<ArrayBuffer>("voice_sample", { voice });
```

A short sentence with a voice.

## onVoiceNow

```ts
export const onVoiceNow = (heard: (now: MakeNow) => void) =>
  listen<MakeNow>("voice-now", (e) => heard(e.payload));
```

How far it is.
