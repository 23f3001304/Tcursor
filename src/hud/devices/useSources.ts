import { useState } from "react";
import { useChoices } from "./choices";
import { resolveId, wantedId } from "./selectDevices";
import { useDevices } from "./useDevices";

export function useSources() {
  const [choices, choose] = useChoices();
  const [camLive, setCamLive] = useState(false);
  const { targets, findTargets, mics, cameras } = useDevices(camLive);
  const camWanted = wantedId(cameras, choices.cam);
  return {
    choices,
    choose,
    camLive,
    setCamLive,
    targets,
    findTargets,
    mics,
    cameras,
    screenId: resolveId(targets, choices.screen),
    micId: resolveId(mics ?? [], choices.mic),
    camWanted,
    camId: resolveId(cameras ?? [], camWanted),
    camOn: choices.camOn && cameras?.length !== 0,
    micOn: choices.micOn && mics?.length !== 0,
  };
}
