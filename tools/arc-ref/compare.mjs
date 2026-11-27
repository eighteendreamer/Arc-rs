#!/usr/bin/env node
/**
 * Ported from Arc (MIT) © 2026 Elia Kuratli
 * Curve (< 5%) and static screenshot pixel-diff (< 2%) verification tool (`arc-rust-plan.md` §3.3).
 */

import fs from "node:fs";
import path from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const CURVE_THRESHOLD_PCT = 5.0;
const PIXEL_THRESHOLD_PCT = 2.0;

function sampleCurveAt(samples, tMs) {
  if (!samples.length) return null;
  if (tMs <= samples[0].t_ms || samples.length === 1) return samples[0].value;
  for (let i = 0; i < samples.length - 1; i++) {
    const a = samples[i];
    const b = samples[i + 1];
    if (tMs <= b.t_ms) {
      const dt = Math.max(b.t_ms - a.t_ms, 1e-9);
      const frac = Math.min(1, Math.max(0, (tMs - a.t_ms) / dt));
      return a.value + (b.value - a.value) * frac;
    }
  }
  return samples[samples.length - 1].value;
}

function compareCurves(actualPath, expectedPath) {
  const actual = JSON.parse(fs.readFileSync(actualPath, "utf8"));
  const expected = JSON.parse(fs.readFileSync(expectedPath, "utf8"));
  const vals = expected.samples.map((s) => s.value);
  const span = Math.max(Math.abs(Math.max(...vals) - Math.min(...vals)), 1.0);
  let maxErrPct = 0;
  for (const ref of expected.samples) {
    const v = sampleCurveAt(actual.samples, ref.t_ms);
    if (v === null) continue;
    const pct = (Math.abs(v - ref.value) / span) * 100;
    if (pct > maxErrPct) maxErrPct = pct;
  }
  const pass = maxErrPct < CURVE_THRESHOLD_PCT;
  console.log(
    JSON.stringify({
      kind: "curve",
      component: actual.component ?? expected.component,
      property: actual.property ?? expected.property,
      maxErrorPct: Number(maxErrPct.toFixed(4)),
      thresholdPct: CURVE_THRESHOLD_PCT,
      pass,
    }),
  );
  if (!pass) process.exit(1);
}

async function compareImages(actualPath, expectedPath) {
  let PNG;
  try {
    ({ PNG } = await import("pngjs"));
  } catch {
    console.error("pngjs is required for pixel diffing. Run `cd tools/arc-ref && npm install`.");
    process.exit(1);
  }
  const imgA = PNG.sync.read(fs.readFileSync(actualPath));
  const imgB = PNG.sync.read(fs.readFileSync(expectedPath));
  if (imgA.width !== imgB.width || imgA.height !== imgB.height) {
    console.error(`Dimension mismatch: ${imgA.width}x${imgA.height} vs ${imgB.width}x${imgB.height}`);
    process.exit(1);
  }
  const total = imgA.width * imgA.height;
  let diffPixels = 0;
  for (let i = 0; i < imgA.data.length; i += 4) {
    const dr = Math.abs(imgA.data[i] - imgB.data[i]);
    const dg = Math.abs(imgA.data[i + 1] - imgB.data[i + 1]);
    const db = Math.abs(imgA.data[i + 2] - imgB.data[i + 2]);
    const da = Math.abs(imgA.data[i + 3] - imgB.data[i + 3]);
    // Tolerance of 8/255 absorbs minor subpixel font AA differences across platforms
    if (Math.max(dr, dg, db, da) > 8) diffPixels++;
  }
  const diffPct = (diffPixels / total) * 100;
  const pass = diffPct < PIXEL_THRESHOLD_PCT;
  console.log(
    JSON.stringify({
      kind: "pixel",
      diffPixels,
      totalPixels: total,
      diffPct: Number(diffPct.toFixed(4)),
      thresholdPct: PIXEL_THRESHOLD_PCT,
      pass,
    }),
  );
  if (!pass) process.exit(1);
}

async function verifyMotionReference() {
  const root = path.resolve(__dirname, "..", "..", "Arc源码", "arc-library", "node_modules");
  const springUrl = pathToFileURL(
    path.join(root, "motion-dom", "dist", "es", "animation", "generators", "spring.mjs"),
  ).href;
  const bezierUrl = pathToFileURL(
    path.join(root, "motion-utils", "dist", "es", "easing", "cubic-bezier.mjs"),
  ).href;
  const { spring } = await import(springUrl);
  const { cubicBezier } = await import(bezierUrl);

  const snappy = spring({ keyframes: [0, 18], visualDuration: 0.26, bounce: 0 });
  const glide = spring({ keyframes: [0, 18], visualDuration: 0.3, bounce: 0 });
  const enter = cubicBezier(0.16, 1, 0.3, 1);

  const report = {
    snappy_at_100ms: snappy.next(100).value,
    glide_at_100ms: glide.next(100).value,
    enter_at_0_5: enter(0.5),
  };
  console.log(JSON.stringify(report, null, 2));
}

async function main() {
  const argv = process.argv.slice(2);
  if (argv.includes("--verify-motion")) {
    await verifyMotionReference();
    return;
  }
  const get = (flag) => {
    const idx = argv.indexOf(flag);
    return idx >= 0 ? argv[idx + 1] : null;
  };
  const curveActual = get("--curve-actual");
  const curveExpected = get("--curve-expected");
  if (curveActual && curveExpected) {
    compareCurves(curveActual, curveExpected);
    return;
  }
  const imgActual = get("--img-actual");
  const imgExpected = get("--img-expected");
  if (imgActual && imgExpected) {
    await compareImages(imgActual, imgExpected);
    return;
  }
  console.error("Usage: node compare.mjs [--verify-motion | --curve-actual A --curve-expected B | --img-actual A --img-expected B]");
  process.exit(1);
}

main().catch((err) => {
  console.error(err);
  process.exit(1);
});
