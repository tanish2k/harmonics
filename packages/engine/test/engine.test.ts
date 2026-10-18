// The WASM ABI against F&R chapter 1, run in Node. The Rust tests check the
// physics; these tests check that numbers survive the trip through linear memory.

import { readFileSync } from "node:fs";
import { beforeAll, describe as group, expect, test } from "vitest";
import { describe, Engine, fromF0Q, loadEngine } from "../src/index";

let engine: Engine;

beforeAll(async () => {
  engine = await loadEngine(readFileSync(new URL("../wasm/harmonics.wasm", import.meta.url)));
});

group("sdofFreeResponse", () => {
  test("matches F&R Eq. 1.38 (underdamped)", () => {
    const p = fromF0Q(440, 10, 0.01);
    const { alpha, omegaD } = describe(p);
    const fs = 48000;
    const x = engine.sdofFreeResponse(p, 1e-3, 0, fs, 4800);
    let worst = 0;
    x.forEach((xi, n) => {
      const t = n / fs;
      const exact = Math.exp(-alpha * t) * 1e-3 * (Math.cos(omegaD! * t) + (alpha / omegaD!) * Math.sin(omegaD! * t));
      worst = Math.max(worst, Math.abs(xi - exact));
    });
    expect(worst).toBeLessThan(1e-15);
  });

  test("critically damped response never changes sign (F&R Eq. 1.40)", () => {
    const m = 0.02;
    const w0 = 2 * Math.PI * 50;
    const x = engine.sdofFreeResponse({ m, k: m * w0 * w0, r: 2 * m * w0 }, 1, 0, 48000, 24000);
    expect(x.every((xi) => xi > 0)).toBe(true);
  });
});

group("sdofReceptance", () => {
  test("gain is Q at resonance and the phase is -pi/2 (F&R Eqs. 1.64, 1.65)", () => {
    const p = fromF0Q(200, 25, 0.01);
    const { omega0, q } = describe(p);
    const { mag, phase } = engine.sdofReceptance(p, new Float64Array([omega0 / 10, omega0, omega0 * 10]));
    expect(mag[1] * p.k).toBeCloseTo(q, 9);
    expect(phase[1]).toBeCloseTo(-Math.PI / 2, 12);
    expect(phase[0]).toBeGreaterThan(-0.1); // stiffness controlled
    expect(phase[2]).toBeLessThan(-Math.PI + 0.1); // mass controlled
  });
});

group("sdofImpedance", () => {
  test("Z = R + j(omega m - K/omega) (F&R Eq. 1.62)", () => {
    const p = { m: 0.5, k: 2000, r: 3 };
    const { re, im } = engine.sdofImpedance(p, new Float64Array([10, 100]));
    expect(re[0]).toBe(3);
    expect(im[0]).toBeCloseTo(10 * 0.5 - 2000 / 10, 12);
    expect(im[1]).toBeCloseTo(100 * 0.5 - 2000 / 100, 12);
  });
});

group("audio voice", () => {
  test("a plucked voice produces the free response, in f32", () => {
    const e = engine.exports as unknown as Record<string, (...a: number[]) => number> & { memory: WebAssembly.Memory };
    const p = fromF0Q(330, 50, 0.01);
    const fs = 48000;
    const voice = e.sdof_new(p.m, p.k, p.r, fs);
    e.sdof_set_state(voice, 0.5, 0);
    const n = 128;
    const buf = e.hm_alloc_f32(n);
    e.sdof_process(voice, buf, n, 0, 1.0);
    const out = new Float32Array(e.memory.buffer, buf, n).slice();
    const ref = engine.sdofFreeResponse(p, 0.5, 0, fs, n + 1).subarray(1); // process writes after each step
    out.forEach((v, i) => expect(Math.abs(v - ref[i])).toBeLessThan(1e-7));
    e.hm_free_f32(buf, n);
    e.sdof_free(voice);
  });
});

group("SdofStepper", () => {
  test("steps the same voice: free response, velocity and drive force", () => {
    const p = fromF0Q(2, 10, 1); // slow motion: 2 Hz
    const fs = 600;
    const s = engine.createStepper(p, fs);
    s.setState(1, 0);
    s.advance(150);
    const ref = engine.sdofFreeResponse(p, 1, 0, fs, 151);
    expect(Math.abs(s.x - ref[150])).toBeLessThan(1e-12);
    // v = dx/dt: compare with a central difference of the free response.
    const dense = engine.sdofFreeResponse(p, 1, 0, 600_000, 150_002);
    const dxdt = (dense[150_001] - dense[149_999]) / (2 / 600_000);
    expect(Math.abs(s.v - dxdt)).toBeLessThan(1e-6 * Math.abs(dxdt) + 1e-9);
    expect(s.force).toBe(0);
    s.setDrive(true, 3, 2);
    s.advance(1);
    expect(s.force).not.toBe(0);
    expect(Math.abs(s.force)).toBeLessThanOrEqual(3 * 1.001);
    s.free();
  });
});

group("bores (F&R ch. 8)", () => {
  const o = { temperature: 20, radiation: "open" as const, wallLosses: false };

  test("an ideally open, lossless cylinder has impedance peaks at odd multiples of c/4L (Eq. 8.25)", () => {
    const L = 0.6;
    const prof = engine.boreShape("cylinder", L, 0.01, 0.01, 0, 50);
    const c = engine.airC(20);
    const peaks = engine.borePeaks(prof, o, 30, 1500);
    peaks.slice(0, 4).forEach((p, i) => expect(p.frequency / (((2 * i + 1) * c) / (4 * L))).toBeCloseTo(1, 6));
  });

  test("the reflection function of an ideal open pipe is an echo of -1 at 2L/c (Eq. 8.81)", () => {
    const fs = 48000;
    const c = engine.airC(20);
    const L = (96 * c) / (2 * fs); // 96 samples
    const r = engine.boreReflection(engine.boreShape("cylinder", L, 0.01, 0.01, 0, 10), o, fs, 1024);
    expect(r[96]).toBeCloseTo(-1, 9);
  });

  test("impedance, field and impulse response are finite and consistent", () => {
    const prof = engine.boreShape("bessel", 1.2, 0.006, 0.06, 0.7, 120);
    const opts = { temperature: 20, radiation: "unflanged" as const, wallLosses: true };
    const { re, im } = engine.boreImpedance(prof, opts, new Float64Array([100, 400]));
    expect(re.every(Number.isFinite) && im.every(Number.isFinite)).toBe(true);
    const field = engine.boreField(prof, opts, 300, 80);
    expect(field[0].uAbs).toBeCloseTo(1, 9); // unit input flow
    expect(field.length).toBeGreaterThan(40);
    const ir = engine.boreImpulseResponse(prof, opts, 48000, 4096);
    expect(ir.some((v) => v !== 0) && ir.every(Number.isFinite)).toBe(true);
  });
});
