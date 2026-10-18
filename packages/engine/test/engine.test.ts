// The WASM ABI against F&R chapter 1, run in Node. The Rust tests check the
// physics; these tests check that numbers survive the trip through linear memory.

import { readFileSync } from "node:fs";
import { beforeAll, describe as group, expect, test } from "vitest";
import { AIRWAY_OPTIONS, describe, Engine, fromF0Q, lips, loadEngine, reed } from "../src/index";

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

group("wind instruments (F&R ch. 13-15)", () => {
  const o = { temperature: 20, radiation: "unflanged" as const, wallLosses: true };
  // Clarinet-like: 58 cm cylinder of 7.5 mm radius with a small flare (as in crates/harmonics-core/tests/wind.rs).
  const clarinet = new Float64Array([0, 0.0075, 0.58, 0.0075, 0.64, 0.02]);

  test("the modal fit has the bore's impedance peaks", () => {
    const fit = engine.boreModal(clarinet, o, 30, 2000, 16);
    const peaks = engine.borePeaks(clarinet, o, 30, 2000);
    expect(fit.count).toBeGreaterThanOrEqual(6);
    fit.frequencies.slice(0, 6).forEach((f, i) => expect(Math.abs(f / peaks[i].frequency - 1)).toBeLessThan(2e-3));
    expect(fit.zInf).toBeGreaterThanOrEqual(0);
  });

  test("a tunable bore fits like the whole bore", () => {
    // Trumpet-like: mouthpiece and leadpipe, a variable cylinder, a Bessel bell.
    const pre = new Float64Array([0, 0.008, 0.0035, 0.008, 0.0035, 0.0018, 0.0105, 0.0018, 0.0705, 0.0042, 0.3205, 0.0056]);
    const bell = engine.boreShape("bessel", 0.5, 0.0058, 0.061, 0.75, 120);
    const tb = engine.tunableBore(pre, 0.0058, bell, o, 1500);
    for (const length of [0.55, 0.72]) {
      const start = 0.3205 + length;
      // The leadpipe ends at 5.6 mm and the cylinder is 5.8 mm: a step, written as two points at one x.
      const whole = new Float64Array([...pre, 0.3205, 0.0058, ...Array.from(bell, (v, i) => (i % 2 === 0 ? v + start : v))]);
      const a = tb.fit(length, 30, 1500);
      const b = engine.boreModal(whole, o, 30, 1500);
      expect(a.count).toBe(b.count);
      a.flat.forEach((v, i) => expect(Math.abs(v - b.flat[i])).toBeLessThan(1e-6 * Math.abs(b.flat[i]) + 1e-9));
    }
    tb.free();
  });

  test("the clarinet starts at its threshold and plays its first resonance", () => {
    const fit = engine.boreModal(clarinet, o, 30, 3000, 20);
    const th = engine.windThreshold(fit, reed(), 20, 40, 1240)!;
    expect(th.pressure / 1325 - 1).toBeCloseTo(0, 1); // Rust tests: 1325 Pa at 138.8 Hz
    expect(th.frequency).toBeCloseTo(138.8, 0);
    const fs = 48000;
    const play = (pressure: number) => {
      const v = engine.createWindVoice(fs);
      v.setModes(fit);
      v.setValve(reed());
      v.setBreath(pressure);
      v.process(fs);
      const block = v.process(4096);
      v.free();
      return block.p;
    };
    const quiet = play(0.85 * th.pressure);
    expect(Math.max(...quiet) - Math.min(...quiet)).toBeLessThan(1);
    const pitch = engine.pitch(play(2500), fs, 40, 1500)!;
    expect(Math.abs(pitch.frequency / fit.frequencies[0] - 1)).toBeLessThan(0.03);
  });

  test("lips on a trumpet bore buzz above the threshold, silent without breath", () => {
    const pre = new Float64Array([0, 0.008, 0.0035, 0.008, 0.0035, 0.0018, 0.0105, 0.0018, 0.0705, 0.0042, 0.3205, 0.0056]);
    const bell = engine.boreShape("bessel", 0.5, 0.0058, 0.061, 0.75, 120);
    const tb = engine.tunableBore(pre, 0.0058, bell, o, 3000);
    const fit = tb.fit(0.55, 30);
    tb.free();
    const valve = lips(0.9 * fit.frequencies[2]);
    const th = engine.windThreshold(fit, valve, 20, 40, 1500)!;
    const v = engine.createWindVoice(48000);
    v.setModes(fit);
    v.setValve(valve);
    expect(v.process(4800).radiated.every((x) => x === 0)).toBe(true);
    v.setBreath(2 * th.pressure);
    v.process(48000);
    const { p, radiated } = v.process(4096);
    expect(v.mouthPressure).toBeCloseTo(2 * th.pressure, 3);
    v.free();
    const pitch = engine.pitch(p, 48000, 40, 1500)!;
    const cents = 1200 * Math.log2(pitch.frequency / fit.frequencies[2]);
    expect(cents).toBeGreaterThan(-20);
    expect(cents).toBeLessThan(80);
    expect(radiated.every(Number.isFinite)).toBe(true);
  });

  test("pitch reads a sine within a cent and rejects silence", () => {
    const x = Array.from({ length: 4096 }, (_, i) => Math.sin((2 * Math.PI * 466.16 * i) / 48000));
    expect(1200 * Math.log2(engine.pitch(x, 48000, 40, 1500)!.frequency / 466.16)).toBeCloseTo(0, 1);
    expect(engine.pitch(new Float64Array(4096), 48000, 40, 1500)).toBeNull();
  });
});

