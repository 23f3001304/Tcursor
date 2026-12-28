import type { Objects } from "../hooks/doc/useObjects";
import type { Picking } from "../hooks/input/usePicking";

const noop = () => {};
export const NO_OBJECTS: Objects = {
  found: [],
  now: null,
  trouble: [],
  models: null,
  fetching: null,
  fetchWhy: "",
  fetch: noop,
  stopFetch: noop,
  remove: noop,
  again: noop,
  stop: noop,
};
export const NO_PICKING: Picking = {
  pick: null,
  begin: noop,
  point: noop,
  box: noop,
  person: noop,
  change: noop,
  done: noop,
  stop: noop,
};
