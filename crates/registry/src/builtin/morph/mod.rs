//! Morph PDF 动作：pdfium 负责 meta/render/搜索/出图；lopdf 负责合并/拆分/页整理。

mod hit;
mod pdfium;

use crate::ActionRegistry;
use crate::builtin::util::{
    confine_path, copy_bytes, ensure_parent, opt_f64, opt_i64, opt_strs, opt_u32s, require_map,
    require_path, require_str,
};
use async_trait::async_trait;
use base64::{Engine, engine::general_purpose::STANDARD};
use corex_core::{
    Action, ActionError, ActionMeta, Bucket, ExecutionContext, ParamSchema, PermissionSet,
    SchemaType, Unit, Value,
};
use lopdf::{Document as LopdfDoc, Object as LopdfObj, ObjectId as LopdfId, dictionary};
use pdfium_render::prelude::*;
use std::collections::{BTreeMap, HashSet, VecDeque};
use std::io::Cursor;
use std::path::Path;
use std::sync::Arc;

const MAX_SCALE: f64 = 10.0;
const MAX_PAGES: usize = 200;
const MAX_CANVAS_PIXELS: u64 = 100_000_000;
const MAX_THUMB_BYTES: usize = 50 * 1024 * 1024;

// ─── Actions ─────────────────────────────────────────────────────────────────

pub struct MorphMeta;
pub struct MorphRender;
pub struct MorphThumbnails;
pub struct MorphMatch;
pub struct MorphExport;
pub struct MorphMerge;
pub struct MorphStack;
pub struct MorphSplit;
pub struct MorphImages;
pub struct MorphDocument;
pub struct MorphReorder;
pub struct MorphRotate;
pub struct MorphRemove;
pub struct MorphExtract;

#[async_trait]
impl Action for MorphMeta {
    fn permissions(&self) -> PermissionSet {
        PermissionSet::FILESYSTEM
    }

    fn meta(&self) -> ActionMeta {
        ActionMeta::new(
            "morph.meta",
            "PDF 元数据",
            "读取 PDF 页数与文档信息",
            Bucket::Data,
        )
        .with_params(vec![ParamSchema::new("path", SchemaType::File, true)])
    }

    async fn execute(
        &self,
        params: Value,
        ctx: &mut ExecutionContext,
    ) -> Result<Value, ActionError> {
        let map = require_map(&params)?;
        let path = confine_path(ctx, &require_path(map, "path")?)?;
        let path_str = path.to_string_lossy().into_owned();
        let pdfium = pdfium::bootstrap().map_err(ActionError::execution)?;
        let doc = pdfium
            .load_pdf_from_file(&path, None)
            .map_err(|e| ActionError::execution(format!("无法打开 PDF: {e}")))?;
        let count = doc.pages().len() as u32;
        let meta = doc.metadata();
        let title = meta
            .get(PdfDocumentMetadataTagType::Title)
            .map(|t| t.value().to_string())
            .unwrap_or_default();
        let author = meta
            .get(PdfDocumentMetadataTagType::Author)
            .map(|t| t.value().to_string())
            .unwrap_or_default();
        let (width, height) = if count > 0 {
            let page = doc
                .pages()
                .get(0)
                .map_err(|e| ActionError::execution(format!("读取首页失败: {e}")))?;
            (page.width().value as f64, page.height().value as f64)
        } else {
            (595.0, 842.0)
        };
        Ok(Value::Map(BTreeMap::from([
            ("path".into(), Value::Str(path_str)),
            ("title".into(), Value::Str(title)),
            ("author".into(), Value::Str(author)),
            ("count".into(), Value::Int(count as i64)),
            ("width".into(), Value::Float(width)),
            ("height".into(), Value::Float(height)),
        ])))
    }
}

#[async_trait]
impl Action for MorphRender {
    fn permissions(&self) -> PermissionSet {
        PermissionSet::FILESYSTEM
    }

    fn meta(&self) -> ActionMeta {
        ActionMeta::new(
            "morph.render",
            "PDF 渲染",
            "渲染 PDF 单页为 PNG base64",
            Bucket::Data,
        )
        .with_params(vec![
            ParamSchema::new("path", SchemaType::File, true),
            ParamSchema::new("offset", SchemaType::Int, false).with_default(0),
            ParamSchema::new("scale", SchemaType::Float, false).with_default(2.0),
        ])
    }

    async fn execute(
        &self,
        params: Value,
        ctx: &mut ExecutionContext,
    ) -> Result<Value, ActionError> {
        let map = require_map(&params)?;
        let path = confine_path(ctx, &require_path(map, "path")?)?;
        let offset = opt_i64(map, "offset", 0).max(0) as u32;
        let scale = opt_f64(map, "scale", 2.0) as f32;
        check_scale(scale)?;
        let pdfium = pdfium::bootstrap().map_err(ActionError::execution)?;
        let doc = pdfium
            .load_pdf_from_file(&path, None)
            .map_err(|e| ActionError::execution(format!("无法打开 PDF: {e}")))?;
        let page = doc
            .pages()
            .get(offset as i32)
            .map_err(|e| ActionError::execution(format!("页 {offset} 不存在: {e}")))?;
        let (img, w, h) = page_img(&page, scale)?;
        Ok(render_value(offset, w, h, &png_b64(img)?))
    }
}

#[async_trait]
impl Action for MorphThumbnails {
    fn permissions(&self) -> PermissionSet {
        PermissionSet::FILESYSTEM
    }

    fn meta(&self) -> ActionMeta {
        ActionMeta::new(
            "morph.thumbnails",
            "PDF 缩略图",
            "渲染全部页为低分辨率 PNG",
            Bucket::Data,
        )
        .with_params(vec![
            ParamSchema::new("path", SchemaType::File, true),
            ParamSchema::new("scale", SchemaType::Float, false).with_default(0.5),
        ])
    }

