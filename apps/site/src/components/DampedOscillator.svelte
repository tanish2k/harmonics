<script lang="ts">
  // Damped oscillator lab (F&R sections 1.5-1.8): change f0, Q and the drive;
  // see the free decay, the resonance curve and a live scope; hear the voice.
  import { onDestroy, onMount } from "svelte";
  import uPlot from "uplot";
  import { describe, type Engine, fromF0Q } from "@harmonics/engine";
  import { getEngine, SdofVoice } from "../lib/audio";
  import MassSpring3D from "./MassSpring3D.svelte";

  const MASS = 0.01; // kg; the system is linear, so the mass only scales forces
  const FS_PLOT = 48000;

  let f0 = $state(220);
  let logQ = $state(Math.log10(20));
  let driveHz = $state(220);
  let driving = $state(false);
  let output = $state<"x" | "v" | "a">("x");
  let running = $state(false);
  let error = $state("");

  const q = $derived(10 ** logQ);
  const params = $derived(fromF0Q(f0, q, MASS));
  const info = $derived(describe(params));

  let engine: Engine | null = null;
  let viz: { pluck(): void; strike(): void; silence(): void } | undefined = $state();
  let voice = $state.raw<SdofVoice | null>(null);
  let decayEl: HTMLDivElement, responseEl: HTMLDivElement, scopeEl: HTMLDivElement;
  let decayPlot: uPlot | null = null, responsePlot: uPlot | null = null, scopePlot: uPlot | null = null;
  let raf = 0;

  const css = (name: string) => getComputedStyle(document.documentElement).getPropertyValue(name).trim();
  const axes = () => ({ stroke: css("--muted"), grid: { stroke: css("--grid") }, ticks: { stroke: css("--grid") } });

  function decayData(): uPlot.AlignedData {
    // Show about five decay times, at most 0.6 s; plot every k-th sample.
    const seconds = Math.min(0.6, Math.max(5 * info.tau, 8 / info.f0));
    const n = Math.round(seconds * FS_PLOT);
    const x = engine!.sdofFreeResponse(params, 1, 0, FS_PLOT, n);
    const step = Math.max(1, Math.floor(n / 3000));
    const t: number[] = [], xs: number[] = [], env: number[] = [];
    for (let i = 0; i < n; i += step) {
      t.push((i / FS_PLOT) * 1000);
      xs.push(x[i]);
      env.push(Math.exp((-info.alpha * i) / FS_PLOT)); // envelope e^{-alpha t}, Eq. 1.36
    }
    return [t, xs, env, env.map((e) => -e)];
  }

  function responseData(): uPlot.AlignedData {
    const n = 600;
    const lo = Math.log10(info.f0 / 10), hi = Math.log10(info.f0 * 10);
    const f = Float64Array.from({ length: n }, (_, i) => 10 ** (lo + ((hi - lo) * i) / (n - 1)));
    const { mag, phase } = engine!.sdofReceptance(params, f.map((v) => 2 * Math.PI * v));
    // |x| / x_s with x_s = F/K (Fig. 1.12a) and the phase in degrees (Fig. 1.12b).
    return [Array.from(f), Array.from(mag, (m) => m * params.k), Array.from(phase, (p) => (p * 180) / Math.PI)];
  }

  function buildPlots() {
    const w = Math.min(760, decayEl.clientWidth || 760);
    decayPlot = new uPlot(
      {
        width: w, height: 220,
        scales: { x: { time: false } },
        axes: [{ ...axes(), label: "t (ms)" }, { ...axes(), label: "x / x0" }],
        series: [
          {},
          { label: "x(t)", stroke: css("--series-1"), width: 1.5 },
          { label: "e^(−αt)", stroke: css("--muted"), dash: [5, 5], width: 1 },
          { label: "", stroke: css("--muted"), dash: [5, 5], width: 1 },
        ],
        legend: { show: false },
        cursor: { show: false },
      },
      decayData(), decayEl,
    );
    responsePlot = new uPlot(
      {
        width: w, height: 240,
        scales: { x: { time: false, distr: 3, range: (_u, min, max) => [min, max] }, y: { distr: 3, range: magRange }, deg: { range: [-180, 0] } },
        axes: [
          { ...axes(), label: "drive frequency (Hz)" },
          { ...axes(), label: "|x| / x_s" },
          { ...axes(), side: 1, scale: "deg", label: "phase (deg)", grid: { show: false } },
        ],
        series: [
          {},
          { label: "|x| / x_s", stroke: css("--series-1"), width: 2 },
          { label: "phase", stroke: css("--series-2"), width: 1.5, scale: "deg" },
        ],
        legend: { show: false },
        hooks: { draw: [(u) => markDrive(u)] },
      },
      responseData(), responseEl,
    );
    scopePlot = new uPlot(
      {
        width: w, height: 160,
        scales: { x: { time: false }, y: { range: [-1, 1] } },
        axes: [{ ...axes(), label: "t (ms)" }, { ...axes() }],
        series: [{}, { stroke: css("--series-1"), width: 1.5 }],
        legend: { show: false },
        cursor: { show: false },
      },
      [[0], [0]], scopeEl,
    );
  }

  /** Log range for |x|/x_s: one decade below the smallest value to a bit above the peak. */
  function magRange(_u: uPlot, min: number, max: number): [number, number] {
    return [10 ** Math.floor(Math.log10(Math.max(min, 1e-6)) - 0.5), 10 ** Math.ceil(Math.log10(max) + 0.2)];
  }

  /** Vertical line at the drive frequency on the resonance curve. */
  function markDrive(u: uPlot) {
    const x = u.valToPos(driveHz, "x", true);
    const ctx = u.ctx;
    ctx.save();
    ctx.strokeStyle = css("--accent");
    ctx.setLineDash([4, 4]);
    ctx.beginPath();
    ctx.moveTo(x, u.bbox.top);
    ctx.lineTo(x, u.bbox.top + u.bbox.height);
    ctx.stroke();
    ctx.restore();
  }

  onMount(async () => {
    try {
      engine = await getEngine();
      buildPlots();
    } catch (e) {
      error = String(e);
    }
  });

  // Each effect builds its message first, so Svelte tracks every value it reads;
  // `voice?.send(...)` alone would skip reading them while voice is null.
  $effect(() => {
    const msg = { type: "params" as const, ...params };
    if (engine && decayPlot && responsePlot) {
      decayPlot.setData(decayData());
      responsePlot.setData(responseData());
    }
    voice?.send(msg);
  });

  $effect(() => {
    const msg = { type: "drive" as const, on: driving, amplitude: driveAmplitude(), frequency: driveHz };
    responsePlot?.redraw(false);
    voice?.send(msg);
  });

  $effect(() => {
    const msg = { type: "output" as const, what: output, gain: outputGain() };
    voice?.send(msg);
  });

  /** Force that gives |x| about 1 at resonance and below it: F = K / max(Q, 1). */
  function driveAmplitude() {
    return params.k / Math.max(q, 1);
  }

  /** Scale v and a by 1/omega0 and 1/omega0^2 so all three outputs have similar levels. */
  function outputGain() {
    const w0 = info.omega0;
    return 0.5 * (output === "x" ? 1 : output === "v" ? 1 / w0 : 1 / (w0 * w0));
  }

  async function startAudio() {
    try {
      voice = await SdofVoice.start(params); // the effects above now send the current state
      running = true;
      scopeLoop();
    } catch (e) {
      error = String(e);
    }
  }

  function scopeLoop() {
    const a = voice!.analyser;
    const buf = new Float32Array(a.fftSize);
    const fs = voice!.ctx.sampleRate;
    const draw = () => {
      a.getFloatTimeDomainData(buf);
      // Trigger on a rising zero crossing so the trace stands still.
      let start = 0;
      for (let i = 1; i < buf.length / 2; i++) {
        if (buf[i - 1] < 0 && buf[i] >= 0) { start = i; break; }
      }
      const n = Math.min(buf.length - start, Math.round(fs * Math.min(0.04, 6 / info.f0)));
      const t = Array.from({ length: n }, (_, i) => (i / fs) * 1000);
      scopePlot?.setData([t, Array.from(buf.subarray(start, start + n))]);
      raf = requestAnimationFrame(draw);
    };
    draw();
  }

  // Every action goes to the sound (if on) and to the slow-motion 3D view.
  const pluck = () => { voice?.send({ type: "pluck", x0: 1 }); viz?.pluck(); };
  // Impulse J = m omega0 gives an initial velocity omega0, so |x| is about 1 (Eq. 1.38).
  const strike = () => { voice?.send({ type: "strike", impulse: MASS * info.omega0 }); viz?.strike(); };
  const toggleDrive = () => (driving = !driving);
  const silence = () => { driving = false; voice?.send({ type: "silence" }); viz?.silence(); };

  async function toggleSound() {
    if (voice) {
      cancelAnimationFrame(raf);
      await voice.close();
      voice = null;
      running = false;
    } else {
      await startAudio();
    }
  }

  onDestroy(() => {
    cancelAnimationFrame(raf);
    voice?.close();
    decayPlot?.destroy(); responsePlot?.destroy(); scopePlot?.destroy();
  });

  const fmt = (v: number, d = 1) => (Number.isFinite(v) ? v.toFixed(d) : "∞");
