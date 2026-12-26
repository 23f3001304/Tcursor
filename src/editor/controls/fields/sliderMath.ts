export function snapToStep(raw: number, min: number, max: number, step: number): number {
  const stepped = Math.max(min, Math.min(max, min + Math.round((raw - min) / step) * step));
  const text = step.toString();
  const dot = text.indexOf(".");
  return Number(stepped.toFixed(dot === -1 ? 0 : text.length - dot - 1));
}

export function sliderKeyValue(
  key: string,
  value: number,
  min: number,
  max: number,
  step: number,
): number | null {
  switch (key) {
    case "ArrowRight":
    case "ArrowUp":
      return snapToStep(value + step, min, max, step);
    case "ArrowLeft":
    case "ArrowDown":
      return snapToStep(value - step, min, max, step);
    case "PageUp":
      return snapToStep(value + step * 10, min, max, step);
    case "PageDown":
      return snapToStep(value - step * 10, min, max, step);
    case "Home":
      return min;
    case "End":
      return max;
    default:
      return null;
  }
}