    async fn execute(
        &self,
        params: Value,
        ctx: &mut ExecutionContext,
    ) -> Result<Value, ActionError> {
        let map = require_map(&params)?;
        let path = confine_path(ctx, &require_path(map, "path")?)?;
        let scale = opt_f64(map, "scale", 0.5) as f32;
        check_scale(scale)?;
        let pdfium = pdfium::bootstrap().map_err(ActionError::execution)?;
        let doc = pdfium
            .load_pdf_from_file(&path, None)
            .map_err(|e| ActionError::execution(format!("无法打开 PDF: {e}")))?;
        let page_count = doc.pages().len() as usize;
        check_pages(page_count, "thumbnails")?;
        let mut results = Vec::with_capacity(page_count);
        let mut payload_bytes = 0usize;
        ctx.chunk(0, Some(page_count as u64), Unit::Items);
        for i in 0..page_count {
            let page = doc
                .pages()
                .get(i as i32)
                .map_err(|e| ActionError::execution(format!("页 {i} 失败: {e}")))?;
            let (img, w, h) = page_img(&page, scale)?;
            let b64 = png_b64(img)?;
            payload_bytes += b64.len();
            if payload_bytes > MAX_THUMB_BYTES {
                return Err(ActionError::execution(format!(
                    "缩略图总输出超过 {MAX_THUMB_BYTES} 字节上限"
                )));
            }
            results.push(render_value(i as u32, w, h, &b64));
            ctx.chunk(i as u64 + 1, Some(page_count as u64), Unit::Items);
        }
        Ok(Value::Array(results))
    }
}

#[async_trait]
impl Action for MorphMatch {
    fn permissions(&self) -> PermissionSet {
        PermissionSet::FILESYSTEM
    }

    fn meta(&self) -> ActionMeta {
        ActionMeta::new(
            "morph.match",
            "PDF 搜索",
            "按关键词搜索 PDF 文本",
            Bucket::Data,
        )
        .with_params(vec![
            ParamSchema::new("path", SchemaType::File, true),
            ParamSchema::new("query", SchemaType::Str, true),
        ])
    }

    async fn execute(
        &self,
        params: Value,
        ctx: &mut ExecutionContext,
    ) -> Result<Value, ActionError> {
        let map = require_map(&params)?;
        let path = confine_path(ctx, &require_path(map, "path")?)?;
        let query = require_str(map, "query")?;
        if query.trim().is_empty() {
            return Err(ActionError::InvalidParams("搜索关键词不能为空".into()));
        }
        let pdfium = pdfium::bootstrap().map_err(ActionError::execution)?;
        let doc = pdfium
            .load_pdf_from_file(&path, None)
            .map_err(|e| ActionError::execution(format!("无法打开 PDF: {e}")))?;
        let page_count = doc.pages().len();
        let mut hits = Vec::new();
        for i in 0..page_count {
            let page = doc
                .pages()
                .get(i as i32)
                .map_err(|e| ActionError::execution(format!("页 {i} 失败: {e}")))?;
            let text = page
                .text()
                .map_err(|e| ActionError::execution(format!("抽取文本失败: {e}")))?;
            hits.extend(hit::find_hits(&text.all(), &query, i as u32));
        }
        Ok(Value::Array(hits))
    }
}

#[async_trait]
impl Action for MorphExport {
    fn permissions(&self) -> PermissionSet {
        PermissionSet::FILESYSTEM
    }

    fn meta(&self) -> ActionMeta {
        ActionMeta::new(
            "morph.export",
            "PDF 导出",
            "复制 PDF 到目标路径",
            Bucket::Data,
        )
        .with_params(vec![
            ParamSchema::new("src", SchemaType::File, true),
            ParamSchema::new("dest", SchemaType::File, true),
        ])
    }

    async fn execute(
        &self,
        params: Value,
        ctx: &mut ExecutionContext,
    ) -> Result<Value, ActionError> {
        let map = require_map(&params)?;
        let src = confine_path(ctx, &require_path(map, "src")?)?;
        let dest = confine_path(ctx, &require_path(map, "dest")?)?;
        ensure_parent(&dest)?;
        let total = std::fs::metadata(&src).map(|m| m.len()).unwrap_or(0);
        copy_bytes(&src, &dest, 0, total, ctx).await?;
        Ok(Value::File(dest))
    }
}

#[async_trait]
impl Action for MorphMerge {
    fn permissions(&self) -> PermissionSet {
        PermissionSet::FILESYSTEM
    }

    fn meta(&self) -> ActionMeta {
        ActionMeta::new("morph.merge", "PDF 合并", "合并多个 PDF", Bucket::Data).with_params(vec![
            ParamSchema::new("paths", SchemaType::Array, true),
            ParamSchema::new("dest", SchemaType::File, true),
        ])
    }

    async fn execute(
        &self,
        params: Value,
        ctx: &mut ExecutionContext,
    ) -> Result<Value, ActionError> {
        let map = require_map(&params)?;
        let paths = opt_strs(map, "paths");
        if paths.is_empty() {
            return Err(ActionError::InvalidParams(
                "至少需要一个输入文件".to_string(),
            ));
        }
        let mut confined = Vec::with_capacity(paths.len());
        for path in &paths {
            confined.push(confine_path(ctx, Path::new(path))?);
        }
        let dest = confine_path(ctx, &require_path(map, "dest")?)?;
        ensure_parent(&dest)?;

        let mut merged = LopdfDoc::with_version("1.5");
        let mut kids: Vec<LopdfId> = Vec::new();
        merged.max_id += 1;
        let pages_id: LopdfId = (merged.max_id, 0);
        ctx.chunk(0, Some(confined.len() as u64), Unit::Items);
        for (done, path) in confined.iter().enumerate() {
            let mut src = LopdfDoc::load(path)
                .map_err(|e| ActionError::execution(format!("无法加载 {}: {e}", path.display())))?;
            src.renumber_objects_with(merged.max_id + 1);
            let page_ids = page_order(&src);
            for &pid in &page_ids {
                if let Some(LopdfObj::Dictionary(dict)) = src.objects.get_mut(&pid) {
                    dict.set("Parent", LopdfObj::Reference(pages_id));
                }
            }
            for (id, obj) in src.objects {
                merged.objects.insert(id, obj);
            }
            merged.max_id = src.max_id;
            kids.extend(page_ids);
            ctx.chunk(done as u64 + 1, Some(confined.len() as u64), Unit::Items);
        }
        finish_catalog(&mut merged, pages_id, &kids)?;
        merged
            .save(&dest)
            .map_err(|e| ActionError::execution(format!("保存合并 PDF 失败: {e}")))?;
        Ok(Value::File(dest))
    }
}

