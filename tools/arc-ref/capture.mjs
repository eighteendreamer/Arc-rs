#!/usr/bin/env node
/**
 * Ported from Arc (MIT) © 2026 Elia Kuratli
 * Playwright reference capture script for Arc-rs (`arc-rust-plan.md` §3.3).
 *
 * Captures:
 *   1. Static screenshots (light / dark) -> out/<component>/<theme>_rest.png
 *   2. 16ms animation property curve (getBoundingClientRect + opacity) -> out/<component>/<theme>_curve.json
 */

import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const __dirname = path.dirname(fileURLToPath(import.meta.url));

function parseArgs(argv) {
  const args = { component: "switch", url: "", theme: "light", selector: "[role='switch']", durationMs: 600 };
  for (let i = 2; i < argv.length; i++) {
    const k = argv[i];
    const v = argv[i + 1];
    if (k === "--component" && v) { args.component = v; i++; }
    else if (k === "--url" && v) { args.url = v; i++; }
    else if (k === "--theme" && v) { args.theme = v; i++; }
    else if (k === "--selector" && v) { args.selector = v; i++; }
    else if (k === "--duration" && v) { args.durationMs = Number(v); i++; }
  }
  if (!args.url) {
    args.url = `https://uiarc.dev/components/${args.component}`;
  }
  return args;
}

async function main() {
  const args = parseArgs(process.argv);
  let playwright;
  try {
    playwright = await import("playwright");
  } catch {
    console.error("Playwright is not installed. Run `cd tools/arc-ref && npm install && npx playwright install chromium`.");
    process.exit(1);
  }

  const outDir = path.join(__dirname, "out", args.component);
  fs.mkdirSync(outDir, { recursive: true });

  const browser = await playwright.chromium.launch();
  const page = await browser.newPage({ viewport: { width: 1280, height: 800 }, deviceScaleFactor: 2 });
  await page.goto(args.url, { waitUntil: "networkidle" });

  await page.evaluate((theme) => {
    document.documentElement.setAttribute("data-theme", theme);
  }, args.theme);

  const locator = page.locator(args.selector).first();
  await locator.waitFor({ state: "visible", timeout: 10000 });
  await locator.screenshot({ path: path.join(outDir, `${args.theme}_rest.png`) });

  const samples = await page.evaluate(async ({ selector, durationMs }) => {
    const el = document.querySelector(selector);
    if (!el) return [];
    const frames = [];
    const start = performance.now();
    el.click();
    return await new Promise((resolve) => {
      function tick(now) {
        const rect = el.getBoundingClientRect();
        const style = getComputedStyle(el);
        frames.push({
          t_ms: Number((now - start).toFixed(2)),
          x: rect.x,
          y: rect.y,
          width: rect.width,
          height: rect.height,
          opacity: Number(style.opacity),
        });
        if (now - start >= durationMs) resolve(frames);
        else requestAnimationFrame(tick);
      }
      requestAnimationFrame(tick);
    });
  }, { selector: args.selector, durationMs: args.durationMs });

  await locator.screenshot({ path: path.join(outDir, `${args.theme}_active.png`) });
  fs.writeFileSync(
    path.join(outDir, `${args.theme}_curve.json`),
    JSON.stringify({ component: args.component, theme: args.theme, samples }, null, 2),
  );

  await browser.close();
  console.log(`Captured ${samples.length} frames to ${outDir}`);
}

main().catch((err) => {
  console.error(err);
  process.exit(1);
});
