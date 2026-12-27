import { useEffect, useRef } from "react";

const EVENT = "tcursor:ask";

// Opens the Ask with the beginning of a sentence, for the person to finish.
export const startAsk = (text: string): void =>
  void window.dispatchEvent(new CustomEvent(EVENT, { detail: text }));

export function useAskStart(begin: (text: string) => void): void {
  const latest = useRef(begin);
  latest.current = begin;
  useEffect(() => {
    const on = (e: Event) => latest.current((e as CustomEvent<string>).detail);
    window.addEventListener(EVENT, on);
    return () => window.removeEventListener(EVENT, on);
  }, []);
}
