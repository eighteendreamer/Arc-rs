//! 原生文字蒙版及固定高斯层级。准备工作离开绘制线程，运动仅改变纹理变换和混合。
use gpui_kit::{AlphaMask, DevicePixels, Pixels, ShapedLine, TextSystem, px, size};

/// 固定层级使缓存数量与动画帧数、选中状态无关。
pub const BLUR_LEVELS: [f32; 7] = [0.0, 1.0, 2.0, 4.0, 8.0, 16.0, 32.0];

#[derive(Clone)]
pub struct MaskLayer {
    pub mask: AlphaMask,
    pub padding: f32,
    pub scale: f32,
}

/// 两个相邻层级连续交叉淡入，是高斯模糊的近似，不是实时 GPU 卷积。
pub fn mask_blend(blur: f32) -> (usize, usize, f32) {
    let blur = if blur.is_finite() {
        blur.clamp(0.0, 32.0)
    } else {
        0.0
    };
    let hi = BLUR_LEVELS
        .iter()
        .position(|level| *level >= blur)
        .unwrap_or(6);
    let lo = hi.saturating_sub(1);
    let t = if hi == lo {
        0.0
    } else {
        (blur - BLUR_LEVELS[lo]) / (BLUR_LEVELS[hi] - BLUR_LEVELS[lo])
    };
    (lo, hi, t)
}

/// 平台原生字体塑形结果直接生成 alpha，完全不经过 SVG/PNG。
pub fn native_mask_pyramid(
    system: &TextSystem,
    line: &ShapedLine,
    line_height: Pixels,
    scale: f32,
) -> Result<Vec<MaskLayer>, String> {
    let source = system
        .rasterize_line_alpha(line, line_height, px(2.0), scale)
        .map_err(|e| e.to_string())?;
    mask_pyramid(source, scale)
}

/// 对已有覆盖图生成层级，亦可用于非文字的原生单色材质。
pub fn mask_pyramid(source: AlphaMask, scale: f32) -> Result<Vec<MaskLayer>, String> {
    if !scale.is_finite() || scale <= 0.0 {
        return Err("蒙版倍率无效".into());
    }
    let sw = source.size().width.0 as usize;
    let sh = source.size().height.0 as usize;
    let mut layers = Vec::new();
    for blur in BLUR_LEVELS {
        if blur == 0.0 {
            layers.push(MaskLayer {
                mask: source.clone(),
                padding: 2.0,
                scale,
            });
            continue;
        }
        let margin = (blur * 3.0 * scale).ceil() as usize;
        let w = sw + margin * 2;
        let h = sh + margin * 2;
        if w.checked_mul(h).is_none_or(|n| n > 16_777_216) {
            return Err("文字蒙版尺寸过大".into());
        }
        let mut pixels = vec![0.0; w * h];
        for y in 0..sh {
            for x in 0..sw {
                pixels[(y + margin) * w + x + margin] = source.bytes()[y * sw + x] as f32;
            }
        }
        // 三次箱式卷积逼近 Gaussian，滑动窗口复杂度与半径无关。
        let sigma = blur * scale;
        let ideal = (4.0 * sigma * sigma + 1.0).sqrt();
        let mut lower = ideal.floor() as usize;
        if lower.is_multiple_of(2) {
            lower = lower.saturating_sub(1);
        }
        lower = lower.max(1);
        let l = lower as f32;
        let small = ((12.0 * sigma * sigma - 3.0 * l * l - 12.0 * l - 9.0) / (-4.0 * l - 4.0))
            .round()
            .clamp(0.0, 3.0) as usize;
        let mut temp = vec![0.0; pixels.len()];
        for pass in 0..3 {
            let radius = (if pass < small { lower } else { lower + 2 }) / 2;
            box_blur(&pixels, &mut temp, w, h, radius, false);
            box_blur(&temp, &mut pixels, w, h, radius, true);
        }
        let bytes = pixels
            .into_iter()
            .map(|v| v.round().clamp(0.0, 255.0) as u8)
            .collect::<Vec<_>>();
        let mask = AlphaMask::new(
            size(DevicePixels(w as i32), DevicePixels(h as i32)),
            bytes.into(),
        )
        .map_err(|e| e.to_string())?;
        layers.push(MaskLayer {
            mask,
            padding: 2.0 + margin as f32 / scale,
            scale,
        });
    }
    Ok(layers)
}

fn box_blur(src: &[f32], dest: &mut [f32], w: usize, h: usize, radius: usize, vertical: bool) {
    let (lines, length, step) = if vertical { (w, h, w) } else { (h, w, 1) };
    for line in 0..lines {
        let base = if vertical { line } else { line * w };
        let mut sum: f32 = (0..=radius.min(length - 1))
            .map(|i| src[base + i * step])
            .sum();
        for i in 0..length {
            dest[base + i * step] = sum / (radius * 2 + 1) as f32;
            if i >= radius {
                sum -= src[base + (i - radius) * step];
            }
            if i + radius + 1 < length {
                sum += src[base + (i + radius + 1) * step];
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mask_pyramid_preserves_alpha_and_spreads_coverage() {
        let mut bytes = vec![0u8; 32 * 24];
        for y in 8..16 {
            for x in 8..24 {
                bytes[y * 32 + x] = 255;
            }
        }
        let mask = AlphaMask::new(size(DevicePixels(32), DevicePixels(24)), bytes.into()).unwrap();
        let layers = mask_pyramid(mask, 1.0).unwrap();
        let sharp = layers[0].mask.bytes().iter().filter(|a| **a > 0).count();
        assert_eq!(sharp, 128);
        assert!(layers[3].mask.bytes().iter().filter(|a| **a > 0).count() > sharp);
        assert!(layers[3].mask.bytes().iter().any(|a| *a > 0 && *a < 255));
        for layer in layers {
            let sum: u64 = layer.mask.bytes().iter().map(|a| *a as u64).sum();
            assert!((sum as f64 / (128.0 * 255.0) - 1.0).abs() < 0.12);
        }
    }

    #[test]
    fn mask_blending_is_continuous_and_bounded() {
        for (i, value) in BLUR_LEVELS.iter().enumerate() {
            let (lo, hi, t) = mask_blend(*value);
            assert!((BLUR_LEVELS[lo] * (1.0 - t) + BLUR_LEVELS[hi] * t - value).abs() < 1e-5);
            assert!(lo <= i && hi >= i);
        }
        assert_eq!(mask_blend(f32::NAN), (0, 0, 0.0));
        let src = vec![0.0, 0.0, 255.0, 0.0, 0.0];
        let mut dest = vec![0.0; 5];
        box_blur(&src, &mut dest, 5, 1, 1, false);
        assert_eq!(dest, vec![0.0, 85.0, 85.0, 85.0, 0.0]);
    }
}
