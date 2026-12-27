import type { ArtChange } from "../../../../shared/art/types";
import type { Graphic } from "../../../model/graphic";

export interface GraphicProps {
  art: Graphic["art"];
  send: (change: ArtChange) => Promise<unknown>;
}
