import type { Point, Pose } from "./poses";
import { FRAG, VERT } from "./shader";

export interface Look {
  time: number;
  energy?: number;
  ripple?: number;
  hit?: Point;
  view?: number;
  shade?: number;
  room?: Point;
  corner?: number;
  layers?: Point;
  glint?: number;
  stars?: number;
  halo?: number;
  cradle?: [number, number, number];
  lean?: Point;
  band?: Point;
}

const PLAIN = {
  energy: 0,
  ripple: -1,
  hit: [0, 0] as Point,
  view: 1.22,
  shade: 1,
  room: [1, 1] as Point,
  corner: 0,
  layers: [0, 5] as Point,
  glint: 0,
  stars: 1,
  halo: 1,
  cradle: [0, 0, 0] as [number, number, number],
  lean: [0, 0] as Point,
};

export type Draw = (pose: Pose, look: Look) => void;

function program(gl: WebGL2RenderingContext): WebGLProgram | null {
  const made = gl.createProgram();
  for (const [kind, source] of [
    [gl.VERTEX_SHADER, VERT],
    [gl.FRAGMENT_SHADER, FRAG],
  ] as const) {
    const shader = gl.createShader(kind);
    if (!shader) return null;
    gl.shaderSource(shader, source);
    gl.compileShader(shader);
    gl.attachShader(made, shader);
  }
  gl.linkProgram(made);
  return gl.getProgramParameter(made, gl.LINK_STATUS) ? made : null;
}

export function sunrise(canvas: HTMLCanvasElement, keep = true): Draw | null {
  const gl = canvas.getContext("webgl2", {
    alpha: true,
    antialias: false,
    depth: false,
    preserveDrawingBuffer: keep,
  });
  const made = gl && program(gl);
  if (!gl || !made) return null;
  gl.useProgram(made);
  const places = new Map<string, WebGLUniformLocation | null>();
  const set = (name: string, value: number | readonly number[]) => {
    if (!places.has(name)) places.set(name, gl.getUniformLocation(made, name));
    const place = places.get(name) ?? null;
    if (typeof value === "number") gl.uniform1f(place, value);
    else if (value.length === 2) gl.uniform2f(place, value[0], value[1]);
    else if (value.length === 3) gl.uniform3f(place, value[0], value[1], value[2]);
    else gl.uniform1fv(place, value);
  };
  return (pose, look) => {
    const { time, energy, ripple, band, ...others } = { ...PLAIN, ...look };
    gl.viewport(0, 0, canvas.width, canvas.height);
    if (band) {
      const [low, high] = band.map((v) => Math.round(Math.max(0, Math.min(1, v)) * canvas.height));
      gl.disable(gl.SCISSOR_TEST);
      gl.clear(gl.COLOR_BUFFER_BIT);
      gl.enable(gl.SCISSOR_TEST);
      gl.scissor(0, low, canvas.width, Math.max(0, high - low));
    } else gl.disable(gl.SCISSOR_TEST);
    for (const [name, value] of Object.entries(pose)) set(name, value);
    for (const [name, value] of Object.entries({ T: time, E: energy, C: ripple, ...others }))
      set(name, value);
    set("R", [canvas.width, canvas.height]);
    gl.drawArrays(gl.TRIANGLES, 0, 3);
  };
}
