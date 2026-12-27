import type { Recipe, TextureRecipe } from "../../../../shared/words/recipes";
import { textStill } from "../../../../shared/words/recipes";
import { Shelf, type ShelfOption } from "../../../controls/Controls";
import { StillArt } from "../../../panels/effects/gallery/ThingArt";
import type { Stills } from "../../../panels/effects/gallery/stills";

const FEW = 6;

export function ReadyShelf({
  kind,
  label,
  many,
  value,
  ready,
  groupOf,
  none,
  pics,
  onChange,
}: {
  kind: "style" | "texture" | "motion";
  label: string;
  many: string;
  value: string | null;
  ready: readonly (Recipe | TextureRecipe)[];
  groupOf?: (key: string) => string;
  none?: ShelfOption;
  pics: Stills;
  onChange: (key: string) => void;
}) {
  const options = ready.map((r) => ({
    value: r.key,
    label: r.name,
    title: r.say,
    group: groupOf?.(r.key),
    art: <StillArt looks={textStill(kind, r.key)} mark="words" pics={pics} />,
  }));
  return (
    <Shelf
      label={label}
      many={many}
      options={none ? [none, ...options] : options}
      value={value}
      count={FEW}
      onChange={onChange}
    />
  );
}
