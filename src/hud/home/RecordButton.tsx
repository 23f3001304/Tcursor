import { motion } from "motion/react";
import { cancelExport } from "../../shared/ipc";
import { QUICK } from "../../editor/controls/springs";

export function RecordButton({ exporting, onClick }: { exporting: number | null; onClick: () => void }) {
  if (exporting !== null)
    return (
      <div className="h-record busy">
        <span className="h-done" style={{ width: `${exporting}%` }} />
        <span role="status">Exporting {exporting}%</span>
        <button type="button" className="h-stop" onClick={() => void cancelExport().catch(() => {})}>
          Cancel
        </button>
      </div>
    );
  return (
    <motion.button
      type="button"
      className="h-record"
      whileTap={{ scale: 0.98 }}
      transition={QUICK}
      onClick={onClick}
    >
      <i />
      <span>Record</span>
    </motion.button>
  );
}
