import type { RefCallback } from "react";
import { AnimatePresence, motion } from "motion/react";
import {
  IconAdjustmentsHorizontal,
  IconPlayerPauseFilled,
  IconPlayerPlayFilled,
  IconPlayerStopFilled,
  IconVideo,
} from "@tabler/icons-react";
import { QUICK } from "../../../editor/controls/springs";
import { IdleWave } from "../../../shared/wave/ui/QuietWaves";
import { RecMeter } from "./RecMeter";
import { meterSize } from "../../window/hudSize";
import { formatTimer } from "./formatTimer";
import "../take.css";

const PRESS = { whileTap: { scale: 0.92 }, transition: QUICK };

const PULSE = { duration: 1.3, repeat: Infinity, ease: "easeInOut" as const };
const FILL = { type: "spring" as const, stiffness: 120, damping: 24 };

export function TakeBar({
  starting,
  paused,
  saving,
  savePct,
  elapsed,
  err,
  micOn,
  sysOn,
  live,
  read,
  camRef,
  camOn,
  camLive,
  toggle,
  togglePause,
  sources,
  onSources,
}: {
  starting: boolean;
  paused: boolean;
  saving: boolean;
  savePct: number;
  elapsed: number;
  err: string | null;
  micOn: boolean;
  sysOn: boolean;
  live: boolean;
  read: () => { mic: number; sys: number };
  camRef: RefCallback<HTMLVideoElement>;
  camOn: boolean;
  camLive: boolean;
  toggle: () => void;
  togglePause: () => void;
  sources: boolean;
  onSources: () => void;
}) {
  if (saving) {
    return (
      <div className="take saving" data-tauri-drag-region role="status" aria-label={`Saving, ${savePct}%`}>
        <span className="take-spin">
          <IdleWave size={18} />
        </span>
        <span className="take-label">Saving</span>
        <span className="take-pct">{savePct}%</span>
        <span className="take-bar">
          <motion.span
            className="take-fill"
            initial={false}
            animate={{ width: `${savePct}%` }}
            transition={FILL}
          />
        </span>
      </div>
    );
  }
  return (
    <div
      className={`take${starting ? " starting" : paused ? " paused" : ""}`}
      data-tauri-drag-region
      aria-busy={starting}
    >
      {camOn && (
        <span className="take-cam">
          <IconVideo size={18} stroke={1.8} aria-hidden />
          <video ref={camRef} className={camLive ? undefined : "off"} autoPlay muted playsInline />
        </span>
      )}
      <span className="take-clock">
        <motion.span
          className="take-dot"
          animate={{ opacity: paused || starting ? 1 : [1, 0.35, 1] }}
          transition={paused || starting ? { duration: 0.16 } : PULSE}
        />
        <span className="take-timer">{formatTimer(elapsed)}</span>
      </span>
      {err && (
        <span className="take-warn" title={err} aria-label={err}>
          !
        </span>
      )}
      {(micOn || sysOn) && (
        <RecMeter
          size={meterSize({ cam: camOn, warn: err !== null })}
          live={live}
          read={read}
          paused={paused}
        />
      )}
      <motion.button
        type="button"
        className={`take-btn${sources ? " on" : ""}`}
        title="Sources"
        aria-label="Sources"
        aria-expanded={sources}
        disabled={starting}
        onClick={onSources}
        {...PRESS}
      >
        <IconAdjustmentsHorizontal size={20} stroke={1.8} aria-hidden />
      </motion.button>
      <motion.button
        type="button"
        className="take-btn"
        title={paused ? "Resume" : "Pause"}
        aria-label={paused ? "Resume" : "Pause"}
        disabled={starting}
        onClick={togglePause}
        {...PRESS}
      >
        <AnimatePresence mode="wait" initial={false}>
          <motion.span
            key={paused ? "play" : "pause"}
            className="take-ico"
            initial={{ scale: 0.4, opacity: 0 }}
            animate={{ scale: 1, opacity: 1 }}
            exit={{ scale: 0.4, opacity: 0, transition: { duration: 0.08 } }}
            transition={QUICK}
          >
            {paused ? (
              <IconPlayerPlayFilled size={20} aria-hidden />
            ) : (
              <IconPlayerPauseFilled size={20} aria-hidden />
            )}
          </motion.span>
        </AnimatePresence>
      </motion.button>
      <motion.button
        type="button"
        className="take-btn stop"
        title="Stop and save"
        aria-label="Stop and save"
        disabled={starting}
        onClick={toggle}
        {...PRESS}
      >
        <IconPlayerStopFilled size={20} aria-hidden />
      </motion.button>
    </div>
  );
}
