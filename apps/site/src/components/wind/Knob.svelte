<script lang="ts">
  // A rotary control: drag up or down, turn the wheel, or use the arrow keys when focused.
  // 270 degrees of travel, linear or logarithmic.
  interface Props {
    value: number;
    min: number;
    max: number;
    log?: boolean;
    label: string;
    display: string;
    size?: number;
  }
  let { value = $bindable(), min, max, log = false, label, display, size = 64 }: Props = $props();

  const clamp = (t: number) => Math.min(1, Math.max(0, t));
  const toPos = (v: number) => (log ? Math.log(v / min) / Math.log(max / min) : (v - min) / (max - min));
  const fromPos = (t: number) => (log ? min * (max / min) ** clamp(t) : min + clamp(t) * (max - min));
  const pos = $derived(clamp(toPos(value)));
  const angle = $derived(-135 + 270 * pos);
  const ticks = Array.from({ length: 11 }, (_, i) => -135 + 27 * i);

  let drag: { y: number; pos: number } | null = null;

  function down(e: PointerEvent) {
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
    drag = { y: e.clientY, pos };
  }
  function move(e: PointerEvent) {
    if (!drag) return;
    const fine = e.shiftKey ? 0.2 : 1;
    value = fromPos(drag.pos + ((drag.y - e.clientY) / 180) * fine);
  }
  function up() {
    drag = null;
  }
  function wheel(e: WheelEvent) {
    e.preventDefault();
    value = fromPos(pos - Math.sign(e.deltaY) * (e.shiftKey ? 0.002 : 0.01));
  }
  function key(e: KeyboardEvent) {
    const step = e.shiftKey ? 0.002 : 0.01;
    const moves: Record<string, number> = { ArrowUp: step, ArrowRight: step, ArrowDown: -step, ArrowLeft: -step, PageUp: 0.1, PageDown: -0.1 };
    if (e.key in moves) value = fromPos(pos + moves[e.key]);
    else if (e.key === "Home") value = min;
    else if (e.key === "End") value = max;
    else return;
    e.preventDefault();
    e.stopPropagation();
  }
</script>

<div class="knob" style="--size: {size}px">
  <div
    class="knob-body"
    role="slider"
    tabindex="0"
    aria-label={label}
    aria-valuemin={min}
    aria-valuemax={max}
    aria-valuenow={value}
    aria-valuetext={display}
    onpointerdown={down}
    onpointermove={move}
    onpointerup={up}
    onpointercancel={up}
    onwheel={wheel}
    onkeydown={key}
  >
    <svg viewBox="-50 -50 100 100" aria-hidden="true">
      {#each ticks as t, i (i)}
        <line class="knob-tick" class:major={i % 5 === 0} x1="0" y1={i % 5 === 0 ? -49 : -48} x2="0" y2="-44" transform="rotate({t})" />
      {/each}
    </svg>
    <div class="knob-cap" style="transform: rotate({angle}deg)"><i></i></div>
  </div>
  <span class="ctl-label">{label}</span>
  <span class="ctl-value">{display}</span>
</div>
