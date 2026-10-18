// The player's head in mid-sagittal section (units: cm; lips at the origin, facing +x, y up).
// The airway is drawn from the same area function the acoustics uses: along a midline from the
// glottis up the pharynx, round the bend at the soft palate, forward through the mouth to the
// lips. At each point the walls are the midline +/- half the diameter of a circle with the
// measured area (the acoustics depends on the area only, not on the shape of the cross-section).
// The outline of the head is a drawing; the airway is data.

import * as THREE from "three";
import { Path, type Vec3 } from "./layout";

/** Cross-sectional areas of the vocal tract from the glottis to the lips. */
export interface AreaFunction {
  /** Length of each section (cm). */
  dx: number[];
  /** Area of each section (cm^2). */
  area: number[];
}

export const TRACHEA = { length: 12, area: 2.5 }; // cm, cm^2 (drawing; the acoustics has its own)
/** Where the airway leaves the mouth into the lips (cm from the lip line). */
export const MOUTH_END = -1.0;
const BEND_RADIUS = 2.0;

export function tractLength(a: AreaFunction): number {
  return a.dx.reduce((x, y) => x + y, 0);
}

/** Area (cm^2) at distance d (cm) from the glottis. */
export function areaAt(a: AreaFunction, d: number): number {
  let x = 0;
  for (let i = 0; i < a.dx.length; i++) {
    if (d < x + a.dx[i] || i === a.dx.length - 1) return a.area[i];
    x += a.dx[i];
  }
  return a.area[a.area.length - 1];
}

/**
 * The airway midline from the bottom of the trachea (s = 0) through the glottis
 * (s = TRACHEA.length) to the lips. The oral part is 45 % of the tract and horizontal.
 */
export function midline(a: AreaFunction): { path: Path; glottis: number } {
  const L = tractLength(a);
  const oral = 0.45 * L;
  const pharynx = L - oral - (Math.PI / 2) * BEND_RADIUS;
  // Build from the lips backwards, then reverse, so the lips land exactly at MOUTH_END.
  const pts: Vec3[] = [];
  const s: number[] = [];
  const add = (x: number, y: number) => {
    if (pts.length) {
      const [px, py] = pts[pts.length - 1];
      s.push(s[s.length - 1] + Math.hypot(x - px, y - py));
    } else s.push(0);
    pts.push([x, y, 0]);
  };
  const x0 = MOUTH_END - oral; // start of the bend
  const steps = (len: number) => Math.max(2, Math.ceil(len / 0.4));
  // Trachea and pharynx: a vertical line at x = x0 - R.
  const xp = x0 - BEND_RADIUS;
  const yTop = -BEND_RADIUS; // top of the pharynx (start of the bend)
  const yGlottis = yTop - pharynx;
  const yBottom = yGlottis - TRACHEA.length;
  for (let i = 0, n = steps(yTop - yBottom); i <= n; i++) add(xp, yBottom + ((yTop - yBottom) * i) / n);
  for (let i = 1, n = 12; i <= n; i++) {
    const t = (i / n) * (Math.PI / 2);
    add(x0 - BEND_RADIUS * Math.cos(t), -BEND_RADIUS + BEND_RADIUS * Math.sin(t));
  }
  for (let i = 1, n = steps(oral); i <= n; i++) add(x0 + (oral * i) / n, 0);
  return { path: new Path(pts, s), glottis: TRACHEA.length };
}

/** Diameter (cm) of a circle of area A (cm^2). */
const diameter = (A: number) => 2 * Math.sqrt(Math.max(A, 0.01) / Math.PI);

export interface HeadGeometry {
  path: Path;
  glottis: number;
  /** Radius (cm) of the airway at arc length s on `path`. */
  radius: (s: number) => number;
  /** Tissue behind and above the airway (palate, skull, spine), and in front and below (tongue, jaw, neck). */
  posterior: THREE.Shape;
  anterior: THREE.Shape;
  /** Outline of the whole head and neck, for the translucent volume. */
  outline: THREE.Shape;
}

const smooth = (pts: [number, number][], n = 8) =>
  new THREE.SplineCurve(pts.map(([x, y]) => new THREE.Vector2(x, y))).getPoints(pts.length * n);

