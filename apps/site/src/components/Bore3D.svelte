<script lang="ts">
  // A bore drawn as a solid of revolution, coloured by the acoustic pressure of one mode:
  // p(x, t) = |p(x)| cos(w t + arg p(x)), animated in slow motion (F&R ch. 8 standing waves).
  import { onDestroy, onMount } from "svelte";
  import * as THREE from "three";
  import { OrbitControls } from "three/examples/jsm/controls/OrbitControls.js";
  import type { FieldRow } from "@harmonics/engine";

  interface Props {
    profile: Float64Array; // x0, r0, x1, r1, ... (m)
    field: FieldRow[]; // standing wave of the selected mode (unit input flow)
    label: string;
  }
  let { profile, field, label }: Props = $props();

  const LENGTH_UNITS = 5; // scene units for the whole bore
  const CYCLE_SECONDS = 2.0; // one acoustic cycle on screen
  let host: HTMLDivElement;
  let raf = 0;
  let renderer: THREE.WebGLRenderer, scene: THREE.Scene, camera: THREE.PerspectiveCamera, controls: OrbitControls;
  let mesh: THREE.Mesh | null = null;
  let xsOfVertex: Float32Array = new Float32Array(0);
  let exaggeration = $state(1);
  let ro: ResizeObserver;

  const css = (n: string) => new THREE.Color(getComputedStyle(document.documentElement).getPropertyValue(n).trim());

  function rebuild() {
    if (!scene) return;
    if (mesh) {
      scene.remove(mesh);
      mesh.geometry.dispose();
      (mesh.material as THREE.Material).dispose();
    }
    const n = profile.length / 2;
    if (n < 2) return;
    const length = profile[2 * (n - 1)];
    let rMax = 0;
    for (let i = 0; i < n; i++) rMax = Math.max(rMax, profile[2 * i + 1]);
    const s = LENGTH_UNITS / length;
    // Real bores are long and thin: widen the radius so the shape is visible.
    exaggeration = Math.max(1, Math.min(12, (0.7 / (rMax * s))));
    const pts = Array.from({ length: n }, (_, i) => new THREE.Vector2(profile[2 * i + 1] * s * exaggeration, profile[2 * i] * s - LENGTH_UNITS / 2));
    const geo = new THREE.LatheGeometry(pts, 48);
    geo.rotateZ(-Math.PI / 2); // lathe axis (y) -> x
    const count = geo.attributes.position.count;
    xsOfVertex = new Float32Array(count);
    for (let i = 0; i < count; i++) xsOfVertex[i] = (geo.attributes.position.getX(i) + LENGTH_UNITS / 2) / s; // metres
    geo.setAttribute("color", new THREE.BufferAttribute(new Float32Array(count * 3), 3));
    mesh = new THREE.Mesh(geo, new THREE.MeshStandardMaterial({ vertexColors: true, side: THREE.DoubleSide, roughness: 0.6, metalness: 0.1 }));
    scene.add(mesh);
  }

  /** Pressure at x (m) from the field rows, by linear interpolation. */
  function pressureAt(x: number, phase: number): number {
    const f = field;
    if (f.length === 0) return 0;
    let i = 0;
    while (i < f.length - 2 && f[i + 1].x < x) i++;
    const a = f[i], b = f[i + 1] ?? a;
    const t = b.x > a.x ? Math.min(1, Math.max(0, (x - a.x) / (b.x - a.x))) : 0;
    const pa = a.pAbs * Math.cos(phase + a.pArg), pb = b.pAbs * Math.cos(phase + b.pArg);
    return pa + t * (pb - pa);
  }

  $effect(() => {
    profile;
    rebuild();
  });

  onMount(() => {
    renderer = new THREE.WebGLRenderer({ antialias: true, alpha: true });
    renderer.setPixelRatio(Math.min(window.devicePixelRatio, 2));
    host.appendChild(renderer.domElement);
    scene = new THREE.Scene();
    camera = new THREE.PerspectiveCamera(32, 1, 0.05, 100);
    camera.position.set(0.8, 2.6, 7.2);
    controls = new OrbitControls(camera, renderer.domElement);
    controls.enableDamping = true;
    controls.enablePan = false;
    scene.add(new THREE.HemisphereLight(0xffffff, 0x777777, 1.6));
    const sun = new THREE.DirectionalLight(0xffffff, 1.4);
    sun.position.set(2, 4, 5);
    scene.add(sun);
    const resize = () => {
      const w = host.clientWidth, h = host.clientHeight;
      renderer.setSize(w, h, false);
      camera.aspect = w / h;
      camera.updateProjectionMatrix();
    };
    ro = new ResizeObserver(resize);
    ro.observe(host);
    resize();
    rebuild();

    const pos = css("--series-2"), neg = css("--series-1"), mid = css("--surface").lerp(new THREE.Color(0xffffff), 0.35);
    const tmp = new THREE.Color();
    const t0 = performance.now();
    const frame = (now: number) => {
      const phase = (2 * Math.PI * (now - t0)) / 1000 / CYCLE_SECONDS;
      if (mesh) {
        let pMax = 1e-30;
        for (const r of field) pMax = Math.max(pMax, r.pAbs);
        const col = mesh.geometry.attributes.color as THREE.BufferAttribute;
        for (let i = 0; i < xsOfVertex.length; i++) {
          const v = pressureAt(xsOfVertex[i], phase) / pMax; // -1 .. 1
          tmp.copy(mid).lerp(v >= 0 ? pos : neg, Math.min(1, Math.abs(v)));
          col.setXYZ(i, tmp.r, tmp.g, tmp.b);
        }
        col.needsUpdate = true;
      }
      controls.update();
      renderer.render(scene, camera);
      raf = requestAnimationFrame(frame);
    };
    raf = requestAnimationFrame(frame);
  });

  onDestroy(() => {
    cancelAnimationFrame(raf);
    ro?.disconnect();
    controls?.dispose();
    mesh?.geometry.dispose();
    renderer?.dispose();
  });
</script>

<figure class="bore3d">
  <div class="canvas" bind:this={host}></div>
  <figcaption>
    {label} Orange is pressure above ambient, blue below; one acoustic cycle takes {CYCLE_SECONDS} s on screen.
    Radius drawn ×{exaggeration.toFixed(1)}. Drag to turn.
  </figcaption>
</figure>
