import { STYLES, TEXTURES } from "../../../../shared/words/recipes";
import { MAX_TONES } from "../../../../shared/words/words";
import { Item } from "../../../controls/Controls";
import type { Stills } from "../../../panels/effects/gallery/stills";
import { AccentFold } from "../look/AccentFold";
import { ColourFold } from "../look/ColourFold";
import { BehindFold } from "../look/depth/BehindFold";
import { EchoFold } from "../look/depth/EchoFold";
import { SurfaceFold } from "../look/depth/SurfaceFold";
import { Finishes } from "../look/Finishes";
import { Tones } from "../look/Tones";
import { LOOK_SLOTS } from "../formula/formulas";
import { OwnFormula } from "../formula/OwnFormula";
import { ReadyShelf } from "../parts/ReadyShelf";
import { Share } from "../parts/Share";
import type { FreeProps } from "../parts/props";
import { SavedTexts, SaveText, type Saved } from "../saved/SavedTexts";
import { hasLook } from "../saved/textLooks";

const SMOOTH = "none";
const NONE = { value: SMOOTH, label: "None", title: "Plain colour", art: <strong>Aa</strong> };

export function LookTab({ pics, saved, ...p }: FreeProps & { pics: Stills; saved: Saved }) {
  const { w, send } = p;
  const { ink } = w;
  return (
    <>
      <Item>
        <h3>Style</h3>
        <SavedTexts saved={saved} has={hasLook} onUse={(words) => void send(words)} />
        <ReadyShelf
          kind="style"
          label="Style"
          many="styles"
          value={w.style || null}
          ready={STYLES}
          pics={pics}
          onChange={(style) => void send({ style })}
        />
        <SaveText w={w} first="look" saved={saved} />
      </Item>
      <Item>
        <h3>Texture</h3>
        <ReadyShelf
          kind="texture"
          label="Texture"
          many="textures"
          value={ink.stuff.look || SMOOTH}
          ready={TEXTURES}
          none={NONE}
          pics={pics}
          onChange={(look) => void send({ ink: { stuff: look === SMOOTH ? null : { look } } })}
        />
      </Item>
      <Item>
        <h3>Colour and depth</h3>
        <Tones
          label="Colours"
          tones={ink.tones}
          least={1}
          most={MAX_TONES}
          onChange={(tones) => send({ ink: { tones } })}
        />
        <Share label="Outline" value={ink.rim} onChange={(rim) => send({ ink: { rim } })} />
        <Share label="Shadow" value={ink.shadow} onChange={(shadow) => send({ ink: { shadow } })} />
        <Share label="Glow" value={ink.glow} onChange={(glow) => send({ ink: { glow } })} />
        <Share label="Depth" value={ink.deep} onChange={(deep) => send({ ink: { deep } })} />
      </Item>
      <Item>
        <Finishes {...p} />
      </Item>
      <Item>
        <ColourFold {...p} />
        <SurfaceFold {...p} />
        <AccentFold {...p} />
        <BehindFold {...p} />
        <EchoFold {...p} />
        <OwnFormula id="free-look" slots={LOOK_SLOTS} {...p} />
      </Item>
    </>
  );
}
