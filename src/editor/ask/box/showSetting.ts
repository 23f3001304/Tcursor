import { openDisclosure } from "../../controls/surfaces/Disclosure";
import { openTab, tabForSetting } from "../../panels/effects/tabs";
import type { Setting } from "../words/find";

const FLASH_MS = 1400;
const OPENING_MS = 260;

export function showSetting(s: Setting, open: (section: Setting["section"]) => void): void {
  if (s.deep) openDisclosure(s.section);
  if (s.section === "effects") openTab(tabForSetting(s.name));
  open(s.section);
  const find = () => document.querySelector<HTMLElement>(`.e-page [data-name="${s.name}"]`);
  setTimeout(() => {
    const el = find();
    if (!el) return;
    el.scrollIntoView({ block: "center", behavior: "smooth" });
    el.classList.add("e-found");
    setTimeout(() => el.classList.remove("e-found"), FLASH_MS);
  }, OPENING_MS);
}
