# src/editor/effects/effectsFlag.ts

The on/off switch for the editor's interface effects (`InterfaceSettings.interface_effects`), as a small module store.

It is a module value and not a React context, so it needs no provider and can be read from a plain event handler. It starts `true`, because the settings read is async and most people have the effects on.

## interfaceEffectsOn

```ts
export function interfaceEffectsOn(): boolean
```

The current value. [InterfaceEffects](InterfaceEffects.md) seeds its state from it.

## setInterfaceEffects

```ts
export function setInterfaceEffects(v: boolean): void
```

Stores a new value.
