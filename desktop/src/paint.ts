/** Pure paint-telemetry helpers, kept out of the DOM-heavy main bundle. */

export interface PaintSample {
  keystrokeToPaintMs: number;
  paintMs: number;
}

export const PAINT_SAMPLE_EVERY = 8;

/** Build a sample only when the frame timestamps are sane. */
export function paintSample(
  keystrokeAt: number,
  renderStart: number,
  paintedAt: number,
): PaintSample | null {
  if (
    !Number.isFinite(keystrokeAt) ||
    !Number.isFinite(renderStart) ||
    !Number.isFinite(paintedAt)
  ) {
    return null;
  }
  const keystrokeToPaintMs = paintedAt - keystrokeAt;
  const paintMs = paintedAt - renderStart;
  if (keystrokeToPaintMs < 0 || paintMs < 0 || keystrokeToPaintMs > 5_000) {
    return null;
  }
  return { keystrokeToPaintMs, paintMs };
}

/** Sample 1 in `every` keystroke-driven paints. */
export function shouldSample(paintCount: number, every = PAINT_SAMPLE_EVERY): boolean {
  return every > 0 && paintCount > 0 && paintCount % every === 0;
}
