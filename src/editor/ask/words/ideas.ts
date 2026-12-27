import { isFree } from "../../model/freeText";
import { isGraphic } from "../../model/graphic";
import type { Picked } from "../../model/selected";
import { hides } from "../../model/strength";

const LONG = "Keep it for the whole video";

export function ideasFor(
  picked: Picked | null,
  has: { quiet: boolean; captions: boolean; asset?: string },
): string[] {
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
      case "look":
        if (isFree(first.look)) return ["Bigger", "Longer", "Make it melt like ice", "Let the letters dance"];
        if (isGraphic(first.look))
          return [
            "Bigger",
            "Longer",
            "Let the parts come in one after the other",
            "Make it calmer and lighter",
          ];
        return first.look.whole ? ["Stronger", "Lighter"] : ["Stronger", "Lighter", "Longer"];
      case "layout":
      case "caption":
        return ["Longer", "Shorter"];
    }
  }
  return [
    "Make a launch video",
    "Make a tutorial",
    "Make a short upright clip",
    "Explain how it works with a diagram",
    "Say three facts with large numbers",
    ...(has.asset ? [`Let "${has.asset}" show what matters`] : []),
    "Tidy it up",
    "Zoom in where I click",
    ...(has.quiet ? ["Cut the quiet parts"] : []),
    ...(has.captions ? [] : ["Write captions"]),
  ];
}
