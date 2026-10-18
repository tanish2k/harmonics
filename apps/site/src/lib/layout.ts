// Where each instrument's air column runs in space (units: cm, the player's lips at the origin,
// facing +x, y up, the cut plane z = 0). Acoustically the bore is one-dimensional: bends change
// the sound only above a few kHz, so the folds here are drawing only. The path length always
// equals the bore length, so a point s cm along the bore is s cm along the path.

import { type Preset, sectionsLength } from "./instruments";

export type Vec3 = [number, number, number];

/** A path built from straight lines and arcs in the x-y plane, then sampled finely. */
class Turtle {
  pts: Vec3[] = [];
  s: number[] = [];
  private x: number;
  private y: number;
  private z: number;
  private heading: number;

  constructor(x: number, y: number, z: number, headingDeg: number) {
    this.x = x;
    this.y = y;
    this.z = z;
    this.heading = (headingDeg * Math.PI) / 180;
    this.pts.push([x, y, z]);
    this.s.push(0);
  }

  get length() {
    return this.s[this.s.length - 1];
  }

  private push() {
    const [px, py] = this.pts[this.pts.length - 1];
    this.s.push(this.length + Math.hypot(this.x - px, this.y - py));
    this.pts.push([this.x, this.y, this.z]);
  }

  forward(len: number) {
    const n = Math.max(1, Math.ceil(len / 2));
    for (let i = 0; i < n; i++) {
      this.x += (Math.cos(this.heading) * len) / n;
      this.y += (Math.sin(this.heading) * len) / n;
      this.push();
    }
    return this;
  }

  /** A straight piece across planes: move `dz` cm in z (the heading in x-y stays). */
  shiftZ(dz: number) {
    const n = Math.max(2, Math.ceil(Math.abs(dz) / 2));
    for (let i = 0; i < n; i++) {
      this.z += dz / n;
      this.pts.push([this.x, this.y, this.z]);
      this.s.push(this.length + Math.abs(dz) / n);
    }
    return this;
  }

  /** Arc of `radius` cm turning by `deg` degrees (positive: to the left, counterclockwise). */
  turn(radius: number, deg: number) {
    const n = Math.max(2, Math.ceil(Math.abs(deg) / 6));
    const step = ((deg * Math.PI) / 180) / n;
    for (let i = 0; i < n; i++) {
      // Chord of the arc piece, taken from the middle heading.
      const chord = 2 * radius * Math.sin(Math.abs(step) / 2);
      const mid = this.heading + step / 2;
      this.x += Math.cos(mid) * chord;
      this.y += Math.sin(mid) * chord;
      this.heading += step;
      this.pts.push([this.x, this.y, this.z]);
      this.s.push(this.length + radius * Math.abs(step));
    }
    return this;
  }
}

/** A sampled path with its arc length, and the point and direction at any arc length. */
export class Path {
  readonly pts: Vec3[];
  readonly s: number[];

  constructor(pts: Vec3[], s: number[]) {
    this.pts = pts;
    this.s = s;
  }

  get length() {
    return this.s[this.s.length - 1];
  }

  private locate(s: number): [number, number] {
    const a = this.s;
    const q = Math.min(Math.max(s, 0), this.length);
    let lo = 0, hi = a.length - 1;
    while (hi - lo > 1) {
      const m = (lo + hi) >> 1;
      if (a[m] <= q) lo = m;
      else hi = m;
    }
    const t = a[hi] > a[lo] ? (q - a[lo]) / (a[hi] - a[lo]) : 0;
    return [lo, t];
  }

  at(s: number): Vec3 {
    const [i, t] = this.locate(s);
    const p = this.pts[i], q = this.pts[Math.min(i + 1, this.pts.length - 1)];
    return [p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t, p[2] + (q[2] - p[2]) * t];
  }

  /** Unit tangent at arc length s. */
  tangent(s: number): Vec3 {
    const [i] = this.locate(s);
    const j = Math.min(i + 1, this.pts.length - 1), k = j === i ? Math.max(0, i - 1) : i;
    const p = this.pts[k], q = this.pts[j];
    const d = Math.hypot(q[0] - p[0], q[1] - p[1], q[2] - p[2]) || 1;
    return [(q[0] - p[0]) / d, (q[1] - p[1]) / d, (q[2] - p[2]) / d];
  }

  /** In-plane normal (tangent turned +90 degrees about z); +y where the path runs along z. */
  normal(s: number): Vec3 {
    const [tx, ty] = this.tangent(s);
    const d = Math.hypot(tx, ty);
    if (d < 1e-6) return [0, 1, 0];
    return [-ty / d, tx / d, 0];
  }

  /** True where the path lies in a plane z = const (not a piece across planes). */
  planar(s: number): boolean {
    return Math.abs(this.tangent(s)[2]) < 1e-3;
  }
}

