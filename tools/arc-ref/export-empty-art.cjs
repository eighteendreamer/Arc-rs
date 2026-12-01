// 从本地 MIT 上游生成等点数几何，保留四场景 × idle/loading/done，不手绘近似图。
const fs = require("node:fs");
const path = require("node:path");
const root = path.resolve(__dirname, "../..");
const ts = require(path.join(root, "Arc源码/arc-library/node_modules/typescript"));
const source = fs.readFileSync(path.join(root, "Arc源码/arc-library/registry/blocks/empty-states/empty-states-art.ts"), "utf8");
const code = ts.transpileModule(source, { compilerOptions: { module: ts.ModuleKind.CommonJS } }).outputText;
const mod = { exports: {} };
new Function("exports", "module", code)(mod.exports, mod);
let output = "// Ported from Arc (MIT) © 2026 Elia Kuratli\n// 自动生成：node tools/arc-ref/export-empty-art.cjs；来源 empty-states-art.ts。\nuse super::ArtPrim;\n";
// 320px 画布保留万分之一像素，避免超过 f32 的有效十进制位数。
const num = x => { const n = Math.round(x * 10000) / 10000; return Number.isInteger(n) ? n + ".0" : String(n); };
for (const [scene, frames] of Object.entries(mod.exports.FRAMES)) {
  for (const [phase, frame] of Object.entries(frames)) {
    output += `pub(super) const ${scene.toUpperCase()}_${phase.toUpperCase()}: &[ArtPrim] = &[\n`;
    for (const p of frame.prims) {
      output += `    ArtPrim { kind: "${p.kind}", tone: "${p.tone}", geo: &[${p.geo.map(num).join(", ")}], fx: [${p.fx.map(num).join(", ")}] },\n`;
    }
    output += "];\n";
  }
}
fs.writeFileSync(path.join(root, "crates/arc-ui/src/blocks/empty_art_frames.rs"), output);
console.log("Exported upstream 12 frames × 10 primitives");
