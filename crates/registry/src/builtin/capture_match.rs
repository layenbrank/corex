//! 模板图匹配（不依赖 OpenCV）。

use corex_core::ActionError;
use image::{GrayImage, Luma};

const MAX_HAYSTACK_PIXELS: u64 = 8_000_000;

/// 在 `haystack` 中搜索 `needle`（可限定区域），返回最佳匹配。
///
/// 每扫完一行调一次 `on_row(已扫行数, 总行数)`：匹配是 O(行 × 列 × 模板) 的纯算术，
/// 大图上耗得住时间，进度就只存在于这里。
pub fn find_template(
    haystack: &GrayImage,
    needle: &GrayImage,
    region: Option<(u32, u32, u32, u32)>,
    step: u32,
    threshold: f64,
    on_row: &mut dyn FnMut(u32, u32),
) -> Result<MatchResult, ActionError> {
    let (hw, hh) = haystack.dimensions();
    let (nw, nh) = needle.dimensions();
    if nw == 0 || nh == 0 {
        return Err(ActionError::InvalidParams("needle 尺寸无效".into()));
    }
    if (hw as u64) * (hh as u64) > MAX_HAYSTACK_PIXELS {
        return Err(ActionError::execution(format!(
            "haystack 超过 {MAX_HAYSTACK_PIXELS} 像素上限"
        )));
    }
    let (rx, ry, rw, rh) = region.unwrap_or((0, 0, hw, hh));
    let x0 = rx.min(hw.saturating_sub(1));
    let y0 = ry.min(hh.saturating_sub(1));
    let x1 = (rx.saturating_add(rw)).min(hw);
    let y1 = (ry.saturating_add(rh)).min(hh);
    if x1.saturating_sub(x0) < nw || y1.saturating_sub(y0) < nh {
        return Ok(MatchResult {
            found: false,
            score: 0.0,
            x: 0,
            y: 0,
            width: nw,
            height: nh,
        });
    }

    let step = step.max(1);
    let mut best = MatchResult {
        found: false,
        score: f64::NEG_INFINITY,
        x: 0,
        y: 0,
        width: nw,
        height: nh,
    };

    // 行数先算死：`y` 从 `y0` 起步、每行跨 `step`，能站住的行数是闭式解。
    let rows = (y1 - nh - y0) / step + 1;
    let mut scanned = 0u32;
    let mut y = y0;
    while y + nh <= y1 {
        let mut x = x0;
        while x + nw <= x1 {
            let score = ncc_at(haystack, needle, x, y);
            if score > best.score {
                best.score = score;
                best.x = x;
                best.y = y;
            }
            x += step;
        }
        scanned += 1;
        on_row(scanned, rows);
        y += step;
    }

    best.found = best.score >= threshold;
    if !best.found && best.score == f64::NEG_INFINITY {
        best.score = 0.0;
    }
    Ok(best)
}

fn ncc_at(hay: &GrayImage, needle: &GrayImage, ox: u32, oy: u32) -> f64 {
    let (nw, nh) = needle.dimensions();
    let n = (nw * nh) as f64;
    if n == 0.0 {
        return 0.0;
    }
    let mut sum_h = 0.0;
    let mut sum_n = 0.0;
    let mut sum_hh = 0.0;
    let mut sum_nn = 0.0;
    let mut sum_hn = 0.0;
    for j in 0..nh {
        for i in 0..nw {
            let hv = hay.get_pixel(ox + i, oy + j).0[0] as f64;
            let nv = needle.get_pixel(i, j).0[0] as f64;
            sum_h += hv;
            sum_n += nv;
            sum_hh += hv * hv;
            sum_nn += nv * nv;
            sum_hn += hv * nv;
        }
    }
    let mean_h = sum_h / n;
    let mean_n = sum_n / n;
    let var_h = sum_hh - n * mean_h * mean_h;
    let var_n = sum_nn - n * mean_n * mean_n;
    let cov = sum_hn - n * mean_h * mean_n;
    let denom = (var_h * var_n).sqrt();
    if denom < 1e-9 {
        return 0.0;
    }
    (cov / denom).clamp(-1.0, 1.0)
}

#[derive(Debug, Clone)]
pub struct MatchResult {
    pub found: bool,
    pub score: f64,
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

pub fn to_gray(img: image::DynamicImage) -> GrayImage {
    img.to_luma8()
}

/// 两帧灰度图的平均绝对像素差（0–255）。尺寸不同视为完全变化。
pub fn mean_abs_diff(a: &GrayImage, b: &GrayImage) -> f64 {
    if a.dimensions() != b.dimensions() {
        return 255.0;
    }
    let n = a.pixels().len();
    if n == 0 {
        return 0.0;
    }
    let mut sum = 0u64;
    for (pa, pb) in a.pixels().zip(b.pixels()) {
        sum += pa.0[0].abs_diff(pb.0[0]) as u64;
    }
    sum as f64 / n as f64
}

#[allow(dead_code)]
fn _use_luma(_: Luma<u8>) {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identical_frames_have_zero_diff() {
        let img = GrayImage::from_pixel(8, 8, Luma([40]));
        assert_eq!(mean_abs_diff(&img, &img), 0.0);
    }

    #[test]
    fn mismatched_size_is_max_diff() {
        let a = GrayImage::from_pixel(4, 4, Luma([0]));
        let b = GrayImage::from_pixel(5, 4, Luma([0]));
        assert_eq!(mean_abs_diff(&a, &b), 255.0);
    }
}
