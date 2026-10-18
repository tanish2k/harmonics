<script lang="ts">
  // HW 1, a playable wind instrument. The physics is instrument::WindInstrument from the Rust
  // engine (a one-mass lip or reed valve, Bernoulli flow, and a modal bore fitted to the exact
  // input impedance), running in an AudioWorklet. This component holds the player's controls,
  // refits the bore when a valve or the slide moves, reads the note, and drives the displays.
  import { onDestroy, onMount, untrack } from "svelte";
  import type { Engine, ModalFit, TunableBore, ValveParams } from "@harmonics/engine";
  import { getEngine } from "../../lib/audio";
  import { WindAudio, type WindTrace } from "../../lib/wind-audio";
  import { noteOf, PRESET_ORDER, PRESETS, type PresetId, sectionPoints, sectionsLength, variableLength, wholeProfile } from "../../lib/instruments";
  import { Strobe } from "../../lib/strobe";
  import Dial from "./Dial.svelte";
  import Fader from "./Fader.svelte";
  import Knob from "./Knob.svelte";
  import Scope from "./Scope.svelte";
  import Stage3D, { OPENING_X, RADIUS_X } from "./Stage3D.svelte";

  const TEMPERATURE = 20;
  const OPTIONS = { temperature: TEMPERATURE, radiation: "unflanged" as const, wallLosses: true };
  /** Lowest bore mode in the model (Hz). */
  const F_LO = 20;
  /** Mouthpiece pressure swing (Pa) below which the instrument counts as silent. */
  const SILENT_PA = 5;

  let engine = $state.raw<Engine | null>(null);
  let audio = $state.raw<WindAudio | null>(null);
  let starting = $state(false);
  let error = $state("");

  let presetId = $state<PresetId>("trumpet");
  const preset = $derived(PRESETS[presetId]);
  let valve = $state<ValveParams>({ ...PRESETS.trumpet.valve });
  let pressure = $state(PRESETS.trumpet.pressure);
  let blowKey = $state(false);
  let hold = $state(false);
  const blowing = $derived(blowKey || hold);
  let valves = $state([false, false, false]);
  let slide = $state(0);
  let volume = $state(0.7);
  /** Move the lips with the valves and the slide, as players do. */
  let follow = $state(true);

  // Bore: the fixed parts are computed once per instrument; fits are cached by length.
  let tunable: TunableBore | null = null;
  let tunableFor: PresetId | null = null;
  const fits = new Map<string, ModalFit>();

  const length = $derived(variableLength(preset, valves, slide));
  const fit = $derived.by<ModalFit | null>(() => {
    if (!engine) return null;
    if (tunableFor !== presetId) {
      tunable?.free();
      fits.clear();
      tunable = engine.tunableBore(
        new Float64Array(sectionPoints(engine, preset.pre)),
        preset.radius,
        new Float64Array(sectionPoints(engine, preset.post)),
        OPTIONS,
        preset.fMax,
      );
      tunableFor = presetId;
    }
    const key = length.toFixed(4);
    let f = fits.get(key);
    if (!f) {
      f = tunable!.fit(length, F_LO, preset.fMax, 40);
      if (fits.size > 64) fits.delete(fits.keys().next().value!);
      fits.set(key, f);
    }
    return f;
  });
  const resonances = $derived(fit ? fit.frequencies : []);
  const threshold = $derived(engine && fit ? engine.windThreshold(fit, valve, TEMPERATURE, preset.dial[0], preset.dial[1], 1.5 * preset.pressureMax) : null);
  const profile = $derived(engine ? wholeProfile(engine, preset, length) : new Float64Array());
  const soundSpeed = $derived(engine ? engine.airC(TEMPERATURE) : 343);

  // What the note reader and the displays see.
  let pitch = $state<number | null>(null);
  let level = $state(0);
  let mouthPressure = $state(0);
  let trace = $state.raw<WindTrace | null>(null);
  let slowdown = $state<number | null>(null);
  const strobe = new Strobe();

  const note = $derived(pitch ? noteOf(pitch) : null);
  const lips = $derived(valve.kind === "lips");
  const meter = $derived(Math.max(0, Math.min(12, Math.round(12 * (1 + (20 * Math.log10(Math.max(1e-6, level) / 0.35)) / 36)))));

  // A valve or the slide moved: keep the lips at the same place relative to the resonance they
  // were playing (the next one above the lip frequency), as a player does.
  let prevFit: ModalFit | null = null;
  let prevPreset: PresetId | null = null;
  $effect(() => {
    const f = fit;
    if (!f) return;
    untrack(() => {
      if (follow && prevFit && prevPreset === presetId && valve.kind === "lips") {
        const before = prevFit.frequencies, after = f.frequencies;
        const k = before.findIndex((x) => x > valve.frequency);
        if (k >= 0 && k < after.length) tune((valve.frequency * after[k]) / before[k]);
      }
      prevFit = f;
      prevPreset = presetId;
    });
  });

  // --- send the state to the worklet. Build each message first, so every value is tracked. --
  let lastPreset: PresetId | null = null;
  $effect(() => {
    const f = fit;
    const glide = lastPreset === presetId ? (preset.control.kind === "slide" ? 0.06 : 0.025) : 0;
    const a = audio;
    if (a && f) {
      a.send({ type: "modes", flat: f.flat, glide });
      lastPreset = presetId;
    }
  });
  $effect(() => {
    const msg = { type: "valve" as const, ...$state.snapshot(valve) };
    audio?.send(msg);
  });
  $effect(() => {
    const msg = { type: "breath" as const, pressure: blowing ? pressure : 0, rise: 0.03, fall: 0.07 };
    audio?.send(msg);
  });
  $effect(() => {
    const msg = { type: "gain" as const, gain: preset.gain };
    audio?.send(msg);
  });
  $effect(() => {
    const v = volume;
    audio?.setVolume(v);
  });

  function onTrace(t: WindTrace) {
    const n = t.p.length;
    let mean = 0;
    for (let i = n - 2048; i < n; i++) mean += t.p[i];
    mean /= 2048;
    let swing = 0;
    for (let i = n - 2048; i < n; i++) swing = Math.max(swing, Math.abs(t.p[i] - mean));
    let f: number | null = null;
    if (swing > SILENT_PA && engine) {
      const p = engine.pitch(t.p, t.fs, preset.dial[0], preset.dial[1]);
      if (p && p.clarity > 0.8) f = p.frequency;
    }
    strobe.update(t, f);
    pitch = f;
    level = t.level;
    mouthPressure = t.pMouth;
    trace = t;
    slowdown = strobe.slowdown;
  }

  async function ensureAudio() {
    if (audio || starting) return;
    starting = true;
    error = "";
    try {
      const a = await WindAudio.start(TEMPERATURE, volume);
      a.onTrace = onTrace;
      a.send({ type: "noise", level: 0.008 });
      lastPreset = null;
      audio = a;
    } catch (e) {
      error = `Sound could not start: ${(e as Error).message}`;
    } finally {
      starting = false;
    }
  }

  async function togglePower() {
    if (audio) {
      const a = audio;
      audio = null;
      hold = false;
      pitch = null;
      trace = null;
      await a.close();
    } else {
      await ensureAudio();
    }
  }

  function choosePreset(id: PresetId) {
    const p = PRESETS[id];
    presetId = id;
    valve = { ...p.valve };
    pressure = p.pressure;
    valves = [false, false, false];
    slide = 0;
  }

  function tune(f: number) {
    valve.frequency = Math.min(preset.valveRange[1], Math.max(preset.valveRange[0], f));
  }

  // --- the blow key, the valve keys and the keyboard ------------------------------------------
  function blowDown(e: PointerEvent) {
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
    blowKey = true;
    ensureAudio();
  }

  function valveDown(e: PointerEvent, i: number) {
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
    valves[i] = true;
  }

  function onKeyDown(e: KeyboardEvent) {
    if (e.metaKey || e.ctrlKey || e.altKey) return;
    const target = e.target as HTMLElement | null;
    if (e.code === "Space") {
      e.preventDefault();
      if (!e.repeat) {
        blowKey = true;
        ensureAudio();
      }
      return;
    }
    if ((e.key === "ArrowUp" || e.key === "ArrowDown") && target?.getAttribute("role") !== "slider") {
      e.preventDefault();
      tune(valve.frequency * 2 ** (((e.key === "ArrowUp" ? 1 : -1) * (e.shiftKey ? 0.1 : 1)) / 12));
      return;
    }
    if (/^[1-7]$/.test(e.key)) {
      const i = Number(e.key) - 1;
      const c = preset.control;
      if (c.kind === "valves" && i < 3) valves[i] = true;
      else if (c.kind === "slide") slide = c.positions[i];
      else return;
      e.preventDefault();
    }
  }

  function onKeyUp(e: KeyboardEvent) {
    if (e.code === "Space") {
      e.preventDefault();
      blowKey = false;
    } else if (/^[1-3]$/.test(e.key) && preset.control.kind === "valves") {
      valves[Number(e.key) - 1] = false;
    }
  }

  function releaseAll() {
    blowKey = false;
    valves = [false, false, false];
  }

  onMount(async () => {
    try {
      engine = await getEngine();
    } catch (e) {
      error = `The engine could not load: ${(e as Error).message}`;
    }
  });

  onDestroy(() => {
    audio?.close();
    tunable?.free();
  });

  const kPa = (p: number) => `${(p / 1000).toFixed(p < 1000 ? 2 : 1)} kPa`;
  const hz = (f: number) => `${f < 100 ? f.toFixed(1) : Math.round(f)} Hz`;
  const slideMarks = $derived(
    preset.control.kind === "slide" ? preset.control.positions.map((v, i) => ({ value: v, label: String(i + 1) })) : [],
  );
  const columnLength = $derived(sectionsLength(preset.pre) + length + sectionsLength(preset.post));
  const slideMax = $derived(preset.control.kind === "slide" ? preset.control.positions[6] + 0.03 : 1);
