export type Hex = string;

export const isHex = (v: string): boolean => /^#[0-9a-f]{6}$/i.test(v);
