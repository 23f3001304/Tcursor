import { heldGraphic } from "../graphics/heldGraphic";
import { useGraphicBoxes } from "../graphics/useGraphicBoxes";
import { heldWords } from "../words/heldWords";
import { useWordBoxes } from "../words/useWordBoxes";
import type { Held } from "./held";

// Everything of this moment that has a frame of its own: the free texts and the graphics.
export function useHeld(...at: Parameters<typeof useWordBoxes>): Held[] {
  const words = useWordBoxes(...at);
  const graphics = useGraphicBoxes(...at);
  return [...words.map(heldWords), ...graphics.map(heldGraphic)];
}
