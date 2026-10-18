<script lang="ts">
  // Pipe and horn lab (F&R ch. 8): choose a bore, see its input impedance and resonances,
  // its reflection function and a standing wave in 3D; hear its impulse response.
  import { onDestroy, onMount } from "svelte";
  import uPlot from "uplot";
  import type { BoreOptions, Engine, FieldRow, Peak, Radiation } from "@harmonics/engine";
  import { getEngine } from "../lib/audio";
  import Bore3D from "./Bore3D.svelte";

  type Shape = "cylinder" | "cone" | "exponential" | "bessel" | "cyl+cone" | "cyl+bessel";

  const SHAPES: Record<Shape, string> = {
    cylinder: "Cylinder",
    cone: "Cone",
    exponential: "Exponential horn",
    bessel: "Bessel horn",
    "cyl+cone": "Cylinder + cone (compound)",
    "cyl+bessel": "Cylinder + Bessel bell (brass-like)",
  };

  let shape = $state<Shape>("cylinder");
  let lengthM = $state(1.0);
  let rInMm = $state(8);
  let rOutMm = $state(40);
  let epsilon = $state(0.7);
  let cylFrac = $state(0.5);
  let radiation = $state<Radiation>("unflanged");
  let wallLosses = $state(true);
  let temperature = $state(20);
  let drive = $state<"reed" | "jet">("reed");
  let selected = $state(0);
  let error = $state("");

  let engine = $state.raw<Engine | null>(null);
  const F_LO = 20, F_HI = 4000;

  const flared = $derived(shape !== "cylinder");
  const options = $derived<BoreOptions>({ temperature, radiation, wallLosses });

  /** Profile points (x, r) in metres. Shapes come from the Rust engine; compounds join two. */
  const profile = $derived.by(() => {
    if (!engine) return new Float64Array(0);
    const L = lengthM, r0 = rInMm / 1000, r1 = rOutMm / 1000;
    const simple = (kind: "cylinder" | "cone" | "exponential" | "bessel", len: number, a: number, b: number) =>
      engine!.boreShape(kind, len, a, b, epsilon, kind === "cylinder" ? 2 : 160);
    if (shape === "cylinder") return simple("cylinder", L, r0, r0);
    if (shape === "cone" || shape === "exponential" || shape === "bessel") return simple(shape, L, r0, r1);
    const l1 = L * cylFrac;
    const tube = simple("cylinder", Math.max(l1, 1e-4), r0, r0);
    const bell = simple(shape === "cyl+cone" ? "cone" : "bessel", L - l1, r0, r1);
    const out = new Float64Array(tube.length + bell.length - 2);
    out.set(tube);
    for (let i = 2; i < bell.length; i += 2) {
      out[tube.length + i - 2] = bell[i] + l1;
      out[tube.length + i - 1] = bell[i + 1];
    }
    return out;
  });

  const z0 = $derived(engine ? engine.boreZ0(temperature, rInMm / 1000) : 1);
  const peaks = $derived<Peak[]>(engine && profile.length ? engine.borePeaks(profile, options, F_LO, F_HI, drive === "jet", 16) : []);
  const mode = $derived(peaks[Math.min(selected, Math.max(0, peaks.length - 1))]);
  const field = $derived<FieldRow[]>(engine && mode ? engine.boreField(profile, options, mode.frequency, 160) : []);

  let zEl: HTMLDivElement, rEl: HTMLDivElement, swEl: HTMLDivElement;
  let zPlot: uPlot | null = null, rPlot: uPlot | null = null, swPlot: uPlot | null = null;
  const css = (n: string) => getComputedStyle(document.documentElement).getPropertyValue(n).trim();
  const axes = () => ({ stroke: css("--muted"), grid: { stroke: css("--grid") }, ticks: { stroke: css("--grid") } });

  function impedanceData(): uPlot.AlignedData {
    const n = 700;
    const f = Float64Array.from({ length: n }, (_, i) => F_LO * (F_HI / F_LO) ** (i / (n - 1)));
    const { re, im } = engine!.boreImpedance(profile, options, f);
    const mag = Array.from(re, (r, i) => Math.hypot(r, im[i]) / z0);
    return [Array.from(f), drive === "jet" ? mag.map((m) => 1 / m) : mag];
  }

  function reflectionData(): uPlot.AlignedData {
    const fs = 48000, n = 8192;
    const r = engine!.boreReflection(profile, options, fs, n);
    const c = engine!.airC(temperature);
    const show = Math.min(n, Math.round(fs * (6 * lengthM) / c)); // three round trips
    return [Array.from({ length: show }, (_, i) => (i / fs) * 1000), Array.from(r.subarray(0, show))];
  }

  function standingWaveData(): uPlot.AlignedData {
    const pMax = Math.max(1e-30, ...field.map((r) => r.pAbs));
    const uMax = Math.max(1e-30, ...field.map((r) => r.uAbs));
    return [field.map((r) => r.x * 100), field.map((r) => r.pAbs / pMax), field.map((r) => r.uAbs / uMax)];
  }

  function markPeaks(u: uPlot) {
    const ctx = u.ctx;
    ctx.save();
    peaks.forEach((p, i) => {
      const x = u.valToPos(p.frequency, "x", true);
      const y = u.valToPos(drive === "jet" ? p.height * z0 : p.height / z0, "y", true);
      ctx.fillStyle = i === selected ? css("--series-2") : css("--accent");
      ctx.beginPath();
      ctx.arc(x, y, i === selected ? 5 : 3.5, 0, 2 * Math.PI);
      ctx.fill();
    });
    ctx.restore();
  }

  function buildPlots() {
    const w = Math.min(760, zEl.clientWidth || 760);
    zPlot = new uPlot({
      width: w, height: 260,
      scales: { x: { time: false, distr: 3, range: [F_LO, F_HI] }, y: { distr: 3 } },
      axes: [{ ...axes(), label: "frequency (Hz)" }, { ...axes(), label: "|Z_in| / Z0" }],
      series: [{}, { stroke: css("--series-1"), width: 1.5 }],
      legend: { show: false },
      hooks: { draw: [markPeaks] },
    }, impedanceData(), zEl);
    swPlot = new uPlot({
      width: w, height: 180,
      scales: { x: { time: false }, y: { range: [0, 1.05] } },
      axes: [{ ...axes(), label: "distance from the input (cm)" }, { ...axes(), label: "amplitude" }],
      series: [{}, { label: "|p|", stroke: css("--series-2"), width: 2 }, { label: "|U|", stroke: css("--series-1"), width: 1.5, dash: [6, 4] }],
      legend: { show: true },
    }, standingWaveData(), swEl);
    rPlot = new uPlot({
      width: w, height: 180,
      scales: { x: { time: false } },
      axes: [{ ...axes(), label: "time (ms)" }, { ...axes(), label: "r(t)" }],
      series: [{}, { stroke: css("--series-1"), width: 1.2 }],
      legend: { show: false },
    }, reflectionData(), rEl);
  }

  onMount(async () => {
    try {
      engine = await getEngine();
    } catch (e) {
      error = String(e);
    }
  });

  $effect(() => {
    // Re-read everything the plots depend on, so the effect tracks them.
    const deps = [profile, options, drive, peaks, selected, field];
    if (!engine || !profile.length || !zEl) return;
    if (!zPlot) {
      buildPlots();
      return;
    }
    zPlot.setData(impedanceData());
    swPlot!.setData(standingWaveData());
    rPlot!.setData(reflectionData());
    void deps;
  });

  $effect(() => {
    // Back to the first mode when the bore changes.
    profile;
    drive;
    selected = 0;
  });

  // ---- sound: the bore's impulse response, tapped or blown -------------------------------
  let ctx: AudioContext | null = null;
  let breath: { src: AudioBufferSourceNode; conv: ConvolverNode } | null = null;
  let breathing = $state(false);
  let busy = $state(false);

  async function impulseBuffer(): Promise<AudioBuffer> {
    ctx ??= new AudioContext();
    // Do not wait for resume(): without a user gesture it stays pending. Sources start as
    // soon as the context runs.
    void ctx.resume();
    // At the context rate (a ConvolverNode needs it), about 1.4 s long so the slowest
    // resonances have decayed (the response is computed by frequency sampling).
    const fs = ctx.sampleRate;
    const n = 2 ** Math.ceil(Math.log2(1.3 * fs));
    const ir = engine!.boreImpulseResponse(profile, options, fs, n);
    let peak = 1e-30;
    for (const v of ir) peak = Math.max(peak, Math.abs(v));
    const buf = ctx.createBuffer(1, n, fs);
    const ch = buf.getChannelData(0);
    for (let i = 0; i < n; i++) ch[i] = (0.8 * ir[i]) / peak;
    return buf;
  }

  async function tap() {
    busy = true;
    try {
      await new Promise((r) => setTimeout(r, 10)); // let the button show "busy"
      const buf = await impulseBuffer();
      const src = ctx!.createBufferSource();
      src.buffer = buf;
      src.connect(ctx!.destination);
      src.start();
    } catch (e) {
      error = String(e);
    } finally {
      busy = false;
    }
  }

  async function toggleBreath() {
    if (breath) {
      breath.src.stop();
      breath.src.disconnect();
      breath.conv.disconnect();
      breath = null;
      breathing = false;
      return;
    }
    busy = true;
    try {
    await new Promise((r) => setTimeout(r, 10));
    const ir = await impulseBuffer();
    const noise = ctx!.createBuffer(1, ctx!.sampleRate * 2, ctx!.sampleRate);
    const d = noise.getChannelData(0);
    for (let i = 0; i < d.length; i++) d[i] = Math.random() * 2 - 1;
    const src = ctx!.createBufferSource();
    src.buffer = noise;
    src.loop = true;
    const conv = ctx!.createConvolver();
    conv.normalize = true;
    conv.buffer = ir;
    const gain = ctx!.createGain();
    gain.gain.value = 0.35;
    src.connect(conv).connect(gain).connect(ctx!.destination);
    src.start();
    breath = { src, conv };
    breathing = true;
    } catch (e) {
      error = String(e);
    } finally {
      busy = false;
    }
  }

  // While breathing, follow the bore (debounced, since the response takes a moment).
  let refresh: ReturnType<typeof setTimeout> | undefined;
  $effect(() => {
    const deps = [profile, options];
    if (!breath) return;
    clearTimeout(refresh);
    refresh = setTimeout(async () => {
      if (breath) breath.conv.buffer = await impulseBuffer();
    }, 400);
    void deps;
  });

  onDestroy(() => {
    zPlot?.destroy(); rPlot?.destroy(); swPlot?.destroy();
    breath?.src.stop();
    ctx?.close();
  });

  const harmonicLabel = (ratio: number) => {
    const n = Math.round(ratio);
    const cents = 1200 * Math.log2(ratio / Math.max(1, n));
    return `${n} ${cents >= 0 ? "+" : ""}${cents.toFixed(0)}¢`;
  };
