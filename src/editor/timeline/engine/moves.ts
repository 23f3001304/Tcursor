import type { Block } from "../model/blocks";
import { restack } from "../model/rows";

export class Moves {
  private readonly at = new Map<string, { b: Block; ask: number }>();
  private asks = 0;
  private from: readonly Block[] | null = null;
  private seen: readonly Block[] = [];

  over(blocks: readonly Block[]): readonly Block[] {
    if (!this.at.size) return blocks;
    if (this.from !== blocks) {
      this.from = blocks;
      const seen = blocks.map((b) => this.at.get(b.id)?.b ?? b);
      this.seen = [...this.at.values()].some((m) => m.b.kind === "layout") ? restack(seen) : seen;
    }
    return this.seen;
  }
  private put(blocks: readonly Block[], ask: number): void {
    this.from = null;
    for (const b of blocks) this.at.set(b.id, { b, ask });
  }

  hint(blocks: readonly Block[]): void {
    this.put(blocks, 0);
  }
  ask(blocks: readonly Block[]): number {
    this.put(blocks, ++this.asks);
    return this.asks;
  }
  settle(ask = 0): void {
    this.from = null;
    for (const [id, m] of this.at) if (m.ask === ask) this.at.delete(id);
  }
}
