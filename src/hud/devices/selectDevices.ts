export interface DisplayInfo {
  id: string;
  label: string;
  kind?: string;
}
export interface AudioInfo {
  id: string;
  label: string;
}

export function resolveId(list: readonly { id: string }[], wanted: string | null): string | null {
  return list.some((d) => d.id === wanted) ? wanted : (list[0]?.id ?? null);
}

export function wantedId(list: readonly { id: string }[] | null, wanted: string | null): string | null {
  const known = list?.some((d) => d.id) ?? false;
  return known && !list!.some((d) => d.id === wanted) ? null : wanted;
}

export interface Target {
  name: string;
  size: string | null;
  primary: boolean;
  window: boolean;
}

export function parseTarget(t: DisplayInfo, index: number): Target {
  if (t.kind === "window") return { name: windowName(t.label), size: null, primary: false, window: true };
  const m = /^(.*) \((?:(\d+)x(\d+)(, Primary)?|(Primary))\)$/.exec(t.label);
  return {
    name: screenName(m ? m[1] : t.label, index),
    size: m?.[2] ? `${m[2]} by ${m[3]}` : null,
    primary: Boolean(m?.[4] || m?.[5]) || index === 0,
    window: false,
  };
}

function screenName(label: string, index: number): string {
  const own = label.replace(/^Display \d+: /, "").trim();
  return !own || /^\\\\\.\\DISPLAY\d+$/i.test(own) ? `Screen ${index + 1}` : own;
}

export function windowName(label: string): string {
  const own = label.replace(/^App: /, "");
  if (!/^([a-zA-Z]:\\|\\\\)/.test(own)) return own;
  return (own.split(/[\\/]/).pop() ?? own).replace(/\.[a-zA-Z0-9]{1,6}$/, "");
}

export function cleanDeviceLabel(raw: string): string {
  let s = raw.trim();
  const wrapped =
    /^(?:Microphone(?:\s+Array)?|Headset(?:\s+(?:Microphone|Earphone))?|Headphones?|Speakers?|Line In)\s*\((.+)\)$/i.exec(
      s,
    );
  if (wrapped) s = wrapped[1];
  s = s.replace(/^\d+-\s*/, "");
  s = s.replace(/\s*\(Windows Virtual Camera\)$/i, "");
  return s.trim();
}

export function isOwnProcessWindow(t: DisplayInfo): boolean {
  return t.kind === "window" && /(?:^|[\\/])tcursor-scaffold\.exe$/i.test(t.label);
}
