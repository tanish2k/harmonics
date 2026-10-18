// Audio plumbing for the wind instrument: one AudioContext and an AudioWorklet that runs
// instrument::WindInstrument from the Rust engine. The worklet posts short traces of the
// valve opening, the mouthpiece pressure and the flow about 30 times per second.

import type { ValveParams } from "@harmonics/engine";
import { wasmBytes } from "./audio";

export type WindMessage =
  | { type: "modes"; flat: Float64Array; glide: number }
  | ({ type: "valve" } & ValveParams)
  | { type: "breath"; pressure: number; rise: number; fall: number }
  | { type: "noise"; level: number }
  | { type: "gain"; gain: number }
  | { type: "tract"; flat: Float64Array };

export interface WindTrace {
  fs: number;
  /** Output samples (after the gain and the soft limiter). */
  radiated: Float32Array;
  /** Valve opening (m). */
  opening: Float32Array;
  /** Mouthpiece pressure (Pa). */
  p: Float32Array;
  /** Flow through the valve (m^3/s). */
  u: Float32Array;
  /** Mouth pressure behind the valve (Pa): breath pressure minus the vocal tract's response. */
  mouth: Float32Array;
  /** Mouth pressure now (Pa). */
  pMouth: number;
  /** RMS of the output since the last trace (before the limiter). */
  level: number;
}

export class WindAudio {
  readonly ctx: AudioContext;
  readonly node: AudioWorkletNode;
  readonly volume: GainNode;
  onTrace: ((t: WindTrace) => void) | null = null;

  private constructor(ctx: AudioContext, node: AudioWorkletNode, volume: GainNode) {
    this.ctx = ctx;
    this.node = node;
    this.volume = volume;
    node.port.onmessage = (ev) => {
      if (ev.data?.type === "trace") this.onTrace?.(ev.data as WindTrace);
    };
  }

  /** Must be called from a user gesture (browsers start audio only after one). */
  static async start(temperature: number, volume: number): Promise<WindAudio> {
    const ctx = new AudioContext({ latencyHint: "interactive" });
    await ctx.audioWorklet.addModule("/worklets/wind-processor.js");
    const bytes = await wasmBytes();
    const node = new AudioWorkletNode(ctx, "wind-processor", {
      numberOfInputs: 0,
      outputChannelCount: [2],
      processorOptions: { wasmBytes: bytes.slice(0), temperature },
    });
    const gain = ctx.createGain();
    gain.gain.value = volume;
    node.connect(gain).connect(ctx.destination);
    await ctx.resume();
    return new WindAudio(ctx, node, gain);
  }

  send(msg: WindMessage) {
    this.node.port.postMessage(msg);
  }

  setVolume(v: number) {
    this.volume.gain.setTargetAtTime(v, this.ctx.currentTime, 0.02);
  }

  async close() {
    this.onTrace = null;
    this.node.disconnect();
    await this.ctx.close();
  }
}
