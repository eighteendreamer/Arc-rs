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