group("the player's airway (F&R section 13.3)", () => {
  test("the neutral tract with the glottis open has its playing resonances where players have them", () => {
    // Boutin et al. (2015), trombone players: tract peaks in 200-325 Hz and 513-985 Hz.
    const a = engine.airway(0, 0, 1.0);
    const f = a.modes.frequencies;
    expect(a.areas).toHaveLength(44);
    expect(a.profile[a.profile.length - 2]).toBeGreaterThan(0.36); // 17.5 cm tract + glottis + 19.5 cm below
    const z = (hz: number) => {
      const { re, im } = engine.boreImpedance(a.profile, AIRWAY_OPTIONS, new Float64Array([hz]));
      return Math.hypot(re[0], im[0]);
    };
    expect(z(292)).toBeGreaterThan(z(150));
    expect(z(292)).toBeGreaterThan(z(450));
    expect(f.length).toBeGreaterThan(10);
  });

  test("vowel articulations: /i/ fronts the tongue, /ɑ/ backs it", () => {
    const v = engine.airwayVowels();
    expect(v.map((x) => x.name)).toEqual(["i", "ɑ", "u"]);
    expect(v[0].q1).toBeLessThan(0);
    expect(v[1].q1).toBeGreaterThan(0);
    // /ɑ/ opens the mouth (large areas near the lips), /i/ narrows the front (palatal constriction).
    const front = (q: { q1: number; q2: number }) => engine.airway(q.q1, q.q2, 1).areas.slice(32, 40).reduce((x, y) => x + y, 0);
    expect(front(v[1])).toBeGreaterThan(front(v[0]));
  });

  test("a voice with the airway plays, and the mouth pressure oscillates less than the mouthpiece", () => {
    const o = { temperature: 20, radiation: "unflanged" as const, wallLosses: true };
    const pre = new Float64Array([0, 0.008, 0.0035, 0.008, 0.0035, 0.0018, 0.0105, 0.0018, 0.0705, 0.0042, 0.3205, 0.0056]);
    const bell = engine.boreShape("bessel", 0.5, 0.0058, 0.061, 0.75, 120);
    const tb = engine.tunableBore(pre, 0.0058, bell, o, 3000);
    const fit = tb.fit(0.55, 30);
    tb.free();
    const tract = engine.airway(0, 0, 1.0).modes;
    const valve = lips(0.9 * fit.frequencies[2]);
    const th = engine.windThreshold(fit, valve, 20, 40, 1500, 15000, tract)!;
    const v = engine.createWindVoice(48000);
    v.setModes(fit);
    v.setTract(tract);
    v.setValve(valve);
    v.setBreath(2 * th.pressure);
    v.process(48000);
    const { p, mouth } = v.process(4096);
    v.free();
    const sd = (x: Float32Array) => {
      const m = x.reduce((a, b) => a + b, 0) / x.length;
      return Math.sqrt(x.reduce((a, b) => a + (b - m) ** 2, 0) / x.length);
    };
    const ratio = sd(mouth) / sd(p);
    // F&R ch. 14 (Elliott and Bowsher 1982): up to about one quarter.
    expect(sd(p)).toBeGreaterThan(200);
    expect(ratio).toBeGreaterThan(0.02);
    expect(ratio).toBeLessThan(0.3);
  });
});
