// The ad's own music and sounds, made here from nothing: no samples, nothing licensed. 120 a minute, timed to the cuts in src/Ad.tsx.
import { writeFileSync } from 'node:fs';
const R = 48000, D = 30, N = R * D, L = new Float32Array(N), M = new Float32Array(N), B = 0.5, tau = Math.PI * 2; let seed = 7; const rnd = () => { seed = (seed * 1664525 + 1013904223) >>> 0; return seed / 2147483648 - 1; };
const hz = (m) => 440 * 2 ** ((m - 69) / 12);
const put = (at, dur, fn, g = 1, pan = 0) => { const a = Math.round(at * R), n = Math.round(dur * R), l = g * Math.sqrt((1 - pan) / 2) * 1.41, r = g * Math.sqrt((1 + pan) / 2) * 1.41; for (let i = 0; i < n && a + i < N; i++) { if (a + i < 0) continue; const v = fn(i / R, i); L[a + i] += v * l; M[a + i] += v * r; } };
const low = (fc) => { let y = 0, z = 0; const k = 1 - Math.exp(-tau * fc / R); return (x) => { y += k * (x - y); z += k * (y - z); return z; }; };
const lowTo = () => { let y = 0, z = 0; return (x, fc) => { const k = 1 - Math.exp(-tau * fc / R); y += k * (x - y); z += k * (y - z); return z; }; };
const noise = (at, dur, env, fc, g, pan = 0, high = 0) => { const f = low(fc), h = low(high || 1); put(at, dur, (t) => { const x = f(rnd()); return (high ? x - h(x) : x) * env(t); }, g, pan); };
const kick = (at, g = 0.85) => put(at, 0.42, (t) => Math.tanh(1.7 * Math.sin(tau * (47 * t + 3.9 * (1 - Math.exp(-t * 30))))) * Math.exp(-t * 7.5), g);
const snap = (at, g = 0.3) => noise(at, 0.22, (t) => Math.exp(-t * 26) + 0.5 * Math.exp(-Math.abs(t - 0.014) * 400), 7000, g * 2.2, 0.08, 1200);
const hat = (at, g, pan) => noise(at, 0.07, (t) => Math.exp(-t * 75), 16000, g, pan, 7500);
const key = (at, g = 0.3) => { const p = rnd() * 0.5, q = 1 + rnd() * 0.12; put(at, 0.05, (t) => (Math.sin(tau * 1700 * q * t) * Math.exp(-t * 190) * 0.5 + Math.sin(tau * 260 * q * t) * Math.exp(-t * 110)), g, p); noise(at, 0.03, (t) => Math.exp(-t * 220), 6000, g * 1.4, p, 1500); };
const boom = (at, g = 0.8) => { put(at, 1.8, (t) => Math.sin(tau * (38 * t + 6 * (1 - Math.exp(-t * 14)))) * Math.exp(-t * 2.4), g); noise(at, 0.9, (t) => Math.exp(-t * 6), 1500, g * 0.9); };
const whoosh = (at, g = 0.5, d = 0.5) => { const f = lowTo(); put(at - d, d + 0.25, (t) => { const e = t < d ? (t / d) ** 2.4 : Math.exp(-(t - d) * 16); return f(rnd(), 400 + 5000 * Math.min(1, t / d) ** 2) * e; }, g * 1.6); };
const ding = (at, m, g = 0.2) => { for (const [k, a, d] of [[1, 1, 5], [2.01, 0.35, 8], [3.98, 0.15, 13]]) put(at, 1.4, (t) => Math.sin(tau * hz(m) * k * t) * Math.exp(-t * d) * a, g); };
const chords = [[45, 60, 64, 67, 71], [41, 60, 64, 65, 69], [48, 59, 62, 64, 67], [43, 59, 62, 66, 69]]; // Am9, Fmaj7, Cmaj9, Gmaj9
const fr = (f) => f / 30, drop = fr(75), quiet = [[fr(540), fr(600)]];
// the typing, then the drop
for (let i = 0; i < 22; i++) key(fr(6 + i * 2.55) + rnd() * 0.012, 0.26 + rnd() * 0.05); key(fr(72), 0.6); whoosh(drop, 0.4, 1.1); boom(drop, 0.8);
// soft chords all the way, brighter after the drop
for (let b = 0; b * 2 + 0.5 < D; b++) { const at = b === 0 ? 0 : (b - 1) * 2 + 0.5 + 2, len = b === 0 ? 2.5 : 2, ch = chords[(b + 3) % 4]; if (at >= 29) break; for (const m of ch.slice(1)) for (const [dt, pan] of [[-0.06, -0.6], [0.05, 0.6]]) { const f = low(at < drop ? 500 : 1500), w = hz(m + dt), ph = rnd(); put(at, len + 0.5, (t) => { const s = 2 * ((w * t + ph + 1) % 1) - 1; return f(s) * Math.min(1, t / 0.25) * Math.min(1, Math.max(0, len + 0.5 - t) / 0.5); }, at < drop ? 0.025 : 0.05, pan); } }
// the groove from the drop to the end card, lighter while the phone comes up
const calm = (t) => quiet.some(([a, z]) => t >= a - 0.01 && t < z - 0.01);
for (let s = 0; drop + s * 0.125 < fr(780) - 0.01; s++) { const at = drop + s * 0.125, ch = chords[Math.floor(s / 16) % 4], c = calm(at), k = s % 16;
  if (!c && k % 4 === 0) kick(at); if (!c && (k === 4 || k === 12)) snap(at); if (k % 2) hat(at + 0.008, c ? 0.12 : 0.24 + (k % 4 === 3 ? 0.08 : 0), 0.35);
  if (!c && [2, 3, 6, 10, 11, 14].includes(k)) { const f = low(340), w = hz(ch[0] - 12 + (k === 11 ? 12 : 0)); put(at, 0.22, (t) => Math.tanh(3 * f(2 * ((w * t) % 1) - 1)) * Math.min(1, t * 300) * Math.exp(-t * 7), 0.32); }
  if ([0, 3, 6, 8, 11, 14].includes(k)) { const m = ch[1 + (s * 3) % 4] + 12, pluck = (t) => { const w = tau * hz(m) * t; return Math.sin(w + 1.6 * Math.sin(2 * w) * Math.exp(-t * 18)) * Math.exp(-t * 9); }; put(at, 0.6, pluck, 0.13, -0.25); put(at + 0.375, 0.6, pluck, 0.05, 0.6); put(at + 0.75, 0.6, pluck, 0.022, -0.6); } }
