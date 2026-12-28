// Runs of colours that belong together, from dark to light.
export interface Palette {
  name: string;
  tones: readonly string[];
}

export const PALETTES: readonly Palette[] = [
  { name: "Ink on paper", tones: ["#16181d", "#f1ede2"] },
  { name: "Blue print", tones: ["#1b2a5e", "#f3efe4"] },
  { name: "Red poster", tones: ["#1b1512", "#e8321f", "#f6e7cf"] },
  { name: "Pocket games", tones: ["#1c2e1f", "#3e6243", "#8fae4c", "#d3e39a"] },
  { name: "First computers", tones: ["#101014", "#c24bb7", "#4fc7d9", "#f4f4f0"] },
  { name: "Green screen", tones: ["#06100b", "#1f7a4c", "#8dffb9"] },
  { name: "Amber screen", tones: ["#120a04", "#a3540f", "#ffc45e"] },
  { name: "Evening", tones: ["#171a33", "#5b3f86", "#e0605f", "#ffc98b"] },
  { name: "Harbour", tones: ["#14213d", "#2a7f9e", "#e4572e", "#f3b61f", "#f7f1e1"] },
  { name: "Forest", tones: ["#13231c", "#3f6b4b", "#b9a45a", "#f0e9d2"] },
];

const bright = (hex: string): number => {
  const [r, g, b] = [1, 3, 5].map((i) => parseInt(hex.slice(i, i + 2), 16));
  return 0.299 * r + 0.587 * g + 0.114 * b;
};

// The colours of a palette in the places of an effect: its darkest one goes where the darkest was, so paper
// stays lighter than ink. A shorter run gives some of them twice only when there are more places.
export function inPlaces(palette: Palette, tones: readonly string[]): string[] {
  const order = tones.map((t, i) => ({ i, v: bright(t) })).sort((a, b) => a.v - b.v);
  const last = Math.max(1, tones.length - 1);
  const out = [...tones];
  order.forEach(({ i }, rank) => {
    out[i] = palette.tones[Math.round((rank / last) * (palette.tones.length - 1))];
  });
  return out;
}

const same = (a: readonly string[], b: readonly string[]) =>
  a.length === b.length && a.every((t, i) => t.toLowerCase() === b[i].toLowerCase());
export const isPalette = (palette: Palette, tones: readonly string[]): boolean =>
  same(inPlaces(palette, tones), tones);
