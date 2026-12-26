import { motion, useReducedMotion } from "motion/react";
import { IconPhotoPlus } from "@tabler/icons-react";
import { QUICK } from "../../controls/springs";
import { below, useMenu } from "../../menu/MenuHost";
import { assetFileName } from "./backgroundAsset";
import type { useOwnPicture } from "./useOwnPicture";

export function OwnPicture({ own, on }: { own: ReturnType<typeof useOwnPicture>; on: boolean }) {
  const still = useReducedMotion();
  const menu = useMenu();
  const more = (el: Element) =>
    menu.open(below(el), {
      title: own.asset ? assetFileName(own.asset) : "Your own",
      hint: "",
      items: [
        { label: "Choose another", run: () => void own.choose() },
        { label: "Remove from this video", bad: true, run: () => void own.remove() },
      ],
    });
  return (
    <motion.button
      type="button"
      aria-label={own.asset ? `Your own: ${assetFileName(own.asset)}` : "Your own picture or video"}
      aria-pressed={on}
      disabled={own.busy}
      whileTap={still ? undefined : { scale: 0.95 }}
      transition={QUICK}
      onClick={(e) => (!own.asset ? void own.choose() : on ? more(e.currentTarget) : own.show())}
      onContextMenu={(e) => {
        e.preventDefault();
        if (own.asset) more(e.currentTarget);
      }}
    >
      <span className="e-card-art">
        {own.picture ? (
          <span className="e-card-pic" style={{ backgroundImage: `url("${own.picture}")` }} />
        ) : (
          <span className="e-card-own">
            <IconPhotoPlus size={18} stroke={1.7} />
            {own.busy ? "Adding" : "Your own"}
          </span>
        )}
        {on && <b />}
      </span>
    </motion.button>
  );
}
