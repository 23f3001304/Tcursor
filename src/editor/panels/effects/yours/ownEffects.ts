import type { OwnEffect } from "../../../../hud/settings/settings";
import { asItIs } from "../../../../shared/made/made";
import type { Look } from "../../../../shared/looks/types";
import { nameError, nextId } from "../../layout/named";

interface WithOwn {
  own_effects?: OwnEffect[];
}

// What is on the block, with what its sliders are set to, so it comes back just like this.
export function addOwn<S extends WithOwn>(s: S, name: string, k: Look): S {
  const list = s.own_effects ?? [];
  if (!k.made || nameError(name, list)) return s;
  const said = name.trim();
  const secs = Math.max(0.1, (k.end_ms - k.start_ms) / 1000);
  const one = { id: nextId("oe", list), name: said, secs, made: { ...asItIs(k.made, k.set), name: said } };
  return { ...s, own_effects: [...list, one] };
}

export function renameOwn<S extends WithOwn>(s: S, id: string, name: string): S {
  const list = s.own_effects ?? [];
  if (nameError(name, list, id)) return s;
  const said = name.trim();
  const next = list.map((o) => (o.id === id ? { ...o, name: said, made: { ...o.made, name: said } } : o));
  return { ...s, own_effects: next };
}

export const removeOwn = <S extends WithOwn>(s: S, id: string): S => ({
  ...s,
  own_effects: (s.own_effects ?? []).filter((o) => o.id !== id),
});
