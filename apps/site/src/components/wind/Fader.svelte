<script lang="ts">
  // A linear slide control, vertical or horizontal, with optional marks (for example the
  // seven trombone positions). Drag the cap or press the track; arrow keys when focused.
  interface Props {
    value: number;
    min: number;
    max: number;
    label: string;
    display: string;
    vertical?: boolean;
    marks?: { value: number; label: string }[];
  }
  let { value = $bindable(), min, max, label, display, vertical = false, marks = [] }: Props = $props();

  const clamp = (t: number) => Math.min(1, Math.max(0, t));
  const pos = $derived(clamp((value - min) / (max - min)));
  let track: HTMLDivElement;
  let dragging = false;

  function set(e: PointerEvent) {
    const r = track.getBoundingClientRect();
    const t = vertical ? 1 - (e.clientY - r.top) / r.height : (e.clientX - r.left) / r.width;
    value = min + clamp(t) * (max - min);
  }
  function down(e: PointerEvent) {
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
    dragging = true;
    set(e);
  }
  function move(e: PointerEvent) {
    if (dragging) set(e);
  }
  function up() {
    dragging = false;
  }
  function key(e: KeyboardEvent) {
    const step = (e.shiftKey ? 0.002 : 0.02) * (max - min);
    const moves: Record<string, number> = { ArrowUp: step, ArrowRight: step, ArrowDown: -step, ArrowLeft: -step };
    if (e.key in moves) value = Math.min(max, Math.max(min, value + moves[e.key]));
    else if (e.key === "Home") value = min;
    else if (e.key === "End") value = max;
    else return;
    e.preventDefault();
    e.stopPropagation();
  }
</script>

<div class="fader" class:vertical>
  <div
    class="fader-track"
    bind:this={track}
    role="slider"
    tabindex="0"
    aria-label={label}
    aria-orientation={vertical ? "vertical" : "horizontal"}
    aria-valuemin={min}
    aria-valuemax={max}
    aria-valuenow={value}
    aria-valuetext={display}
    onpointerdown={down}
    onpointermove={move}
    onpointerup={up}
    onpointercancel={up}
    onkeydown={key}
  >
    <div class="fader-slot"></div>
    {#each marks as m (m.label)}
      {@const t = (m.value - min) / (max - min)}
      <span class="fader-mark" style={vertical ? `bottom: ${t * 100}%` : `left: ${t * 100}%`}>{m.label}</span>
    {/each}
    <div class="fader-cap" style={vertical ? `bottom: ${pos * 100}%` : `left: ${pos * 100}%`}></div>
  </div>
  <span class="ctl-label">{label}</span>
  <span class="ctl-value">{display}</span>
</div>
