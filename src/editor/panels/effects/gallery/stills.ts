import { lookStills, type LookStill } from "../../../../shared/ipc";

const BATCH = 6;
const WIDTH = 360;
const PAUSE_MS = 40;

type Load = (folder: string, atMs: number, looks: readonly string[], width: number) => Promise<LookStill[]>;

// The pictures on the cards, for one project. Only cards in sight ask, a few at a time, and one that
// scrolls away before its turn is not drawn at all.
export class Stills {
  private pics = new Map<string, string>();
  private asked = new Set<string>();
  private seen = new Map<string, number>();
  private queue: string[] = [];
  private busy = false;
  private listeners = new Set<() => void>();

  constructor(
    private folder: string,
    private atMs: number,
    private load: Load = lookStills,
  ) {}

  get = (look: string): string | undefined => this.pics.get(look);

  subscribe = (call: () => void): (() => void) => {
    this.listeners.add(call);
    return () => void this.listeners.delete(call);
  };

  want = (look: string): void => {
    this.seen.set(look, (this.seen.get(look) ?? 0) + 1);
    if (this.asked.has(look)) return;
    this.asked.add(look);
    this.queue.push(look);
    void this.run();
  };

  // Several cards can show the same effect (a mix is made of others), so one of them leaving is not enough.
  drop = (look: string): void => {
    const left = (this.seen.get(look) ?? 1) - 1;
    this.seen.set(look, left);
    if (left > 0 || !this.queue.includes(look)) return;
    this.queue = this.queue.filter((k) => k !== look);
    this.asked.delete(look);
  };

  again = (): void => {
    this.asked = new Set([...this.pics.keys(), ...this.queue]);
  };

  private async run(): Promise<void> {
    if (this.busy) return;
    this.busy = true;
    await new Promise((done) => setTimeout(done, PAUSE_MS));
    while (this.queue.length) {
      const looks = this.queue.splice(0, BATCH);
      const got = await this.load(this.folder, this.atMs, looks, WIDTH).catch((): LookStill[] => []);
      for (const s of got ?? []) if (s.jpeg) this.pics.set(s.look, `url("data:image/jpeg;base64,${s.jpeg}")`);
      this.listeners.forEach((call) => call());
    }
    this.busy = false;
  }
}

let kept: { folder: string; stills: Stills } | null = null;

export function stillsFor(folder: string, atMs: number): Stills {
  if (kept?.folder !== folder) kept = { folder, stills: new Stills(folder, atMs) };
  return kept.stills;
}
