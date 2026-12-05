# Third-Party Notices

This repository contains code ported from or built on the following open-source projects:

## Arc (`arc-library`)
- **Copyright**: © 2026 Elia Kuratli
- **License**: MIT
- **Homepage**: https://uiarc.dev
- **Repository**: https://github.com/kuratlielia/arc-library
- **Usage**: Design tokens (`foundation.css`, `motion-tokens.ts`), component interaction design, visual styling, and motion choreography ported to Rust + GPUI Kit.

## Motion (`motion` / `motion-dom` / `motion-utils`)
- **License**: MIT
- **Usage**: Reference mathematical formulas for spring physics (`visualDuration`/`bounce` conversion, analytical spring solver), inertia decay, and cubic-bezier easing.

## GPUI Kit (`gpui-kit`)
- **Copyright**: Longbridge / GPUI Kit Contributors
- **License**: Apache-2.0
- **Repository**: https://github.com/longbridge/gpui-kit
- **Usage**: Native desktop UI framework (`gpui-kit = "=0.11.0"`), base motion primitives, accessibility, and Lucide icon assets.

## GPUI (`gpui-pre` snapshot 0.3.14)
- **Copyright**: Nathan Sobo / Zed Industries and contributors
- **License**: Apache-2.0 (retained in `vendor/gpui-pre/LICENSE-APACHE`)
- **Repository**: https://github.com/zed-industries/zed
- **Usage**: Vendored default engine with Arc-rs extensions for native raw alpha-mask atlas upload, transformed glyph painting, and off-thread grayscale line rasterization. Upstream renderer/shader formats are retained. The workspace Cargo patch must also be applied by downstream hosts until the extension is upstreamed.

## gpui-flow
- **Copyright**: © 2026 Adib
- **License**: MIT
- **Repository**: https://github.com/pacifio/gpui-flow
- **Usage**: Edge geometry in `crates/arc-flow-core/src/edge_path.rs` (bezier control points, smooth-step orthogonal routing), graph query API shape, connection rules.

## xyflow (React Flow)
- **License**: MIT
- **Repository**: https://github.com/xyflow/xyflow
- **Usage**: Original `getBezierPath` / `getSmoothStepPath` algorithms, via gpui-flow.

## ferrum-flow
- **Copyright**: 2026 tu6ge
- **License**: Apache-2.0
- **Repository**: https://github.com/tu6ge/ferrum-flow
- **Usage**: Design reference only (no code copied): typed ports and port scopes, nested nodes, reversible graph operations, validation error codes.

