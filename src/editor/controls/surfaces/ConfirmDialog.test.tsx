// @vitest-environment jsdom
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { ConfirmDialog } from "./ConfirmDialog";

let root: Root, host: HTMLDivElement;
const onConfirm = vi.fn();
const onCancel = vi.fn();
const outside = vi.fn();

const show = (open: boolean, more: Partial<Parameters<typeof ConfirmDialog>[0]> = {}) =>
  act(() => {
    root.render(
      <>
        <button id="opener">Open</button>
        <ConfirmDialog
          open={open}
          title="Delete all captions?"
          body="You can undo this."
          confirmLabel="Delete"
          onConfirm={onConfirm}
          onCancel={onCancel}
          {...more}
        />
      </>,
    );
  });
const sheet = () => host.querySelector<HTMLElement>("[role=alertdialog]")!;
const button = (name: string) =>
  [...sheet().querySelectorAll("button")].find((b) => b.textContent === name || b.ariaLabel === name)!;
const press = (key: string, more: KeyboardEventInit = {}) =>
  act(() => {
    const e = new KeyboardEvent("keydown", { key, bubbles: true, cancelable: true, ...more });
    document.activeElement!.dispatchEvent(e);
  });

beforeEach(() => {
  (globalThis as unknown as { IS_REACT_ACT_ENVIRONMENT: boolean }).IS_REACT_ACT_ENVIRONMENT = true;
  host = document.createElement("div");
  host.className = "editor";
  document.body.appendChild(host);
  const inner = host.appendChild(document.createElement("div"));
  root = createRoot(inner);
  window.addEventListener("keydown", outside);
  show(false);
  host.querySelector<HTMLElement>("#opener")!.focus();
});
afterEach(() => {
  act(() => root.unmount());
  host.remove();
  window.removeEventListener("keydown", outside);
  vi.clearAllMocks();
});

describe("ConfirmDialog", () => {
  it("opens in the editor's own box with focus on Cancel, and gives focus back", () => {
    show(true);
    expect(sheet().closest(".editor")).toBe(host);
    expect(sheet().getAttribute("aria-labelledby")).toBe(sheet().querySelector("h2")!.id);
    expect(document.activeElement).toBe(button("Cancel"));
    show(false);
    expect(document.activeElement!.id).toBe("opener");
  });

  it("Escape cancels and Enter confirms once, and no key reaches the editor behind it", () => {
    show(true);
    press("Escape");
    expect(onCancel).toHaveBeenCalledTimes(1);
    press("Enter");
    press("Enter", { repeat: true });
    expect(onConfirm.mock.calls).toEqual([[false]]);
    press("Delete");
    press("z", { ctrlKey: true });
    expect(outside).not.toHaveBeenCalled();
  });

  it("keeps Tab inside, and Enter then belongs to the button it is on", () => {
    show(true);
    button("Delete").focus();
    press("Tab");
    expect(document.activeElement).toBe(button("Cancel"));
    press("Tab", { shiftKey: true });
    expect(document.activeElement).toBe(button("Delete"));
    press("Enter");
    expect(onConfirm).not.toHaveBeenCalled();
  });

  it("passes on the switch, which starts off again each time", () => {
    show(true, { dontAskLabel: "Do not ask again" });
    act(() => button("Do not ask again").click());
    act(() => button("Delete").click());
    show(false);
    show(true, { dontAskLabel: "Do not ask again" });
    act(() => button("Delete").click());
    expect(onConfirm.mock.calls).toEqual([[true], [false]]);
  });

  it("is red only for something that destroys", () => {
    show(true);
    expect(button("Delete").className).toContain("solid");
    show(true, { danger: true });
    expect(button("Delete").className).toContain("red");
  });

  it("takes a key back when focus was lost to the page", () => {
    show(true);
    (document.activeElement as HTMLElement).blur();
    press("Delete");
    expect(outside).not.toHaveBeenCalled();
    expect(sheet().contains(document.activeElement)).toBe(true);
  });
});
