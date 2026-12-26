import type { Picked } from "../../model/selected";
import { hides } from "../../model/strength";

const LONG = "Keep it for the whole video";

export function ideasFor(picked: Picked | null, has: { quiet: boolean; captions: boolean }): string[] {
  if (picked?.same) {
    const { first } = picked;
    switch (first.kind) {
      case "zoom":
        return ["Closer", "Wider", "Calmer", "Make every zoom calmer"];
      case "speed":
        return ["Faster", "Slower"];
      case "text":
        return ["Bigger", "Longer", LONG];
      case "fx":
        return ["Darker", "Lighter", LONG];
      case "mask":
        return [hides(first.effect.kind) ? "Stronger" : "Darker", "Lighter", LONG];
      case "layout":
      case "caption":
        return ["Longer", "Shorter"];
    }
  }
  return [
    "Tidy up this recording",
    "Zoom in where I click",
    ...(has.quiet ? ["Cut the quiet parts"] : []),
    ...(has.captions ? [] : ["Write captions"]),
  ];
}
