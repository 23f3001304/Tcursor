import { describe, expect, it } from "vitest";
import type { EditDoc } from "../../../shared/edit";
import { stored } from "../../../shared/art/art.fixture";
import { look } from "../../../shared/looks/look.fixture";
import { LOOKS } from "../../../shared/looks/catalog";
import { TEXTS } from "../../../shared/words/recipes";
import { pickedOf } from "../../model/selected";
import { DOC, shellProps } from "../../shell/shellFixture";
import { askRows } from "../box/rows";
import { changeWords } from "./changeWords";
import { ideasFor } from "./ideas";
import { lookSaid } from "./lookWords";

const doc: EditDoc = {
  ...DOC,
  looks: [
    look("k", "tilt", 1000, 5000),
    look("w", "word-by-word", 0, 2000),
    look("f", "free-text", 0, 2000, { words: { text: "Hi", face: { size: 0.2 } } }),
    look("g", "graphic", 0, 2000, { art: stored("big-number") }),
  ],
};
const ask = (text: string, ...picks: string[]) => changeWords(text, doc, picks, { dur: 20_000, dim: 0.5 });

describe("lookSaid", () => {
  it("finds an effect by its name, however it is asked for", () => {
    const said = [
      "confetti",
      "Add confetti",
      "put in some confetti here",
      "Show the confetti effect, please.",
    ];
    expect(said.map((s) => lookSaid(s.replace(",", ""))?.look)).toEqual(Array(4).fill("confetti"));
    expect(lookSaid("page turn")?.look).toBe("page-turn");
  });

  it("knows the ready texts, but an effect of the same name goes first", () => {
    const [ready] = TEXTS.filter((t) => !LOOKS.some((e) => e.name === t.name));
    expect(lookSaid(`add ${ready.name}`)).toMatchObject({ look: "free-text", like: ready.key });
  });

  it("knows the mixes too", () => {
    expect(lookSaid("add the golden hour mix")).toMatchObject({ id: "mix", look: "golden" });
  });

  it("leaves everything else to the AI", () => {
    const said = ["make it more exciting", "add confetti when I press save", "", "add"];
    expect(said.map(lookSaid)).toEqual([null, null, null, null]);
  });
});

describe("words about a picked effect", () => {
  it("make it stronger, put it on for the whole video, and rewrite its words", () => {
    expect(ask("stronger", "k")?.op).toEqual({ op: "update_look", id: "k", strength: 0.7 });
    expect(ask("keep it for the whole video", "k")?.op).toEqual({ op: "update_look", id: "k", whole: true });
    expect(ask("say “Hello there”", "w")?.op).toMatchObject({
      op: "update_look",
      id: "w",
      set: { text: "Hello there" },
    });
    expect(ask("say “Hello there”", "f")?.op).toEqual({
      op: "update_look",
      id: "f",
      words: { text: "Hello there" },
    });
    expect(ask("smaller", "f")).toMatchObject({
      op: { words: { face: { size: 0.174 } } },
      did: "Text made smaller",
    });
  });

  it("rewrite the line of a graphic or the number it counts to, and size all of it", () => {
    expect(ask("say “files sorted”", "g")?.op).toEqual({
      op: "update_look",
      id: "g",
      art: { parts: { label: { text: "files sorted" } } },
    });
    expect(ask("say “4,000”", "g")?.op).toMatchObject({
      art: { parts: { value: { text: "{0>4,000}" } } },
    });
    expect(ask("bigger", "g")).toMatchObject({ op: { stand: { size: 1.15 } } });
  });

  it("are offered as ideas", () => {
    expect(ideasFor(pickedOf(doc, ["k"]), { quiet: false, captions: false })).toContain("Stronger");
    expect(ideasFor(pickedOf(doc, ["g"]), { quiet: false, captions: false })).toContain("Bigger");
  });
});

it("offers an effect by name in the list under the box, the best match first", () => {
  const rows = askRows(shellProps({ doc }), "confetti");
  expect(rows[0]).toMatchObject({ id: "add-look-confetti", label: "Add confetti", more: "Clicks" });
});

describe("ideas for a whole video", () => {
  const has = { quiet: false, captions: false };

  it("begin with one about the user's own things only when there are some", () => {
    const own = ideasFor(null, { ...has, asset: "Mascot" }).filter((i) => i.includes("Mascot"));
    expect(own).toEqual(['Let "Mascot" show what matters']);
    expect(ideasFor(null, has).join(" ")).not.toContain("undefined");
  });
});