#[async_trait]
impl Action for MorphStack {
    fn permissions(&self) -> PermissionSet {
        PermissionSet::FILESYSTEM
    }

    fn meta(&self) -> ActionMeta {
        ActionMeta::new(
            "morph.stack",
            "PDF 拼接",
            "相邻两页垂直堆叠为一页",
            Bucket::Data,
        )
        .with_params(vec![
            ParamSchema::new("path", SchemaType::File, true),
            ParamSchema::new("dest", SchemaType::File, true),
            ParamSchema::new("scale", SchemaType::Float, false).with_default(2.0),
        ])
    }

    async fn execute(
        &self,
        params: Value,
        ctx: &mut ExecutionContext,
    ) -> Result<Value, ActionError> {
        let map = require_map(&params)?;
        let path = confine_path(ctx, &require_path(map, "path")?)?;
        let dest = confine_path(ctx, &require_path(map, "dest")?)?;
        ensure_parent(&dest)?;
        let scale = opt_f64(map, "scale", 2.0) as f32;
        check_scale(scale)?;
        let pdfium = pdfium::bootstrap().map_err(ActionError::execution)?;
        let doc = pdfium
            .load_pdf_from_file(&path, None)
            .map_err(|e| ActionError::execution(format!("无法打开 PDF: {e}")))?;
        let page_count = doc.pages().len() as usize;
        if page_count == 0 {
            return Err(ActionError::execution("PDF 无页面"));
        }
        check_pages(page_count, "stack")?;
        let mut out = pdfium
            .create_new_pdf()
            .map_err(|e| ActionError::execution(format!("创建 PDF 失败: {e}")))?;
        let pairs = page_count.div_ceil(2);
        ctx.chunk(0, Some(pairs as u64), Unit::Items);
        for (pair_idx, pair) in (0..page_count).step_by(2).enumerate() {
            let top_page = doc
                .pages()
                .get(pair as i32)
                .map_err(|e| ActionError::execution(e.to_string()))?;
            let (top, tw, th) = page_img(&top_page, scale)?;
            let bottom = if pair + 1 < page_count {
                let bottom_page = doc
                    .pages()
                    .get((pair + 1) as i32)
                    .map_err(|e| ActionError::execution(e.to_string()))?;
                Some(page_img(&bottom_page, scale)?)
            } else {
                None
            };
            let (canvas, cw, ch) =
                match &bottom {
                    Some((img, bw, bh)) => {
                        let cw = tw.max(*bw);
                        let ch = th + bh;
                        let pixels = (cw as u64).checked_mul(ch as u64).unwrap_or(u64::MAX);
                        if pixels > MAX_CANVAS_PIXELS {
                            return Err(ActionError::execution(format!(
                                "合成画布 {cw}×{ch} 像素过大，请降低 scale"
                            )));
                        }
                        let mut canvas = image::DynamicImage::ImageRgba8(
                            image::RgbaImage::from_pixel(cw, ch, image::Rgba([255, 255, 255, 255])),
                        );
                        image::imageops::overlay(&mut canvas, &top, 0, 0);
                        image::imageops::overlay(&mut canvas, img, 0, th as i64);
                        (canvas, cw, ch)
                    }
                    None => (top, tw, th),
                };
            let w_pt = PdfPoints::new(cw as f32 / scale);
            let h_pt = PdfPoints::new(ch as f32 / scale);
            let image_obj = PdfPageImageObject::new_with_size(&out, &canvas, w_pt, h_pt)
                .map_err(|e| ActionError::execution(format!("嵌入图像失败: {e}")))?;
            let mut page = out
                .pages_mut()
                .create_page_at_end(PdfPagePaperSize::from_points(w_pt, h_pt))
                .map_err(|e| ActionError::execution(format!("创建页失败: {e}")))?;
            page.objects_mut()
                .add_image_object(image_obj)
                .map_err(|e| ActionError::execution(format!("写入页失败: {e}")))?;
            ctx.chunk(pair_idx as u64 + 1, Some(pairs as u64), Unit::Items);
        }
        out.save_to_file(&dest)
            .map_err(|e| ActionError::execution(format!("保存拼接 PDF 失败: {e}")))?;
        Ok(Value::File(dest))
    }
}

#[async_trait]
impl Action for MorphSplit {
    fn permissions(&self) -> PermissionSet {
        PermissionSet::FILESYSTEM
    }

    fn meta(&self) -> ActionMeta {
        ActionMeta::new(
            "morph.split",
            "PDF 拆分",
            "按页数上限或范围拆分 PDF",
            Bucket::Data,
        )
        .with_params(vec![
            ParamSchema::new("path", SchemaType::File, true),
            ParamSchema::new("dir", SchemaType::File, true),
            ParamSchema::new("limit", SchemaType::Int, false).with_default(1),
            ParamSchema::new("ranges", SchemaType::Array, false),
        ])
    }

    async fn execute(
        &self,
        params: Value,
        ctx: &mut ExecutionContext,
    ) -> Result<Value, ActionError> {
        let map = require_map(&params)?;
        let path = confine_path(ctx, Path::new(&require_str(map, "path")?))?;
        let dir = confine_path(ctx, Path::new(&require_str(map, "dir")?))?;
        std::fs::create_dir_all(&dir)?;

        let ranges = if let Some(Value::Array(raw)) = map.get("ranges") {
            let mut out = Vec::new();
            for item in raw {
                let s = item.as_str().ok_or_else(|| {
                    ActionError::InvalidParams("ranges 项必须是字符串 start-end".to_string())
                })?;
                out.push(parse_range(s)?);
            }
            out
        } else {
            let limit = opt_i64(map, "limit", 1).max(1) as u32;
            let page_count = LopdfDoc::load(&path)
                .map_err(|e| ActionError::execution(format!("加载 PDF 失败: {e}")))?
                .get_pages()
                .len() as u32;
            if page_count == 0 {
                return Err(ActionError::execution("PDF 无页面"));
            }
            let mut ranges = Vec::new();
            let mut start = 1u32;
            while start <= page_count {
                let end = (start + limit - 1).min(page_count);
                ranges.push([start, end]);
                start = end + 1;
            }
            ranges
        };

        let paths = split_pdf(&path, ranges, &dir, ctx)?;
        Ok(Value::Array(
            paths.into_iter().map(|p| Value::File(p.into())).collect(),
        ))
    }
}