## React Bits (`StrokeText` / `FoldText` / `FolderFloat` / `ElasticSlider` / `AccordionGallery` / `OptionWheel` / `ReflectiveCard` / `BranchedMenu` / `SwipeRow` / `LatticeLoader` / `Commit` / `SlideCommit`)
- **Copyright**: © David Haz (DavidHDev)
- **License**: MIT + Commons Clause (see https://github.com/DavidHDev/react-bits/blob/main/LICENSE.md)
- **Repository**: https://github.com/DavidHDev/react-bits
- **Usage**: Timing choreography and prop surface of `StrokeText` re-implemented in Rust + GPUI (`crates/arc-ui/src/text/stroke_text.rs`): per-glyph outline draw, staggered fade/wipe fill, dashed and dotted outlines, hover redraw, shadow offset. `FoldText` (`crates/arc-ui/src/text/fold_text.rs`): per-panel hinge fold, blinds slats, flip, cascade origins, loop refold and pointer refold, re-implemented as per-vertex perspective projection over real glyph outlines. `FolderFloat` (`crates/arc-ui/src/overlay/folder_float.rs`): folder/paper/flap layering, staggered label layout, hover/click selection and drag-to-throw choreography re-implemented using per-vertex paths and the existing `arc-physics3d` engine. `ElasticSlider` (`crates/arc-ui/src/inputs/music_player.rs`): independent React Bits slider with source sigmoid overscroll, three shared-engine spring channels, thickness activation, ticks, bidirectional fill, keyboard and wheel interaction. This is separate from the Arc ElasticSlider. Icons use the project's existing icon assets rather than Hugeicons. `AccordionGallery` (`crates/arc-ui/src/data/accordion_gallery.rs`): proportional image panels, perspective texture-strip approximation, grayscale/parallax and caption choreography ported to Rust with shared arc-motion duration tweens. Gallery demo photographs were downloaded from the five user-provided Picsum URLs (ids 1015, 1018, 1039, 1043, 1044) into `apps/arc-gallery/assets/accordion-gallery/` for offline display; these photographs are not covered by the React Bits code license. `OptionWheel` (`crates/arc-ui/src/inputs/option_wheel.rs`): circular option geometry, mirrored anchoring, exponential smoothing, pointer/wheel/keyboard selection and optional throttled tick audio re-implemented natively; SVG text uses system fonts and Gaussian blur. The Gallery's soft tick is synthesized locally, not copied from external sound assets. `ReflectiveCard` (`crates/arc-ui/src/data/reflective_card.rs`, `crates/arc-graphics3d/src/reflective.rs` and `reflective.wgsl`): native WGSL adaptation of the supplied metal plate shader, gradient-noise warp, grain, softbox illumination, bevel and glare, with inverse-ray perspective composition of an SVG content layer. Capture uses an optional host-provided RGBA frame or external local FFmpeg decoding; no built-in camera capture. Icons are original simplified badge/fingerprint drawings, not Hugeicons assets. Gaussian capture filtering uses a bounded 9×9 GPU kernel, not the original adaptive multi-pass capture chain. FFmpeg is optional, externally installed/configured and not distributed by this project; users must comply with the license of their selected binary. `BranchedMenu` (`crates/arc-ui/src/data/branched_menu.rs`): independent two-level disclosure navigation, quarter-circle branch geometry, arc-length active-path drawing and rail marker choreography ported with the shared cubic-bezier duration engine. Uses existing native icon assets rather than Hugeicons; does not replace TreeView or the Gallery sidebar. No JavaScript, matter-js, GSAP, or React runtime is included.
- **SwipeRow** (`crates/arc-ui/src/actions/swipe_row.rs`): user-supplied React Bits source re-implemented as a standalone native row with mirrored action drawers, invertible rubber-band mapping, duration-defined springs, full-swipe cover/landing, keyboard input and delayed collapse callbacks. Icons use existing Lucide assets, not Hugeicons. Haptic feedback is a host callback only; no device access or mobile platform runtime is added.
- **LatticeLoader** (`crates/arc-ui/src/feedback/lattice_loader.rs`): user-supplied React Bits source re-implemented as a status row with per-cell keyframe sampling on the shared MotionClock, source pattern tables (holes, loop, scale, lit fractions), stopwatch freeze on done/error, and concentric-quad glow approximation of CSS box-shadow (no Gaussian halo). Status verbs switch without text blur (inactive verbs are not rendered); the accessible name carries the spoken timer.
- **Commit** (`crates/arc-ui/src/data/commit.rs`): user-supplied React Bits change-summary card re-implemented as folder-grouped file rows with internal fold state (or controlled expansion), automatic addition/deletion totals, chevron rotation sampled at render time over the shared MotionClock and a 150ms content fade in place of the source grid-rows transition. Open diff is a host callback; file-type icon tones reuse the TreeView mapping table, not Hugeicons.
- **SlideCommit** (`crates/arc-ui/src/inputs/slide_commit.rs`): user-supplied React Bits slide-to-confirm pill re-implemented as a native gesture capsule: pointer/touch drag with 10px intent slop, spring-home return driven by the source `speed`/`returnBounce` physics (stiffness 260–900, mass 0.9), React squash formula on negative overshoot, pending spinner painted as a polyline arc (1 rev/s; breathing opacity under reduced motion), success unfurl via anchor clip emulation with landing-dip keyframes, and a 450ms seven-keyframe error shake. `onConfirm` promise semantics map to a synchronous `SlideCommitConfirm` enum (`Ok`/`Err`/`PendingOk`/`PendingErr`); keyboard `End`/arrow stepping, slider semantics and the `holdMs`/`minPendingMs` timers are preserved. The 1.03 hover swell is omitted; icons use existing native assets (ArrowRight/Check), not Hugeicons; vertical touch scrolling passes through to the host list.
- **Folder** (`crates/arc-ui/src/data/folder.rs`): user-supplied React Bits source adapted as an independent native collection with flap/book covers, spread/stack/row layouts, six document/photo entries, controlled opening, hover peek, pointer tilt, drag-out/drop-back and zoom. Cover, page and glyph vertices use the source column-major perspective convention; motion uses the shared arc-motion solver. Native limitations: glass uses translucent frost tint and edge highlights rather than WebGL backdrop blur/refraction/chromatic dispersion; images use 8x12 projected tiles; arbitrary React children/content are supplied as host-rendered ImageSource. Gallery options live below the fixed preview, not inside it.
- **Note**: The Commons Clause forbids selling the software (or services whose value derives substantially from it). Distributing `arc-ui` free of charge, including via crates.io, is compatible; offering the component itself as a paid product is not.

## rodio / cpal / Symphonia / hound
- **License**: rodio and cpal: Apache-2.0; Symphonia: MPL-2.0; hound: Apache-2.0.
- **Repositories**: https://github.com/RustAudio/rodio, https://github.com/RustAudio/cpal, https://github.com/pdeljanov/Symphonia, https://github.com/ruuda/hound
- **Usage**: Optional user-enabled native WAV/MP3 tick playback for OptionWheel; local synthetic soft tick is generated by Arc-rs. Audio device access is lazy and playback failures remain non-fatal.

## fontdb
- **License**: MIT
- **Repository**: https://github.com/RazrFalcon/fontdb
- **Usage**: System font enumeration and face lookup for real glyph outlines (`crates/arc-ui/src/text/glyph_outline.rs`, shared by `stroke-text` and `fold-text`).

## ttf-parser
- **License**: MIT OR Apache-2.0
- **Repository**: https://github.com/harfbuzz/ttf-parser
- **Usage**: TrueType/OpenType outline extraction for `stroke-text` and `fold-text`.
