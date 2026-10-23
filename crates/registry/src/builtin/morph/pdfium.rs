//! Pdfium 原生库动态加载（仅捆绑目录，不回退系统库）。

use pdfium_render::prelude::*;
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};

static PDFIUM: OnceLock<Result<Mutex<Pdfium>, String>> = OnceLock::new();

/// 与 `assets/pdfium/VERSION` 及 Cargo.toml 中 `pdfium-render` 的 `pdfium_XXXX` feature 对齐。
pub fn version() -> &'static str {
    "7881"
}

/// 懒加载并锁定全局 Pdfium 实例。
pub fn bootstrap() -> Result<std::sync::MutexGuard<'static, Pdfium>, String> {
    PDFIUM
        .get_or_init(|| load().map(|b| Mutex::new(Pdfium::new(b))))
        .as_ref()
        .map_err(|e| e.clone())?
        .lock()
        .map_err(|e| format!("pdfium mutex poisoned: {e}"))
}

fn load() -> Result<Box<dyn PdfiumLibraryBindings>, String> {
    let dirs = lib_dirs();
    let mut last_err = None;

    for dir in &dirs {
        let path = Pdfium::pdfium_platform_library_name_at_path(dir);
        match Pdfium::bind_to_library(&path) {
            Ok(bindings) => return Ok(bindings),
            Err(e) => last_err = Some(e.to_string()),
        }
    }

    let searched = dirs
        .iter()
        .map(|d| d.display().to_string())
        .collect::<Vec<_>>()
        .join(", ");

    Err(format!(
        "pdfium.dll not found (chromium/{}); searched: [{}]; {}",
        version(),
        searched,
        last_err.unwrap_or_else(|| "no search paths".into())
    ))
}

fn lib_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();

    if let Ok(exe) = std::env::current_exe()
        && let Some(dir) = exe.parent()
    {
        dirs.push(dir.to_path_buf());
    }

    if let Ok(dir) = std::env::var("COREX_PDFIUM_DIR") {
        dirs.push(PathBuf::from(dir));
    }

    dirs
}
