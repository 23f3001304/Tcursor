import { useState } from "react";
import { IconDots, IconPlus } from "@tabler/icons-react";
import type { Asset } from "../../../../shared/ipc/graphics";
import { Btn } from "../../../controls/Controls";
import { ConfirmDialog } from "../../../controls/surfaces/ConfirmDialog";
import { removeAsset, renameAsset } from "../../../hooks/assets/assets";
import { makeAsset, makeLike } from "../../../hooks/make/making";
import { canMake, useMakeStatus } from "../../../hooks/make/setup";
import { below, useMenu } from "../../../menu/MenuHost";
import type { MenuItem } from "../../../menu/types";
import type { Carry } from "../../../timeline/add/useCarry";
import { assetThing } from "../../../timeline/model/graphicThings";
import type { Thing } from "../../../timeline/model/things";
import type { Stills } from "../../effects/gallery/stills";
import { ThingArt } from "../../effects/gallery/ThingArt";
import { LookName } from "../../layout/LookName";
import { nameError } from "../../layout/named";
import { aboutAsset } from "./aboutAsset";
import { MakeBox } from "./make/MakeBox";
import type { AddFiles } from "./useAddFiles";

const NOT_RENAMED = "The name could not be changed.";
const NOT_REMOVED = "It could not be removed.";

export function AssetShelf({
  all,
  files,
  over,
  pics,
  carry,
  onAdd,
  openMaking,
}: {
  all: readonly Asset[];
  files: AddFiles;
  // Files are held above the page.
  over: boolean;
  pics: Stills;
  carry: Carry;
  onAdd: (t: Thing) => void;
  openMaking: () => void;
}) {
  const menu = useMenu();
  const setup = useMakeStatus();
  const { busy, error, choose, fail } = files;
  const [naming, setNaming] = useState<string | null>(null);
  const [leaving, setLeaving] = useState<Asset | null>(null);
  const tried = (work: Promise<unknown>, failed: string) =>
    work.catch((e) => fail(typeof e === "string" ? e : failed));
  const make = (a: Asset): MenuItem[] => {
    const ask = a.made?.ask;
    return [
      ...(ask ? [{ label: "Make another", run: () => void makeAsset({ ...ask, seed: undefined }) }] : []),
      { label: "Make one like it", run: () => makeLike(a) },
    ];
  };
  const more = (el: Element, a: Asset) =>
    menu.open(below(el), {
      title: a.name,
      hint: "",
      items: [
        ...(canMake(setup) ? make(a) : []),
        { label: "Rename", run: () => setNaming(a.id) },
        { label: "Remove", bad: true, run: () => setLeaving(a) },
      ],
    });
  const row = (a: Asset) => {
    const t = assetThing(a);
    const from = a.made ? `. Made from "${a.made.ask.say}" with ${a.made.by}` : "";
    return (
      <div className="e-saved e-saved-pic e-asset" key={a.id}>
        <button
          type="button"
          title={`Add ${a.name} at the playhead${from}`}
          onClick={(e) => e.detail < 2 && onAdd(t)}
          {...carry.bind(t)}
        >
          <span className="e-card-art">
            <ThingArt of={t} pics={pics} />
          </span>
          <span>
            {a.name}
            <small>{aboutAsset(a)}</small>
          </span>
        </button>
        <Btn
          label={`More for ${a.name}`}
          icon={<IconDots size={16} />}
          onClick={(e) => more(e.currentTarget, a)}
        />
      </div>
    );
  };
  return (
    <>
      <p>
        {all.length
          ? "Click one, or drag it onto the timeline. Drop new files here. The AI can use them too."
          : "Add your characters, logos, photos, GIFs, clips, SVG drawings and 3D models, or drop them here. You and the AI can put them in every video."}
      </p>
      <Btn kind="soft" disabled={busy} icon={<IconPlus size={15} stroke={2} />} onClick={() => void choose()}>
        {busy ? "Adding" : over ? "Drop to add" : "Add files"}
      </Btn>
      {error && (
        <p className="e-err" role="alert">
          {error}
        </p>
      )}
      <MakeBox openSettings={openMaking} />
      {all.map((a) =>
        naming === a.id ? (
          <LookName
            key={a.id}
            what="asset"
            initial={a.name}
            check={(n) => nameError(n, all, a.id)}
            onCancel={() => setNaming(null)}
            onCommit={(n) => {
              setNaming(null);
              void tried(renameAsset(a.id, n), NOT_RENAMED);
            }}
          />
        ) : (
          row(a)
        ),
      )}
      <ConfirmDialog
        open={!!leaving}
        title={`Remove ${leaving?.name ?? "this"}?`}
        body="You and the AI can no longer add it. Videos that already use it have their own copy and stay as they are."
        confirmLabel="Remove"
        danger
        onCancel={() => setLeaving(null)}
        onConfirm={() => {
          if (leaving) void tried(removeAsset(leaving.id), NOT_REMOVED);
          setLeaving(null);
        }}
      />
    </>
  );
}