#[async_trait]
impl Action for MorphImages {
    fn permissions(&self) -> PermissionSet {
        PermissionSet::FILESYSTEM
    }

    fn meta(&self) -> ActionMeta {
        ActionMeta::new(
            "morph.images",
            "PDF 转图片",
            "将每页导出为 PNG/JPEG",
            Bucket::Data,
        )
        .with_params(vec![
            ParamSchema::new("path", SchemaType::File, true),
            ParamSchema::new("dir", SchemaType::File, true),
            ParamSchema::new("scale", SchemaType::Float, false).with_default(2.0),
            ParamSchema::new("format", SchemaType::Str, false).with_default("png"),
        ])
    }

    async fn execute(
        &self,
        params: Value,
        ctx: &mut ExecutionContext,
    ) -> Result<Value, ActionError> {
        let map = require_map(&params)?;
        let path = confine_path(ctx, &require_path(map, "path")?)?;
        let dir = confine_path(ctx, Path::new(&require_str(map, "dir")?))?;
        std::fs::create_dir_all(&dir)?;
        let scale = opt_f64(map, "scale", 2.0) as f32;
        check_scale(scale)?;
        let format = map
            .get("format")
            .and_then(|v| v.as_str())
            .unwrap_or("png")
            .to_lowercase();
        let is_png = !matches!(format.as_str(), "jpg" | "jpeg");
        let ext = if is_png { "png" } else { "jpg" };
        let pdfium = pdfium::bootstrap().map_err(ActionError::execution)?;
        let doc = pdfium
            .load_pdf_from_file(&path, None)
            .map_err(|e| ActionError::execution(format!("无法打开 PDF: {e}")))?;
        let page_count = doc.pages().len() as usize;
        check_pages(page_count, "images")?;
        let stem = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("output");
        let mut output_paths = Vec::new();
        ctx.chunk(0, Some(page_count as u64), Unit::Items);
        for i in 0..page_count {
            let page = doc
                .pages()
                .get(i as i32)
                .map_err(|e| ActionError::execution(e.to_string()))?;
            let (img, _, _) = page_img(&page, scale)?;
            let out_path = dir.join(format!("{stem}_{:04}.{ext}", i + 1));
            if is_png {
                img.save_with_format(&out_path, image::ImageFormat::Png)
                    .map_err(|e| ActionError::execution(format!("保存 PNG 失败: {e}")))?;
            } else {
                img.save_with_format(&out_path, image::ImageFormat::Jpeg)
                    .map_err(|e| ActionError::execution(format!("保存 JPEG 失败: {e}")))?;
            }
            output_paths.push(Value::File(out_path));
            ctx.chunk(i as u64 + 1, Some(page_count as u64), Unit::Items);
        }
        Ok(Value::Array(output_paths))
    }
}

#[async_trait]
impl Action for MorphDocument {
    fn permissions(&self) -> PermissionSet {
        PermissionSet::FILESYSTEM
    }

    fn meta(&self) -> ActionMeta {
        ActionMeta::new(
            "morph.document",
            "PDF 转文档",
            "抽取文本为 DOCX 或 XLSX",
            Bucket::Data,
        )
        .with_params(vec![
            ParamSchema::new("path", SchemaType::File, true),
            ParamSchema::new("format", SchemaType::Str, true),
            ParamSchema::new("dir", SchemaType::File, true),
        ])
    }

    async fn execute(
        &self,
        params: Value,
        ctx: &mut ExecutionContext,
    ) -> Result<Value, ActionError> {
        let map = require_map(&params)?;
        let path = confine_path(ctx, &require_path(map, "path")?)?;
        let dir = confine_path(ctx, Path::new(&require_str(map, "dir")?))?;
        std::fs::create_dir_all(&dir)?;
        let format = require_str(map, "format")?.to_lowercase();
        let stem = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("output");
        let pdfium = pdfium::bootstrap().map_err(ActionError::execution)?;
        let doc = pdfium
            .load_pdf_from_file(&path, None)
            .map_err(|e| ActionError::execution(format!("无法打开 PDF: {e}")))?;
        let page_count = doc.pages().len() as usize;
        check_pages(page_count, "document")?;
        let out_path = match format.as_str() {
            "docx" => {
                use docx_rs::{BreakType, Docx, Paragraph, Run};
                let mut docx = Docx::new();
                let mut first_page = true;
                for i in 0..page_count {
                    let page = doc
                        .pages()
                        .get(i as i32)
                        .map_err(|e| ActionError::execution(e.to_string()))?;
                    let content = page
                        .text()
                        .map_err(|e| ActionError::execution(e.to_string()))?
                        .all();
                    if !first_page {
                        docx = docx.add_paragraph(
                            Paragraph::new().add_run(Run::new().add_break(BreakType::Page)),
                        );
                    }
                    first_page = false;
                    for line in content.split('\n') {
                        let trimmed = line.trim();
                        if trimmed.is_empty() {
                            docx = docx.add_paragraph(Paragraph::new());
                        } else {
                            docx = docx.add_paragraph(
                                Paragraph::new().add_run(Run::new().add_text(trimmed)),
                            );
                        }
                    }
                }
                let out = dir.join(format!("{stem}.docx"));
                docx.build()
                    .pack(
                        std::fs::File::create(&out)
                            .map_err(|e| ActionError::execution(format!("创建 DOCX 失败: {e}")))?,
                    )
                    .map_err(|e| ActionError::execution(format!("写出 DOCX 失败: {e}")))?;
                out
            }
            "xlsx" => {
                use rust_xlsxwriter::Workbook;
                let mut workbook = Workbook::new();
                for i in 0..page_count {
                    let content = doc
                        .pages()
                        .get(i as i32)
                        .map_err(|e| ActionError::execution(e.to_string()))?
                        .text()
                        .map_err(|e| ActionError::execution(e.to_string()))?
                        .all();
                    let ws = workbook.add_worksheet();
                    ws.set_name(format!("Page {}", i + 1))
                        .map_err(|e| ActionError::execution(format!("工作表命名失败: {e}")))?;
                    let mut excel_row: u32 = 0;
                    for line in content.split('\n') {
                        let trimmed = line.trim();
                        if trimmed.is_empty() {
                            continue;
                        }
                        for (col_idx, cell) in split_cols(trimmed).iter().enumerate() {
                            if !cell.is_empty() {
                                ws.write_string(excel_row, col_idx as u16, cell.as_str())
                                    .map_err(|e| {
                                        ActionError::execution(format!("写单元格失败: {e}"))
                                    })?;
                            }
                        }
                        excel_row += 1;
                    }
                }
                let out = dir.join(format!("{stem}.xlsx"));
                workbook
                    .save(&out)
                    .map_err(|e| ActionError::execution(format!("保存 XLSX 失败: {e}")))?;
                out
            }
            other => {
                return Err(ActionError::InvalidParams(format!(
                    "不支持的格式: {other}，请选择 docx 或 xlsx"
                )));
            }
        };
        Ok(Value::File(out_path))
    }
}

