const BARS = [
  [3.2, 6],
  [7.2, 12],
  [11.2, 17],
  [15.2, 10],
  [19.2, 5],
] as const;

// What is heard: a sound, somebody who speaks, and music.
export const SOUND_MARKS = {
  sound: (
    <g className="g-bars">
      {BARS.map(([x, h]) => (
        <rect key={x} x={x - 0.4} y={12 - h / 2} width="2.6" height={h} rx="1.3" />
      ))}
    </g>
  ),
  voice: (
    <>
      <path
        d="M7 4h10a5 5 0 0 1 5 5v4a5 5 0 0 1-5 5h-5.4L7.2 21.4V18H7a5 5 0 0 1-5-5V9a5 5 0 0 1 5-5Z"
        opacity=".36"
      />
      <rect x="6.6" y="9" width="2.4" height="4" rx="1.2" />
      <rect x="10.8" y="7" width="2.4" height="8" rx="1.2" />
      <rect x="15" y="9" width="2.4" height="4" rx="1.2" />
    </>
  ),
  music: <path d="M9.4 6.4 20.4 3.8v11.4a3.8 3.2 0 1 1-2.2-2.9V8.6l-6.6 1.6v7.2a3.8 3.2 0 1 1-2.2-2.9Z" />,
};
