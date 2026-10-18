// Geometry along a path: a tube of varying radius (whole, or the far half for a cut view)
// and a flat "section ribbon" in the cut plane that shows the air inside, coloured per vertex.

import * as THREE from "three";
import type { Path } from "./layout";

/** Radius (cm) at distance s (cm) from a profile of (x, r) pairs in metres. */
export function radiusFromProfile(profile: Float64Array): (s: number) => number {
  const n = profile.length / 2;
  return (s: number) => {
    const x = s / 100;
    if (n === 0) return 0.5;
    if (x <= profile[0]) return profile[1] * 100;
    // Last point at or before x (a radius step is two points at one x: take the later one).
    let lo = 0, hi = n - 1;
    while (hi - lo > 1) {
      const m = (lo + hi) >> 1;
      if (profile[2 * m] <= x) lo = m;
      else hi = m;
    }
    const x0 = profile[2 * lo], x1 = profile[2 * hi];
    if (x1 <= x0 || x >= x1) return profile[2 * hi + 1] * 100;
    const t = (x - x0) / (x1 - x0);
    return (profile[2 * lo + 1] + (profile[2 * hi + 1] - profile[2 * lo + 1]) * t) * 100;
  };
}

export interface SweepOptions {
  /** Arc-length range on the path (cm). */
  from?: number;
  to?: number;
  /** Radius at the path's arc length s (cm). */
  radius: (s: number) => number;
  /** Keep only the far half (z <= path z) for a cut view. */
  half?: boolean;
  step?: number;
  segments?: number;
}

/**
 * A tube along a path. Frames: N is the in-plane normal and B = T x N (the z axis for a path in a
 * plane z = const). With `half`, only the far half (B <= 0 side) is built, for a cut view; a
 * piece of path that runs across planes is always built whole.
 */
export function sweepTube(path: Path, o: SweepOptions): THREE.BufferGeometry {
  const from = o.from ?? 0, to = Math.min(o.to ?? path.length, path.length);
  const step = o.step ?? 0.5;
  const seg = o.segments ?? 24;
  const rings = Math.max(2, Math.ceil((to - from) / step) + 1);
  const pos: number[] = [];
  const idx: number[] = [];
  const cols = seg + 1;
  const T = new THREE.Vector3(), N = new THREE.Vector3(), B = new THREE.Vector3();
  for (let i = 0; i < rings; i++) {
    const s = from + ((to - from) * i) / (rings - 1);
    const c = path.at(s);
    T.fromArray(path.tangent(s));
    N.fromArray(path.normal(s));
    if (!path.planar(s)) N.set(0, 1, 0);
    B.crossVectors(T, N).normalize();
    if (B.z > 0) B.negate(); // B points away from the viewer, into the far half
    const half = o.half && path.planar(s);
    const r = o.radius(s);
    for (let j = 0; j < cols; j++) {
      // Far half: phi from 0 to pi on the B side; whole: 0 to 2 pi.
      const phi = (half ? Math.PI : 2 * Math.PI) * (j / seg);
      const cn = Math.cos(phi) * r, sb = Math.sin(phi) * r;
      pos.push(c[0] + N.x * cn + B.x * sb, c[1] + N.y * cn + B.y * sb, c[2] + N.z * cn + B.z * sb);
    }
  }
  for (let i = 0; i < rings - 1; i++) {
    for (let j = 0; j < seg; j++) {
      const a = i * cols + j, b = a + 1, c = (i + 1) * cols + j, d = c + 1;
      idx.push(a, c, b, b, c, d);
    }
  }
  const g = new THREE.BufferGeometry();
  g.setAttribute("position", new THREE.Float32BufferAttribute(pos, 3));
  g.setIndex(idx);
  g.computeVertexNormals();
  return g;
}

/**
 * A flat strip in the cut plane between the two walls of a duct: s from `from` to `to`, width
 * 2 r(s) times `fill`. Vertex k * 2 and k * 2 + 1 belong to sample k (positions `samples`).
 */
export function ribbon(path: Path, radius: (s: number) => number, samples: number[], fill = 0.94, z = 0.02): THREE.BufferGeometry {
  const pos: number[] = [];
  const idx: number[] = [];
  samples.forEach((s, k) => {
    const c = path.at(s), n = path.normal(s);
    const r = path.planar(s) ? radius(s) * fill : 0; // no strip where the path crosses planes
    pos.push(c[0] + n[0] * r, c[1] + n[1] * r, c[2] + z, c[0] - n[0] * r, c[1] - n[1] * r, c[2] + z);
    if (k > 0) {
      const a = 2 * (k - 1);
      idx.push(a, a + 1, a + 2, a + 1, a + 3, a + 2);
    }
  });
  const g = new THREE.BufferGeometry();
  g.setAttribute("position", new THREE.Float32BufferAttribute(pos, 3));
  g.setAttribute("color", new THREE.Float32BufferAttribute(new Float32Array(pos.length), 3));
  g.setIndex(idx);
  return g;
}
