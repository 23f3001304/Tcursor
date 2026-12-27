import { expect, it } from "vitest";
import { STATUS } from "./aiFixture";
import { needOf, wayName } from "./aiWay";

it("asks for what is missing, one thing at a time", () => {
  expect(needOf({ ...STATUS, key: false, agreed: false })).toBe("key");
  expect(needOf({ ...STATUS, agreed: false })).toBe("agree");
  expect(needOf(STATUS)).toBeNull();
  expect(needOf({ ...STATUS, way: "own", key: false, agreed: false })).toBe("agree");
  expect(needOf({ ...STATUS, way: "own", key: false })).toBe("own");
  expect(needOf({ ...STATUS, way: "local", key: false, agreed: false })).toBeNull();
});

it("names the AI that answers", () => {
  expect(wayName(STATUS)).toBe("Claude Opus 5.6");
  expect(wayName({ ...STATUS, key: false })).toBe("Claude is not set up yet");
  expect(wayName({ ...STATUS, way: "own" })).toBe("Your own Claude");
  expect(wayName({ ...STATUS, way: "local" })).toBe("The AI on this computer");
});
