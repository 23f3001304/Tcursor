import { IconX } from "@tabler/icons-react";
import type { MakeStatus } from "../../../../../shared/ipc/make";
import { Btn, Item, Segmented } from "../../../../controls/Controls";
import {
  makeFrom,
  makeLike,
  pickKind,
  stopMaking,
  useMaking,
  type Making,
} from "../../../../hooks/make/making";
import { canMake, useMakeStatus } from "../../../../hooks/make/setup";
import { Describe } from "../../../../inspectors/parts/Describe";
import { Doing } from "../../../captions/Doing";

const KINDS: { value: Making; label: string; title: string }[] = [
  { value: "object", label: "Object", title: "One thing, cut out" },
  { value: "character", label: "Character", title: "Somebody, cut out. The next one can be the same" },
  { value: "scene", label: "Scene", title: "A place or a mood that fills the frame" },
  { value: "texture", label: "Texture", title: "A surface that goes on without a seam" },
  { value: "photo", label: "Photo", title: "A photograph that fills the frame" },
];
const SOLID: (typeof KINDS)[number] = {
  value: "model",
  label: "3D model",
  title: "A thing you can turn. An experiment that takes minutes",
};
const SHOW: Record<Making, string> = {
  object: "A red mug with a steel rim",
  character: "A small fox with a blue scarf",
  scene: "Hills at dawn, drawn in flat shapes",
  texture: "Light brushed steel",
  photo: "A desk by a window in the morning",
  model: "A wooden toy car",
};

export function MakeBox({ openSettings }: { openSettings: () => void }) {
  const setup = useMakeStatus();
  if (!setup) return null;
  return (
    <Item className="e-make">
      <h3>Make a picture</h3>
      {canMake(setup) ? (
        <Fields setup={setup} />
      ) : (
        <>
          <p>Say what you need, and TCursor paints it for you. This has to be set up once.</p>
          <Btn kind="soft" onClick={openSettings}>
            Set it up
          </Btn>
        </>
      )}
    </Item>
  );
}

function Fields({ setup }: { setup: MakeStatus }) {
  const { kind: picked, like, now, error } = useMaking();
  const kinds = setup.no_model ? KINDS : [...KINDS, SOLID];
  const kind = kinds.some((k) => k.value === picked) ? picked : "object";
  const maker = {
    phase: now ? ("asking" as const) : ("" as const),
    ask: makeFrom,
    stop: () => void stopMaking(),
  };
  return (
    <>
      <Segmented ariaLabel="What to make" value={kind} options={kinds} columns={3} onChange={pickKind} />
      {like && (
        <div className="e-ons" role="group" aria-label="It will look like this">
          <div>
            <span>
              <span>Like {like.name}</span>
            </span>
            <button
              type="button"
              className="off"
              aria-label={`Not like ${like.name}`}
              onClick={() => makeLike(null)}
            >
              <IconX size={12} />
            </button>
          </div>
        </div>
      )}
      <Describe plan={maker} label="Make a picture" placeholder={SHOW[kind]} />
      {now && <Doing label={now.line} pct={now.part * 100} />}
      {error && (
        <p className="e-err" role="alert">
          {error}
        </p>
      )}
    </>
  );
}