</script>

<div class="lab">
  {#if error}<p class="error">{error}</p>{/if}

  <div class="controls">
    <label>
      <span>Natural frequency f₀ <b>{fmt(f0, 0)} Hz</b></span>
      <input type="range" min="40" max="2000" step="1" bind:value={f0} />
    </label>
    <label>
      <span>Quality factor Q <b>{q < 10 ? q.toFixed(2) : q.toFixed(0)}</b></span>
      <input type="range" min="-0.7" max="3" step="0.01" bind:value={logQ} />
    </label>
    <label>
      <span>Drive frequency <b>{fmt(driveHz, 0)} Hz</b></span>
      <input type="range" min="20" max="4000" step="1" bind:value={driveHz} />
    </label>
    <label class="select">
      <span>Listen to</span>
      <select bind:value={output}>
        <option value="x">displacement x</option>
        <option value="v">velocity v</option>
        <option value="a">acceleration a</option>
      </select>
    </label>
  </div>

  <div class="buttons">
    <button class:primary={!running} class:active={running} onclick={toggleSound}>{running ? "Sound on" : "Start audio"}</button>
    <button onclick={pluck}>Pluck (x₀ = 1)</button>
    <button onclick={strike}>Strike (impulse)</button>
    <button class:active={driving} onclick={toggleDrive}>{driving ? "Stop drive" : "Start drive"}</button>
    <button onclick={silence}>Silence</button>
  </div>

  <dl class="readout">
    <div><dt>ω₀ = √(K/m)</dt><dd>{fmt(info.omega0, 0)} rad/s</dd></div>
    <div><dt>α = R/2m</dt><dd>{fmt(info.alpha, 1)} s⁻¹</dd></div>
    <div><dt>τ = 1/α</dt><dd>{fmt(info.tau * 1000, 1)} ms</dd></div>
    <div><dt>f_d</dt><dd>{info.omegaD ? fmt(info.omegaD / (2 * Math.PI), 1) + " Hz" : "none"}</dd></div>
    <div><dt>regime</dt><dd>{info.damping}damped</dd></div>
  </dl>

  <MassSpring3D {f0} {q} {driveHz} {driving} bind:this={viz} />

  <h4>Free decay after a pluck (Eq. 1.38; Figs. 1.6, 1.14)</h4>
  <div bind:this={decayEl} class="plot"></div>
  <h4>Resonance curve: amplitude and phase (Eqs. 1.60, 1.65; Fig. 1.12)</h4>
  <div bind:this={responseEl} class="plot"></div>
  <h4>Live scope (what you hear)</h4>
  <div bind:this={scopeEl} class="plot"></div>
</div>

