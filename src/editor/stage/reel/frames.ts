export const FPS = 60;

// The export draws 60 pictures a second. This is the one that shows at `outMs`.
export const frameOf = (outMs: number): number => Math.max(0, Math.floor((Math.round(outMs) * FPS) / 1000));

export const msOf = (frame: number): number => Math.ceil((frame * 1000) / FPS);
