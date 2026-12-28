// Seconds. Under `NEAR` nobody hears that a sound is early or late.
const NEAR = 0.06;
const CLOSE = 0.015;
const FAR = 0.3;
// Half a percent is less than a tenth of a half tone.
const MOST_BEND = 0.005;

// The added sounds lie on the clock of the finished film, so they are heard at their own pace while the
// recording under them is cut and sped up. A small difference is caught up unheard, a large one with a jump.
export function follow(el: HTMLMediaElement, outMs: number): void {
  const off = outMs / 1000 - el.currentTime;
  if (Math.abs(off) > FAR) {
    el.currentTime = outMs / 1000;
    el.playbackRate = 1;
    return;
  }
  if (Math.abs(off) > NEAR) el.playbackRate = 1 + Math.sign(off) * MOST_BEND;
  else if (Math.abs(off) < CLOSE && el.playbackRate !== 1) el.playbackRate = 1;
}
