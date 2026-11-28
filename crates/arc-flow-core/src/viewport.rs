//! 视口：世界坐标 ↔ 画布局部屏幕坐标、以锚点缩放、适配视图（纯数学，可无窗口测试）。

use crate::geometry::{Rect, Size2, Vec2};
use serde::{Deserialize, Serialize};

pub const DEFAULT_MIN_ZOOM: f32 = 0.1;
pub const DEFAULT_MAX_ZOOM: f32 = 4.0;

/// `screen = world * zoom + offset`；屏幕坐标以画布左上角为原点。
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Viewport {
    pub offset: Vec2,
    pub zoom: f32,
    pub min_zoom: f32,
    pub max_zoom: f32,
}

impl Default for Viewport {
    fn default() -> Self {
        Self {
            offset: Vec2::ZERO,
            zoom: 1.0,
            min_zoom: DEFAULT_MIN_ZOOM,
            max_zoom: DEFAULT_MAX_ZOOM,
        }
    }
}

impl Viewport {
    pub fn world_to_screen(&self, p: Vec2) -> Vec2 {
        p.scale(self.zoom).plus(self.offset)
    }

    pub fn screen_to_world(&self, p: Vec2) -> Vec2 {
        p.minus(self.offset).scale(1.0 / self.zoom)
    }

    pub fn world_rect_to_screen(&self, r: &Rect) -> Rect {
        Rect {
            min: self.world_to_screen(r.min),
            max: self.world_to_screen(r.max),
        }
    }

    /// 当前可见的世界区域（裁剪用）。
    pub fn visible_world_rect(&self, view: Size2) -> Rect {
        Rect {
            min: self.screen_to_world(Vec2::ZERO),
            max: self.screen_to_world(Vec2::new(view.w, view.h)),
        }
    }

    pub fn pan_by(&mut self, screen_delta: Vec2) {
        self.offset = self.offset.plus(screen_delta);
    }

    pub fn clamp_zoom(&self, z: f32) -> f32 {
        z.clamp(self.min_zoom, self.max_zoom)
    }

    /// 以屏幕锚点为中心缩放到 `zoom`，锚点下的世界坐标保持不动。
    pub fn zoom_to_at(&mut self, zoom: f32, anchor: Vec2) {
        let world = self.screen_to_world(anchor);
        self.zoom = self.clamp_zoom(zoom);
        self.offset = anchor.minus(world.scale(self.zoom));
    }

    /// 乘性缩放（滚轮 / 捏合）。
    pub fn zoom_by_at(&mut self, factor: f32, anchor: Vec2) {
        self.zoom_to_at(self.zoom * factor, anchor);
    }

    /// 让世界矩形完整落在视图内并居中；`padding` 为屏幕像素留白。最大不超过 1:1，避免小图被放大。
    pub fn fit(&mut self, world: &Rect, view: Size2, padding: f32) {
        let avail_w = (view.w - padding * 2.0).max(1.0);
        let avail_h = (view.h - padding * 2.0).max(1.0);
        let zx = avail_w / world.width().max(1.0);
        let zy = avail_h / world.height().max(1.0);
        self.zoom = self.clamp_zoom(zx.min(zy).min(1.0));
        let center = world.center();
        self.offset = Vec2::new(view.w / 2.0, view.h / 2.0).minus(center.scale(self.zoom));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_and_anchor_zoom() {
        let mut v = Viewport {
            offset: Vec2::new(30.0, -20.0),
            zoom: 1.5,
            ..Default::default()
        };
        let p = Vec2::new(12.0, 7.0);
        let back = v.screen_to_world(v.world_to_screen(p));
        assert!(back.distance(p) < 1e-4);
        let anchor = Vec2::new(200.0, 150.0);
        let world = v.screen_to_world(anchor);
        v.zoom_by_at(1.7, anchor);
        assert!(v.world_to_screen(world).distance(anchor) < 1e-3);
        v.zoom_by_at(100.0, anchor);
        assert_eq!(v.zoom, DEFAULT_MAX_ZOOM);
    }

    #[test]
    fn fit_centres_content() {
        let mut v = Viewport::default();
        let world = Rect::from_corners(Vec2::new(0.0, 0.0), Vec2::new(2000.0, 1000.0));
        v.fit(&world, Size2::new(1000.0, 600.0), 50.0);
        assert!((v.zoom - 0.45).abs() < 1e-5);
        let s = v.world_rect_to_screen(&world);
        assert!((s.center().x - 500.0).abs() < 1e-3 && (s.center().y - 300.0).abs() < 1e-3);
        let vis = v.visible_world_rect(Size2::new(1000.0, 600.0));
        assert!(vis.contains_rect(&world));
    }
}
