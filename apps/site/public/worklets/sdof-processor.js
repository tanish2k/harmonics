// @ts-check
// AudioWorkletProcessor for one osc::Sdof voice (crates/harmonics-wasm).
// The main thread sends the WASM bytes in processorOptions; this file only
// moves samples. All physics runs in Rust.

/** @typedef {{m: number, k: number, r: number}} SdofParams */

const OUTPUTS = { x: 0, v: 1, a: 2 };

class SdofProcessor extends AudioWorkletProcessor {
  /** @param {{processorOptions: {wasmBytes: ArrayBuffer, params: SdofParams}}} options */
  constructor(options) {
    super();
    const { wasmBytes, params } = options.processorOptions;
    const module = new WebAssembly.Module(wasmBytes);
    /** @type {any} */
    this.e = new WebAssembly.Instance(module, {}).exports;
    this.voice = this.e.sdof_new(params.m, params.k, params.r, sampleRate);
    this.capacity = 128;
    this.buf = this.e.hm_alloc_f32(this.capacity);
    this.what = OUTPUTS.x;
    this.gain = 0.5;
    this.port.onmessage = (ev) => this.onMessage(ev.data);
  }

  /** @param {any} msg */
  onMessage(msg) {
    const e = this.e;
    switch (msg.type) {
      case "params":
        e.sdof_set_params(this.voice, msg.m, msg.k, msg.r);
        break;
      case "pluck":
        e.sdof_set_state(this.voice, msg.x0, 0);
        break;
      case "strike":
        e.sdof_strike(this.voice, msg.impulse);
        break;
      case "drive":
        e.sdof_set_drive(this.voice, msg.on ? 1 : 0, msg.amplitude, msg.frequency);
        break;
      case "output":
        this.what = OUTPUTS[/** @type {"x"|"v"|"a"} */ (msg.what)] ?? 0;
        this.gain = msg.gain;
        break;
      case "silence":
        e.sdof_set_drive(this.voice, 0, 0, 0);
        e.sdof_set_state(this.voice, 0, 0);
        break;
    }
  }

  /** @param {Float32Array[][]} _inputs @param {Float32Array[][]} outputs */
  process(_inputs, outputs) {
    const out = outputs[0];
    const n = out[0].length;
    if (n > this.capacity) {
      this.e.hm_free_f32(this.buf, this.capacity);
      this.capacity = n;
      this.buf = this.e.hm_alloc_f32(n);
    }
    this.e.sdof_process(this.voice, this.buf, n, this.what, this.gain);
    const view = new Float32Array(this.e.memory.buffer, this.buf, n);
    // Soft limit at the output stage only, so a loud setting cannot clip harshly.
    for (let i = 0; i < n; i++) view[i] = Math.tanh(view[i]);
    for (const channel of out) channel.set(view);
    return true;
  }
}

registerProcessor("sdof-processor", SdofProcessor);
