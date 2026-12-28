import { useEffect, useState } from "react";
import type { SheetSize } from "../window/hudSize";

export type Page = "home" | "screens" | "recordings" | "settings" | "demo";
export type SourceView = "rows" | "screen" | "camera" | "mic";

export const sheetSize = (view: SourceView | null): SheetSize =>
  view === null ? "shut" : view === "rows" ? "rows" : "list";

export function useViews(recording: boolean) {
  const [page, setPage] = useState<Page>("home");
  const [sources, setSources] = useState<SourceView | null>(null);

  useEffect(() => {
    if (recording) return;
    setSources(null);
    setPage("home");
  }, [recording]);

  const away = page !== "home" || sources !== null;
  useEffect(() => {
    if (!away) return;
    const onKey = (e: KeyboardEvent) => {
      if (e.key !== "Escape" || e.defaultPrevented) return;
      setPage("home");
      setSources((s) => (s === null || s === "rows" ? null : "rows"));
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [away]);

  return { page, setPage, sources, setSources };
}