export interface ValveLoop {
  /** Which valve (0, 1, 2 for valves 1, 2, 3). */
  valve: number;
  /** Arc length on the main path where the valve sends the air into its loop (cm). */
  at: number;
  /** The loop, starting and ending on the main path (cm). */
  path: Path;
  /** Piston position (cm). */
  piston: Vec3;
}

export interface InstrumentLayout {
  main: Path;
  loops: ValveLoop[];
  /** Arc length where the mouthpiece ends and the instrument tube starts (cm). */
  mouthpieceEnd: number;
  /** Heading of the mouthpiece at the lips (degrees from +x). */
  headingDeg: number;
}

/** Piston casing size (cm) on the trumpet, shared with the drawing. */
export const PISTON = { casingBelow: 3.2, casingAbove: 3.4, capAbove: 4.5, press: 1.0 };

/**
 * The air column of a preset laid out in space. The main path has the length of the bore with
 * no valve pressed and the slide at `slide` (m); valve loops hang below their pistons.
 */
export function layout(p: Preset, slide: number): InstrumentLayout {
  const cm = 100;
  const pre = sectionsLength(p.pre) * cm;
  const total = (sectionsLength(p.pre) + p.baseLength + 2 * slide + sectionsLength(p.post)) * cm;
  const mouthpieceEnd = p.pre.length >= 3 ? (p.pre[0].length + p.pre[1].length + p.pre[2].length) * cm : 0;
  let t: Turtle;
  let headingDeg = 0;
  const loops: ValveLoop[] = [];

  if (p.id === "trumpet") {
    // Leadpipe forward, main tuning slide, back through the valves, second bow, bell forward.
    t = new Turtle(0, 0, 0, 0).forward(pre + 6).turn(3, -180).forward(30).turn(3, 180);
    t.forward(total - t.length);
    const main = new Path(t.pts, t.s);
    // Pistons on the tube that runs back (y = -6), below the leadpipe: valve 1 nearest the player.
    const back0 = pre + 6 + Math.PI * 3; // arc length where that tube starts
    const ex = p.control.kind === "valves" ? p.control.extra : [0, 0, 0];
    const xs = [16, 20, 24]; // cm from the lips
    for (let i = 0; i < 3; i++) {
      const at = back0 + (pre + 6 - xs[i]); // the tube runs from x = pre + 6 back toward the player
      const start = main.at(at);
      const r = 1.1;
      const leg = Math.max(0.5, (ex[i] * cm - Math.PI * r) / 2);
      // Down, a half turn, back up: a U below the piston.
      const lt = new Turtle(start[0], start[1], -2.2, -90).forward(leg).turn(r, 180).forward(leg);
      loops.push({ valve: i, at, path: new Path(lt.pts, lt.s), piston: [start[0], start[1], 0] });
    }
    loops.sort((a, b) => a.at - b.at); // the order in which the air meets them
    return { main, loops, mouthpieceEnd, headingDeg };
  }
  if (p.id === "trombone") {
    // The slide in the cut plane: forward, the crook, back. Then across to a parallel plane
    // 16 cm behind (past the player's left shoulder, as on a real trombone): up, back over the
    // shoulder, the tuning-slide bow, and the bell section forward.
    const reach = 45 + slide * cm;
    t = new Turtle(0, 0, 0, 0).forward(pre + reach).turn(5, -180).forward(reach).shiftZ(-16).turn(5, -90).forward(14).turn(5, 90).forward(26).turn(4, -180);
    t.forward(total - t.length);
    return { main: new Path(t.pts, t.s), loops, mouthpieceEnd, headingDeg };
  }
  if (p.id === "alphorn") {
    headingDeg = 0;
    t = new Turtle(0, 0, 0, 0).forward(pre).turn(60, -32);
    const bend = 30 * ((75 * Math.PI) / 180);
    t.forward(total - t.length - bend - 20).turn(30, 75);
    t.forward(total - t.length);
    return { main: new Path(t.pts, t.s), loops, mouthpieceEnd, headingDeg };
  }
  if (p.id === "didgeridoo") {
    t = new Turtle(0, 0, 0, 0).turn(25, -28);
    t.forward(total - t.length);
    return { main: new Path(t.pts, t.s), loops, mouthpieceEnd: 0, headingDeg };
  }
  // Clarinet: straight, held about 35 degrees below horizontal.
  headingDeg = -35;
  t = new Turtle(0, 0, 0, headingDeg);
  t.forward(total);
  return { main: new Path(t.pts, t.s), loops, mouthpieceEnd: 0, headingDeg };
}

/**
 * Where a point s cm along the bore is in space, with the pressed valves' loops inserted.
 * Returns the path and the arc length on it.
 */
export function placeOnBore(l: InstrumentLayout, valves: boolean[], s: number): [Path, number] {
  let shift = 0;
  for (const loop of l.loops) {
    if (!valves[loop.valve]) continue;
    const start = loop.at + shift;
    if (s < start) break;
    if (s < start + loop.path.length) return [loop.path, s - start];
    shift += loop.path.length;
  }
  return [l.main, s - shift];
}