#[async_trait]
impl Action for MorphReorder {
    fn permissions(&self) -> PermissionSet {
        PermissionSet::FILESYSTEM
    }

    fn meta(&self) -> ActionMeta {
        ActionMeta::new(
            "morph.reorder",
            "PDF 重排",
            "按 0-based 页序重排并写出",
            Bucket::Data,
        )
        .with_params(vec![
            ParamSchema::new("path", SchemaType::File, true),
            ParamSchema::new("order", SchemaType::Array, true),
            ParamSchema::new("dest", SchemaType::File, true),
        ])
    }

    async fn execute(
        &self,
        params: Value,
        ctx: &mut ExecutionContext,
    ) -> Result<Value, ActionError> {
        let map = require_map(&params)?;
        let path = confine_path(ctx, &require_path(map, "path")?)?;
        let dest = confine_path(ctx, &require_path(map, "dest")?)?;
        ensure_parent(&dest)?;
        let order = opt_u32s(map, "order");
        let source = LopdfDoc::load(&path)
            .map_err(|e| ActionError::execution(format!("加载 PDF 失败: {e}")))?;
        let page_ids = page_order(&source);
        let count = page_ids.len() as u32;
        if order.len() as u32 != count {
            return Err(ActionError::InvalidParams(format!(
                "order 长度 {} 与页数 {count} 不一致",
                order.len()
            )));
        }
        let mut seen = HashSet::with_capacity(order.len());
        for &idx in &order {
            if idx >= count {
                return Err(ActionError::InvalidParams(format!(
                    "页索引 {idx} 超出范围（0..{count}）"
                )));
            }
            if !seen.insert(idx) {
                return Err(ActionError::InvalidParams(format!(
                    "order 含重复页索引 {idx}"
                )));
            }
        }
        let ordered: Vec<LopdfId> = order.iter().map(|&idx| page_ids[idx as usize]).collect();
        write_pages(&source, &ordered, &dest)?;
        Ok(Value::File(dest))
    }
}

#[async_trait]
impl Action for MorphRotate {
    fn permissions(&self) -> PermissionSet {
        PermissionSet::FILESYSTEM
    }

    fn meta(&self) -> ActionMeta {
        ActionMeta::new(
            "morph.rotate",
            "PDF 旋转",
            "旋转指定页（0-based offsets）并写出",
            Bucket::Data,
        )
        .with_params(vec![
            ParamSchema::new("path", SchemaType::File, true),
            ParamSchema::new("offsets", SchemaType::Array, true),
            ParamSchema::new("degrees", SchemaType::Int, true),
            ParamSchema::new("dest", SchemaType::File, true),
        ])
    }

    async fn execute(
        &self,
        params: Value,
        ctx: &mut ExecutionContext,
    ) -> Result<Value, ActionError> {
        let map = require_map(&params)?;
        let path = confine_path(ctx, &require_path(map, "path")?)?;
        let dest = confine_path(ctx, &require_path(map, "dest")?)?;
        ensure_parent(&dest)?;
        let offsets = opt_u32s(map, "offsets");
        let degrees = opt_i64(map, "degrees", 90) as i32;
        if degrees % 90 != 0 {
            return Err(ActionError::InvalidParams(format!(
                "degrees 须为 90 的倍数，收到 {degrees}"
            )));
        }
        let delta = ((degrees % 360) + 360) % 360;
        let source = LopdfDoc::load(&path)
            .map_err(|e| ActionError::execution(format!("加载 PDF 失败: {e}")))?;
        let page_ids = page_order(&source);
        map_offsets(&page_ids, &offsets, "rotate")?;
        write_pages(&source, &page_ids, &dest)?;
        let mut dest_doc = LopdfDoc::load(&dest)
            .map_err(|e| ActionError::execution(format!("重载目标 PDF 失败: {e}")))?;
        let dest_ids = page_order(&dest_doc);
        for &idx in &offsets {
            let pid = dest_ids[idx as usize];
            if let Some(LopdfObj::Dictionary(dict)) = dest_doc.objects.get_mut(&pid) {
                let current = match dict.get(b"Rotate") {
                    Ok(LopdfObj::Integer(v)) => *v,
                    _ => 0,
                };
                let next = (current + delta as i64).rem_euclid(360);
                dict.set("Rotate", LopdfObj::Integer(next));
            } else {
                return Err(ActionError::execution("无法读取页对象"));
            }
        }
        dest_doc
            .save(&dest)
            .map_err(|e| ActionError::execution(format!("保存旋转 PDF 失败: {e}")))?;
        Ok(Value::File(dest))
    }
}

