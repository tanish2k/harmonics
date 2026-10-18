<script lang="ts">
  // 3D views of the damped oscillator: the mechanism (wall, spring, dashpot, mass, drive
  // force) and the phase helix (x, v/omega, time). A second copy of the engine voice runs
  // here in slow motion: same Q and same drive ratio f/f0 as the sound, one cycle per second.
  import { onDestroy, onMount } from "svelte";
  import * as THREE from "three";
  import { OrbitControls } from "three/examples/jsm/controls/OrbitControls.js";
  import { fromF0Q, type SdofStepper } from "@harmonics/engine";
  import { getEngine } from "../lib/audio";

  interface Props {
    f0: number;
    q: number;
    driveHz: number;
    driving: boolean;
  }
  let { f0, q, driveHz, driving }: Props = $props();

  const F_VIS = 1.0; // Hz on screen: one oscillation per second
  const W_VIS = 2 * Math.PI * F_VIS;
  const FS_VIS = 600; // engine steps per second of screen time
  const MASS = 1.0;
  const TRAIL_POINTS = 480; // 8 s of trail at 60 frames per second

  // Geometry of the mechanism, in scene units.
  const WALL_FACE = -2.32;
  const REST_X = 0.4; // centre of the mass at rest
  const HALF = 0.31; // half the size of the mass
  const X_SCALE = 0.55; // scene units per unit of displacement
  const HOUSING_LEN = 1.3;
  const ROD_LEN = 1.25;

  const slow = $derived(f0 / F_VIS);
  const visParams = $derived(fromF0Q(F_VIS, q, MASS));

  let stepper = $state.raw<SdofStepper | null>(null);
  let mechEl: HTMLDivElement, helixEl: HTMLDivElement;
  let raf = 0;
  const cleanups: (() => void)[] = [];

  // ---- controls from the parent --------------------------------------------------------
  export function pluck() {
    stepper?.setState(1, 0);
  }
  export function strike() {
    stepper?.strike(MASS * W_VIS); // initial velocity omega: amplitude about 1
  }
  export function silence() {
    stepper?.setDrive(false, 0, 0);
    stepper?.setState(0, 0);
  }

  // Build each value first, so Svelte tracks it even while the stepper is null.
  $effect(() => {
    const p = visParams;
    stepper?.setParams(p);
  });
  $effect(() => {
    const on = driving;
    const frequency = driveHz / slow;
    const amplitude = visParams.k / Math.max(q, 1); // |x| about 1 at resonance
    stepper?.setDrive(on, amplitude, frequency);
  });

  // ---- scene helpers -------------------------------------------------------------------
  const css = (name: string) => new THREE.Color(getComputedStyle(document.documentElement).getPropertyValue(name).trim());

  class Helix extends THREE.Curve<THREE.Vector3> {
    turns: number;
    radius: number;
    constructor(turns: number, radius: number) {
      super();
      this.turns = turns;
      this.radius = radius;
    }
    getPoint(t: number, target = new THREE.Vector3()) {
      const a = 2 * Math.PI * this.turns * t;
      return target.set(t, this.radius * Math.cos(a), this.radius * Math.sin(a));
    }
  }

  function makeView(host: HTMLDivElement, cameraPos: THREE.Vector3, target: THREE.Vector3) {
    const renderer = new THREE.WebGLRenderer({ antialias: true, alpha: true });
    renderer.setPixelRatio(Math.min(window.devicePixelRatio, 2));
    renderer.shadowMap.enabled = true;
    host.appendChild(renderer.domElement);
    const scene = new THREE.Scene();
    const camera = new THREE.PerspectiveCamera(35, 1, 0.05, 100);
    camera.position.copy(cameraPos);
    const controls = new OrbitControls(camera, renderer.domElement);
    controls.target.copy(target);
    controls.enableDamping = true;
    controls.enablePan = false;
    scene.add(new THREE.HemisphereLight(0xffffff, 0x606060, 1.4));
    const sun = new THREE.DirectionalLight(0xffffff, 1.8);
    sun.position.set(2, 5, 4);
    sun.castShadow = true;
    sun.shadow.mapSize.set(1024, 1024);
    scene.add(sun);
    const resize = () => {
      const w = host.clientWidth, h = host.clientHeight;
      renderer.setSize(w, h, false);
      camera.aspect = w / h;
      camera.updateProjectionMatrix();
    };
    const ro = new ResizeObserver(resize);
    ro.observe(host);
    resize();
    cleanups.push(() => {
      ro.disconnect();
      controls.dispose();
      renderer.dispose();
      renderer.domElement.remove();
    });
    return { renderer, scene, camera, controls };
  }

  function buildMechanism() {
    const view = makeView(mechEl, new THREE.Vector3(0.4, 2.1, 6.4), new THREE.Vector3(-0.6, -0.05, 0));
    const { scene } = view;
    const metal = (c: THREE.Color, opts: THREE.MeshStandardMaterialParameters = {}) =>
      new THREE.MeshStandardMaterial({ color: c, metalness: 0.4, roughness: 0.45, ...opts });

    const floor = new THREE.Mesh(new THREE.PlaneGeometry(9, 4), new THREE.MeshStandardMaterial({ color: css("--surface"), roughness: 1 }));
    floor.rotation.x = -Math.PI / 2;
    floor.position.y = -0.62;
    floor.receiveShadow = true;
    scene.add(floor);

    const wall = new THREE.Mesh(new THREE.BoxGeometry(0.16, 1.7, 1.6), metal(css("--muted")));
    wall.position.set(WALL_FACE - 0.08, 0.23, 0);
    wall.receiveShadow = true;
    scene.add(wall);

    // Spring: a unit-length helix along +x, stretched to the gap between wall and mass.
    const spring = new THREE.Mesh(
      new THREE.TubeGeometry(new Helix(11, 0.15), 700, 0.026, 10, false),
      metal(css("--series-1"), { metalness: 0.7, roughness: 0.3 }),
    );
    spring.position.set(WALL_FACE, 0.2, 0);
    spring.castShadow = true;
    scene.add(spring);

    // Dashpot (the resistance R): a clear housing on the wall, a rod and piston on the mass.
    const housing = new THREE.Mesh(
      new THREE.CylinderGeometry(0.11, 0.11, HOUSING_LEN, 32, 1, true),
      metal(css("--muted"), { transparent: true, opacity: 0.35, side: THREE.DoubleSide }),
    );
    housing.rotation.z = Math.PI / 2;
    housing.position.set(WALL_FACE + HOUSING_LEN / 2, -0.3, 0);
    scene.add(housing);
    const rod = new THREE.Mesh(new THREE.CylinderGeometry(0.025, 0.025, ROD_LEN, 12), metal(css("--fg")));
    rod.rotation.z = Math.PI / 2;
    rod.position.y = -0.3;
    scene.add(rod);
    const piston = new THREE.Mesh(new THREE.CylinderGeometry(0.095, 0.095, 0.05, 24), metal(css("--fg")));
    piston.rotation.z = Math.PI / 2;
    piston.position.y = -0.3;
    scene.add(piston);

    const mass = new THREE.Mesh(new THREE.BoxGeometry(2 * HALF, 2 * HALF, 2 * HALF), metal(css("--accent"), { metalness: 0.2 }));
    mass.position.y = -0.62 + HALF;
    mass.castShadow = true;
    scene.add(mass);

    // Rest position mark on the floor.
    const mark = new THREE.Mesh(new THREE.PlaneGeometry(0.02, 1.2), new THREE.MeshBasicMaterial({ color: css("--muted") }));
    mark.rotation.x = -Math.PI / 2;
    mark.position.set(REST_X, -0.615, 0);
    scene.add(mark);

    const arrow = new THREE.ArrowHelper(new THREE.Vector3(1, 0, 0), new THREE.Vector3(), 1, css("--series-2"), 0.18, 0.12);
    arrow.visible = false;
    scene.add(arrow);

    return (x: number, forceRatio: number) => {
      const xm = REST_X + X_SCALE * Math.max(-2.4, Math.min(2.4, x));
      const face = xm - HALF;
      mass.position.x = xm;
      spring.scale.x = face - WALL_FACE;
      rod.position.x = face - ROD_LEN / 2;
      piston.position.x = face - ROD_LEN;
      arrow.visible = Math.abs(forceRatio) > 1e-3;
      if (arrow.visible) {
        // The drive force acts on the mass: draw it from the mass face it pushes.
        const len = 0.25 + 0.75 * Math.min(1.5, Math.abs(forceRatio));
        arrow.setDirection(new THREE.Vector3(Math.sign(forceRatio), 0, 0));
        arrow.position.set(forceRatio > 0 ? xm + HALF + 0.05 : xm + HALF + 0.05 + len, mass.position.y, 0);
        arrow.setLength(len, 0.18, 0.12);
      }
      view.controls.update();
      view.renderer.render(view.scene, view.camera);
    };
  }

  function buildHelix() {
    const view = makeView(helixEl, new THREE.Vector3(4.2, 2.6, 4.4), new THREE.Vector3(0, 0, -1.3));
    const { scene } = view;
    const axisMat = new THREE.LineBasicMaterial({ color: css("--muted") });
    const line = (a: number[], b: number[]) =>
      scene.add(new THREE.Line(new THREE.BufferGeometry().setFromPoints([new THREE.Vector3(...a), new THREE.Vector3(...b)]), axisMat));
    line([-1.4, 0, 0], [1.4, 0, 0]); // x
    line([0, -1.4, 0], [0, 1.4, 0]); // v / omega
    line([0, 0, 0.3], [0, 0, -4.2]); // time, into the screen

    // The undamped orbit for x0 = 1: a circle. Damping makes the trail spiral inside it.
    const ring = new THREE.LineLoop(
      new THREE.BufferGeometry().setFromPoints(new THREE.Path().absarc(0, 0, 1, 0, 2 * Math.PI, false).getPoints(96).map((p) => new THREE.Vector3(p.x, p.y, 0))),
      new THREE.LineDashedMaterial({ color: css("--muted"), dashSize: 0.06, gapSize: 0.05 }),
    );
    ring.computeLineDistances();
    scene.add(ring);

    const positions = new Float32Array(TRAIL_POINTS * 3);
    const trailGeo = new THREE.BufferGeometry();
    trailGeo.setAttribute("position", new THREE.BufferAttribute(positions, 3));
    trailGeo.setDrawRange(0, 0);
    scene.add(new THREE.Line(trailGeo, new THREE.LineBasicMaterial({ color: css("--series-1") })));

    const dot = new THREE.Mesh(new THREE.SphereGeometry(0.05, 16, 16), new THREE.MeshStandardMaterial({ color: css("--accent") }));
    scene.add(dot);
    const phasorGeo = new THREE.BufferGeometry().setFromPoints([new THREE.Vector3(), new THREE.Vector3()]);
    scene.add(new THREE.Line(phasorGeo, new THREE.LineBasicMaterial({ color: css("--series-2") })));

    // Ring buffer of the last samples; time runs into the screen at DEPTH units per second.
    const DEPTH = 0.5;
    const xs = new Float32Array(TRAIL_POINTS), vs = new Float32Array(TRAIL_POINTS), ts = new Float32Array(TRAIL_POINTS);
    let head = 0, count = 0;

    return (t: number, x: number, vn: number) => {
      xs[head] = x;
      vs[head] = vn;
      ts[head] = t;
      head = (head + 1) % TRAIL_POINTS;
      count = Math.min(count + 1, TRAIL_POINTS);
      for (let i = 0; i < count; i++) {
        const k = (head - count + i + TRAIL_POINTS) % TRAIL_POINTS;
        positions[3 * i] = xs[k];
        positions[3 * i + 1] = vs[k];
        positions[3 * i + 2] = -(t - ts[k]) * DEPTH;
      }
      trailGeo.attributes.position.needsUpdate = true;
      trailGeo.setDrawRange(0, count);
      dot.position.set(x, vn, 0);
      const p = phasorGeo.attributes.position as THREE.BufferAttribute;
      p.setXYZ(1, x, vn, 0);
      p.needsUpdate = true;
      view.controls.update();
      view.renderer.render(view.scene, view.camera);
    };
  }

  onMount(async () => {
    const engine = await getEngine();
    const s = engine.createStepper(visParams, FS_VIS);
    s.setState(1, 0); // start with a pluck, so the view moves at once
    stepper = s;
    const drawMechanism = buildMechanism();
    const drawHelix = buildHelix();

    let visible = true;
    const io = new IntersectionObserver(([e]) => (visible = e.isIntersecting));
    io.observe(mechEl);
    cleanups.push(() => io.disconnect());

    let last = performance.now(), carry = 0, t = 0;
    const frame = (now: number) => {
      const dt = Math.min(0.05, (now - last) / 1000);
      last = now;
      carry += dt * FS_VIS;
      const n = Math.floor(carry);
      carry -= n;
      s.advance(n);
      t += n / FS_VIS;
      if (visible) {
        const amplitude = visParams.k / Math.max(q, 1);
        drawMechanism(s.x, s.force / amplitude);
        drawHelix(t, s.x, s.v / W_VIS);
      }
      raf = requestAnimationFrame(frame);
    };
    raf = requestAnimationFrame(frame);
  });

  onDestroy(() => {
    cancelAnimationFrame(raf);
    cleanups.forEach((c) => c());
    stepper?.free();
  });
</script>

<div class="viz3d">
  <figure>
    <div class="canvas" bind:this={mechEl}></div>
    <figcaption>Mass, spring (K) and dashpot (R). The orange arrow is the drive force. Drag to turn the view.</figcaption>
  </figure>
  <figure>
    <div class="canvas" bind:this={helixEl}></div>
    <figcaption>Phase helix: x (across), v/ω (up), time (into the screen). No loss gives a circle; loss gives a spiral.</figcaption>
  </figure>
  <p class="slowmo">Slow motion: the 3D views run {slow.toFixed(0)}× slower than the sound (one cycle ≈ 1 s), with the same Q and the same drive ratio f/f₀.</p>
</div>
