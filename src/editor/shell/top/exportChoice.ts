import { DEFAULT_EXPORT_SETTINGS, type ExportSettings } from "../../../shared/ipc";

const KEY = "tcursor.editor.export";
const CRF_BEST = 18;
const CRF_SMALL = 28;

export const FORMATS = [
  { value: "mp4", label: "MP4", title: "Plays everywhere" },
  { value: "webm", label: "WebM", title: "Smaller, for the web" },
  { value: "gif", label: "GIF", title: "Short loops, no sound" },
] as const;

export const SIZES = [
  { value: "source", label: "Original", title: "The size of the recording" },
  { value: "p720", label: "720" },
  { value: "p1080", label: "1080" },
  { value: "p1440", label: "1440" },
  { value: "p2160", label: "4K" },
] as const;

export const RATES = [
  { value: "f30", label: "30 fps" },
  { value: "f60", label: "60 fps" },
  { value: "source", label: "As recorded" },
] as const;

export const qualityOf = (crf: number): number =>
  Math.round(((CRF_SMALL - crf) / (CRF_SMALL - CRF_BEST)) * 100);
export const crfOf = (quality: number): number =>
  Math.round(CRF_SMALL - (quality / 100) * (CRF_SMALL - CRF_BEST));

export function readExportChoice(): ExportSettings {
  try {
    const v = JSON.parse(localStorage.getItem(KEY) ?? "{}") as Partial<ExportSettings>;
    const known = <T extends string>(all: readonly { value: T }[], x: unknown, or: T): T =>
      all.find((o) => o.value === x)?.value ?? or;
    const d = DEFAULT_EXPORT_SETTINGS;
    const crf = v.quality_crf;
    return {
      format: known(FORMATS, v.format, d.format),
      resolution: known(SIZES, v.resolution, d.resolution),
      fps: known(RATES, v.fps, d.fps),
      quality_crf: typeof crf === "number" && crf >= CRF_BEST && crf <= CRF_SMALL ? crf : d.quality_crf,
    };
  } catch {
    return DEFAULT_EXPORT_SETTINGS;
  }
}

export function writeExportChoice(s: ExportSettings): void {
  try {
    localStorage.setItem(KEY, JSON.stringify(s));
  } catch {}
}