</script>

<div class="lab">
  {#if error}<p class="error">{error}</p>{/if}

  <div class="controls">
    <label class="select">
      <span>Bore shape</span>
      <select bind:value={shape}>
        {#each Object.entries(SHAPES) as [k, v]}<option value={k}>{v}</option>{/each}
      </select>
    </label>
    <label>
      <span>Length <b>{lengthM.toFixed(2)} m</b></span>
      <input type="range" min="0.2" max="2.5" step="0.01" bind:value={lengthM} />
    </label>
    <label>
      <span>Input radius <b>{rInMm.toFixed(1)} mm</b></span>
      <input type="range" min="2" max="30" step="0.5" bind:value={rInMm} />
    </label>
    {#if flared}
      <label>
        <span>Mouth radius <b>{rOutMm.toFixed(0)} mm</b></span>
        <input type="range" min={Math.ceil(rInMm) + 1} max="120" step="1" bind:value={rOutMm} />
      </label>
    {/if}
    {#if shape === "bessel" || shape === "cyl+bessel"}
      <label>
        <span>Bessel flare ε <b>{epsilon.toFixed(2)}</b></span>
        <input type="range" min="0.2" max="1.4" step="0.01" bind:value={epsilon} />
      </label>
    {/if}
    {#if shape === "cyl+cone" || shape === "cyl+bessel"}
      <label>
        <span>Cylindrical part <b>{(cylFrac * 100).toFixed(0)} %</b></span>
        <input type="range" min="0" max="0.95" step="0.01" bind:value={cylFrac} />
      </label>
    {/if}
    <label class="select">
      <span>Far end</span>
      <select bind:value={radiation}>
        <option value="unflanged">open, unflanged (real pipe)</option>
        <option value="flanged">open, in a flange</option>
        <option value="open">ideally open (Z = 0)</option>
        <option value="closed">closed</option>
      </select>
    </label>
    <label class="select">
      <span>Driven by</span>
      <select bind:value={drive}>
        <option value="reed">reed or lips: impedance peaks</option>
        <option value="jet">air jet (flute): admittance peaks</option>
      </select>
    </label>
    <label>
      <span>Air temperature <b>{temperature.toFixed(0)} °C</b></span>
      <input type="range" min="0" max="40" step="1" bind:value={temperature} />
    </label>
    <label class="check"><input type="checkbox" bind:checked={wallLosses} /> <span>Wall losses (Eqs. 8.10-8.15)</span></label>
  </div>

  <div class="buttons">
    <button class="primary" onclick={tap} disabled={busy || !engine}>Tap the bore</button>
    <button class:active={breathing} onclick={toggleBreath} disabled={busy || !engine}>{breathing ? "Stop breath" : "Breathe through it"}</button>
    {#if busy}<span class="busy">computing the response…</span>{/if}
  </div>

  <h4>Input {drive === "jet" ? "admittance" : "impedance"} (Eqs. 8.23, 8.51; Figs. 8.11, 8.15)</h4>
  <div bind:this={zEl} class="plot"></div>

  {#if peaks.length}
    <table class="peaks">
      <thead><tr><th>Mode</th><th>f (Hz)</th><th>f / f₁</th><th>nearest harmonic</th><th>Q</th></tr></thead>
      <tbody>
        {#each peaks.slice(0, 10) as p, i}
          <tr class:sel={i === selected} onclick={() => (selected = i)}>
            <td>{i + 1}</td>
            <td>{p.frequency.toFixed(1)}</td>
            <td>{(p.frequency / peaks[0].frequency).toFixed(3)}</td>
            <td>{harmonicLabel(p.frequency / peaks[0].frequency)}</td>
            <td>{Number.isFinite(p.q) ? p.q.toFixed(0) : "–"}</td>
          </tr>
        {/each}
      </tbody>
    </table>
    <p class="hint">Click a row to see that mode's standing wave.</p>
  {/if}

  {#if mode}
    <Bore3D {profile} {field} label={`Mode ${selected + 1} at ${mode.frequency.toFixed(1)} Hz.`} />
    <h4>Standing wave of mode {selected + 1}: pressure and flow along the bore</h4>
    <div bind:this={swEl} class="plot"></div>
  {:else}
    <div bind:this={swEl} class="plot"></div>
  {/if}

  <h4>Reflection function r(t) at the input (Eqs. 8.77-8.82)</h4>
  <div bind:this={rEl} class="plot"></div>
</div>