#[async_trait]
impl Action for MorphRemove {
    fn permissions(&self) -> PermissionSet {
        PermissionSet::FILESYSTEM
    }

    fn meta(&self) -> ActionMeta {
        ActionMeta::new(
            "morph.remove",
            "PDF 删页",
            "删除指定页（0-based offsets）并写出",
            Bucket::Data,
        )
        .with_params(vec![
            ParamSchema::new("path", SchemaType::File, true),
            ParamSchema::new("offsets", SchemaType::Array, true),
            ParamSchema::new("dest", SchemaType::File, true),
        ])
    }

    async fn execute(
        &self,
        params: Value,
        ctx: &mut ExecutionContext,
    ) -> Result<Value, ActionError> {
        let map = require_map(&params)?;
        let path = confine_path(ctx, &require_path(map, "path")?)?;
        let dest = confine_path(ctx, &require_path(map, "dest")?)?;
        ensure_parent(&dest)?;
        let offsets = opt_u32s(map, "offsets");
        let source = LopdfDoc::load(&path)
            .map_err(|e| ActionError::execution(format!("加载 PDF 失败: {e}")))?;
        let page_ids = page_order(&source);
        let count = page_ids.len() as u32;
        if offsets.is_empty() {
            return Err(ActionError::InvalidParams("至少需要指定一页".into()));
        }
        let mut remove = HashSet::new();
        for &idx in &offsets {
            if idx >= count {
                return Err(ActionError::InvalidParams(format!(
                    "页索引 {idx} 超出范围（0..{count}）"
                )));
            }
            remove.insert(idx);
        }
        if remove.len() as u32 >= count {
            return Err(ActionError::InvalidParams("不能删除全部页面".into()));
        }
        let kept: Vec<LopdfId> = page_ids
            .into_iter()
            .enumerate()
            .filter(|(i, _)| !remove.contains(&(*i as u32)))
            .map(|(_, id)| id)
            .collect();
        write_pages(&source, &kept, &dest)?;
        Ok(Value::File(dest))
    }
}

#[async_trait]
impl Action for MorphExtract {
    fn permissions(&self) -> PermissionSet {
        PermissionSet::FILESYSTEM
    }

    fn meta(&self) -> ActionMeta {
        ActionMeta::new(
            "morph.extract",
            "PDF 抽取",
            "抽取指定页（0-based offsets）为新 PDF",
            Bucket::Data,
        )
        .with_params(vec![
            ParamSchema::new("path", SchemaType::File, true),
            ParamSchema::new("offsets", SchemaType::Array, true),
            ParamSchema::new("dest", SchemaType::File, true),
        ])
    }

    async fn execute(
        &self,
        params: Value,
        ctx: &mut ExecutionContext,
    ) -> Result<Value, ActionError> {
        let map = require_map(&params)?;
        let path = confine_path(ctx, &require_path(map, "path")?)?;
        let dest = confine_path(ctx, &require_path(map, "dest")?)?;
        ensure_parent(&dest)?;
        let offsets = opt_u32s(map, "offsets");
        let source = LopdfDoc::load(&path)
            .map_err(|e| ActionError::execution(format!("加载 PDF 失败: {e}")))?;
        let page_ids = page_order(&source);
        let selected = map_offsets(&page_ids, &offsets, "extract")?;
        write_pages(&source, &selected, &dest)?;
        Ok(Value::File(dest))
    }
}

pub fn register(registry: &mut ActionRegistry) {
    registry.register(Arc::new(MorphMeta));
    registry.register(Arc::new(MorphRender));
    registry.register(Arc::new(MorphThumbnails));
    registry.register(Arc::new(MorphMatch));
    registry.register(Arc::new(MorphExport));
    registry.register(Arc::new(MorphMerge));
    registry.register(Arc::new(MorphStack));
    registry.register(Arc::new(MorphSplit));
    registry.register(Arc::new(MorphImages));
    registry.register(Arc::new(MorphDocument));
    registry.register(Arc::new(MorphReorder));
    registry.register(Arc::new(MorphRotate));
    registry.register(Arc::new(MorphRemove));
    registry.register(Arc::new(MorphExtract));
}

// ─── helpers ─────────────────────────────────────────────────────────────────

fn check_scale(scale: f32) -> Result<(), ActionError> {
    if !scale.is_finite() || scale <= 0.0 || scale as f64 > MAX_SCALE {
        return Err(ActionError::InvalidParams(format!(
            "scale 必须在 (0, {MAX_SCALE}] 范围内"
        )));
    }
    Ok(())
}

fn check_pages(count: usize, op: &str) -> Result<(), ActionError> {
    if count > MAX_PAGES {
        return Err(ActionError::execution(format!(
            "{op} 页数 {count} 超过上限 {MAX_PAGES}"
        )));
    }
    Ok(())
}

fn png_b64(img: image::DynamicImage) -> Result<String, ActionError> {
    let mut buf = Vec::new();
    img.write_to(&mut Cursor::new(&mut buf), image::ImageFormat::Png)
        .map_err(|e| ActionError::execution(format!("编码 PNG 失败: {e}")))?;
    Ok(STANDARD.encode(&buf))
}

fn page_img(page: &PdfPage, scale: f32) -> Result<(image::DynamicImage, u32, u32), ActionError> {
    let target_w = (page.width().value * scale) as i32;
    let target_h = (page.height().value * scale) as i32;
    let config = PdfRenderConfig::new()
        .set_target_width(target_w)
        .set_maximum_height(target_h);
    let bitmap = page
        .render_with_config(&config)
        .map_err(|e| ActionError::execution(format!("渲染失败: {e}")))?;
    let img = bitmap
        .as_image()
        .map_err(|e| ActionError::execution(format!("转图像失败: {e}")))?;
    let (w, h) = (img.width(), img.height());
    Ok((img, w, h))
}

