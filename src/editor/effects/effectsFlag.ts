let on = true;

export function interfaceEffectsOn(): boolean {
  return on;
}

export function setInterfaceEffects(v: boolean): void {
  on = v;
}