</script>

<svelte:window onkeydown={onKeyDown} onkeyup={onKeyUp} onblur={releaseAll} />

<div class="hw1">
  <div class="hw1-top">
    <div class="hw1-name"><b>HW 1</b> <span>wind instrument</span></div>
    <div class="hw1-status">
      <span class="lamp-label"><i class="lamp" class:on={!!audio}></i>sound</span>
      <span class="lamp-label"><i class="lamp" class:on={pitch !== null}></i>note</span>
      <button class="key key-wide" onclick={togglePower} aria-pressed={!!audio} disabled={starting}>
        {audio ? "sound off" : starting ? "starting" : "sound on"}
      </button>
    </div>
  </div>

  <div class="hw1-window">
    {#if engine && fit}
      <Stage3D
        {preset}
        {profile}
        {valves}
        added={length - preset.baseLength}
        {strobe}
        {level}
        mouthLevel={mouthPressure / preset.pressureMax}
        {soundSpeed}
      />
    {:else}
      <p class="hw1-loading">{error || "Loading the engine"}</p>
    {/if}
    <p class="hw1-tag hw1-tag-mouth">
      Mouth, cut through the middle. Opening drawn {OPENING_X[valve.kind]} times larger.
      {#if slowdown}One real cycle, {Math.round(slowdown)} times slower.{/if}
    </p>
    <p class="hw1-tag hw1-tag-horn">Air column, unrolled. Radius drawn {RADIUS_X} times larger. Drag to turn.</p>
  </div>

  <div class="hw1-display">
    <div class="hw1-note" aria-live="polite">
      <div class="hw1-note-name">
        {#if note}{note.name}<sub>{note.octave}</sub>{:else}<span class="dim">—</span>{/if}
      </div>
      <div class="hw1-tuner" aria-hidden="true">
        <span class="hw1-tuner-mid"></span>
        {#if note}<span class="hw1-tuner-needle" style="left: {50 + note.cents}%"></span>{/if}
      </div>
      <div class="hw1-readout">
        <span>{pitch ? hz(pitch) : "silent"}</span>
        <span>{note ? `${note.cents >= 0 ? "+" : "−"}${Math.abs(note.cents).toFixed(0)} cents` : ""}</span>
      </div>
      <div class="hw1-meter" aria-label="Level">
        {#each Array.from({ length: 12 }, (_, i) => i) as i (i)}
          <i class:on={i < meter} class:hot={i >= 10}></i>
        {/each}
      </div>
    </div>
    <div class="hw1-tuning">
      <Dial
        fMin={preset.dial[0]}
        fMax={preset.dial[1]}
        {resonances}
        valveFrequency={valve.frequency}
        sounding={pitch}
        start={threshold?.frequency ?? null}
        valveName={lips ? "Lip" : "Reed"}
        onTune={tune}
      />
      <p class="hw1-legend">
        <span><i class="key-mode"></i>bore resonances</span>
        <span><i class="key-needle"></i>{lips ? "lips" : "reed"} {hz(valve.frequency)}</span>
        <span><i class="key-start"></i>{threshold ? `starts at ${kPa(threshold.pressure)}, ${hz(threshold.frequency)}` : "does not start"}</span>
      </p>
    </div>
    <div class="hw1-scope">
      <Scope {trace} frequency={pitch} />
      <p class="hw1-legend">
        <span><i class="key-pressure"></i>mouthpiece</span>
        <span><i class="key-opening"></i>{lips ? "lips" : "reed"}</span>
      </p>
    </div>
  </div>

  <div class="hw1-face">
    <section class="hw1-col" aria-label="Breath">
      <h3>breath</h3>
      <div class="hw1-breath">
        <div class="hw1-keys-v">
          <button
            class="key key-round key-signal"
            class:down={blowKey}
            aria-label="Blow (hold, or hold the space bar)"
            onpointerdown={blowDown}
            onpointerup={() => (blowKey = false)}
            onpointercancel={() => (blowKey = false)}
          ></button>
          <span class="ctl-label">blow <kbd>space</kbd></span>
          <button class="key key-small" class:down={hold} aria-pressed={hold} onclick={() => { hold = !hold; if (hold) ensureAudio(); }}>hold</button>
        </div>
        <Fader bind:value={pressure} min={0} max={preset.pressureMax} label="pressure" display={kPa(pressure)} vertical />
      </div>
      <p class="hw1-note-text">In the mouth now: {kPa(mouthPressure)}</p>
    </section>

    <section class="hw1-col" aria-label={lips ? "Embouchure" : "Reed"}>
      <h3>{lips ? "embouchure" : "reed"}</h3>
      <div class="hw1-knobs">
        <Knob bind:value={valve.frequency} min={preset.valveRange[0]} max={preset.valveRange[1]} log label={lips ? "lip tension" : "reed stiffness"} display={hz(valve.frequency)} />
        <Knob bind:value={valve.restOpening} min={0.00005} max={lips ? 0.0008 : 0.0008} label={lips ? "aperture" : "tip opening"} display={`${(valve.restOpening * 1000).toFixed(2)} mm`} />
        <Knob bind:value={valve.q} min={lips ? 2 : 0.4} max={lips ? 25 : 4} log label="damping" display={`Q ${valve.q.toFixed(1)}`} />
      </div>
      {#if lips && preset.control.kind !== "none"}
        <button class="key key-small key-lamp" aria-pressed={follow} onclick={() => (follow = !follow)}>
          <i class="lamp" class:on={follow}></i>lips follow the {preset.control.kind === "slide" ? "slide" : "valves"}
        </button>
      {/if}
      <p class="hw1-note-text">
        {lips ? "Tune the lips near a resonance: up and down arrow keys, or drag the dial." : "The reed sounds far below its own resonance: the bore sets the note."}
      </p>
    </section>

    <section class="hw1-col" aria-label="Instrument">
      <h3>instrument</h3>
      <div class="hw1-presets" role="radiogroup" aria-label="Instrument">
        {#each PRESET_ORDER as id (id)}
          <button class="key key-preset" role="radio" aria-checked={presetId === id} onclick={() => choosePreset(id)}>
            <i class="lamp" class:on={presetId === id}></i>{PRESETS[id].name.toLowerCase()}
          </button>
        {/each}
      </div>
      {#if preset.control.kind === "valves"}
        <div class="hw1-valves">
          {#each [0, 1, 2] as i (i)}
            <button
              class="key key-round"
              class:down={valves[i]}
              aria-label="Valve {i + 1} (hold, or hold key {i + 1})"
              onpointerdown={(e) => valveDown(e, i)}
              onpointerup={() => (valves[i] = false)}
              onpointercancel={() => (valves[i] = false)}
            >{i + 1}</button>
          {/each}
          <span class="ctl-label">valves <kbd>1</kbd> <kbd>2</kbd> <kbd>3</kbd></span>
        </div>
      {:else if preset.control.kind === "slide"}
        <div class="hw1-slide">
          <Fader bind:value={slide} min={0} max={slideMax} label="slide" display={`${(slide * 100).toFixed(0)} cm`} marks={slideMarks} />
          <span class="ctl-label">positions <kbd>1</kbd> to <kbd>7</kbd></span>
        </div>
      {:else}
        <p class="hw1-note-text">No keys. Change the note with the {lips ? "lips" : "breath"}.</p>
      {/if}
      <p class="hw1-note-text">{preset.about}. Air column now {columnLength.toFixed(2)} m.</p>
      <div class="hw1-speaker">
        <Knob bind:value={volume} min={0} max={1} label="volume" display={`${Math.round(volume * 100)}`} size={44} />
        <div class="hw1-grille" aria-hidden="true"></div>
      </div>
    </section>
  </div>
  {#if error}<p class="hw1-error" role="alert">{error}</p>{/if}
</div>
