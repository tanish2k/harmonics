<script lang="ts">
  // A two-axis control in a square recess: drag the dot, or use the arrow keys when focused.
  // Markers name points of interest (for the tongue: the measured vowels).
  interface Props {
    x: number;
    y: number;
    xRange: [number, number];
    yRange: [number, number];
    label: string;
    display: string;
    xLabels: [string, string];
    yLabels: [string, string];
    marks?: { x: number; y: number; label: string }[];
    size?: number;
  }
  let { x = $bindable(), y = $bindable(), xRange, yRange, label, display, xLabels, yLabels, marks = [], size = 132 }: Props = $props();

  const clamp = (v: number, [a, b]: [number, number]) => Math.min(b, Math.max(a, v));
  const px = (v: number) => ((v - xRange[0]) / (xRange[1] - xRange[0])) * 100;
  const py = (v: number) => (1 - (v - yRange[0]) / (yRange[1] - yRange[0])) * 100;
  let box: HTMLDivElement;
  let dragging = false;

  function set(e: PointerEvent) {
    const r = box.getBoundingClientRect();
    x = clamp(xRange[0] + ((e.clientX - r.left) / r.width) * (xRange[1] - xRange[0]), xRange);
    y = clamp(yRange[1] - ((e.clientY - r.top) / r.height) * (yRange[1] - yRange[0]), yRange);
  }
  function down(e: PointerEvent) {
    box.setPointerCapture(e.pointerId);
    dragging = true;
    set(e);
  }
  function key(e: KeyboardEvent) {
    const sx = (xRange[1] - xRange[0]) * (e.shiftKey ? 0.01 : 0.04);
    const sy = (yRange[1] - yRange[0]) * (e.shiftKey ? 0.01 : 0.04);
    const moves: Record<string, [number, number]> = { ArrowLeft: [-sx, 0], ArrowRight: [sx, 0], ArrowUp: [0, sy], ArrowDown: [0, -sy] };
    const m = moves[e.key];
    if (!m) return;
    e.preventDefault();
    e.stopPropagation();
    x = clamp(x + m[0], xRange);
    y = clamp(y + m[1], yRange);
  }
</script>

<div class="pad" style="--size: {size}px">
  <div
    class="pad-box"
    bind:this={box}
    role="slider"
    tabindex="0"
    aria-label={label}
    aria-valuetext={display}
    aria-valuenow={x}
    onpointerdown={down}
    onpointermove={(e) => dragging && set(e)}
    onpointerup={() => (dragging = false)}
    onpointercancel={() => (dragging = false)}
    onkeydown={key}
  >
    <span class="pad-axis pad-x0">{xLabels[0]}</span>
    <span class="pad-axis pad-x1">{xLabels[1]}</span>
    <span class="pad-axis pad-y1">{yLabels[1]}</span>
    <span class="pad-axis pad-y0">{yLabels[0]}</span>
    {#each marks as m (m.label)}
      <span class="pad-mark" style="left: {px(m.x)}%; top: {py(m.y)}%">{m.label}</span>
    {/each}
    <span class="pad-dot" style="left: {px(x)}%; top: {py(y)}%"></span>
  </div>
  <span class="ctl-label">{label}</span>
  <span class="ctl-value">{display}</span>
</div>
