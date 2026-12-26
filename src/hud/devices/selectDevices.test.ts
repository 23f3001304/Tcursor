import { describe, expect, it } from "vitest";
import {
  cleanDeviceLabel,
  isOwnProcessWindow,
  parseTarget,
  resolveId,
  wantedId,
  windowName,
} from "./selectDevices";

describe("resolveId", () => {
  const mics = [{ id: "m1" }, { id: "m2" }];

  it("keeps the pick while it is there, else takes the first", () => {
    expect(resolveId(mics, "m2")).toBe("m2");
    expect(resolveId(mics, "gone")).toBe("m1");
    expect(resolveId(mics, null)).toBe("m1");
  });

  it("is null when there is nothing to pick", () => {
    expect(resolveId([], "m1")).toBeNull();
  });
});

describe("wantedId", () => {
  it("drops a camera that is gone, so the camera opens with any that is there", () => {
    expect(wantedId([{ id: "c1" }], "c9")).toBeNull();
    expect(wantedId([{ id: "c1" }], "c1")).toBe("c1");
  });

  it("trusts the pick while the ids are not known yet", () => {
    expect(wantedId(null, "c1")).toBe("c1");
    expect(wantedId([{ id: "" }], "c1")).toBe("c1");
  });
});

describe("parseTarget", () => {
  const screen = (label: string, at: number) =>
    parseTarget({ id: `display:${at}`, label, kind: "display" }, at);

  it("names a screen by its number and says its size in words", () => {
    expect(screen("Display 1: \\\\.\\DISPLAY1 (2560x1440, Primary)", 0)).toEqual({
      name: "Screen 1",
      size: "2560 by 1440",
      primary: true,
      window: false,
    });
    expect(screen("Display 2: \\\\.\\DISPLAY2 (1920x1080)", 1)).toMatchObject({
      name: "Screen 2",
      primary: false,
    });
  });

  it("copes with a screen that has no size", () => {
    expect(screen("Display 1: \\\\.\\DISPLAY1 (Primary)", 0)).toMatchObject({ name: "Screen 1", size: null });
    expect(screen("Display 3: \\\\.\\DISPLAY3", 2)).toMatchObject({ name: "Screen 3", primary: false });
  });

  it("keeps a monitor's own name", () => {
    expect(screen("DELL U2720Q (3840x2160)", 1)).toMatchObject({ name: "DELL U2720Q", size: "3840 by 2160" });
  });

  it("a window has its title and is never the primary screen", () => {
    expect(parseTarget({ id: "window:0x1", label: "App: Notepad", kind: "window" }, 0)).toEqual({
      name: "Notepad",
      size: null,
      primary: false,
      window: true,
    });
  });
});

describe("windowName", () => {
  it("shortens a program's path to its name", () => {
    expect(windowName("App: C:\\Program Files\\Tool\\tool-host.exe")).toBe("tool-host");
  });
  it("leaves a normal title alone, slashes and all", () => {
    expect(windowName("App: a/b notes.txt - Notepad")).toBe("a/b notes.txt - Notepad");
  });
});

describe("cleanDeviceLabel", () => {
  it("unwraps a Windows category-wrapped device name with cpal's numeric prefix", () => {
    expect(cleanDeviceLabel("Microphone (3- Insta360 Link 2C)")).toBe("Insta360 Link 2C");
  });
  it("preserves nested parens in the unwrapped product name", () => {
    expect(cleanDeviceLabel("Microphone (Realtek(R) Audio)")).toBe("Realtek(R) Audio");
  });
  it("unwraps a Headset-category label", () => {
    expect(cleanDeviceLabel("Headset (WH-1000XM4 Hands-Free AG Audio)")).toBe(
      "WH-1000XM4 Hands-Free AG Audio",
    );
  });
  it("strips a numeric enumeration prefix with no category wrapper", () => {
    expect(cleanDeviceLabel("2- USB Audio Device")).toBe("USB Audio Device");
  });
  it("drops the Windows Virtual Camera driver-shim suffix", () => {
    expect(cleanDeviceLabel("Insta360 Link 2C (Windows Virtual Camera)")).toBe("Insta360 Link 2C");
  });
  it("leaves an already-clean label untouched", () => {
    expect(cleanDeviceLabel("Realtek(R) Audio")).toBe("Realtek(R) Audio");
  });
  it("unwraps a two-word 'Headset Microphone' category (Bluetooth/USB headset mic endpoint)", () => {
    expect(cleanDeviceLabel("Headset Microphone (2- Realtek(R) Audio)")).toBe("Realtek(R) Audio");
  });
  it("unwraps a two-word 'Microphone Array' category (built-in laptop array mic)", () => {
    expect(cleanDeviceLabel("Microphone Array (Realtek High Definition Audio)")).toBe(
      "Realtek High Definition Audio",
    );
  });
  it("unwraps a two-word 'Headset Earphone' category", () => {
    expect(cleanDeviceLabel("Headset Earphone (2- Realtek(R) Audio)")).toBe("Realtek(R) Audio");
  });
  it("leaves a two-word category name with no parenthetical untouched", () => {
    expect(cleanDeviceLabel("Headset Microphone")).toBe("Headset Microphone");
  });
});

describe("isOwnProcessWindow", () => {
  it("flags this process's raw-path window", () => {
    expect(
      isOwnProcessWindow({
        id: "window:0x1",
        label: "App: C:\\Users\\x\\tcursor-scaffold.exe",
        kind: "window",
      }),
    ).toBe(true);
  });
  it("does not flag an unrelated window", () => {
    expect(isOwnProcessWindow({ id: "window:0x2", label: "App: Notepad", kind: "window" })).toBe(false);
  });
  it("does not flag a display, even if its label matched the pattern by coincidence", () => {
    expect(isOwnProcessWindow({ id: "display:0", label: "tcursor-scaffold.exe", kind: "display" })).toBe(
      false,
    );
  });
});
