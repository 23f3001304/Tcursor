import { MAX_PRESET_NAME } from "./layoutPresets";

export interface Named {
  id: string;
  name: string;
}

export function nameError(name: string, list: readonly Named[], except?: string): string | null {
  const said = name.trim();
  if (!said) return "Give it a name.";
  if (said.length > MAX_PRESET_NAME) return `Keep the name under ${MAX_PRESET_NAME} characters.`;
  const taken = list.some((t) => t.id !== except && t.name.trim().toLowerCase() === said.toLowerCase());
  return taken ? `There is already one called "${said}".` : null;
}

export function nextId(prefix: string, list: readonly Named[]): string {
  const used = new Set(list.map((t) => t.id));
  let n = 1;
  while (used.has(`${prefix}${n}`)) n += 1;
  return `${prefix}${n}`;
}
