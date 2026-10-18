// @ts-check
// AudioWorkletProcessor for one instrument::WindInstrument voice (crates/harmonics-wasm).
// The main thread sends the WASM bytes in processorOptions, then the bore modes, the valve
// and the breath. All physics runs in Rust. This file moves samples, glides between bore
// fits, and keeps a short trace of the valve, the mouthpiece pressure and the flow for the
// displays (scope, stroboscope).

/** Samples in each trace: 85 ms at 48 kHz, two periods of a 23 Hz pedal note. */
const TRACE = 4096;
/** Seconds between trace messages. */
const POST_EVERY = 1 / 30;

class WindProcessor extends AudioWorkletProcessor {
  /** @param {{processorOptions: {wasmBytes: ArrayBuffer, temperature: number}}} options */
  constructor(options) {
    super();
    const { wasmBytes, temperature } = options.processorOptions;
    /** @type {any} */
    this.e = new WebAssembly.Instance(new WebAssembly.Module(wasmBytes), {}).exports;
    this.voice = this.e.wind_new(sampleRate, temperature);
    this.capacity = 128;
    this.bufs = [0, 1, 2, 3, 4].map(() => this.e.hm_alloc_f32(this.capacity));
    this.modesPtr = 0;
    this.modesCap = 0;
    /** @type {Float64Array | null} the bore modes in use (flat form) */
    this.modes = null;
    /** @type {{from: Float64Array, to: Float64Array, block: number, blocks: number} | null} */
    this.glide = null;
    this.gain = 1;
    this.rings = [0, 1, 2, 3, 4].map(() => new Float32Array(TRACE));
    this.write = 0;
    this.sincePost = 0;
    this.levelSum = 0;
    this.levelCount = 0;
    this.port.onmessage = (ev) => this.onMessage(ev.data);
  }

  /** @param {Float64Array} flat */
  setModes(flat) {
    const e = this.e;
    if (flat.length > this.modesCap) {
      if (this.modesCap) e.hm_free_f64(this.modesPtr, this.modesCap);
      this.modesCap = flat.length;
      this.modesPtr = e.hm_alloc_f64(flat.length);
    }
    new Float64Array(e.memory.buffer, this.modesPtr, flat.length).set(flat);
    e.wind_set_modes(this.voice, this.modesPtr, (flat.length - 1) / 6);
  }

  /** @param {any} msg */
  onMessage(msg) {
    const e = this.e;
    switch (msg.type) {
      case "modes": {
        /** @type {Float64Array} */
        const to = msg.flat;
        const blocks = Math.round((msg.glide * sampleRate) / 128);
        // Glide (a valve moving, the slide) when the mode count is the same; else jump.
        if (blocks > 1 && this.modes && this.modes.length === to.length) {
          this.glide = { from: this.glideNow(), to, block: 0, blocks };
        } else {
          this.glide = null;
          this.setModes(to);
        }
        this.modes = to;
        break;
      }
      case "tract": {
        /** @type {Float64Array} */
        const flat = msg.flat;
        const n = Math.max(1, flat.length);
        const ptr = e.hm_alloc_f64(n);
        new Float64Array(e.memory.buffer, ptr, flat.length).set(flat);
        e.wind_set_tract(this.voice, ptr, (flat.length - 1) / 6);
        e.hm_free_f64(ptr, n);
        break;
      }
      case "valve":
        e.wind_set_valve(this.voice, msg.kind === "reed" ? 1 : 0, msg.frequency, msg.q, msg.mu, msg.width, msg.restOpening, msg.sweptArea ?? 0);
        break;
      case "breath":
        e.wind_set_breath(this.voice, msg.pressure, msg.rise, msg.fall);
        break;
      case "noise":
        e.wind_set_noise(this.voice, msg.level);
        break;
      case "gain":
        this.gain = msg.gain;
        break;
    }
  }

  /** The modes in use right now (mid-glide, the interpolated ones). */
  glideNow() {
    const g = this.glide;
    if (!g) return /** @type {Float64Array} */ (this.modes);
    const t = g.block / g.blocks;
    return g.from.map((a, i) => a + (g.to[i] - a) * t);
  }

  /** @param {Float32Array[][]} _inputs @param {Float32Array[][]} outputs */
  process(_inputs, outputs) {
    const e = this.e;
    const out = outputs[0];
    const n = out[0].length;
    if (n > this.capacity) {
      this.bufs.forEach((b) => e.hm_free_f32(b, this.capacity));
      this.capacity = n;
      this.bufs = [0, 1, 2, 3, 4].map(() => e.hm_alloc_f32(n));
    }
    if (this.glide) {
      this.glide.block++;
      this.setModes(this.glideNow());
      if (this.glide.block >= this.glide.blocks) this.glide = null;
    }
    const [r, o, p, u, m] = this.bufs;
    e.wind_process(this.voice, n, this.gain, r, o, p, u, m);
    const views = this.bufs.map((b) => new Float32Array(e.memory.buffer, b, n));
    const rad = views[0];
    for (let i = 0; i < n; i++) {
      this.levelSum += rad[i] * rad[i];
      // Soft limit at the output stage only, so a loud note cannot clip harshly.
      rad[i] = Math.tanh(rad[i]);
    }
    this.levelCount += n;
    for (const channel of out) channel.set(rad);

    // Trace rings: order (radiated, opening, p, u, mouth); `write` is the next index.
    for (let k = 0; k < 5; k++) {
      const ring = this.rings[k], src = views[k];
      for (let i = 0; i < n; i++) ring[(this.write + i) % TRACE] = src[i];
    }
    this.write = (this.write + n) % TRACE;
    this.sincePost += n;
    if (this.sincePost >= POST_EVERY * sampleRate) {
      this.sincePost = 0;
      const ordered = this.rings.map((ring) => {
        const a = new Float32Array(TRACE);
        a.set(ring.subarray(this.write));
        a.set(ring.subarray(0, this.write), TRACE - this.write);
        return a;
      });
      const level = Math.sqrt(this.levelSum / Math.max(1, this.levelCount));
      this.levelSum = 0;
      this.levelCount = 0;
      this.port.postMessage(
        {
          type: "trace",
          fs: sampleRate,
          radiated: ordered[0],
          opening: ordered[1],
          p: ordered[2],
          u: ordered[3],
          mouth: ordered[4],
          pMouth: e.wind_mouth_pressure(this.voice),
          level,
        },
        ordered.map((a) => a.buffer),
      );
    }
    return true;
  }
}

registerProcessor("wind-processor", WindProcessor);
