// Audio plumbing for playgrounds: one AudioContext, the WASM module, and an
// AudioWorklet voice. The physics runs in Rust inside the worklet.

import { type Engine, loadEngine, type SdofParams } from "@harmonics/engine";

const WASM_URL = "/wasm/harmonics.wasm";

let bytesPromise: Promise<ArrayBuffer> | null = null;
let enginePromise: Promise<Engine> | null = null;

/** The WASM module bytes, fetched once (the AudioWorklets compile their own copy). */
export function wasmBytes(): Promise<ArrayBuffer> {
  bytesPromise ??= fetch(WASM_URL).then((r) => {
    if (!r.ok) throw new Error(`cannot load ${WASM_URL}: ${r.status}`);
    return r.arrayBuffer();
  });
  return bytesPromise;
}

/** The engine on the main thread, for plots. */
export function getEngine(): Promise<Engine> {
  enginePromise ??= wasmBytes().then((b) => loadEngine(b));
  return enginePromise;
}

export type SdofMessage =
  | ({ type: "params" } & SdofParams)
  | { type: "pluck"; x0: number }
  | { type: "strike"; impulse: number }
  | { type: "drive"; on: boolean; amplitude: number; frequency: number }
  | { type: "output"; what: "x" | "v" | "a"; gain: number }
  | { type: "silence" };

export class SdofVoice {
  private constructor(
    readonly ctx: AudioContext,
    readonly node: AudioWorkletNode,
    readonly analyser: AnalyserNode,
    readonly volume: GainNode,
  ) {}

  /** Must be called from a user gesture (browsers start audio only after one). */
  static async start(params: SdofParams): Promise<SdofVoice> {
    const ctx = new AudioContext({ latencyHint: "interactive" });
    await ctx.audioWorklet.addModule("/worklets/sdof-processor.js");
    const bytes = await wasmBytes();
    const node = new AudioWorkletNode(ctx, "sdof-processor", {
      numberOfInputs: 0,
      outputChannelCount: [2],
      processorOptions: { wasmBytes: bytes.slice(0), params },
    });
    const analyser = ctx.createAnalyser();
    analyser.fftSize = 4096;
    const volume = ctx.createGain();
    volume.gain.value = 0.6;
    node.connect(analyser);
    analyser.connect(volume).connect(ctx.destination);
    await ctx.resume();
    return new SdofVoice(ctx, node, analyser, volume);
  }

  send(msg: SdofMessage) {
    this.node.port.postMessage(msg);
  }

  async close() {
    this.node.disconnect();
    await this.ctx.close();
  }
}