// what happens on screen
key(fr(188), 0.75); ding(fr(191), 76, 0.12); whoosh(fr(285), 0.35); boom(fr(285), 0.3); whoosh(fr(405), 0.35); boom(fr(405), 0.3); key(fr(466), 0.75); whoosh(fr(540), 0.45); key(fr(604), 0.75); ding(fr(606), 79, 0.16); ding(fr(609), 83, 0.12); boom(fr(600), 0.35); whoosh(fr(690), 0.5); boom(fr(690), 0.45); for (let i = 0; i < 8; i++) key(fr(701 + i * 4), 0.22);
whoosh(fr(780), 0.6, 0.9); boom(fr(780), 0.95); [57, 64, 69, 71, 76].forEach((m, i) => ding(fr(780) + i * 0.0625, m + 12, 0.11)); ding(fr(824), 88, 0.08);
// one level for everything: even it out, keep the peaks under -1 dB, and end clean
let pk = 0; for (let i = 0; i < N; i++) { const e = Math.min(1, (N - i) / (R * 1.3)); L[i] = Math.tanh(L[i] * 1.05) * e; M[i] = Math.tanh(M[i] * 1.05) * e; pk = Math.max(pk, Math.abs(L[i]), Math.abs(M[i])); }
const buf = Buffer.alloc(44 + N * 4); buf.write('RIFF', 0); buf.writeUInt32LE(36 + N * 4, 4); buf.write('WAVEfmt ', 8); buf.writeUInt32LE(16, 16); buf.writeUInt16LE(1, 20); buf.writeUInt16LE(2, 22); buf.writeUInt32LE(R, 24); buf.writeUInt32LE(R * 4, 28); buf.writeUInt16LE(4, 32); buf.writeUInt16LE(16, 34); buf.write('data', 36); buf.writeUInt32LE(N * 4, 40);
const g = 0.72 / pk; for (let i = 0; i < N; i++) { buf.writeInt16LE(Math.round(L[i] * g * 32767), 44 + i * 4); buf.writeInt16LE(Math.round(M[i] * g * 32767), 46 + i * 4); }
writeFileSync('sound.wav', buf); const rms = []; for (let s = 0; s < D; s++) { let e = 0; for (let i = s * R; i < (s + 1) * R; i++) e += (L[i] * g) ** 2; rms.push((10 * Math.log10(e / R + 1e-12)).toFixed(0)); } console.log('level each second:', rms.join(' '));
