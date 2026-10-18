<script module lang="ts">
  /** Radius of the air column drawn this many times larger (real bores are long and thin). */
  export const RADIUS_X = 2.5;
  /** Valve opening drawn this many times larger (lips open by a fraction of a millimetre). */
  export const OPENING_X = { lips: 6, reed: 8 };
</script>

<script lang="ts">
  // The 3D window of the wind instrument. One WebGL canvas, two viewports:
  // - left, the mouth in section (cut through the axis): lips or reed, the mouthpiece, and the
  //   air that the valve lets through. It replays one real vibration cycle in slow motion
  //   (lib/strobe.ts). Particle speed is flow / local cross-section, so the jet through the lips
  //   is fast, the cup is slow and the throat is fast again.
  // - right, the air column unrolled into a straight horn, drawn from the same profile the
  //   engine fits. Orange collars mark the tube that the valves or the slide add. Sound leaves
  //   the bell as wave fronts one wavelength apart (in the same slow motion).
  import { onDestroy, onMount, untrack } from "svelte";
  import * as THREE from "three";
  import { OrbitControls } from "three/examples/jsm/controls/OrbitControls.js";
  import { RoomEnvironment } from "three/examples/jsm/environments/RoomEnvironment.js";
  import { maxLength, type Preset, sectionsLength } from "../../lib/instruments";
  import type { Strobe } from "../../lib/strobe";

  interface Props {
    preset: Preset;
    /** The whole bore now: x0, r0, x1, r1, ... (m). */
    profile: Float64Array;
    valves: boolean[];
    /** Variable cylinder length added to the base (valve loops or 2 x slide), m. */
    added: number;
    strobe: Strobe;
    /** Output level (rms) for the wave fronts. */
    level: number;
    /** Mouth pressure relative to the breath fader's maximum, 0..1. */
    mouthLevel: number;
    /** Speed of sound (m/s). */
    soundSpeed: number;
  }
  let { preset, profile, valves, added, strobe, level, mouthLevel, soundSpeed }: Props = $props();

  const HORN_UNITS = 7; // scene units for the preset's longest air column
  const MIN_R = 0.03;
  const PARTICLES = 900;
  const RINGS = 12;

  let host: HTMLDivElement;
  let raf = 0;
  let ro: ResizeObserver | null = null;
  let renderer: THREE.WebGLRenderer;
  let envTex: THREE.Texture;
  const horn = { scene: new THREE.Scene(), camera: new THREE.PerspectiveCamera(28, 2, 0.05, 100) };
  const mouth = { scene: new THREE.Scene(), camera: new THREE.PerspectiveCamera(30, 1, 0.05, 100) };
  let hornControls: OrbitControls, mouthControls: OrbitControls;
  let stacked = false;

  // --- materials (Braun palette: aluminium, graphite, one orange accent) ---------------------
  const mat = {
    metal: new THREE.MeshStandardMaterial({ color: 0xc4c6c9, metalness: 1, roughness: 0.3, side: THREE.DoubleSide }),
    wood: new THREE.MeshStandardMaterial({ color: 0xb59a78, metalness: 0, roughness: 0.75, side: THREE.DoubleSide }),
    darkWood: new THREE.MeshStandardMaterial({ color: 0x6b4e3a, metalness: 0, roughness: 0.8, side: THREE.DoubleSide }),
    ebonite: new THREE.MeshStandardMaterial({ color: 0x2e2f31, metalness: 0.05, roughness: 0.45, side: THREE.DoubleSide }),
    section: new THREE.MeshStandardMaterial({ color: 0x2b2c2e, metalness: 0, roughness: 0.9, side: THREE.DoubleSide }),
    graphite: new THREE.MeshStandardMaterial({ color: 0x2b2c2e, metalness: 0.2, roughness: 0.5 }),
    signal: new THREE.MeshStandardMaterial({ color: 0xee6a1f, metalness: 0, roughness: 0.5 }),
    lip: new THREE.MeshStandardMaterial({ color: 0xc08a80, metalness: 0, roughness: 0.62 }),
    lipCut: new THREE.MeshStandardMaterial({ color: 0x9c6259, metalness: 0, roughness: 0.8 }),
    reed: new THREE.MeshStandardMaterial({ color: 0xd8c59b, metalness: 0, roughness: 0.7 }),
    cavity: new THREE.MeshStandardMaterial({ color: 0xd9a493, transparent: true, opacity: 0.12, depthWrite: false, side: THREE.DoubleSide }),
  };

  function hornMaterial(p: Preset) {
    if (p.finish === "metal") return mat.metal;
    if (p.id === "clarinet") return mat.ebonite;
    if (p.id === "didgeridoo") return mat.darkWood;
    return mat.wood;
  }

  // --- horn view ---------------------------------------------------------------------------
  let scale = 1; // scene units per metre
  let x0 = -HORN_UNITS / 2;
  let hornMesh: THREE.Mesh | null = null;
  let bellX = 0, bellR = 0.3;
  const pistons: { cap: THREE.Mesh; rest: number }[] = [];
  const hornParts = new THREE.Group();
  const collars = [0, 1].map(() => {
    const c = new THREE.Mesh(new THREE.TorusGeometry(1, 0.08, 10, 48), mat.signal);
    c.rotation.y = Math.PI / 2; // ring around the x axis
    return c;
  });
  const rings: { line: THREE.LineLoop; age: number; alive: boolean; amp: number }[] = [];
  let shadow: THREE.Mesh;

  const drawR = (r: number) => Math.max(MIN_R, r * scale * RADIUS_X);

  function buildHorn() {
    if (hornMesh) {
      horn.scene.remove(hornMesh);
      hornMesh.geometry.dispose();
    }
    const n = profile.length / 2;
    if (n < 2) return;
    const pts: THREE.Vector2[] = [];
    for (let i = 0; i < n; i++) pts.push(new THREE.Vector2(drawR(profile[2 * i + 1]), x0 + profile[2 * i] * scale));
    const geo = new THREE.LatheGeometry(pts, 72);
    geo.rotateZ(-Math.PI / 2); // lathe axis (y) -> x
    hornMesh = new THREE.Mesh(geo, hornMaterial(preset));
    horn.scene.add(hornMesh);
    bellX = x0 + profile[2 * (n - 1)] * scale;
    bellR = drawR(profile[2 * n - 1]);
    placeCollars();
  }

  /** Where the added tube starts (m from the mouthpiece): just after the valve block or slide joint. */
  function addedStart() {
    return sectionsLength(preset.pre) + (preset.control.kind === "valves" ? 0.12 : 0.02);
  }

  function placeCollars() {
    const r = drawR(preset.radius) * 1.35;
    const xa = x0 + addedStart() * scale;
    const xs = [xa, xa + added * scale];
    collars.forEach((c, i) => {
      c.visible = added > 1e-4 && preset.control.kind !== "none";
      c.position.set(xs[i], 0, 0);
      c.scale.set(r, r, r * 0.25);
    });
  }

  /** Remove a group's children and free their geometry (shared materials stay). */
  function empty(g: THREE.Group, keep: THREE.Object3D[] = []) {
    for (const child of [...g.children]) {
      g.remove(child);
      if (keep.includes(child)) continue;
      child.traverse((o) => {
        if (o instanceof THREE.Mesh) o.geometry.dispose();
      });
    }
  }

  function buildHornParts() {
    empty(hornParts, collars);
    pistons.length = 0;
    const tubeR = drawR(preset.radius);
    if (preset.control.kind === "valves") {
      // Three piston casings on the leadpipe end, with finger buttons that move down when pressed.
      const xFirst = x0 + (sectionsLength(preset.pre) + 0.025) * scale;
      const spacing = Math.max(0.16, 0.03 * scale);
      const casingR = Math.max(0.07, tubeR * 1.6);
      const height = 0.55;
      for (let i = 0; i < 3; i++) {
        const x = xFirst + i * spacing;
        const casing = new THREE.Mesh(new THREE.CylinderGeometry(casingR, casingR, height, 32), mat.metal);
        casing.position.set(x, 0.12, 0);
        const stem = new THREE.Mesh(new THREE.CylinderGeometry(casingR * 0.25, casingR * 0.25, 0.2, 12), mat.metal);
        stem.position.set(x, 0.12 + height / 2 + 0.08, 0);
        const rest = 0.12 + height / 2 + 0.19;
        const cap = new THREE.Mesh(new THREE.CylinderGeometry(casingR * 0.95, casingR * 0.95, 0.05, 32), mat.graphite);
        cap.position.set(x, rest, 0);
        hornParts.add(casing, stem, cap);
        pistons.push({ cap, rest });
      }
    }
    for (const c of collars) hornParts.add(c);
    horn.scene.add(hornParts);
  }

  function buildRings() {
    const pts = Array.from({ length: 97 }, (_, i) => {
      const a = (i / 96) * Math.PI * 2;
      return new THREE.Vector3(0, Math.cos(a), Math.sin(a));
    });
    const geo = new THREE.BufferGeometry().setFromPoints(pts);
    for (let i = 0; i < RINGS; i++) {
      const line = new THREE.LineLoop(geo, new THREE.LineBasicMaterial({ color: 0x2b2c2e, transparent: true, opacity: 0 }));
      line.visible = false;
      horn.scene.add(line);
      rings.push({ line, age: 0, alive: false, amp: 0 });
    }
  }

  function buildShadow() {
    const c = document.createElement("canvas");
    c.width = c.height = 128;
    const g = c.getContext("2d")!;
    const grad = g.createRadialGradient(64, 64, 4, 64, 64, 64);
    grad.addColorStop(0, "rgba(40,40,42,0.28)");
    grad.addColorStop(1, "rgba(40,40,42,0)");
    g.fillStyle = grad;
    g.fillRect(0, 0, 128, 128);
    const tex = new THREE.CanvasTexture(c);
    shadow = new THREE.Mesh(new THREE.PlaneGeometry(1, 1), new THREE.MeshBasicMaterial({ map: tex, transparent: true, depthWrite: false }));
    shadow.rotation.x = -Math.PI / 2;
    horn.scene.add(shadow);
  }

  function setupPreset() {
    scale = HORN_UNITS / maxLength(preset);
    x0 = -HORN_UNITS / 2;
    buildHornParts();
    buildHorn();
    const maxR = drawR(Math.max(...preset.post.map((s) => ("rOut" in s ? s.rOut : s.r)), preset.radius));
    shadow.position.set(0, -Math.max(0.35, maxR + 0.15), 0);
    shadow.scale.set(HORN_UNITS * 1.15, Math.max(0.8, maxR * 3), 1);
    buildMouth();
  }

  // --- mouth view (units: cm) --------------------------------------------------------------
  type MouthKind = "cup" | "tube" | "reed";
  const mouthGroup = new THREE.Group();
  let mouthKind: MouthKind = "cup";
  let upper: THREE.Mesh, lower: THREE.Mesh, reedMesh: THREE.Mesh | null = null, cavity: THREE.Mesh;
  let lipRy = 0.5;
  /** Half-length of the lip section along the flow (cm); the lip tip reaches x = slitX. */
  const LIP_RX = 0.9;
  /** Inner radius of the duct (cm) along x (cm) in the mouthpiece, for the particles. */
  let duct: (x: number) => number = () => 1;
  let ductEnd = 5;
  let slitX = 0.35;

  function sectionMesh(points: [number, number][], material: THREE.Material) {
    // A solid of revolution cut through the axis: the far half (z <= 0) plus the cut face.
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

  /** Aim the mouth camera at x = `cx` (cm), `k` times farther than for a trumpet cup. */
  function frameMouth(k: number, cx: number) {
    k *= 1.75;
    mouthControls.target.set(cx, 0, -0.5);
    mouth.camera.position.set(cx - 2.2 * k, 1.3 * k, 6.9 * k - 0.5);
    mouthControls.update();
  }

  function lipMesh(rx: number, ry: number) {
    const s = new THREE.Shape();
    s.absellipse(0, 0, rx, ry, 0, Math.PI * 2, false, 0);
    const geo = new THREE.ExtrudeGeometry(s, { depth: 1.3, bevelEnabled: true, bevelThickness: 0.08, bevelSize: 0.06, bevelSegments: 4, curveSegments: 32 });
    // Cut face just in front of the mouthpiece's cut face (z = 0), so the two do not flicker.
    geo.translate(0, 0, -1.3 + 0.03);
    return new THREE.Mesh(geo, [mat.lipCut, mat.lip]);
  }

  function buildMouth() {
    empty(mouthGroup);
    reedMesh = null;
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
      ductEnd = 5.5;
      const pts: [number, number][] = [
        [ductEnd, rb],
        [throatEnd, rt],
        ...inner.reverse(),
        [0, R + 0.5],
        [0.3, R + 0.5],
        [depth + 0.4, Math.max(rt + 0.45, 0.62)],
        [ductEnd, rb + 0.16],
      ];
      mouthGroup.add(sectionMesh(pts, mat.metal));
      duct = (x) => {
        if (x <= depth) return rt + (R - rt) * Math.pow(Math.max(0, 1 - (x / depth) ** 2), 0.6);
        if (x <= throatEnd) return rt;
        return rt + ((rb - rt) * (x - throatEnd)) / (ductEnd - throatEnd);
      };
      lipRy = Math.min(0.48, R * 0.55);
      slitX = 0.3;
      frameMouth(Math.max(1, (R + 0.6) / 1.45), 1.3);
    } else if (mouthKind === "tube") {
      const r = p.radius * 100;
      ductEnd = 7;
      mouthGroup.add(sectionMesh([[ductEnd, r], [0, r], [0, r + 0.35], [ductEnd, r + 0.35]], mat.darkWood));
      duct = () => r;
      lipRy = 0.62;
      slitX = 0.25;
      frameMouth(1.45, 1.6);
    } else {
      // Clarinet mouthpiece in section: a roof over the chamber; the reed is the floor.
      ductEnd = 6.5;
      const roof = new THREE.Shape([
        new THREE.Vector2(0, 0.08),
        new THREE.Vector2(0.5, 0.42),
        new THREE.Vector2(3.6, 1.05),
        new THREE.Vector2(ductEnd, 1.08),
        new THREE.Vector2(ductEnd, 0.78),
        new THREE.Vector2(2.4, 0.74),
        new THREE.Vector2(0.9, 0.2),
        new THREE.Vector2(0.4, 0.04),
      ]);
      const body = new THREE.Mesh(new THREE.ExtrudeGeometry(roof, { depth: 1.2, bevelEnabled: false }), [mat.section, mat.ebonite]);
      body.geometry.translate(0, 0, -1.2);
      mouthGroup.add(body);
      const reedGeo = new THREE.BoxGeometry(4.6, 0.11, 1.2);
      reedGeo.translate(-4.6 / 2 + 0.25, -0.055, -0.6); // hinge (ligature) at x = 0 of the group
      reedMesh = new THREE.Mesh(reedGeo, mat.reed);
      const hinge = new THREE.Group();
      hinge.position.set(4.3, 0, 0);
      hinge.add(reedMesh);
      mouthGroup.add(hinge);
      duct = (x) => (x < 0.9 ? 0.25 : x < 2.4 ? 0.25 + ((x - 0.9) / 1.5) * 0.45 : 0.7);
      slitX = 0;
      lipRy = 0.42;
      frameMouth(1.25, 1.4);
    }
    upper = lipMesh(LIP_RX, lipRy);
    lower = lipMesh(LIP_RX, lipRy);
    mouthGroup.add(upper, lower);
    cavity = new THREE.Mesh(new THREE.SphereGeometry(2.3, 40, 20, Math.PI, Math.PI), mat.cavity);
    cavity.scale.set(1, 0.72, 0.9);
    cavity.position.set(-2.9, mouthKind === "reed" ? 0.3 : 0, 0);
    mouthGroup.add(cavity);
    mouth.scene.add(mouthGroup);
    particles.forEach((q) => (q.alive = false));
  }

  // --- particles -------------------------------------------------------------------------------
  const particles = Array.from({ length: PARTICLES }, () => ({ alive: false, x: 0, eta: 0, z: 0, age: 0 }));
  const pGeo = new THREE.BufferGeometry();
  const pPos = new Float32Array(PARTICLES * 3);
  pGeo.setAttribute("position", new THREE.BufferAttribute(pPos, 3));
  const pMat = new THREE.PointsMaterial({ color: 0x2b2c2e, size: 0.055, transparent: true, opacity: 0.75, depthWrite: false });
  const points = new THREE.Points(pGeo, pMat);
  points.frustumCulled = false; // positions change every frame; parked particles sit far away
  let emitDebt = 0;

  /** Visual speed (cm/s on screen) of the air at x for flow u (m^3/s), slowed like the strobe. */
  function speed(x: number, u: number, gapCm: number, slow: number): number {
    const widthM = preset.valve.width;
    const area = x < slitX + 0.15 ? widthM * Math.max(gapCm, 0.02) * 1e-2 / (mouthKind === "reed" ? OPENING_X.reed : OPENING_X.lips) : Math.PI * (duct(x) * 1e-2) ** 2;
    const v = u / area / slow; // m/s on screen
    return Math.max(-3, Math.min(6, v * 100));
  }

  function stepParticles(dt: number, u: number, gap: number, slow: number) {
    const rate = Math.max(0, u / strobe.uMax) * 420; // particles per second on screen
    emitDebt += rate * dt;
    for (const q of particles) {
      if (emitDebt < 1) break;
      if (q.alive) continue;
      q.alive = true;
      q.x = slitX - 0.1;
      q.eta = Math.random() * 2 - 1;
      q.z = -Math.random();
      q.age = 0;
      emitDebt -= 1;
    }
    emitDebt = Math.min(emitDebt, 5);
    let k = 0;
    for (const q of particles) {
      if (q.alive) {
        q.x += speed(q.x, u, gap, slow) * dt;
        q.age += dt;
        if (q.x > ductEnd || q.x < slitX - 0.6 || q.age > 14) q.alive = false;
      }
      if (q.alive) {
        let y: number, zr: number;
        if (q.x < slitX + 0.15) {
          // In the slit between the lips (or under the reed tip).
          const half = gap / 2;
          y = mouthKind === "reed" ? -gap / 2 + q.eta * half + 0.04 : q.eta * half;
          zr = 1.2;
        } else {
          const r = duct(q.x) * 0.9;
          y = mouthKind === "reed" ? 0.05 + (q.eta * 0.5 + 0.5) * (r - 0.05) : q.eta * r;
          zr = mouthKind === "reed" ? 1.1 : Math.min(1.2, r);
        }
        pPos[3 * k] = q.x;
        pPos[3 * k + 1] = y;
        pPos[3 * k + 2] = q.z * zr - 0.02;
      } else {
        pPos[3 * k] = 1e4;
        pPos[3 * k + 1] = 1e4;
        pPos[3 * k + 2] = 1e4;
      }
      k++;
    }
    pGeo.attributes.position.needsUpdate = true;
  }

  // --- animation ---------------------------------------------------------------------------
  let last = performance.now();
  let lastPhase = 0;

  function frame(now: number) {
    const dt = Math.min(0.05, (now - last) / 1000);
    last = now;
    const s = strobe.at(now / 1000);
    const lipsKind = mouthKind !== "reed";
    const gap = Math.max(0, s.opening) * 100 * (lipsKind ? OPENING_X.lips : OPENING_X.reed);

    if (lipsKind) {
      // Outward-striking lips: mouth pressure opens them and swings them downstream.
      const swing = gap * 0.35;
      upper.position.set(slitX - LIP_RX + swing, lipRy + 0.06 + gap / 2, 0);
      lower.position.set(slitX - LIP_RX + swing, -(lipRy + 0.06 + gap / 2), 0);
    } else if (reedMesh) {
      const hinge = reedMesh.parent!;
      hinge.rotation.z = Math.atan2(gap, 4.3);
      // Upper lip on the beak of the mouthpiece, lower lip under the reed.
      upper.position.set(-0.3, 0.42 + lipRy + 0.02, 0);
      lower.position.set(-0.1, -gap * 0.98 - 0.11 - lipRy - 0.02, 0);
    }
    mat.cavity.opacity = 0.08 + 0.22 * Math.min(1, Math.max(0, mouthLevel));
    const slow = strobe.slowdown ?? 300;
    stepParticles(dt, s.u, gap, slow);

    // Pistons follow the valve keys.
    pistons.forEach((p, i) => {
      const target = p.rest - (valves[i] ? 0.13 : 0);
      p.cap.position.y += (target - p.cap.position.y) * Math.min(1, dt * 25);
    });

    // Wave fronts: one per replayed cycle, one wavelength apart.
    if (s.sounding && s.phase < lastPhase) {
      const r = rings.find((q) => !q.alive) ?? rings[0];
      r.alive = true;
      r.age = 0;
      r.amp = Math.min(1, level / 0.25);
    }
    lastPhase = s.phase;
    const f = strobe.frequency;
    const lambda = f ? (soundSpeed / f) * scale : 1;
    for (const r of rings) {
      if (!r.alive) {
        r.line.visible = false;
        continue;
      }
      r.age += dt;
      const travel = (r.age / strobe.slowSeconds) * lambda;
      const life = Math.min(4.5, 1.6 * lambda);
      if (travel > life) {
        r.alive = false;
        r.line.visible = false;
        continue;
      }
      r.line.visible = true;
      r.line.position.set(bellX + travel * 0.75, 0, 0);
      const rad = bellR + travel * 0.3;
      r.line.scale.set(1, rad, rad);
      (r.line.material as THREE.LineBasicMaterial).opacity = 0.55 * r.amp * (1 - travel / life);
    }

    hornControls.update();
    mouthControls.update();
    render();
    raf = requestAnimationFrame(frame);
  }

  function viewports() {
    const w = host.clientWidth, h = host.clientHeight;
    if (stacked) {
      const hm = Math.round(h * 0.45);
      return { mouth: [0, h - hm, w, hm], horn: [0, 0, w, h - hm] };
    }
    const wm = Math.round(w * 0.36);
    return { mouth: [0, 0, wm, h], horn: [wm, 0, w - wm, h] };
  }

  function render() {
    const v = viewports();
    for (const [view, rect, wide] of [[mouth, v.mouth, 1.2], [horn, v.horn, 1.9]] as const) {
      const [x, y, w, h] = rect;
      renderer.setViewport(x, y, w, h);
      renderer.setScissor(x, y, w, h);
      view.camera.aspect = w / Math.max(1, h);
      // Narrower than the layout it was framed for: zoom out so the whole object stays in view.
      view.camera.zoom = Math.min(1, view.camera.aspect / wide);
      view.camera.updateProjectionMatrix();
      renderer.render(view.scene, view.camera);
    }
  }

  function resize() {
    const w = host.clientWidth, h = host.clientHeight;
    stacked = window.matchMedia("(max-width: 640px)").matches; // same breakpoint as wind-device.css
    renderer.setSize(w, h, false);
  }

  $effect(() => {
    // A new instrument: new scale, horn parts and mouthpiece.
    preset;
    if (renderer) untrack(setupPreset);
  });

  $effect(() => {
    // Valves or slide moved: a longer air column.
    profile;
    if (renderer) untrack(buildHorn);
  });

  $effect(() => {
    added;
    if (renderer) untrack(placeCollars);
  });

  onMount(() => {
    renderer = new THREE.WebGLRenderer({ antialias: true, alpha: true });
    renderer.setPixelRatio(Math.min(window.devicePixelRatio, 2));
    renderer.setScissorTest(true);
    renderer.toneMapping = THREE.ACESFilmicToneMapping;
    renderer.toneMappingExposure = 1.05;
    host.appendChild(renderer.domElement);
    const pmrem = new THREE.PMREMGenerator(renderer);
    envTex = pmrem.fromScene(new RoomEnvironment(), 0.04).texture;
    pmrem.dispose();

    for (const view of [horn, mouth]) {
      view.scene.environment = envTex;
      view.scene.add(new THREE.HemisphereLight(0xffffff, 0x8a8a8a, 0.9));
      const key = new THREE.DirectionalLight(0xffffff, 1.6);
      key.position.set(-3, 6, 5);
      view.scene.add(key);
    }
    horn.camera.position.set(0.8, 1.9, 9.6);
    hornControls = new OrbitControls(horn.camera, renderer.domElement);
    hornControls.target.set(0.3, 0, 0);
    mouthControls = new OrbitControls(mouth.camera, renderer.domElement);
    for (const c of [hornControls, mouthControls]) {
      c.enableDamping = true;
      c.enablePan = false;
      c.minPolarAngle = 0.2;
      c.maxPolarAngle = Math.PI - 0.2;
    }
    hornControls.minDistance = 3;
    hornControls.maxDistance = 16;
    mouthControls.minDistance = 2.5;
    mouthControls.maxDistance = 12;
    // Each viewport turns only its own camera: choose before OrbitControls sees the pointer.
    renderer.domElement.addEventListener(
      "pointerdown",
      (e) => {
        const r = renderer.domElement.getBoundingClientRect();
        const inMouth = stacked ? e.clientY - r.top < r.height * 0.45 : e.clientX - r.left < r.width * 0.36;
        mouthControls.enabled = inMouth;
        hornControls.enabled = !inMouth;
      },
      { capture: true },
    );

    buildShadow();
    buildRings();
    mouth.scene.add(points);
    ro = new ResizeObserver(resize);
    ro.observe(host);
    resize();
    setupPreset();
    raf = requestAnimationFrame(frame);
  });

  onDestroy(() => {
    cancelAnimationFrame(raf);
    ro?.disconnect();
    hornControls?.dispose();
    mouthControls?.dispose();
    for (const view of [horn, mouth]) {
      view.scene.traverse((o) => {
        if (o instanceof THREE.Mesh || o instanceof THREE.Points || o instanceof THREE.Line) o.geometry.dispose();
      });
    }
    Object.values(mat).forEach((m) => m.dispose());
    envTex?.dispose();
    renderer?.dispose();
  });
</script>

<div class="stage" bind:this={host}></div>
