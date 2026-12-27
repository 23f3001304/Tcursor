/** A small invented app to record: when is high water at which beach. */
const BEACHES = [
  { name: "North Pier", high: "06:42", low: "12:55", water: 14, wind: 9, sun: "06:12", shift: 0 },
  { name: "Long Sand", high: "07:05", low: "13:20", water: 15, wind: 12, sun: "06:11", shift: 0.5 },
  { name: "Lighthouse", high: "06:18", low: "12:31", water: 13, wind: 17, sun: "06:09", shift: -0.6 },
  { name: "Old Harbour", high: "07:31", low: "13:44", water: 16, wind: 5, sun: "06:14", shift: 1.1 },
];
const WIDE = 780;
const TALL = 250;

const curve = (shift: number): string => {
  const points = Array.from({ length: 61 }, (_, i) => {
    const x = (i / 60) * WIDE;
    const y = TALL * 0.5 - Math.cos((i / 60) * 6.6 - 1.75 + shift) * TALL * 0.33 - Math.cos(i / 9 + shift) * 8;
    return `${x.toFixed(1)} ${y.toFixed(1)}`;
  });
  return `M${points.join("L")}`;
};

export class Tide {
  readonly el = document.createElement("div");
  private beach = 0;
  private metres = true;
  private planned = false;

  constructor(private readonly live = true) {
    this.el.className = "tide";
    this.el.innerHTML = `<aside><b>Tide</b><nav>${BEACHES.map((b, i) => `<button data-k="b${i}">${b.name}<small>${b.high}</small></button>`).join("")}</nav>
<div class="who"><i></i><span>Mara Lind<small>mara.lind@tide.example</small></span></div></aside>
<section><header><div><h3></h3><p></p></div><button data-k="unit" class="unit"><span>m</span><span>ft</span></button></header>
<div class="water"><svg viewBox="0 0 ${WIDE} ${TALL}" preserveAspectRatio="none"><path class="fill"/><path class="line"/></svg><i class="now"></i><ol>${["00", "04", "08", "12", "16", "20"].map((h) => `<li>${h}:00</li>`).join("")}</ol></div>
<div class="cells"><div><small>Water</small><b class="w"></b></div><div><small>Wind</small><b class="d"></b></div><div><small>Sunrise</small><b class="s"></b></div><button data-k="plan" class="plan"></button></div></section>`;
    if (!live) this.el.inert = true;
    this.paint();
  }

  reset(): void {
    [this.beach, this.metres, this.planned] = [0, true, false];
    this.paint();
  }

  /** Does what a click on that part does, so a take can be played again. */
  press(key: string | null): void {
    if (!key) return;
    if (key === "unit") this.metres = !this.metres;
    else if (key === "plan") this.planned = !this.planned;
    else [this.beach, this.planned] = [Number(key.slice(1)), false];
    this.paint();
  }

  private paint(): void {
    const b = BEACHES[this.beach];
    const find = (s: string) => this.el.querySelector(s)!;
    find("h3").textContent = b.name;
    find("header p").textContent = `High water ${b.high}, low water ${b.low}`;
    const line = curve(b.shift);
    find(".line").setAttribute("d", line);
    find(".fill").setAttribute("d", `${line}L${WIDE} ${TALL}L0 ${TALL}Z`);
    find(".w").textContent = `${b.water}°`;
    find(".d").textContent = `${b.wind} kn`;
    find(".s").textContent = b.sun;
    find(".plan").textContent = this.planned ? `Swim at ${b.high}` : "Plan a swim";
    find(".plan").classList.toggle("on", this.planned);
    find(".unit").classList.toggle("feet", !this.metres);
    this.el.querySelectorAll("nav button").forEach((el, i) => el.classList.toggle("on", i === this.beach));
    if (!this.live) this.el.querySelectorAll("button").forEach((el) => (el.tabIndex = -1));
  }
}