fn render_value(offset: u32, width: u32, height: u32, base64: &str) -> Value {
    Value::Map(BTreeMap::from([
        ("offset".into(), Value::Int(offset as i64)),
        ("width".into(), Value::Int(width as i64)),
        ("height".into(), Value::Int(height as i64)),
        ("base64".into(), Value::Str(base64.to_string())),
    ]))
}

fn split_cols(line: &str) -> Vec<String> {
    let mut cols = Vec::new();
    let mut current = String::new();
    let mut space_run = 0usize;
    for ch in line.chars() {
        if ch == ' ' {
            space_run += 1;
            if space_run < 2 {
                current.push(ch);
            } else if space_run == 2 {
                if current.ends_with(' ') {
                    current.pop();
                }
                let trimmed = current.trim().to_string();
                if !trimmed.is_empty() {
                    cols.push(trimmed);
                }
                current = String::new();
            }
        } else {
            space_run = 0;
            current.push(ch);
        }
    }
    let trimmed = current.trim().to_string();
    if !trimmed.is_empty() {
        cols.push(trimmed);
    }
    if cols.is_empty() && !line.trim().is_empty() {
        cols.push(line.trim().to_string());
    }
    cols
}

fn parse_range(s: &str) -> Result<[u32; 2], ActionError> {
    let parts: Vec<&str> = s.split('-').collect();
    if parts.len() != 2 {
        return Err(ActionError::InvalidParams(format!("无效页码范围: {s}")));
    }
    let start: u32 = parts[0]
        .trim()
        .parse()
        .map_err(|_| ActionError::InvalidParams("无效起始页".to_string()))?;
    let end: u32 = parts[1]
        .trim()
        .parse()
        .map_err(|_| ActionError::InvalidParams("无效结束页".to_string()))?;
    Ok([start, end])
}

fn push_refs(obj: &LopdfObj, needed: &mut HashSet<LopdfId>, queue: &mut VecDeque<LopdfId>) {
    match obj {
        LopdfObj::Reference(id) if needed.insert(*id) => {
            queue.push_back(*id);
        }
        LopdfObj::Array(arr) => {
            for item in arr {
                push_refs(item, needed, queue);
            }
        }
        LopdfObj::Dictionary(dict) => {
            for (key, val) in dict.iter() {
                if key.as_slice() == b"Parent" {
                    continue;
                }
                push_refs(val, needed, queue);
            }
        }
        LopdfObj::Stream(stream) => {
            for (key, val) in stream.dict.iter() {
                if key.as_slice() == b"Parent" {
                    continue;
                }
                push_refs(val, needed, queue);
            }
        }
        _ => {}
    }
}

fn walk_refs(source: &LopdfDoc, root_ids: &[LopdfId]) -> HashSet<LopdfId> {
    let mut needed = HashSet::new();
    let mut queue = VecDeque::new();
    for id in root_ids {
        if needed.insert(*id) {
            queue.push_back(*id);
        }
    }
    while let Some(id) = queue.pop_front() {
        if let Some(obj) = source.objects.get(&id) {
            push_refs(obj, &mut needed, &mut queue);
        }
    }
    needed
}

fn page_order(source: &LopdfDoc) -> Vec<LopdfId> {
    let pages_map = source.get_pages();
    let mut sorted: Vec<(u32, LopdfId)> = pages_map.into_iter().collect();
    sorted.sort_by_key(|(k, _)| *k);
    sorted.into_iter().map(|(_, id)| id).collect()
}

fn map_offsets(
    page_ids: &[LopdfId],
    offsets: &[u32],
    op: &str,
) -> Result<Vec<LopdfId>, ActionError> {
    if offsets.is_empty() {
        return Err(ActionError::InvalidParams(format!("{op} 至少需要指定一页")));
    }
    let count = page_ids.len() as u32;
    let mut out = Vec::with_capacity(offsets.len());
    for &idx in offsets {
        if idx >= count {
            return Err(ActionError::InvalidParams(format!(
                "{op} 页索引 {idx} 超出范围（0..{count}）"
            )));
        }
        out.push(page_ids[idx as usize]);
    }
    Ok(out)
}

fn finish_catalog(
    doc: &mut LopdfDoc,
    pages_id: LopdfId,
    kids: &[LopdfId],
) -> Result<(), ActionError> {
    doc.objects.insert(
        pages_id,
        LopdfObj::Dictionary(dictionary! {
            "Type"  => LopdfObj::Name(b"Pages".to_vec()),
            "Kids"  => LopdfObj::Array(
                           kids.iter().map(|id| LopdfObj::Reference(*id)).collect()),
            "Count" => LopdfObj::Integer(kids.len() as i64),
        }),
    );
    doc.max_id += 1;
    let catalog_id: LopdfId = (doc.max_id, 0);
    doc.objects.insert(
        catalog_id,
        LopdfObj::Dictionary(dictionary! {
            "Type"  => LopdfObj::Name(b"Catalog".to_vec()),
            "Pages" => LopdfObj::Reference(pages_id),
        }),
    );
    doc.trailer.set("Root", LopdfObj::Reference(catalog_id));
    doc.trailer
        .set("Size", LopdfObj::Integer((doc.max_id + 1) as i64));
    Ok(())
}

fn write_pages(source: &LopdfDoc, page_ids: &[LopdfId], dest: &Path) -> Result<(), ActionError> {
    if page_ids.is_empty() {
        return Err(ActionError::execution("至少需要一页"));
    }
    let needed = walk_refs(source, page_ids);
    let mut doc = LopdfDoc::with_version("1.5");
    for id in &needed {
        if let Some(obj) = source.objects.get(id) {
            doc.objects.insert(*id, obj.clone());
        }
    }
    doc.max_id = source.max_id;
    doc.max_id += 1;
    let pages_id: LopdfId = (doc.max_id, 0);
    for &pid in page_ids {
        if let Some(LopdfObj::Dictionary(dict)) = doc.objects.get_mut(&pid) {
            dict.set("Parent", LopdfObj::Reference(pages_id));
        }
    }
    finish_catalog(&mut doc, pages_id, page_ids)?;
    doc.save(dest)
        .map_err(|e| ActionError::execution(format!("写出 PDF 失败: {e}")))?;
    Ok(())
}

