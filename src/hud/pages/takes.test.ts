import { describe, expect, it } from "vitest";
import type { RecentProject } from "../../shared/ipc";
import { friendlyDate, lengthOf, takenAt, wordsOf } from "./takes";

const at = (...p: [number, number, number, number, number]) => new Date(...p).getTime();
const NOW = at(2026, 11, 26, 20, 0);
const say = (ms: number) => friendlyDate(ms, NOW, "en-GB");

describe("friendlyDate", () => {
  it("says today and yesterday by the calendar, not by 24 hours", () => {
    expect(say(at(2026, 11, 26, 19, 38))).toBe("Today, 19:38");
    expect(say(at(2026, 11, 25, 23, 59))).toBe("Yesterday, 23:59");
  });

  it("names the day this year, and the year before that", () => {
    expect(say(at(2026, 11, 12, 9, 5))).toMatch(/^Sat,? 12 Dec, 0?9:05$/);
    expect(say(at(2025, 5, 3, 9, 5))).toBe("3 Jun 2025");
  });
});

describe("lengthOf", () => {
  it("reads as a clock, with hours only when there are any", () => {
    expect([lengthOf(7000), lengthOf(412_000), lengthOf(3_723_000)]).toEqual(["0:07", "6:52", "1:02:03"]);
  });

  it("says nothing when the length is not known", () => {
    expect([lengthOf(null), lengthOf(undefined), lengthOf(0)]).toEqual(["", "", ""]);
  });
});

describe("wordsOf", () => {
  const ms = at(2026, 11, 26, 19, 38);
  const take: RecentProject = {
    folder: "C:\\v\\rec",
    name: `rec-${ms}`,
    opened_unix_ms: NOW,
    duration_ms: 412_000,
    poster: null,
  };

  it("titles a recording by when it was made", () => {
    expect(takenAt(take)).toBe(ms);
    expect(wordsOf(take, NOW, "en-GB")).toEqual({ title: "Today, 19:38", note: "6:52" });
  });

  it("calls a film without a recording a film and leaves out the length of its empty video", () => {
    const film = { ...take, name: `film-${ms}`, duration_ms: 1000 };
    expect(wordsOf(film, NOW, "en-GB")).toEqual({ title: "Film", note: "Today, 19:38" });
  });

  it("keeps a name the owner gave it", () => {
    expect(wordsOf({ ...take, name: "Product demo", opened_unix_ms: ms }, NOW, "en-GB")).toEqual({
      title: "Product demo",
      note: "Today, 19:38 · 6:52",
    });
  });
});
