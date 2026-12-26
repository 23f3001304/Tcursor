export class Reel {
  private frames: HTMLImageElement[] = [];
  private urls: readonly string[] = [];

  constructor(private readonly onReady: () => void) {}

  load(urls: readonly string[]): void {
    if (urls === this.urls) return;
    this.urls = urls;
    this.frames = urls.map((url) => {
      const img = new Image();
      img.decoding = "async";
      img.onload = this.onReady;
      img.src = url;
      return img;
    });
  }

  at(share: number): HTMLImageElement | null {
    const n = this.frames.length;
    if (!n) return null;
    const i = Math.max(0, Math.min(n - 1, Math.floor(share * n)));
    const img = this.frames[i];
    return img.complete && img.naturalWidth ? img : null;
  }

  url(share: number): string {
    const n = this.urls.length;
    return n ? this.urls[Math.max(0, Math.min(n - 1, Math.floor(share * n)))] : "";
  }

  get aspect(): number {
    const img = this.frames.find((f) => f.complete && f.naturalWidth);
    return img ? img.naturalWidth / img.naturalHeight : 16 / 9;
  }
}
