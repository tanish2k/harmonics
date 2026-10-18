<script module lang="ts">
  /** Valve opening drawn this many times larger (lips open by a fraction of a millimetre). */
  export const OPENING_X = { lips: 6, reed: 8 };
  /** Acoustic air motion drawn this many times larger (it is a fraction of a millimetre). */
  export const MOTION_X = 30;
  export type View = "player" | "mouth" | "bell";
</script>

<script lang="ts">
  // The player and the instrument in one space (units: cm; lips at the origin, facing +x, y up).
  // The scene is cut through the middle (the plane z = 0), like a medical section, so the
  // airway and the bore are open to view:
  // - the head in mid-sagittal section, with the airway drawn from the vocal tract's area
  //   function (lib/anatomy.ts);
  // - the lips (or the reed) replaying one real vibration cycle in slow motion (lib/strobe.ts);
  // - the instrument folded in its real shape (lib/layout.ts), with valve loops and slide;
  // - the air: a section strip in each duct coloured by the acoustic pressure, tracer
  //   particles that oscillate with the sound and drift with the breath, and orange "breath"
  //   particles that leave the lips in puffs;
  // - the sound leaving the bell into the room (pressure x distance, so far waves stay
  //   visible).
  // Pressure and air motion come from the real simulated flow, harmonic by harmonic, through
  // the exact duct transfer matrices (lib/acoustic-field.ts).
  import { onDestroy, onMount, untrack } from "svelte";
  import * as THREE from "three";
  import { OrbitControls } from "three/examples/jsm/controls/OrbitControls.js";
  import { RoomEnvironment } from "three/examples/jsm/environments/RoomEnvironment.js";
  import type { BoreOptions, Engine } from "@harmonics/engine";
  import { type AreaFunction, headGeometry, type HeadGeometry, MOUTH_END, teeth } from "../../lib/anatomy";
  import { cycleHarmonics, DuctField, type Harmonics, radiated } from "../../lib/acoustic-field";
  import { type Preset, sectionsLength, variableLength, wholeProfile } from "../../lib/instruments";
  import { type InstrumentLayout, layout, type Path, PISTON, placeOnBore } from "../../lib/layout";
  import type { Strobe } from "../../lib/strobe";
  import { radiusFromProfile, ribbon, sweepTube } from "../../lib/sweep";

  interface Props {
    engine: Engine;
    preset: Preset;
    /** The bore now (with valves or slide), x and r in m. */
    profile: Float64Array;
    valves: boolean[];
    slide: number;
    strobe: Strobe;
    /** Output level (rms), for the radiated field when nothing is measured yet. */
    level: number;
    /** Mouth pressure relative to the breath fader's maximum, 0..1. */
    mouthLevel: number;
    area: AreaFunction;
    /** The vocal tract seen from the lips (x from the lips, m), or null. */
    tractProfile: Float64Array | null;
    tractOptions: BoreOptions;
    boreOptions: BoreOptions;
    soundSpeed: number;
    view: View;
  }
  let { engine, preset, profile, valves, slide, strobe, level, mouthLevel, area, tractProfile, tractOptions, boreOptions, soundSpeed, view }: Props = $props();

  const K = 12; // harmonics in the field
  const TRACERS_TRACT = 420, TRACERS_BORE = 900, BREATH = 520;

  let host: HTMLDivElement;
  let raf = 0;
  let ro: ResizeObserver | null = null;
  let renderer: THREE.WebGLRenderer;
  let envTex: THREE.Texture;
  const scene = new THREE.Scene();
  const camera = new THREE.PerspectiveCamera(32, 2, 0.1, 5000);
  let controls: OrbitControls;

  // --- materials: the Braun palette, plus tissue colours for the section -------------------
  const mat = {
    metal: new THREE.MeshStandardMaterial({ color: 0xc4c6c9, metalness: 1, roughness: 0.3, side: THREE.DoubleSide }),
    metalDim: new THREE.MeshStandardMaterial({ color: 0xa9abae, metalness: 1, roughness: 0.38, side: THREE.DoubleSide }),
    wood: new THREE.MeshStandardMaterial({ color: 0xb59a78, roughness: 0.75, side: THREE.DoubleSide }),
    darkWood: new THREE.MeshStandardMaterial({ color: 0x6b4e3a, roughness: 0.8, side: THREE.DoubleSide }),
    ebonite: new THREE.MeshStandardMaterial({ color: 0x2e2f31, metalness: 0.05, roughness: 0.45, side: THREE.DoubleSide }),
    section: new THREE.MeshStandardMaterial({ color: 0x2b2c2e, roughness: 0.9, side: THREE.DoubleSide }),
    graphite: new THREE.MeshStandardMaterial({ color: 0x2b2c2e, metalness: 0.2, roughness: 0.5 }),
    signal: new THREE.MeshStandardMaterial({ color: 0xee6a1f, roughness: 0.5, side: THREE.DoubleSide }),
    // The cut face of the head is flat colour, like a drawn section; the airway behind it is lit.
    tissue: new THREE.MeshBasicMaterial({ color: 0xc49c92, side: THREE.DoubleSide }),
    airway: new THREE.MeshStandardMaterial({ color: 0xe6c3b9, roughness: 0.75, side: THREE.DoubleSide }),
    skin: new THREE.MeshStandardMaterial({ color: 0xd8c3b8, roughness: 0.8, transparent: true, opacity: 0.16, depthWrite: false, side: THREE.DoubleSide }),
    tooth: new THREE.MeshStandardMaterial({ color: 0xf2efe6, roughness: 0.4 }),
    lip: new THREE.MeshStandardMaterial({ color: 0xc08a80, roughness: 0.62 }),
    lipCut: new THREE.MeshStandardMaterial({ color: 0x9c6259, roughness: 0.8 }),
    reed: new THREE.MeshStandardMaterial({ color: 0xd8c59b, roughness: 0.7 }),
    ribbon: new THREE.MeshBasicMaterial({ vertexColors: true, side: THREE.DoubleSide, transparent: true, opacity: 0.85, depthWrite: false }),
  };
  const NEUTRAL = new THREE.Color(0xe4e1da), POS = new THREE.Color(0xee6a1f), NEG = new THREE.Color(0x3d5a78);

  function hornMaterial(p: Preset) {
    if (p.finish === "metal") return mat.metal;
    if (p.id === "clarinet") return mat.ebonite;
    if (p.id === "didgeridoo") return mat.darkWood;
    return mat.wood;
  }

  /** Remove a group's children and free their geometry (shared materials stay). */
  function empty(g: THREE.Object3D) {
    for (const child of [...g.children]) {
      g.remove(child);
      child.traverse((o) => {
        if (o instanceof THREE.Mesh || o instanceof THREE.Points || o instanceof THREE.Line) o.geometry.dispose();
      });
    }
  }

  // --- head -----------------------------------------------------------------------------
  const headGroup = new THREE.Group();
  let head: HeadGeometry | null = null;
  let tractRibbon: THREE.Mesh | null = null;
  let tractSamples: number[] = [];

  function buildHead() {
    empty(headGroup);
    head = headGeometry(area);
    const h = head;
    // The far half of the head, behind the cut: the bevel spans z in [-1.5, 9] before the move,
    // so its front ends just behind the section plates at z = 0.
    const vol = new THREE.ExtrudeGeometry(h.outline, { depth: 7.5, bevelEnabled: true, bevelThickness: 1.5, bevelSize: 1.2, bevelSegments: 4, curveSegments: 6 });
    vol.translate(0, 0, -9.1);
    headGroup.add(new THREE.Mesh(vol, mat.skin));
    for (const shape of [h.posterior, h.anterior]) headGroup.add(new THREE.Mesh(new THREE.ShapeGeometry(shape), mat.tissue));
    headGroup.add(new THREE.Mesh(sweepTube(h.path, { radius: h.radius, half: true, step: 0.3 }), mat.airway));
    const t = teeth(h);
    for (const shape of [t.upper, t.lower]) {
      const g = new THREE.ExtrudeGeometry(shape, { depth: 2.2, bevelEnabled: true, bevelThickness: 0.05, bevelSize: 0.05, bevelSegments: 2 });
      g.translate(0, 0, -2.2);
      headGroup.add(new THREE.Mesh(g, mat.tooth));
    }
    tractSamples = [];
    for (let s = 0; s <= h.path.length; s += 0.3) tractSamples.push(s);
    tractRibbon = new THREE.Mesh(ribbon(h.path, h.radius, tractSamples), mat.ribbon);
    headGroup.add(tractRibbon);
    seedTracers(tracersTract, () => Math.random() * h.path.length);
  }

  // --- lips and mouthpiece -------------------------------------------------------------------
  type MouthKind = "cup" | "tube" | "reed";
  const mouthGroup = new THREE.Group();
  let mouthKind: MouthKind = "cup";
  let upper: THREE.Mesh, lower: THREE.Mesh, reedHinge: THREE.Group | null = null;
  let lipRy = 0.5;
  const LIP_RX = 0.75;
  const SLIT_X = 0.3; // lip tips, cm in front of the lip line

  function sectionMesh(points: [number, number][], material: THREE.Material) {
    // A solid of revolution about the x axis, cut through the axis: the far half plus the cut face.
    const group = new THREE.Group();
    const lathe = new THREE.LatheGeometry(points.map(([x, r]) => new THREE.Vector2(r, x)), 64, Math.PI / 2, Math.PI);
    lathe.rotateZ(-Math.PI / 2);
    group.add(new THREE.Mesh(lathe, material));
    const shape = new THREE.Shape(points.map(([x, r]) => new THREE.Vector2(x, r)));
    for (const sy of [1, -1]) {
      const face = new THREE.Mesh(new THREE.ShapeGeometry(shape), mat.section);
      face.scale.y = sy;
      group.add(face);
    }
    return group;
  }

  function lipMesh(rx: number, ry: number) {
    const s = new THREE.Shape();
    s.absellipse(0, 0, rx, ry, 0, Math.PI * 2, false, 0);
    const geo = new THREE.ExtrudeGeometry(s, { depth: 2.3, bevelEnabled: true, bevelThickness: 0.1, bevelSize: 0.08, bevelSegments: 4, curveSegments: 32 });
    geo.translate(0, 0, -2.3 + 0.03); // cut face just in front of the plane z = 0
    return new THREE.Mesh(geo, [mat.lipCut, mat.lip]);
  }

  function buildMouth() {
    empty(mouthGroup);
    reedHinge = null;
    const p = preset;
    mouthKind = p.id === "clarinet" ? "reed" : p.pre.length === 0 ? "tube" : "cup";
    const radius = (i: number) => {
      const s = p.pre[i];
      return s ? ("r" in s ? s.r : s.rOut) * 100 : 0.4;
    };
    if (mouthKind === "cup") {
      const R = radius(0), rt = radius(1), rb = radius(2);
      const depth = Math.max(0.7, R * 0.95);
      const inner: [number, number][] = [];
      for (let k = 0; k <= 10; k++) {
        const t = k / 10;
        inner.push([depth * t, rt + (R - rt) * Math.pow(1 - t * t, 0.6)]);
      }
      const throatEnd = depth + 0.7;
      const end = Math.max(throatEnd + 1, layoutNow.mouthpieceEnd);
      mouthGroup.add(
        sectionMesh(
          [[end, rb], [throatEnd, rt], ...inner.reverse(), [0, R + 0.5], [0.3, R + 0.5], [depth + 0.4, Math.max(rt + 0.45, 0.62)], [end, rb + 0.18]],
          mat.metal,
        ),
      );
      lipRy = Math.min(0.48, R * 0.55);
    } else if (mouthKind === "tube") {
      lipRy = 0.62;
    } else {
      // Clarinet mouthpiece in section: a roof over the chamber; the reed is the floor.
      const roof = new THREE.Shape([
        new THREE.Vector2(0, 0.08), new THREE.Vector2(0.5, 0.42), new THREE.Vector2(3.6, 1.05), new THREE.Vector2(6.5, 1.08),
        new THREE.Vector2(6.5, 0.78), new THREE.Vector2(2.4, 0.74), new THREE.Vector2(0.9, 0.2), new THREE.Vector2(0.4, 0.04),
      ]);
      const body = new THREE.Mesh(new THREE.ExtrudeGeometry(roof, { depth: 1.2, bevelEnabled: false }), [mat.section, mat.ebonite]);
      body.geometry.translate(0, 0, -1.2);
      mouthGroup.add(body);
      const reedGeo = new THREE.BoxGeometry(4.6, 0.11, 1.2);
      reedGeo.translate(-4.6 / 2 + 0.25, -0.055, -0.6); // hinge (ligature) at the group origin
      reedHinge = new THREE.Group();
      reedHinge.position.set(4.3, 0, 0);
      reedHinge.add(new THREE.Mesh(reedGeo, mat.reed));
      mouthGroup.add(reedHinge);
      lipRy = 0.42;
    }
    upper = lipMesh(LIP_RX, lipRy);
    lower = lipMesh(LIP_RX, lipRy);
    mouthGroup.add(upper, lower);
    mouthGroup.rotation.z = (layoutNow.headingDeg * Math.PI) / 180;
  }

  // --- instrument -------------------------------------------------------------------------
  const hornGroup = new THREE.Group();
  let layoutNow: InstrumentLayout = layout(preset, 0);
  const pistonCaps: { cap: THREE.Mesh; rest: number; valve: number }[] = [];
  const loopMeshes: { mesh: THREE.Mesh; valve: number }[] = [];
  let boreRibbon: THREE.Mesh | null = null;
  let boreSamples: number[] = []; // arc length on the main path
  let bell = { x: 0, y: 0, axis: [1, 0] as [number, number], r: 1 };

  function buildInstrument() {
    empty(hornGroup);
    pistonCaps.length = 0;
    loopMeshes.length = 0;
    const p = preset;
    layoutNow = layout(p, slide);
    const l = layoutNow;
    // The main path carries the bore with no valve pressed.
    const open = wholeProfile(engine, p, variableLength(p, [false, false, false], slide));
    const r = radiusFromProfile(open);
    const start = mouthKind === "cup" ? l.mouthpieceEnd : mouthKind === "reed" ? 6.0 : 0;
    hornGroup.add(new THREE.Mesh(sweepTube(l.main, { from: start, radius: (s) => r(s) + 0.06, half: true, step: 0.6 }), hornMaterial(p)));
    for (const loop of l.loops) {
      const mesh = new THREE.Mesh(sweepTube(loop.path, { radius: () => p.radius * 100 + 0.06, step: 0.5 }), mat.metalDim);
      hornGroup.add(mesh);
      loopMeshes.push({ mesh, valve: loop.valve });
      // Piston casing and finger button above the tube.
      const [x, y] = loop.piston;
      const height = PISTON.casingBelow + PISTON.casingAbove;
      const casing = new THREE.Mesh(new THREE.CylinderGeometry(1.15, 1.15, height, 28, 1, false, Math.PI / 2, Math.PI), mat.metal);
      casing.position.set(x, y + (PISTON.casingAbove - PISTON.casingBelow) / 2, 0);
      const stem = new THREE.Mesh(new THREE.CylinderGeometry(0.25, 0.25, PISTON.capAbove - PISTON.casingAbove, 12), mat.metal);
      stem.position.set(x, y + (PISTON.capAbove + PISTON.casingAbove) / 2, -0.6);
      const rest = y + PISTON.capAbove;
      const cap = new THREE.Mesh(new THREE.CylinderGeometry(1.0, 1.0, 0.5, 28), mat.graphite);
      cap.position.set(x, rest, -0.6);
      hornGroup.add(casing, stem, cap);
      pistonCaps.push({ cap, rest, valve: loop.valve });
    }
    boreSamples = [];
    for (let s = Math.max(0, start - 0.5); s <= l.main.length; s += 0.6) boreSamples.push(s);
    boreSamples.push(l.main.length);
    boreRibbon = new THREE.Mesh(ribbon(l.main, (s) => r(s), boreSamples), mat.ribbon);
    hornGroup.add(boreRibbon);
    const end = l.main.length;
    const e = l.main.at(end), t = l.main.tangent(end);
    bell = { x: e[0], y: e[1], axis: [t[0], t[1]], r: r(end) };
    field.position.set(bell.x, bell.y, e[2] - 0.08); // the field fades out 250 cm from the bell
    seedTracers(tracersBore, () => Math.random() * end);
    lastF0 = 0; // refresh the fields
  }

  /** Arc length along the bore (cm) of a point on the main path, with pressed loops inserted. */
  function mainToBore(s: number): number {
    let shift = 0;
    for (const loop of layoutNow.loops) if (valves[loop.valve] && loop.at < s) shift += loop.path.length;
    return s + shift;
  }

  // --- the sound field ----------------------------------------------------------------------
  let boreField: DuctField | null = null;
  let tractField: DuctField | null = null;
  let lastF0 = 0;
  let uHarm: Harmonics | null = null;
  const FIELD_DX = 1.0; // cm between field positions

  function refreshFields(f0: number) {
    const L = (profile[profile.length - 2] ?? 0) * 100;
    const xs: number[] = [];
    for (let x = 0; x <= L; x += FIELD_DX) xs.push(x);
    boreField = new DuctField(engine, profile, boreOptions, f0, K, xs);
    if (tractProfile && tractProfile.length >= 4) {
      const Lt = tractProfile[tractProfile.length - 2] * 100;
      const xt: number[] = [];
      for (let x = 0; x <= Lt; x += 0.5) xt.push(x);
      tractField = new DuctField(engine, tractProfile, tractOptions, f0, K, xt);
    } else tractField = null;
    lastF0 = f0;
  }

  // Radiated field: a plane in z = 0 around the bell; pressure x distance, per harmonic.
  const fieldUniforms = {
    uBell: { value: new THREE.Vector2() },
    uAxis: { value: new THREE.Vector2(1, 0) },
    uAmp: { value: new Array(K).fill(0) },
    uPh: { value: new Array(K).fill(0) },
    uK0: { value: 0 },
    uPhase: { value: 0 },
    uRadius: { value: 3 },
    uScale: { value: 0 },
    uPos: { value: POS.clone() },
    uNeg: { value: NEG.clone() },
  };
  const field = new THREE.Mesh(
    new THREE.PlaneGeometry(520, 520),
    new THREE.ShaderMaterial({
      uniforms: fieldUniforms,
      transparent: true,
      depthWrite: false,
      side: THREE.DoubleSide,
      vertexShader: `varying vec3 vW; void main(){ vec4 w = modelMatrix * vec4(position, 1.0); vW = w.xyz; gl_Position = projectionMatrix * viewMatrix * w; }`,
      fragmentShader: `
        uniform vec2 uBell; uniform vec2 uAxis; uniform float uAmp[${K}]; uniform float uPh[${K}];
        uniform float uK0; uniform float uPhase; uniform float uRadius; uniform float uScale;
        uniform vec3 uPos; uniform vec3 uNeg; varying vec3 vW;
        // Directivity of a baffled piston, 2 J1(x) / x (F&R ch. 7).
        float piston(float x) {
          if (x < 3.0) { float a = x * x; return 1.0 - a / 8.0 + a * a / 192.0 - a * a * a / 9216.0 + a * a * a * a / 737280.0; }
          return 2.0 * sqrt(2.0 / (3.14159265 * x)) * cos(x - 2.35619449) / x;
        }
        void main() {
          vec2 d = vW.xy - uBell;
          float r = length(d);
          if (r < uRadius * 0.8 || uScale <= 0.0) discard;
          float c = dot(d, uAxis) / r;
          float s = sqrt(max(0.0, 1.0 - c * c));
          float p = 0.0;
          for (int k = 0; k < ${K}; k++) {
            float n = float(k + 1);
            float ka = n * uK0 * uRadius;
            // Behind the bell the field falls with ka: a smooth taper (approximate).
            float D = piston(ka * s) * pow(0.5 * (1.0 + c), ka);
            p += uAmp[k] * D * cos(6.2831853 * n * uPhase - n * uK0 * r + uPh[k]);
          }
          float v = clamp(p * uScale, -1.0, 1.0);
          float a = abs(v) * 0.55 * smoothstep(uRadius * 0.8, uRadius * 2.0, r) * (1.0 - smoothstep(170.0, 250.0, r));
          gl_FragColor = vec4(v > 0.0 ? uPos : uNeg, a);
        }`,
    }),
  );

  // --- particles --------------------------------------------------------------------------
  interface Tracer {
    s: number;
    eta: number;
    zeta: number;
    age: number;
    alive: boolean;
  }
  const make = (n: number): Tracer[] => Array.from({ length: n }, () => ({ s: 0, eta: 0, zeta: 0, age: 0, alive: false }));
  const tracersTract = make(TRACERS_TRACT), tracersBore = make(TRACERS_BORE), breath = make(BREATH);
  function seedTracers(list: Tracer[], at: () => number) {
    for (const q of list) {
      q.s = at();
      q.eta = Math.random() * 2 - 1;
      q.zeta = -Math.random();
      q.alive = true;
    }
  }
  function points(n: number, color: number, size: number) {
    const g = new THREE.BufferGeometry();
    g.setAttribute("position", new THREE.BufferAttribute(new Float32Array(n * 3), 3));
    const p = new THREE.Points(g, new THREE.PointsMaterial({ color, size, sizeAttenuation: false, transparent: true, opacity: 0.8, depthWrite: false }));
    p.frustumCulled = false; // positions change every frame
    return p;
  }
  const tractPts = points(TRACERS_TRACT, 0x2b2c2e, 2.2), borePts = points(TRACERS_BORE, 0x2b2c2e, 2.2), breathPts = points(BREATH, 0xee6a1f, 2.6);
  let emitDebt = 0;

  // --- per frame ----------------------------------------------------------------------------
  let last = performance.now();
  let pScale = 50; // Pa, running maximum for the colours
  const tmp = new THREE.Color();

  function colour(attr: THREE.BufferAttribute, k: number, v: number) {
    // Square-root scale: weak pressures (the airway's are a tenth of the bore's) stay visible.
    tmp.copy(NEUTRAL).lerp(v >= 0 ? POS : NEG, Math.min(1, Math.sqrt(Math.abs(v))));
    attr.setXYZ(2 * k, tmp.r, tmp.g, tmp.b);
    attr.setXYZ(2 * k + 1, tmp.r, tmp.g, tmp.b);
  }

  function frame(now: number) {
    const dt = Math.min(0.05, (now - last) / 1000);
    last = now;
    strobe.advance(dt);
    const s = strobe.sample();
    const slow = strobe.slowdown;
    const dtSlow = dt / slow; // seconds of real acoustic time this frame
    const lipsKind = mouthKind !== "reed";
    const gap = Math.max(0, s.opening) * 100 * (lipsKind ? OPENING_X.lips : OPENING_X.reed);

    // Lips and reed.
    if (lipsKind) {
      const swing = gap * 0.35; // outward-striking lips swing downstream as they open
      upper.position.set(SLIT_X - LIP_RX + swing, lipRy + 0.05 + gap / 2, 0);
      lower.position.set(SLIT_X - LIP_RX + swing, -(lipRy + 0.05 + gap / 2), 0);
    } else if (reedHinge) {
      reedHinge.rotation.z = Math.atan2(gap, 4.3);
      upper.position.set(-0.3, 0.42 + lipRy + 0.02, 0);
      lower.position.set(-0.1, -gap * 0.98 - 0.11 - lipRy - 0.02, 0);
    }
    mat.skin.opacity = 0.12 + 0.1 * Math.min(1, Math.max(0, mouthLevel));

    // Fields: harmonics of this cycle's flow, through the exact duct responses.
    const f0 = strobe.frequency;
    if (f0 && strobe.cycle && (!boreField || Math.abs(f0 / lastF0 - 1) > 0.003)) refreshFields(f0);
    uHarm = f0 && strobe.cycle ? cycleHarmonics(strobe.cycle.u, K) : null;
    const uMean = uHarm ? uHarm.mean : s.u;
    let pMaxNow = 0;

    if (boreRibbon && boreField && uHarm) {
      const attr = boreRibbon.geometry.getAttribute("color") as THREE.BufferAttribute;
      for (let k = 0; k < boreSamples.length; k++) {
        const i = Math.min(boreField.xs.length - 1, Math.round(mainToBore(boreSamples[k]) / FIELD_DX));
        const { p } = boreField.at(i, uHarm, s.phase);
        pMaxNow = Math.max(pMaxNow, Math.abs(p));
        colour(attr, k, p / pScale);
      }
      attr.needsUpdate = true;
    } else if (boreRibbon) {
      const attr = boreRibbon.geometry.getAttribute("color") as THREE.BufferAttribute;
      for (let k = 0; k < boreSamples.length; k++) colour(attr, k, 0);
      attr.needsUpdate = true;
    }
    if (tractRibbon && head) {
      const attr = tractRibbon.geometry.getAttribute("color") as THREE.BufferAttribute;
      const L = head.path.length;
      for (let k = 0; k < tractSamples.length; k++) {
        let v = 0;
        if (tractField && uHarm) {
          const i = Math.min(tractField.xs.length - 1, Math.round((L - tractSamples[k]) / 0.5));
          v = tractField.at(i, uHarm, s.phase, -1).p / pScale;
        }
        colour(attr, k, v);
      }
      attr.needsUpdate = true;
    }
    pScale = Math.max(pMaxNow, pScale * 0.995, 20);

    // Radiated field: pressure x distance at each harmonic of the flow out of the bell.
    if (boreField && uHarm && f0) {
      const rad = radiated(boreField.outFlow(uHarm), f0);
      let total = 0;
      for (let k = 0; k < K; k++) {
        fieldUniforms.uAmp.value[k] = rad.amp[k];
        fieldUniforms.uPh.value[k] = rad.phase[k];
        total += rad.amp[k];
      }
      fieldUniforms.uScale.value = total > 0 ? 1.6 / total : 0;
      fieldUniforms.uK0.value = (2 * Math.PI * f0) / (soundSpeed * 100); // rad per cm
      fieldUniforms.uPhase.value = s.phase;
    } else fieldUniforms.uScale.value = 0;
    fieldUniforms.uBell.value.set(bell.x, bell.y);
    fieldUniforms.uAxis.value.set(bell.axis[0], bell.axis[1]);
    fieldUniforms.uRadius.value = bell.r;

    // Particles: drift with the breath (mean flow / area), oscillate with the sound (drawn
    // MOTION_X times larger); breath particles leave the lips at the jet speed.
    moveTracers(dtSlow, uMean, s.phase);
    moveBreath(dt, dtSlow, s, gap, uMean);

    // Pistons follow the valve keys; pressed loops are part of the air path.
    for (const p of pistonCaps) {
      const target = p.rest - (valves[p.valve] ? PISTON.press : 0);
      p.cap.position.y += (target - p.cap.position.y) * Math.min(1, dt * 25);
    }
    for (const l of loopMeshes) l.mesh.material = valves[l.valve] ? mat.signal : mat.metalDim;

    flyCamera(dt);
    controls.update();
    renderer.render(scene, camera);
    raf = requestAnimationFrame(frame);
  }

  function writePoint(arr: Float32Array, k: number, p: [number, number, number] | null) {
    if (!p) {
      arr[3 * k] = arr[3 * k + 1] = arr[3 * k + 2] = 1e6;
      return;
    }
    arr[3 * k] = p[0];
    arr[3 * k + 1] = p[1];
    arr[3 * k + 2] = p[2];
  }

  /** A point across a duct: centre + normal * eta r + z * zeta r (inside the far half). */
  function across(path: Path, s: number, r: number, eta: number, zeta: number): [number, number, number] {
    const c = path.at(s), n = path.normal(s);
    return [c[0] + n[0] * eta * r * 0.85, c[1] + n[1] * eta * r * 0.85, c[2] + zeta * r * 0.85];
  }

  function moveTracers(dtSlow: number, uMean: number, phase: number) {
    const h = head;
    if (!h) return;
    // Vocal tract: the flow toward the lips is the breath; the acoustic part is -U into the tract.
    const L = h.path.length;
    const arrT = (tractPts.geometry.getAttribute("position") as THREE.BufferAttribute).array as Float32Array;
    tracersTract.forEach((q, k) => {
      const r = h.radius(q.s);
      const A = Math.PI * r * r * 1e-4; // m^2
      let v = uMean / A;
      if (tractField && uHarm) {
        const i = Math.min(tractField.xs.length - 1, Math.round((L - q.s) / 0.5));
        v += (-tractField.at(i, uHarm, phase, -1).u / A) * MOTION_X;
      }
      q.s += v * dtSlow * 100;
      if (q.s > L - 0.2 || q.s < 0) q.s = Math.random() * L * 0.9;
      writePoint(arrT, k, across(h.path, q.s, r, q.eta, q.zeta));
    });
    tractPts.geometry.getAttribute("position").needsUpdate = true;

    const l = layoutNow;
    const arrB = (borePts.geometry.getAttribute("position") as THREE.BufferAttribute).array as Float32Array;
    const total = boreField ? boreField.xs[boreField.xs.length - 1] : l.main.length;
    const rB = radiusFromProfile(profile);
    tracersBore.forEach((q, k) => {
      const r = rB(q.s);
      const A = Math.PI * r * r * 1e-4;
      let v = uMean / A;
      if (boreField && uHarm) {
        const i = Math.min(boreField.xs.length - 1, Math.round(q.s / FIELD_DX));
        v += (boreField.at(i, uHarm, phase).u / A) * MOTION_X;
      }
      q.s += v * dtSlow * 100;
      if (q.s > total || q.s < 0) q.s = Math.random() * total;
      const [path, ps] = placeOnBore(l, valves, q.s);
      // Loops are whole tubes behind the cut: spread the tracers through their whole section.
      writePoint(arrB, k, path === l.main && l.main.planar(ps) ? across(path, ps, r, q.eta, q.zeta) : across(path, ps, r, q.eta, q.zeta * 2 + 1));
    });
    borePts.geometry.getAttribute("position").needsUpdate = true;
  }

  function moveBreath(dt: number, dtSlow: number, s: { u: number; opening: number }, gap: number, uMean: number) {
    // Emitted at the lips at a rate proportional to the flow: puffs, as the lips open.
    const rate = Math.max(0, s.u / strobe.uMax) * 260;
    emitDebt = Math.min(6, emitDebt + rate * dt);
    for (const q of breath) {
      if (emitDebt < 1) break;
      if (q.alive) continue;
      q.alive = true;
      q.s = MOUTH_END - 0.2; // cm along the flow: < 0 is between the lips
      q.eta = Math.random() * 2 - 1;
      q.zeta = -Math.random();
      q.age = 0;
      emitDebt -= 1;
    }
    const arr = (breathPts.geometry.getAttribute("position") as THREE.BufferAttribute).array as Float32Array;
    const l = layoutNow;
    const rB = radiusFromProfile(profile);
    const hd = (layoutNow.headingDeg * Math.PI) / 180;
    const cosH = Math.cos(hd), sinH = Math.sin(hd);
    const widthM = preset.valve.width;
    breath.forEach((q, k) => {
      if (!q.alive) return writePoint(arr, k, null);
      q.age += dt;
      let v: number;
      if (q.s < 0) {
        const gapM = Math.max(1e-5, s.opening);
        v = s.u / (widthM * gapM); // the jet between the lips
      } else {
        const r = rB(q.s);
        v = s.u / (Math.PI * r * r * 1e-4);
      }
      q.s += Math.max(-3, Math.min(400, v * dtSlow * 100));
      if (q.s > 25 || q.age > 12 || q.s < MOUTH_END - 0.5) {
        q.alive = false;
        return writePoint(arr, k, null);
      }
      if (q.s < 0) {
        const y = q.eta * gap * 0.45, x = q.s;
        writePoint(arr, k, [x * cosH - y * sinH, x * sinH + y * cosH, q.zeta * 2.0]);
      } else {
        const [path, ps] = placeOnBore(l, valves, q.s);
        writePoint(arr, k, across(path, ps, rB(q.s), q.eta, q.zeta));
      }
    });
    breathPts.geometry.getAttribute("position").needsUpdate = true;
    void uMean;
  }

  // --- camera -------------------------------------------------------------------------------
  const flight = { pos: new THREE.Vector3(), target: new THREE.Vector3(), t: 1 };
  const from = { pos: new THREE.Vector3(), target: new THREE.Vector3() };

  function viewPose(v: View): { pos: THREE.Vector3; target: THREE.Vector3 } {
    if (v === "mouth") {
      const h = (layoutNow.headingDeg * Math.PI) / 180;
      const t = new THREE.Vector3(1.2 * Math.cos(h), 1.2 * Math.sin(h), -0.5);
      return { pos: t.clone().add(new THREE.Vector3(-5, 3.2, 13)), target: t };
    }
    if (v === "bell") {
      const t = new THREE.Vector3(bell.x + bell.axis[0] * 70, bell.y + bell.axis[1] * 70, 0);
      return { pos: t.clone().add(new THREE.Vector3(-40, 70, 300)), target: t };
    }
    const box = new THREE.Box3().setFromObject(hornGroup).union(new THREE.Box3(new THREE.Vector3(-18, -22, -8), new THREE.Vector3(2, 17, 0)));
    const c = box.getCenter(new THREE.Vector3());
    const size = box.getSize(new THREE.Vector3());
    const dist = Math.max(size.x / camera.aspect, size.y) / (2 * Math.tan((camera.fov * Math.PI) / 360)) * 1.15;
    c.z = 0;
    return { pos: c.clone().add(new THREE.Vector3(-0.18 * dist, 0.22 * dist, dist)), target: c };
  }

  function fly(v: View) {
    const p = viewPose(v);
    from.pos.copy(camera.position);
    from.target.copy(controls.target);
    flight.pos.copy(p.pos);
    flight.target.copy(p.target);
    flight.t = 0;
  }

  function flyCamera(dt: number) {
    if (flight.t >= 1) return;
    flight.t = Math.min(1, flight.t + dt / 0.7);
    const e = 1 - Math.pow(1 - flight.t, 3);
    camera.position.lerpVectors(from.pos, flight.pos, e);
    controls.target.lerpVectors(from.target, flight.target, e);
  }

  // --- rebuilds -----------------------------------------------------------------------------
  $effect(() => {
    preset;
    if (renderer)
      untrack(() => {
        layoutNow = layout(preset, slide);
        buildMouth();
        buildInstrument();
        fly(view);
      });
  });
  $effect(() => {
    slide;
    if (renderer && preset.control.kind === "slide") untrack(buildInstrument);
  });
  $effect(() => {
    area;
    if (renderer) untrack(buildHead);
  });
  $effect(() => {
    profile;
    tractProfile;
    untrack(() => (lastF0 = 0)); // the fields change with the bore or the tract
  });
  $effect(() => {
    view;
    if (renderer) untrack(() => fly(view));
  });

  function resize() {
    const w = host.clientWidth, h = host.clientHeight;
    renderer.setSize(w, h, false);
    camera.aspect = w / Math.max(1, h);
    camera.updateProjectionMatrix();
  }

  onMount(() => {
    renderer = new THREE.WebGLRenderer({ antialias: true, alpha: true });
    renderer.setPixelRatio(Math.min(window.devicePixelRatio, 2));
    renderer.toneMapping = THREE.ACESFilmicToneMapping;
    renderer.toneMappingExposure = 1.05;
    host.appendChild(renderer.domElement);
    const pmrem = new THREE.PMREMGenerator(renderer);
    envTex = pmrem.fromScene(new RoomEnvironment(), 0.04).texture;
    pmrem.dispose();
    scene.environment = envTex;
    scene.add(new THREE.HemisphereLight(0xffffff, 0x8a8a8a, 0.9));
    const key = new THREE.DirectionalLight(0xffffff, 1.5);
    key.position.set(-30, 60, 50);
    scene.add(key);
    scene.add(headGroup, mouthGroup, hornGroup, field, tractPts, borePts, breathPts);
    controls = new OrbitControls(camera, renderer.domElement);
    controls.enableDamping = true;
    controls.enablePan = true;
    controls.minDistance = 4;
    controls.maxDistance = 1500;
    controls.addEventListener("start", () => (flight.t = 1)); // the user takes over
    ro = new ResizeObserver(resize);
    ro.observe(host);
    resize();
    layoutNow = layout(preset, slide);
    buildHead();
    buildMouth();
    buildInstrument();
    const p = viewPose(view);
    camera.position.copy(p.pos);
    controls.target.copy(p.target);
    raf = requestAnimationFrame(frame);
  });

  onDestroy(() => {
    cancelAnimationFrame(raf);
    ro?.disconnect();
    controls?.dispose();
    for (const g of [headGroup, mouthGroup, hornGroup]) empty(g);
    for (const p of [tractPts, borePts, breathPts]) {
      p.geometry.dispose();
      (p.material as THREE.Material).dispose();
    }
    field.geometry.dispose();
    (field.material as THREE.Material).dispose();
    Object.values(mat).forEach((m) => m.dispose());
    envTex?.dispose();
    renderer?.dispose();
  });
</script>

<div class="stage" bind:this={host}></div>
