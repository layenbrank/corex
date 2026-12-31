//! MCP 内联图像：缩放、PNG 编码，以及何时回传 ImageContent。

use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use base64::Engine;
use corex_core::Value;
use image::imageops::FilterType;
use rmcp::model::{CallToolResult, ContentBlock};
use serde_json::json;

const MAX_LONG_EDGE: u32 = 1280;

pub struct ScaledImage {
    pub data: String,
    pub mime_type: &'static str,
    pub original_width: u32,
    pub original_height: u32,
    pub width: u32,
    pub height: u32,
    pub scale: f64,
}

pub fn screenshot_path(value: &Value) -> Option<PathBuf> {
    match value {
        Value::File(p) => Some(p.clone()),
        Value::Str(s) if looks_like_image(s) => Some(PathBuf::from(s)),
        Value::Map(m) => m
            .get("path")
            .and_then(|v| v.as_str())
            .filter(|s| looks_like_image(s))
            .map(PathBuf::from),
        _ => None,
    }
}

fn looks_like_image(s: &str) -> bool {
    let lower = s.to_ascii_lowercase();
    lower.ends_with(".png") || lower.ends_with(".jpg") || lower.ends_with(".jpeg")
}

pub fn wants_observe(action_id: &str, params: &Value) -> bool {
    if action_id == "capture.screenshot" {
        return true;
    }
    let observe = params
        .as_map()
        .and_then(|m| m.get("observe"))
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    observe && (action_id.starts_with("ui.") || action_id.starts_with("capture."))
}

pub fn is_ui_failure(action_id: &str) -> bool {
    action_id.starts_with("ui.") || action_id.starts_with("capture.")
}

pub fn encode_scaled_png(path: &Path) -> Result<ScaledImage> {
    let img = image::open(path).with_context(|| format!("无法读取截图: {}", path.display()))?;
    let original_width = img.width();
    let original_height = img.height();
    let long = original_width.max(original_height).max(1);
    let (width, height, scale) = if long > MAX_LONG_EDGE {
        let scale = MAX_LONG_EDGE as f64 / long as f64;
        let width = ((original_width as f64) * scale).round().max(1.0) as u32;
        let height = ((original_height as f64) * scale).round().max(1.0) as u32;
        (width, height, scale)
    } else {
        (original_width, original_height, 1.0)
    };
    let resized = if scale < 1.0 {
        img.resize_exact(width, height, FilterType::Triangle)
    } else {
        img
    };
    let mut buf = Vec::new();
    resized
        .write_to(&mut std::io::Cursor::new(&mut buf), image::ImageFormat::Png)
        .context("PNG 编码失败")?;
    Ok(ScaledImage {
        data: base64::engine::general_purpose::STANDARD.encode(buf),
        mime_type: "image/png",
        original_width,
        original_height,
        width,
        height,
        scale,
    })
}

pub fn attach_image(result: &mut CallToolResult, image: &ScaledImage) {
    result
        .content
        .push(ContentBlock::image(image.data.clone(), image.mime_type));
    let meta = json!({
        "original_width": image.original_width,
        "original_height": image.original_height,
        "width": image.width,
        "height": image.height,
        "scale": image.scale,
        "mimeType": image.mime_type,
    });
    match result.structured_content.as_mut() {
        Some(serde_json::Value::Object(map)) => {
            map.insert("image".into(), meta);
        }
        Some(other) => {
            *other = json!({ "result": other, "image": meta });
        }
        None => {
            result.structured_content = Some(json!({ "image": meta }));
        }
    }
}

pub fn temp_observe_path() -> PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    std::env::temp_dir().join(format!("corex-mcp-observe-{nanos}.png"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{Rgb, RgbImage};

    #[test]
    fn scales_long_edge_to_1280() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("wide.png");
        RgbImage::from_pixel(2000, 1000, Rgb([10, 20, 30]))
            .save(&path)
            .unwrap();
        let scaled = encode_scaled_png(&path).unwrap();
        assert_eq!(scaled.original_width, 2000);
        assert_eq!(scaled.original_height, 1000);
        assert_eq!(scaled.width, 1280);
        assert_eq!(scaled.height, 640);
        assert!((scaled.scale - 0.64).abs() < 0.001);
        assert!(!scaled.data.is_empty());
    }
}
