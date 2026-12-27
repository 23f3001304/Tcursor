import type { AiAsk } from "../../../shared/aiRun";
import { aiPropose } from "../../../shared/ipc";
import { directorRun, type DirectorPlan } from "../../../shared/ipc/director";
import { rowsOfRun, type PlanRow } from "../plan/rows";
import { rowsOfPlan } from "../plan/steps";

export interface Found {
  found: PlanRow[];
  said: string;
  empty: string;
  plan?: DirectorPlan;
}

const NOTHING = "I found nothing to change for that";

export async function askLocal(folder: string, model: string, ask: AiAsk): Promise<Found> {
  const run = await aiPropose(folder, model || undefined, ask);
  return { found: rowsOfRun(run), said: run.note ?? "", empty: NOTHING };
}

export const foundIn = (plan: DirectorPlan): Found => ({
  found: rowsOfPlan(plan),
  said: plan.note,
  empty: NOTHING,
  plan,
});

export const askDirector = async (folder: string, ask: AiAsk): Promise<Found> =>
  foundIn(await directorRun(folder, ask));
