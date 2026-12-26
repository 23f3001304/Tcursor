import { AnimatePresence, motion } from "motion/react";
import { IconCheck, IconChevronLeft } from "@tabler/icons-react";
import { Btn } from "../../editor/controls/Controls";
import { SOFT } from "../../editor/controls/springs";
import type { SourceView } from "../card/useViews";
import { parseTarget, type DisplayInfo } from "../devices/selectDevices";
import { SOURCE_ICONS, targetWords } from "../home/sources";
import type { Choice } from "../parts/ChoiceMenu";
import { SourceRow, type RowMenu } from "../parts/SourceRow";
import "./take.css";

const AWAY = 24;

export function SourceSheet({
  view,
  onView,
  targets,
  screenId,
  onScreen,
  camera,
  camNote,
  mic,
  micNote,
}: {
  view: SourceView;
  onView: (view: SourceView) => void;
  targets: DisplayInfo[];
  screenId: string | null;
  onScreen: (id: string) => void;
  camera: RowMenu | undefined;
  camNote: string;
  mic: RowMenu | undefined;
  micNote: string;
}) {
  const target = targetWords(targets, screenId);
  const screens: RowMenu = {
    options: targets.map((t, i) => ({ id: t.id, label: parseTarget(t, i).name })),
    value: screenId,
    onPick: onScreen,
  };
  const list = { screen: screens, camera, mic, rows: undefined }[view];
  const title = { screen: "What to record", camera: "Camera", mic: "Microphone", rows: "" }[view];
  const from = list ? AWAY : -AWAY;
  return (
    <div className="take-sheet">
      <AnimatePresence mode="popLayout" initial={false}>
        <motion.div
          key={list ? view : "rows"}
          className="take-view"
          initial={{ opacity: 0, x: from }}
          animate={{ opacity: 1, x: 0 }}
          exit={{ opacity: 0, transition: { duration: 0.08 } }}
          transition={SOFT}
        >
          {list ? (
            <Options title={title} list={list} onBack={() => onView("rows")} />
          ) : (
            <>
              <SourceRow
                hue="blue"
                icon={target.window ? SOURCE_ICONS.window : SOURCE_ICONS.screen}
                name={target.name}
                note={target.note}
                onOpen={() => onView("screen")}
              />
              <SourceRow
                hue="green"
                icon={SOURCE_ICONS.camera}
                name="Camera"
                note={camNote}
                onOpen={camera && (() => onView("camera"))}
              />
              <SourceRow
                hue="cyan"
                icon={SOURCE_ICONS.mic}
                name="Microphone"
                note={micNote}
                onOpen={mic && (() => onView("mic"))}
              />
            </>
          )}
        </motion.div>
      </AnimatePresence>
    </div>
  );
}

function Options({ title, list, onBack }: { title: string; list: RowMenu; onBack: () => void }) {
  return (
    <>
      <div className="take-list-head">
        <Btn label="Back" icon={<IconChevronLeft size={18} stroke={1.8} />} onClick={onBack} />
        <b>{title}</b>
      </div>
      <div className="take-list e-scroll" role="listbox" aria-label={title}>
        {list.options.map((o: Choice) => (
          <button
            key={o.id}
            type="button"
            role="option"
            className="e-picker-opt"
            aria-selected={o.id === list.value}
            onClick={() => list.onPick(o.id)}
          >
            <span>{o.label}</span>
            {o.id === list.value && <IconCheck size={15} stroke={2.2} aria-hidden />}
          </button>
        ))}
      </div>
    </>
  );
}