fn split_pdf(
    path: &Path,
    ranges: Vec<[u32; 2]>,
    dir: &Path,
    ctx: &ExecutionContext,
) -> Result<Vec<String>, ActionError> {
    let source =
        LopdfDoc::load(path).map_err(|e| ActionError::execution(format!("加载 PDF 失败: {e}")))?;
    let pages_map = source.get_pages();
    let page_count = pages_map.len() as u32;
    let stem = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("output");
    let mut output_paths = Vec::new();
    ctx.chunk(0, Some(ranges.len() as u64), Unit::Items);
    for range in &ranges {
        let start = range[0];
        let end = range[1];
        if start < 1 || end < start || end > page_count {
            return Err(ActionError::execution(format!(
                "无效页码范围: {start}-{end}（文档共 {page_count} 页）"
            )));
        }
        let mut range_ids = Vec::new();
        for n in start..=end {
            let id = pages_map
                .get(&n)
                .copied()
                .ok_or_else(|| ActionError::execution(format!("页 {n} 不存在")))?;
            range_ids.push(id);
        }
        let out_path = dir.join(format!("{stem}_{start}_{end}.pdf"));
        write_pages(&source, &range_ids, &out_path)?;
        output_paths.push(out_path.to_string_lossy().into_owned());
        ctx.chunk(
            output_paths.len() as u64,
            Some(ranges.len() as u64),
            Unit::Items,
        );
    }
    Ok(output_paths)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::builtin::util::probe::Probe;
    use corex_core::Observer;
    use tempfile::tempdir;

    #[tokio::test]
    async fn export_reports_bytes() {
        const SIZE: usize = 3 * 1024 * 1024;
        let dir = tempdir().unwrap();
        let src = dir.path().join("in.pdf");
        let dst = dir.path().join("out.pdf");
        std::fs::write(&src, vec![7u8; SIZE]).unwrap();

        let probe = Probe::bytes();
        let mut ctx = ExecutionContext::default();
        ctx.observer = Some(Arc::clone(&probe) as Arc<dyn Observer>);
        ctx.enter_step("export", "morph.export");

        let out = MorphExport
            .execute(
                Value::Map(BTreeMap::from([
                    ("src".into(), Value::Str(src.to_string_lossy().into())),
                    ("dest".into(), Value::Str(dst.to_string_lossy().into())),
                ])),
                &mut ctx,
            )
            .await
            .unwrap();

        assert_eq!(out, Value::File(dst.clone()));
        assert_eq!(std::fs::read(&dst).unwrap().len(), SIZE);

        let total = SIZE as u64;
        let marks = probe.marks();
        assert_eq!(marks.last(), Some(&(total, Some(total))), "{marks:?}");
        assert!(
            marks.iter().all(|(_, each)| *each == Some(total)),
            "分母要始终是这个文件：{marks:?}"
        );
    }

    fn make_blank_pdf(path: &Path, page_count: u32) {
        let mut doc = LopdfDoc::with_version("1.5");
        let pages_id = doc.new_object_id();
        let mut kids = Vec::new();
        for i in 0..page_count {
            let content_id = doc.add_object(lopdf::Stream::new(
                dictionary! {},
                format!("BT /F1 12 Tf 100 700 Td (page-{i}) Tj ET").into_bytes(),
            ));
            let page_id = doc.add_object(dictionary! {
                "Type" => LopdfObj::Name(b"Page".to_vec()),
                "Parent" => LopdfObj::Reference(pages_id),
                "MediaBox" => LopdfObj::Array(vec![
                    LopdfObj::Integer(0),
                    LopdfObj::Integer(0),
                    LopdfObj::Integer(612),
                    LopdfObj::Integer(792),
                ]),
                "Contents" => LopdfObj::Reference(content_id),
            });
            kids.push(LopdfObj::Reference(page_id));
        }
        doc.objects.insert(
            pages_id,
            LopdfObj::Dictionary(dictionary! {
                "Type" => LopdfObj::Name(b"Pages".to_vec()),
                "Kids" => LopdfObj::Array(kids),
                "Count" => LopdfObj::Integer(page_count as i64),
            }),
        );
        let catalog_id = doc.add_object(dictionary! {
            "Type" => LopdfObj::Name(b"Catalog".to_vec()),
            "Pages" => LopdfObj::Reference(pages_id),
        });
        doc.trailer.set("Root", LopdfObj::Reference(catalog_id));
        doc.save(path).unwrap();
    }

    #[tokio::test]
    async fn reorder_reverses() {
        let dir = tempdir().unwrap();
        let src = dir.path().join("in.pdf");
        let dst = dir.path().join("out.pdf");
        make_blank_pdf(&src, 3);
        let mut ctx = ExecutionContext::default();
        MorphReorder
            .execute(
                Value::Map(BTreeMap::from([
                    ("path".into(), Value::Str(src.to_string_lossy().into())),
                    (
                        "order".into(),
                        Value::Array(vec![Value::Int(2), Value::Int(1), Value::Int(0)]),
                    ),
                    ("dest".into(), Value::Str(dst.to_string_lossy().into())),
                ])),
                &mut ctx,
            )
            .await
            .unwrap();
        let doc = LopdfDoc::load(&dst).unwrap();
        assert_eq!(page_order(&doc).len(), 3);
    }

    #[tokio::test]
    async fn remove_keeps_rest() {
        let dir = tempdir().unwrap();
        let src = dir.path().join("in.pdf");
        let dst = dir.path().join("out.pdf");
        make_blank_pdf(&src, 3);
        let mut ctx = ExecutionContext::default();
        MorphRemove
            .execute(
                Value::Map(BTreeMap::from([
                    ("path".into(), Value::Str(src.to_string_lossy().into())),
                    ("offsets".into(), Value::Array(vec![Value::Int(1)])),
                    ("dest".into(), Value::Str(dst.to_string_lossy().into())),
                ])),
                &mut ctx,
            )
            .await
            .unwrap();
        let doc = LopdfDoc::load(&dst).unwrap();
        assert_eq!(page_order(&doc).len(), 2);
    }
}
