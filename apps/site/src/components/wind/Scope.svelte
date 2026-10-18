<script lang="ts">
  // A small oscilloscope: mouthpiece pressure and valve opening over about two and a half
  // periods, triggered on the rising pressure, so a steady note stands still.
  import type { WindTrace } from "../../lib/wind-audio";

  interface Props {
    trace: WindTrace | null;
    frequency: number | null;
  }
  let { trace, frequency }: Props = $props();
  let canvas: HTMLCanvasElement;

  $effect(() => {
    draw(trace, frequency);
  });

  function draw(t: WindTrace | null, f: number | null) {
    if (!canvas) return;
    const dpr = Math.min(2, window.devicePixelRatio || 1);
    const w = Math.max(1, Math.round(canvas.clientWidth * dpr));
    const h = Math.max(1, Math.round(canvas.clientHeight * dpr));
    if (canvas.width !== w || canvas.height !== h) {
      canvas.width = w;
      canvas.height = h;
    }
    const ctx = canvas.getContext("2d")!;
    ctx.clearRect(0, 0, w, h);
    const css = getComputedStyle(canvas);
    ctx.strokeStyle = css.getPropertyValue("--scope-grid");
    ctx.lineWidth = 1;
    ctx.beginPath();
    ctx.moveTo(0, h / 2);
    ctx.lineTo(w, h / 2);
    ctx.stroke();
    if (!t) return;

    const n = t.p.length;
    const period = f ? t.fs / f : 0;
    const span = Math.min(n - 2, Math.round(f ? 2.5 * period : 0.02 * t.fs));
    let mean = 0;
    for (let i = n - 2048; i < n; i++) mean += t.p[i];
    mean /= 2048;
    let start = n - span - 1;
    if (f) {
      for (let i = n - span - 1; i > Math.max(1, n - span - 1 - period * 1.5); i--) {
        if (t.p[i - 1] < mean && t.p[i] >= mean) {
          start = i;
          break;
        }
      }
    }
    let amp = 1e-9, oMax = 1e-9;
    for (let i = start; i < start + span; i++) {
      amp = Math.max(amp, Math.abs(t.p[i] - mean));
      oMax = Math.max(oMax, t.opening[i]);
    }
    const quiet = amp < 2; // Pa: no oscillation, draw a flat line
    const trace = (values: (i: number) => number, color: string) => {
      ctx.strokeStyle = color;
      ctx.lineWidth = 1.5 * dpr;
      ctx.beginPath();
      for (let k = 0; k <= span; k++) {
        const px = (k / span) * w;
        const py = values(start + k);
        if (k === 0) ctx.moveTo(px, py);
        else ctx.lineTo(px, py);
      }
      ctx.stroke();
    };
    trace((i) => h * 0.92 - (t.opening[i] / oMax) * h * 0.38, css.getPropertyValue("--scope-opening"));
    trace((i) => h / 2 - (quiet ? 0 : ((t.p[i] - mean) / amp) * h * 0.4), css.getPropertyValue("--scope-pressure"));
  }
</script>

<canvas class="scope" bind:this={canvas} aria-label="Scope: mouthpiece pressure and valve opening"></canvas>
