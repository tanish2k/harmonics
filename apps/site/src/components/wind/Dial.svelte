<script lang="ts">
  // The tuning dial, drawn like a radio scale: the bore's resonances are the "stations", the
  // orange needle is the valve's own resonance (lip tension), the green lamp is the note that
  // sounds. Drag on the scale, or use the arrow keys, to tune the lips.
  import { noteOf } from "../../lib/instruments";

  interface Props {
    fMin: number;
    fMax: number;
    resonances: number[];
    valveFrequency: number;
    sounding: number | null;
    start: number | null;
    valveName: string;
    onTune: (f: number) => void;
  }
  let { fMin, fMax, resonances, valveFrequency, sounding, start, valveName, onTune }: Props = $props();

  let width = $state(600);
  const H = 92;
  const PAD = 16;
  const clamp = (t: number) => Math.min(1, Math.max(0, t));
  const x = (f: number) => PAD + (width - 2 * PAD) * clamp(Math.log(f / fMin) / Math.log(fMax / fMin));
  const fAt = (px: number) => fMin * (fMax / fMin) ** clamp((px - PAD) / (width - 2 * PAD));

  const notes = $derived.by(() => {
    const lo = Math.ceil(69 + 12 * Math.log2(fMin / 440));
    const hi = Math.floor(69 + 12 * Math.log2(fMax / 440));
    const out: { x: number; c: boolean; label: string }[] = [];
    for (let m = lo; m <= hi; m++) {
      const f = 440 * 2 ** ((m - 69) / 12);
      out.push({ x: x(f), c: m % 12 === 0, label: `C${Math.floor(m / 12) - 1}` });
    }
    return out;
  });
  const shown = $derived(resonances.filter((f) => f >= fMin && f <= fMax));
  /** Label every resonance while they are at least 14 px apart. */
  const labelled = $derived(shown.map((f, i) => i === 0 || x(f) - x(shown[i - 1]) >= 14));
  const soundingNote = $derived(sounding ? noteOf(sounding) : null);

  let dragging = false;
  function down(e: PointerEvent) {
    (e.currentTarget as Element).setPointerCapture(e.pointerId);
    dragging = true;
    onTune(fAt(e.offsetX));
  }
  function move(e: PointerEvent) {
    if (dragging) onTune(fAt(e.offsetX));
  }
  function key(e: KeyboardEvent) {
    const k = { ArrowRight: 1, ArrowUp: 1, ArrowLeft: -1, ArrowDown: -1 }[e.key];
    if (!k) return;
    e.preventDefault();
    e.stopPropagation();
    onTune(valveFrequency * 2 ** ((k * (e.shiftKey ? 0.1 : 1)) / 12));
  }
</script>

<div class="dial" bind:clientWidth={width}>
  <svg
    {width}
    height={H}
    role="slider"
    tabindex="0"
    aria-label="{valveName} resonance on the tuning scale"
    aria-valuemin={fMin}
    aria-valuemax={fMax}
    aria-valuenow={valveFrequency}
    aria-valuetext="{Math.round(valveFrequency)} Hz"
    onpointerdown={down}
    onpointermove={move}
    onpointerup={() => (dragging = false)}
    onpointercancel={() => (dragging = false)}
    onkeydown={key}
  >
    {#each notes as n, i (i)}
      <line class="dial-tick" class:c={n.c} x1={n.x} x2={n.x} y1={n.c ? 16 : 21} y2="27" />
      {#if n.c}<text class="dial-octave" x={n.x} y="11">{n.label}</text>{/if}
    {/each}
    <line class="dial-base" x1={PAD} x2={width - PAD} y1="27" y2="27" />
    {#each shown as f, i (i)}
      <line class="dial-mode" x1={x(f)} x2={x(f)} y1="34" y2="66" />
      {#if labelled[i]}<text class="dial-mode-n" x={x(f)} y="80">{resonances.indexOf(f) + 1}</text>{/if}
    {/each}
    {#if start}<circle class="dial-start" cx={x(start)} cy="66" r="3.5" />{/if}
    {#if sounding}
      <circle class="dial-lamp" cx={x(sounding)} cy="42" r="5" />
      <text class="dial-lamp-label" x={x(sounding) + 8} y="46">{soundingNote?.name}{soundingNote?.octave}</text>
    {/if}
    <g class="dial-needle" transform="translate({x(valveFrequency)} 0)">
      <line x1="0" x2="0" y1="3" y2={H - 4} />
      <path d="M -5 3 L 5 3 L 0 9 Z" />
    </g>
  </svg>
</div>