/** Face and skull profile, from the top of the upper lip over the head to the back of the neck. */
const BACK: [number, number][] = [
  [0.45, 1.25], [0.35, 1.9], [0.6, 2.6], [1.9, 3.5], [1.6, 4.4], [0.4, 6.4], [0.75, 8.4], [0.2, 10.8],
  [-3.4, 15.0], [-10.0, 16.6], [-16.5, 12.0], [-18.0, 5.0], [-15.4, -3.0], [-14.2, -10.0], [-14.4, -20.5],
];
/** Chin and neck profile, from the bottom of the lower lip to the front of the neck. */
const FRONT: [number, number][] = [
  [0.45, -1.25], [0.0, -2.1], [0.35, -3.9], [-1.4, -5.9], [-4.8, -6.7], [-6.6, -8.4], [-6.9, -10.6], [-7.1, -14.0], [-7.3, -20.5],
];

export function headGeometry(a: AreaFunction): HeadGeometry {
  const { path, glottis } = midline(a);
  const L = path.length;
  const radius = (s: number) => {
    const d = s < glottis ? diameter(TRACHEA.area) : diameter(areaAt(a, s - glottis));
    return d / 2;
  };
  const samples: number[] = [];
  for (let s = 0; s <= L; s += 0.25) samples.push(s);
  samples.push(L);
  const wall = (side: 1 | -1) =>
    samples.map((s) => {
      const c = path.at(s), n = path.normal(s), r = radius(s);
      return new THREE.Vector2(c[0] + side * n[0] * r, c[1] + side * n[1] * r);
    });
  // The normal points to the left of the direction of travel: behind the pharynx, above the mouth.
  const back = wall(1), front = wall(-1);
  const bottom = path.at(0)[1];

  const posterior = new THREE.Shape();
  const face = smooth(BACK);
  posterior.moveTo(back[back.length - 1].x, back[back.length - 1].y);
  posterior.lineTo(face[0].x, face[0].y);
  face.forEach((p) => posterior.lineTo(p.x, p.y));
  posterior.lineTo(face[face.length - 1].x, bottom);
  for (let i = 0; i < back.length; i++) posterior.lineTo(back[i].x, Math.max(back[i].y, bottom));
  posterior.closePath();

  const anterior = new THREE.Shape();
  const chin = smooth(FRONT);
  anterior.moveTo(front[front.length - 1].x, front[front.length - 1].y);
  anterior.lineTo(chin[0].x, chin[0].y);
  chin.forEach((p) => anterior.lineTo(p.x, p.y));
  anterior.lineTo(chin[chin.length - 1].x, bottom);
  for (let i = 0; i < front.length; i++) anterior.lineTo(front[i].x, Math.max(front[i].y, bottom));
  anterior.closePath();

  const outline = new THREE.Shape();
  outline.moveTo(chin[chin.length - 1].x, bottom);
  [...chin].reverse().forEach((p) => outline.lineTo(p.x, p.y));
  outline.lineTo(0.9, 0);
  face.forEach((p) => outline.lineTo(p.x, p.y));
  outline.lineTo(face[face.length - 1].x, bottom);
  outline.closePath();

  return { path, glottis, radius, posterior, anterior, outline };
}

/** Upper and lower front teeth, just behind the lips, outside the airway (cm). */
export function teeth(h: HeadGeometry): { upper: THREE.Shape; lower: THREE.Shape } {
  const s = h.path.length - 0.25; // about 1.25 cm behind the lip line
  const c = h.path.at(s), r = h.radius(s);
  const tooth = (y0: number, y1: number) => {
    const t = new THREE.Shape();
    const x0 = c[0] - 0.3, x1 = c[0] + 0.1;
    t.moveTo(x0, y0);
    t.lineTo(x1, y0);
    t.lineTo(x1, y1);
    t.lineTo(x0, y1);
    t.closePath();
    return t;
  };
  return { upper: tooth(c[1] + r + 0.05, c[1] + r + 0.85), lower: tooth(c[1] - r - 0.85, c[1] - r - 0.05) };
}
