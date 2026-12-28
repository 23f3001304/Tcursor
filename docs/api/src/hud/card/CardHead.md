# src/hud/card/CardHead.tsx

The 48px head of the card. The whole strip drags the window except its buttons.

## CardHead

```ts
export function CardHead({ title, onBack, onDemo, onRecordings, onSettings, onMinimize, onClose }: {
  title: string; onBack?: () => void; onDemo: () => void; onRecordings: () => void; onSettings: () => void;
  onMinimize: () => void; onClose: () => void;
}): JSX.Element
```

- With no `onBack` it is the first screen: the name, "Let TCursor record a demo", Recordings, Settings, then the two window buttons.
- With `onBack` it is any other page: Back, the page's title, the two window buttons. One way in, one way out.

### Used by

- `src/hud/card/IdleCard.tsx`.
