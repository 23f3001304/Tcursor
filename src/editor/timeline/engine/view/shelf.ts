import type { Block, TrackId } from "../../model/blocks";
import type { Fit, TrackBox, TrackLayout } from "../../model/tracks";
import { fitTracks, GAP, ROW_GAP, rowsUsed } from "../../model/tracks";

const EASE = 16;

export class Shelf {
  shown: TrackLayout = { all: [], tall: GAP };
  goal: TrackLayout = this.shown;
  private room = 0;

  plan(blocks: readonly Block[], ids: readonly TrackId[], fit: Fit, how: { held: boolean; still: boolean }) {
    const now = this.goal.all;
    const short = ids.length > now.length || now.some((t) => rowsUsed(blocks, t.id) > t.rows);
    const sized = fit.room !== this.room;
    if (how.held && !short && !sized) return;
    this.room = fit.room;
    this.aim(fitTracks(ids, blocks, fit), how.still || sized);
  }

  aim(goal: TrackLayout, atOnce: boolean): void {
    this.goal = goal;
    if (atOnce || !this.shown.all.length) this.shown = goal;
  }

  step(dt: number): boolean {
    if (this.shown === this.goal) return false;
    const f = 1 - Math.exp(-EASE * dt);
    let far = false;
    const near = (from: number, to: number) => {
      if (Math.abs(to - from) < 0.4) return to;
      far = true;
      return from + (to - from) * f;
    };
    const all = this.goal.all.map((to): TrackBox => {
      const was = this.shown.all.find((t) => t.id === to.id);
      if (!was) return to;
      const rowH = near(was.rowH, to.rowH);
      return { ...to, y: near(was.y, to.y), rowH, h: (rowH + ROW_GAP) * to.rows - ROW_GAP };
    });
    this.shown = far ? { all, tall: this.goal.tall } : this.goal;
    return far;
  }
}
