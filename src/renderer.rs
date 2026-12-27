use crate::barcode::encode_barcode;
use crate::database::DatabaseConnection;
use crate::model::*;
use base64::Engine;
use chrono::Local;
use image::{imageops, DynamicImage, Rgba, RgbaImage};
use std::io::Write;
use std::path::Path;
use std::process::Command;

const MM_TO_PT: f32 = 72.0 / 25.4;

/// A single resolved print item: database row index (if connected) + serial counter.
#[derive(Debug, Clone)]
pub struct PrintJobItem {
    pub row_idx: Option<usize>,
    pub serial_index: i64,
}

/// Resolve a `DataSource` (plus transforms) for a specific record and serial index.
pub fn resolve_data_source(
    doc: &LabelDocument,
    db: &DatabaseConnection,
    ds: &DataSource,
    transforms: &DataTransforms,
    row_idx: Option<usize>,
    serial_index: i64,
) -> String {
    let raw = match ds {
        DataSource::Embedded { value } => value.clone(),
        DataSource::DatabaseField { column, fallback } => {
            if let Some(ri) = row_idx {
                db.cell(ri, column)
                    .map(|s| s.to_string())
                    .unwrap_or_else(|| fallback.clone())
            } else if db.is_connected() {
                db.cell(db.current_record_idx, column)
                    .map(|s| s.to_string())
                    .unwrap_or_else(|| fallback.clone())
            } else {
                fallback.clone()
            }
        }
        DataSource::Named { name } => doc
            .named_sources
            .iter()
            .find(|n| n.name.eq_ignore_ascii_case(name))
            .map(|n| n.value.clone())
            .unwrap_or_default(),
        DataSource::Clock { format } => {
            let fmt = if format.trim().is_empty() { "%Y-%m-%d %H:%M" } else { format.as_str() };
            Local::now().format(fmt).to_string()
        }
        DataSource::Template { pattern } => expand_template(doc, db, pattern, row_idx),
    };
    transforms.apply(&raw, serial_index)
}

/// Replace `{{FieldOrNamedSource}}` placeholders inside multi-part text or table cells.
pub fn expand_template(
    doc: &LabelDocument,
    db: &DatabaseConnection,
    pattern: &str,
    row_idx: Option<usize>,
) -> String {
    let mut out = String::with_capacity(pattern.len() + 32);
    let mut rest = pattern;
    while let Some(start) = rest.find("{{") {
        out.push_str(&rest[..start]);
        let after = &rest[start + 2..];
        if let Some(end) = after.find("}}") {
            let key = after[..end].trim();
            let val = if key.eq_ignore_ascii_case("date") {
                Local::now().format("%Y-%m-%d").to_string()
            } else if key.eq_ignore_ascii_case("time") {
                Local::now().format("%H:%M:%S").to_string()
            } else if let Some(ri) = row_idx.or(if db.is_connected() { Some(db.current_record_idx) } else { None }) {
                db.cell(ri, key)
                    .map(|s| s.to_string())
                    .or_else(|| {
                        doc.named_sources
                            .iter()
                            .find(|n| n.name.eq_ignore_ascii_case(key))
                            .map(|n| n.value.clone())
                    })
                    .unwrap_or_else(|| format!("[{key}]"))
            } else {
                doc.named_sources
                    .iter()
                    .find(|n| n.name.eq_ignore_ascii_case(key))
                    .map(|n| n.value.clone())
                    .unwrap_or_else(|| format!("[{key}]"))
            };
            out.push_str(&val);
            rest = &after[end + 2..];
        } else {
            out.push_str("{{");
            rest = after;
        }
    }
    out.push_str(rest);
    out
}

const MAX_IMAGE_BYTES: usize = 12 * 1024 * 1024; // 12 MB cap (CWE-400)
const MAX_IMAGE_DIM: u32 = 8192; // 8K max dimension cap against decompression bombs

/// Load a decoded `DynamicImage` from an `ImageProps` (embedded base64 first, then validated file path).
pub fn load_object_image(props: &ImageProps) -> Option<DynamicImage> {
    if let Some(b64) = &props.embedded_base64 {
        if b64.len() <= MAX_IMAGE_BYTES * 4 / 3 + 16 {
            if let Ok(bytes) = base64::engine::general_purpose::STANDARD.decode(b64) {
                if bytes.len() <= MAX_IMAGE_BYTES {
                    if let Ok(img) = decode_image_bounded(std::io::Cursor::new(bytes)) {
                        return Some(apply_image_filters(img, props));
                    }
                }
            }
        }
    }
    let trimmed = props.path.trim();
    if !trimmed.is_empty() {
        let p = Path::new(trimmed);
        if let Ok(meta) = std::fs::metadata(p) {
            if meta.is_file() && meta.len() <= MAX_IMAGE_BYTES as u64 {
                if let Ok(file) = std::fs::File::open(p) {
                    if let Ok(img) = decode_image_bounded(std::io::BufReader::new(file)) {
                        return Some(apply_image_filters(img, props));
                    }
                }
            }
        }
    }
    None
}

fn decode_image_bounded<R: std::io::BufRead + std::io::Seek>(reader: R) -> Result<DynamicImage, String> {
    let mut rdr = image::ImageReader::new(reader)
        .with_guessed_format()
        .map_err(|e| format!("Image format error: {e}"))?;
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(MAX_IMAGE_DIM);
    limits.max_image_height = Some(MAX_IMAGE_DIM);
    limits.max_alloc = Some(128 * 1024 * 1024); // 128 MB max decoded bitmap
    rdr.limits(limits);
    rdr.decode().map_err(|e| format!("Image decode error: {e}"))
}

/// Sanitize ZPL II field data to prevent `^XA`/`^XZ`/`^FD` command injection (OWASP A03).
fn sanitize_zpl_field(s: &str) -> String {
    s.chars()
        .filter_map(|c| match c {
            '^' | '~' => Some(' '),
            '\r' => None,
            '\n' => Some(' '),
            c if c.is_control() => None,
            c => Some(c),
        })
        .collect()
}

/// Sanitize EPL2 / TSPL2 quoted command field strings (prevents breaking out of `"..."` commands).
fn sanitize_quoted_cmd(s: &str) -> String {
    s.chars()
        .filter_map(|c| match c {
            '"' => Some('\''),
            '\r' | '\n' => Some(' '),
            c if c.is_control() => None,
            c => Some(c),
        })
        .collect()
}

/// Escape XML/SVG text safely against markup injection.
fn xml_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            c => out.push(c),
        }
    }
    out
}

fn apply_image_filters(img: DynamicImage, props: &ImageProps) -> DynamicImage {
    if !props.grayscale && !props.threshold_thermal {
        return img;
    }
    let gray = img.to_luma8();
    let mut out = RgbaImage::new(gray.width(), gray.height());
    for (x, y, px) in gray.enumerate_pixels() {
        let v = if props.threshold_thermal {
            if px[0] >= props.threshold_level { 255 } else { 0 }
        } else {
            px[0]
        };
        let a = (props.opacity.clamp(0.0, 1.0) * 255.0) as u8;
        out.put_pixel(x, y, Rgba([v, v, v, a]));
    }
    DynamicImage::ImageRgba8(out)
}

/// Enumerate real printers installed on Windows (falls back to PDF printer on other platforms).
pub fn list_system_printers() -> Vec<String> {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        if let Ok(output) = Command::new("powershell")
            .creation_flags(CREATE_NO_WINDOW)
            .args([
                "-NoProfile",
                "-NonInteractive",
                "-Command",
                "Get-Printer | Select-Object -ExpandProperty Name",
            ])
            .output()
        {
            if output.status.success() {
                let text = String::from_utf8_lossy(&output.stdout);
                let mut list: Vec<String> = text
                    .lines()
                    .map(|l| l.trim().to_string())
                    .filter(|l| !l.is_empty())
                    .collect();
                if !list.is_empty() {
                    list.sort();
                    return list;
                }
            }
        }
    }
    vec!["Microsoft Print to PDF".to_string()]
}

/// Pure-Rust Vector PDF 1.4 multi-page generator (exact physical mm dimensions, vector barcodes!).
pub fn export_pdf(
    doc: &LabelDocument,
    db: &DatabaseConnection,
    items: &[PrintJobItem],
    out_path: &Path,
) -> Result<(), String> {
    let bytes = build_pdf_bytes(doc, db, items)?;
    std::fs::write(out_path, bytes).map_err(|e| format!("Failed to write PDF: {e}"))
}

pub fn build_pdf_bytes(
    doc: &LabelDocument,
    db: &DatabaseConnection,
    items: &[PrintJobItem],
) -> Result<Vec<u8>, String> {
    let job_items: Vec<PrintJobItem> = if items.is_empty() {
        vec![PrintJobItem {
            row_idx: if db.is_connected() { Some(db.current_record_idx) } else { None },
            serial_index: 0,
        }]
    } else {
        items.to_vec()
    };

    let page_w_pt = doc.page.page_w_mm.max(10.0) * MM_TO_PT;
    let page_h_pt = doc.page.page_h_mm.max(10.0) * MM_TO_PT;
    let per_page = doc.page.labels_per_page();
    let num_pages = (job_items.len() + per_page - 1) / per_page;

    // PDF object layout:
    // 1: Catalog
    // 2: Pages
    // 3: Font Helvetica (F1)
    // 4: Font Helvetica-Bold (F2)
    // 5: Font Helvetica-Oblique (F3)
    // 6: Font Courier (F4)
    // Then pairs of (Page, Content) for each page, plus optional Image XObjects.
    let mut objects: Vec<Vec<u8>> = Vec::new();
    let mut push_obj = |body: Vec<u8>| -> usize {
        objects.push(body);
        objects.len()
    };

    let _catalog_id = push_obj(Vec::new()); // 1
    let _pages_id = push_obj(Vec::new()); // 2
    let _f1 = push_obj(b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>".to_vec());
    let _f2 = push_obj(b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica-Bold /Encoding /WinAnsiEncoding >>".to_vec());
    let _f3 = push_obj(b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica-Oblique /Encoding /WinAnsiEncoding >>".to_vec());
    let _f4 = push_obj(b"<< /Type /Font /Subtype /Type1 /BaseFont /Courier /Encoding /WinAnsiEncoding >>".to_vec());

    // Pre-register any image objects as Flate-compressed RGB XObjects.
    let mut img_xobjects: std::collections::HashMap<String, (usize, String)> = std::collections::HashMap::new();
    let mut img_counter = 0usize;
    for obj in &doc.objects {
        if let ObjectKind::Image(ip) = &obj.kind {
            if let Some(img) = load_object_image(ip) {
                let rgb = img.to_rgb8();
                let (w, h) = rgb.dimensions();
                let raw = rgb.into_raw();
                let mut enc = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::fast());
                let _ = enc.write_all(&raw);
                if let Ok(compressed) = enc.finish() {
                    let header = format!(
                        "<< /Type /XObject /Subtype /Image /Width {w} /Height {h} /ColorSpace /DeviceRGB /BitsPerComponent 8 /Filter /FlateDecode /Length {} >>\nstream\n",
                        compressed.len()
                    );
                    let mut body = header.into_bytes();
                    body.extend_from_slice(&compressed);
                    body.extend_from_slice(b"\nendstream");
                    let oid = push_obj(body);
                    img_counter += 1;
                    img_xobjects.insert(obj.id.clone(), (oid, format!("Im{img_counter}")));
                }
            }
        }
    }

    let mut page_ids = Vec::with_capacity(num_pages);

    for p_idx in 0..num_pages {
        let mut s = String::with_capacity(4096);
        let start = p_idx * per_page;
        let end = (start + per_page).min(job_items.len());

        for (slot, item) in job_items[start..end].iter().enumerate() {
            let (ox_mm, oy_mm) = doc.page.label_origin_on_page(slot);
            let lw = doc.page.label_w_mm;
            let lh = doc.page.label_h_mm;

            // Optional label background fill
            let bg = doc.page.background;
            if bg.a > 0 && !(bg.r == 255 && bg.g == 255 && bg.b == 255) {
                let (r, g, b) = bg.to_pdf_rgb();
                s.push_str(&format!("q {r:.3} {g:.3} {b:.3} rg "));
                pdf_rect(&mut s, ox_mm * MM_TO_PT, page_h_pt - (oy_mm + lh) * MM_TO_PT, lw * MM_TO_PT, lh * MM_TO_PT);
                s.push_str(" f Q\n");
            }

            // Optional crop / cut marks
            if doc.page.show_crop_marks {
                let lx = ox_mm * MM_TO_PT;
                let rx = (ox_mm + lw) * MM_TO_PT;
                let ty = page_h_pt - oy_mm * MM_TO_PT;
                let by = page_h_pt - (oy_mm + lh) * MM_TO_PT;
                let m = 2.0 * MM_TO_PT;
                s.push_str("q 0.65 0.65 0.65 RG 0.35 w ");
                s.push_str(&format!("{lx:.2} {ty:.2} m {:.2} {ty:.2} l S ", lx - m));
                s.push_str(&format!("{lx:.2} {ty:.2} m {lx:.2} {:.2} l S ", ty + m));
                s.push_str(&format!("{rx:.2} {ty:.2} m {:.2} {ty:.2} l S ", rx + m));
                s.push_str(&format!("{rx:.2} {ty:.2} m {rx:.2} {:.2} l S ", ty + m));
                s.push_str(&format!("{lx:.2} {by:.2} m {:.2} {by:.2} l S ", lx - m));
                s.push_str(&format!("{lx:.2} {by:.2} m {lx:.2} {:.2} l S ", by - m));
                s.push_str(&format!("{rx:.2} {by:.2} m {:.2} {by:.2} l S ", rx + m));
                s.push_str(&format!("{rx:.2} {by:.2} m {rx:.2} {:.2} l S ", by - m));
                s.push_str("Q\n");
            }

            // Draw objects in layer order
            for layer in &doc.layers {
                if !layer.visible || !layer.printable {
                    continue;
                }
                for obj in doc.objects.iter().filter(|o| o.layer_id == layer.id && o.visible && o.printable) {
                    let abs_x = (ox_mm + obj.x_mm) * MM_TO_PT;
                    let abs_top = oy_mm + obj.y_mm;
                    let abs_w = obj.w_mm * MM_TO_PT;
                    let abs_h = obj.h_mm * MM_TO_PT;
                    let abs_y = page_h_pt - (abs_top + obj.h_mm) * MM_TO_PT;

                    // Wrap in optional rotation transform around center
                    let rotated = obj.rotation_deg.abs() > 0.01;
                    s.push_str("q\n");
                    if rotated {
                        let cx = abs_x + abs_w * 0.5;
                        let cy = abs_y + abs_h * 0.5;
                        let rad = (-obj.rotation_deg).to_radians();
                        let (sn, cs) = rad.sin_cos();
                        s.push_str(&format!("1 0 0 1 {cx:.2} {cy:.2} cm {cs:.5} {sn:.5} {:.5} {cs:.5} 0 0 cm 1 0 0 1 {:.2} {:.2} cm\n", -sn, -cx, -cy));
                    }

                    match &obj.kind {
                        ObjectKind::Shape(sp) => {
                            if sp.line_style == LineStyle::Dashed {
                                s.push_str("[3 2] 0 d ");
                            } else if sp.line_style == LineStyle::Dotted {
                                s.push_str("[1 1.5] 0 d ");
                            }
                            let sw = (sp.stroke_width_mm * MM_TO_PT).max(0.2);
                            let (sr, sg, sb) = sp.stroke.to_pdf_rgb();
                            s.push_str(&format!("{sw:.2} w {sr:.3} {sg:.3} {sb:.3} RG "));
                            if let Some(fill) = sp.fill {
                                let (fr, fg, fb) = fill.to_pdf_rgb();
                                s.push_str(&format!("{fr:.3} {fg:.3} {fb:.3} rg "));
                            }
                            match sp.kind {
                                ShapeKind::Rectangle => pdf_rect(&mut s, abs_x, abs_y, abs_w, abs_h),
                                ShapeKind::RoundedRect => pdf_round_rect(&mut s, abs_x, abs_y, abs_w, abs_h, (sp.corner_radius_mm * MM_TO_PT).min(abs_w.min(abs_h) * 0.45)),
                                ShapeKind::Ellipse => pdf_ellipse(&mut s, abs_x, abs_y, abs_w, abs_h),
                                ShapeKind::Triangle => {
                                    s.push_str(&format!(
                                        "{:.2} {:.2} m {:.2} {:.2} l {:.2} {:.2} l h ",
                                        abs_x + abs_w * 0.5, abs_y + abs_h,
                                        abs_x + abs_w, abs_y,
                                        abs_x, abs_y
                                    ));
                                }
                                ShapeKind::Diamond => {
                                    s.push_str(&format!(
                                        "{:.2} {:.2} m {:.2} {:.2} l {:.2} {:.2} l {:.2} {:.2} l h ",
                                        abs_x + abs_w * 0.5, abs_y + abs_h,
                                        abs_x + abs_w, abs_y + abs_h * 0.5,
                                        abs_x + abs_w * 0.5, abs_y,
                                        abs_x, abs_y + abs_h * 0.5
                                    ));
                                }
                            }
                            if sp.fill.is_some() && sp.stroke.a > 0 && sp.stroke_width_mm > 0.0 {
                                s.push_str("B\n");
                            } else if sp.fill.is_some() {
                                s.push_str("f\n");
                            } else {
                                s.push_str("S\n");
                            }
                        }
                        ObjectKind::Line(lp) => {
                            let (sr, sg, sb) = lp.stroke.to_pdf_rgb();
                            let sw = (lp.stroke_width_mm * MM_TO_PT).max(0.2);
                            if lp.line_style == LineStyle::Dashed {
                                s.push_str("[3 2] 0 d ");
                            } else if lp.line_style == LineStyle::Dotted {
                                s.push_str("[1 1.5] 0 d ");
                            }
                            let (x1, y1, x2, y2) = if lp.flip_vertical {
                                (abs_x, abs_y, abs_x + abs_w, abs_y + abs_h)
                            } else if abs_h < abs_w * 0.15 {
                                let mid = abs_y + abs_h * 0.5;
                                (abs_x, mid, abs_x + abs_w, mid)
                            } else if abs_w < abs_h * 0.15 {
                                let mid = abs_x + abs_w * 0.5;
                                (mid, abs_y, mid, abs_y + abs_h)
                            } else {
                                (abs_x, abs_y + abs_h, abs_x + abs_w, abs_y)
                            };
                            s.push_str(&format!("{sw:.2} w {sr:.3} {sg:.3} {sb:.3} RG {x1:.2} {y1:.2} m {x2:.2} {y2:.2} l S\n"));
                        }
                        ObjectKind::Text(tp) => {
                            let val = resolve_data_source(doc, db, &obj.data_source, &obj.transforms, item.row_idx, item.serial_index);
                            if let Some(bgc) = tp.inverse_bg {
                                let (fr, fg, fb) = bgc.to_pdf_rgb();
                                s.push_str(&format!("{fr:.3} {fg:.3} {fb:.3} rg "));
                                pdf_rect(&mut s, abs_x, abs_y, abs_w, abs_h);
                                s.push_str(" f\n");
                            }
                            let font = if tp.bold { "/F2" } else if tp.italic { "/F3" } else { "/F1" };
                            let fsz = tp.font_size_pt.max(3.0);
                            let (tr, tg, tb) = tp.color.to_pdf_rgb();
                            let lines = wrap_text_approx(&val, abs_w, fsz, tp.wrap);
                            let line_step = fsz * tp.line_height.max(1.0);
                            s.push_str(&format!("{tr:.3} {tg:.3} {tb:.3} rg\n"));
                            for (li, line) in lines.iter().enumerate() {
                                let est_w = line.chars().count() as f32 * fsz * 0.52;
                                let lx = match tp.align {
                                    TextAlign::Left => abs_x + 0.5,
                                    TextAlign::Center => abs_x + (abs_w - est_w).max(0.0) * 0.5,
                                    TextAlign::Right => abs_x + (abs_w - est_w).max(0.0) - 0.5,
                                };
                                let ly = abs_y + abs_h - fsz * 0.9 - li as f32 * line_step;
                                if ly < abs_y - 2.0 {
                                    break;
                                }
                                let esc = pdf_escape(line);
                                s.push_str(&format!("BT {font} {fsz:.2} Tf {lx:.2} {ly:.2} Td ({esc}) Tj ET\n"));
                            }
                        }
                        ObjectKind::Barcode(bp) => {
                            let val = resolve_data_source(doc, db, &obj.data_source, &obj.transforms, item.row_idx, item.serial_index);
                            if bp.bg_color.a > 0 {
                                let (br, bg, bb) = bp.bg_color.to_pdf_rgb();
                                s.push_str(&format!("{br:.3} {bg:.3} {bb:.3} rg "));
                                pdf_rect(&mut s, abs_x, abs_y, abs_w, abs_h);
                                s.push_str(" f\n");
                            }
                            if let Ok(mat) = encode_barcode(bp.symbology, &val, bp.qr_ec, bp.quiet_zone_modules) {
                                let hr_h = if bp.show_human_readable && !mat.is_2d {
                                    (bp.hr_font_size_pt * 1.25).min(abs_h * 0.35)
                                } else {
                                    0.0
                                };
                                let code_h = (abs_h - hr_h).max(2.0);
                                let code_y = abs_y + hr_h;
                                let (fr, fg, fb) = bp.fg_color.to_pdf_rgb();
                                s.push_str(&format!("{fr:.3} {fg:.3} {fb:.3} rg\n"));
                                if mat.is_2d {
                                    let cell = (abs_w / mat.width as f32).min(code_h / mat.height as f32);
                                    let ox = abs_x + (abs_w - cell * mat.width as f32) * 0.5;
                                    let oy = code_y + (code_h - cell * mat.height as f32) * 0.5;
                                    for ry in 0..mat.height {
                                        for (rx, rw) in mat.row_runs(ry) {
                                            let bx = ox + rx as f32 * cell;
                                            let by = oy + (mat.height - 1 - ry) as f32 * cell;
                                            pdf_rect(&mut s, bx, by, rw as f32 * cell + 0.05, cell + 0.05);
                                            s.push_str(" f ");
                                        }
                                    }
                                    s.push('\n');
                                } else {
                                    let bar_w = abs_w / mat.width as f32;
                                    for (rx, rw) in mat.row_runs(0) {
                                        let bx = abs_x + rx as f32 * bar_w;
                                        pdf_rect(&mut s, bx, code_y, rw as f32 * bar_w, code_h);
                                        s.push_str(" f ");
                                    }
                                    s.push('\n');
                                }
                                if bp.show_human_readable && !mat.is_2d {
                                    let fsz = bp.hr_font_size_pt.clamp(4.0, hr_h.max(4.0));
                                    let txt = &mat.encoded_text;
                                    let est_w = txt.chars().count() as f32 * fsz * 0.55;
                                    let tx = abs_x + (abs_w - est_w).max(0.0) * 0.5;
                                    let ty = abs_y + 0.8;
                                    let esc = pdf_escape(txt);
                                    s.push_str(&format!("BT /F4 {fsz:.2} Tf {tx:.2} {ty:.2} Td ({esc}) Tj ET\n"));
                                }
                            }
                        }
                        ObjectKind::Image(_) => {
                            if let Some((_, name)) = img_xobjects.get(&obj.id) {
                                s.push_str(&format!("{abs_w:.2} 0 0 {abs_h:.2} {abs_x:.2} {abs_y:.2} cm /{name} Do\n"));
                            }
                        }
                        ObjectKind::Table(tp) => {
                            let rows = tp.rows.max(1);
                            let cols = tp.cols.max(1);
                            let cw = abs_w / cols as f32;
                            let rh = abs_h / rows as f32;
                            let sw = (tp.border_width_mm * MM_TO_PT).max(0.2);
                            for r in 0..rows {
                                for c in 0..cols {
                                    let cx = abs_x + c as f32 * cw;
                                    let cy = abs_y + (rows - 1 - r) as f32 * rh;
                                    if r == 0 && tp.header_row {
                                        let (hr, hg, hb) = tp.header_bg.to_pdf_rgb();
                                        s.push_str(&format!("{hr:.3} {hg:.3} {hb:.3} rg "));
                                        pdf_rect(&mut s, cx, cy, cw, rh);
                                        s.push_str(" f ");
                                    }
                                    let (br, bg, bb) = tp.border_color.to_pdf_rgb();
                                    s.push_str(&format!("{sw:.2} w {br:.3} {bg:.3} {bb:.3} RG "));
                                    pdf_rect(&mut s, cx, cy, cw, rh);
                                    s.push_str(" S ");
                                    let raw_cell = tp.cells.get(r).and_then(|row| row.get(c)).map(|x| x.as_str()).unwrap_or("");
                                    let txt = expand_template(doc, db, raw_cell, item.row_idx);
                                    let (tr, tg, tb) = if r == 0 && tp.header_row {
                                        tp.header_fg.to_pdf_rgb()
                                    } else {
                                        (0.0, 0.0, 0.0)
                                    };
                                    let font = if r == 0 && tp.header_row { "/F2" } else { "/F1" };
                                    let fsz = tp.font_size_pt.min(rh * 0.65).max(3.5);
                                    let esc = pdf_escape(&txt);
                                    s.push_str(&format!("{tr:.3} {tg:.3} {tb:.3} rg BT {font} {fsz:.2} Tf {:.2} {:.2} Td ({esc}) Tj ET\n", cx + 2.0, cy + (rh - fsz) * 0.45));
                                }
                            }
                        }
                    }

                    s.push_str("Q\n");
                }
            }
        }

        let content_bytes = s.into_bytes();
        let content_hdr = format!("<< /Length {} >>\nstream\n", content_bytes.len());
        let mut content_obj = content_hdr.into_bytes();
        content_obj.extend_from_slice(&content_bytes);
        content_obj.extend_from_slice(b"\nendstream");
        let cid = push_obj(content_obj);

        let mut xobj_res = String::new();
        if !img_xobjects.is_empty() {
            xobj_res.push_str(" /XObject << ");
            for (oid, name) in img_xobjects.values() {
                xobj_res.push_str(&format!("/{name} {oid} 0 R "));
            }
            xobj_res.push_str(">>");
        }
        let page_body = format!(
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {page_w_pt:.2} {page_h_pt:.2}] /Resources << /Font << /F1 3 0 R /F2 4 0 R /F3 5 0 R /F4 6 0 R >>{xobj_res} >> /Contents {cid} 0 R >>"
        );
        let pid = push_obj(page_body.into_bytes());
        page_ids.push(pid);
    }

    objects[0] = b"<< /Type /Catalog /Pages 2 0 R >>".to_vec();
    let kids: String = page_ids.iter().map(|id| format!("{id} 0 R")).collect::<Vec<_>>().join(" ");
    objects[1] = format!("<< /Type /Pages /Kids [{kids}] /Count {} >>", page_ids.len()).into_bytes();

    // Serialize PDF with accurate xref byte offsets.
    let mut out = Vec::new();
    out.extend_from_slice(b"%PDF-1.4\n%\xE2\xE3\xCF\xD3\n");
    let mut offsets = vec![0usize];
    for (i, body) in objects.iter().enumerate() {
        offsets.push(out.len());
        out.extend_from_slice(format!("{} 0 obj\n", i + 1).as_bytes());
        out.extend_from_slice(body);
        out.extend_from_slice(b"\nendobj\n");
    }
    let xref_pos = out.len();
    out.extend_from_slice(format!("xref\n0 {}\n0000000000 65535 f \n", objects.len() + 1).as_bytes());
    for off in offsets.iter().skip(1) {
        out.extend_from_slice(format!("{off:010} 00000 n \n").as_bytes());
    }
    out.extend_from_slice(
        format!(
            "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref_pos}\n%%EOF\n",
            objects.len() + 1
        )
        .as_bytes(),
    );
    Ok(out)
}

fn pdf_rect(s: &mut String, x: f32, y: f32, w: f32, h: f32) {
    s.push_str(&format!("{x:.2} {y:.2} {w:.2} {h:.2} re"));
}

fn pdf_round_rect(s: &mut String, x: f32, y: f32, w: f32, h: f32, r: f32) {
    let k = 0.55228475 * r;
    s.push_str(&format!(
        "{:.2} {:.2} m {:.2} {:.2} l {:.2} {:.2} {:.2} {:.2} {:.2} {:.2} c {:.2} {:.2} l {:.2} {:.2} {:.2} {:.2} {:.2} {:.2} c {:.2} {:.2} l {:.2} {:.2} {:.2} {:.2} {:.2} {:.2} c {:.2} {:.2} l {:.2} {:.2} {:.2} {:.2} {:.2} {:.2} c h ",
        x + r, y,
        x + w - r, y,
        x + w - r + k, y, x + w, y + r - k, x + w, y + r,
        x + w, y + h - r,
        x + w, y + h - r + k, x + w - r + k, y + h, x + w - r, y + h,
        x + r, y + h,
        x + r - k, y + h, x, y + h - r + k, x, y + h - r,
        x, y + r,
        x, y + r - k, x + r - k, y, x + r, y
    ));
}

fn pdf_ellipse(s: &mut String, x: f32, y: f32, w: f32, h: f32) {
    let cx = x + w * 0.5;
    let cy = y + h * 0.5;
    let rx = w * 0.5;
    let ry = h * 0.5;
    let kx = rx * 0.55228475;
    let ky = ry * 0.55228475;
    s.push_str(&format!(
        "{:.2} {:.2} m {:.2} {:.2} {:.2} {:.2} {:.2} {:.2} c {:.2} {:.2} {:.2} {:.2} {:.2} {:.2} c {:.2} {:.2} {:.2} {:.2} {:.2} {:.2} c {:.2} {:.2} {:.2} {:.2} {:.2} {:.2} c h ",
        cx + rx, cy,
        cx + rx, cy + ky, cx + kx, cy + ry, cx, cy + ry,
        cx - kx, cy + ry, cx - rx, cy + ky, cx - rx, cy,
        cx - rx, cy - ky, cx - kx, cy - ry, cx, cy - ry,
        cx + kx, cy - ry, cx + rx, cy - ky, cx + rx, cy
    ));
}

fn pdf_escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '(' => out.push_str("\\("),
            ')' => out.push_str("\\)"),
            '•' => out.push('*'),
            '–' | '—' => out.push('-'),
            '×' => out.push('x'),
            c if c.is_ascii() && !c.is_ascii_control() => out.push(c),
            _ => out.push('?'),
        }
    }
    out
}

fn wrap_text_approx(text: &str, max_w_pt: f32, font_size_pt: f32, wrap: bool) -> Vec<String> {
    let max_chars = ((max_w_pt / (font_size_pt * 0.52)).floor() as usize).max(1);
    let mut lines = Vec::new();
    for para in text.split('\n') {
        if !wrap || para.chars().count() <= max_chars {
            lines.push(para.to_string());
            continue;
        }
        let mut cur = String::new();
        for word in para.split_whitespace() {
            if cur.is_empty() {
                cur.push_str(word);
            } else if cur.chars().count() + 1 + word.chars().count() <= max_chars {
                cur.push(' ');
                cur.push_str(word);
            } else {
                lines.push(cur);
                cur = word.to_string();
            }
        }
        if !cur.is_empty() {
            lines.push(cur);
        }
    }
    if lines.is_empty() {
        lines.push(String::new());
    }
    lines
}

/// Export a single label to crisp editable vector SVG (exact mm viewBox).
pub fn build_svg(doc: &LabelDocument, db: &DatabaseConnection, row_idx: Option<usize>, serial_index: i64) -> String {
    let w = doc.page.label_w_mm;
    let h = doc.page.label_h_mm;
    let mut s = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<svg xmlns="http://www.w3.org/2000/svg" width="{w:.2}mm" height="{h:.2}mm" viewBox="0 0 {w:.2} {h:.2}">
  <rect x="0" y="0" width="{w:.2}" height="{h:.2}" rx="{:.2}" fill="{}"/>
"#,
        doc.page.corner_radius_mm,
        doc.page.background.to_hex()
    );

    for layer in &doc.layers {
        if !layer.visible || !layer.printable {
            continue;
        }
        for obj in doc.objects.iter().filter(|o| o.layer_id == layer.id && o.visible && o.printable) {
            let cx = obj.x_mm + obj.w_mm * 0.5;
            let cy = obj.y_mm + obj.h_mm * 0.5;
            let tf = if obj.rotation_deg.abs() > 0.01 {
                format!(r#" transform="rotate({:.2} {cx:.2} {cy:.2})""#, obj.rotation_deg)
            } else {
                String::new()
            };
            match &obj.kind {
                ObjectKind::Shape(sp) => {
                    let fill = sp.fill.map(|c| c.to_hex()).unwrap_or_else(|| "none".to_string());
                    let stroke = sp.stroke.to_hex();
                    let sw = sp.stroke_width_mm;
                    match sp.kind {
                        ShapeKind::Ellipse => {
                            s.push_str(&format!(
                                r#"  <ellipse cx="{cx:.2}" cy="{cy:.2}" rx="{:.2}" ry="{:.2}" fill="{fill}" stroke="{stroke}" stroke-width="{sw:.2}"{tf}/>
"#,
                                obj.w_mm * 0.5, obj.h_mm * 0.5
                            ));
                        }
                        ShapeKind::RoundedRect | ShapeKind::Rectangle => {
                            let rx = if sp.kind == ShapeKind::RoundedRect { sp.corner_radius_mm } else { 0.0 };
                            s.push_str(&format!(
                                r#"  <rect x="{:.2}" y="{:.2}" width="{:.2}" height="{:.2}" rx="{rx:.2}" fill="{fill}" stroke="{stroke}" stroke-width="{sw:.2}"{tf}/>
"#,
                                obj.x_mm, obj.y_mm, obj.w_mm, obj.h_mm
                            ));
                        }
                        ShapeKind::Triangle => {
                            s.push_str(&format!(
                                r#"  <polygon points="{:.2},{:.2} {:.2},{:.2} {:.2},{:.2}" fill="{fill}" stroke="{stroke}" stroke-width="{sw:.2}"{tf}/>
"#,
                                obj.x_mm + obj.w_mm * 0.5, obj.y_mm,
                                obj.x_mm + obj.w_mm, obj.y_mm + obj.h_mm,
                                obj.x_mm, obj.y_mm + obj.h_mm
                            ));
                        }
                        ShapeKind::Diamond => {
                            s.push_str(&format!(
                                r#"  <polygon points="{:.2},{:.2} {:.2},{:.2} {:.2},{:.2} {:.2},{:.2}" fill="{fill}" stroke="{stroke}" stroke-width="{sw:.2}"{tf}/>
"#,
                                obj.x_mm + obj.w_mm * 0.5, obj.y_mm,
                                obj.x_mm + obj.w_mm, obj.y_mm + obj.h_mm * 0.5,
                                obj.x_mm + obj.w_mm * 0.5, obj.y_mm + obj.h_mm,
                                obj.x_mm, obj.y_mm + obj.h_mm * 0.5
                            ));
                        }
                    }
                }
                ObjectKind::Line(lp) => {
                    let y = obj.y_mm + obj.h_mm * 0.5;
                    s.push_str(&format!(
                        r#"  <line x1="{:.2}" y1="{y:.2}" x2="{:.2}" y2="{y:.2}" stroke="{}" stroke-width="{:.2}"{tf}/>
"#,
                        obj.x_mm, obj.x_mm + obj.w_mm, lp.stroke.to_hex(), lp.stroke_width_mm
                    ));
                }
                ObjectKind::Text(tp) => {
                    let val = resolve_data_source(doc, db, &obj.data_source, &obj.transforms, row_idx, serial_index);
                    let fsz_mm = tp.font_size_pt * 25.4 / 72.0;
                    let anchor = match tp.align {
                        TextAlign::Left => "start",
                        TextAlign::Center => "middle",
                        TextAlign::Right => "end",
                    };
                    let tx = match tp.align {
                        TextAlign::Left => obj.x_mm,
                        TextAlign::Center => obj.x_mm + obj.w_mm * 0.5,
                        TextAlign::Right => obj.x_mm + obj.w_mm,
                    };
                    let weight = if tp.bold { "bold" } else { "normal" };
                    for (i, line) in val.lines().enumerate() {
                        let ty = obj.y_mm + fsz_mm * (1.0 + i as f32 * tp.line_height);
                        let esc = xml_escape(line);
                        s.push_str(&format!(
                            r#"  <text x="{tx:.2}" y="{ty:.2}" font-family="sans-serif" font-size="{fsz_mm:.2}" font-weight="{weight}" text-anchor="{anchor}" fill="{}"{tf}>{esc}</text>
"#,
                            tp.color.to_hex()
                        ));
                    }
                }
                ObjectKind::Barcode(bp) => {
                    let val = resolve_data_source(doc, db, &obj.data_source, &obj.transforms, row_idx, serial_index);
                    if let Ok(mat) = encode_barcode(bp.symbology, &val, bp.qr_ec, bp.quiet_zone_modules) {
                        s.push_str(&format!(r#"  <g fill="{}"{tf}>"#, bp.fg_color.to_hex()));
                        let hr_mm = if bp.show_human_readable && !mat.is_2d { bp.hr_font_size_pt * 25.4 / 72.0 * 1.25 } else { 0.0 };
                        let ch = (obj.h_mm - hr_mm).max(1.0);
                        if mat.is_2d {
                            let cell = (obj.w_mm / mat.width as f32).min(ch / mat.height as f32);
                            let ox = obj.x_mm + (obj.w_mm - cell * mat.width as f32) * 0.5;
                            let oy = obj.y_mm + (ch - cell * mat.height as f32) * 0.5;
                            for ry in 0..mat.height {
                                for (rx, rw) in mat.row_runs(ry) {
                                    s.push_str(&format!(
                                        r#"<rect x="{:.3}" y="{:.3}" width="{:.3}" height="{:.3}"/>"#,
                                        ox + rx as f32 * cell, oy + ry as f32 * cell, rw as f32 * cell + 0.01, cell + 0.01
                                    ));
                                }
                            }
                        } else {
                            let bw = obj.w_mm / mat.width as f32;
                            for (rx, rw) in mat.row_runs(0) {
                                s.push_str(&format!(
                                    r#"<rect x="{:.3}" y="{:.3}" width="{:.3}" height="{ch:.3}"/>"#,
                                    obj.x_mm + rx as f32 * bw, obj.y_mm, rw as f32 * bw
                                ));
                            }
                        }
                        s.push_str("</g>\n");
                    }
                }
                ObjectKind::Table(_) | ObjectKind::Image(_) => {}
            }
        }
    }
    s.push_str("</svg>\n");
    s
}

/// Generate crisp raster PNG preview/export at requested DPI (203 / 300 / 600).
pub fn export_png(
    doc: &LabelDocument,
    db: &DatabaseConnection,
    row_idx: Option<usize>,
    serial_index: i64,
    dpi: u32,
    monochrome_dither: bool,
    out_path: &Path,
) -> Result<(), String> {
    let ppm = dpi as f32 / 25.4;
    let w = (doc.page.label_w_mm * ppm).round().max(32.0) as u32;
    let h = (doc.page.label_h_mm * ppm).round().max(32.0) as u32;
    let mut canvas = RgbaImage::from_pixel(w, h, Rgba([
        doc.page.background.r, doc.page.background.g, doc.page.background.b, 255
    ]));

    for layer in &doc.layers {
        if !layer.visible || !layer.printable { continue; }
        for obj in doc.objects.iter().filter(|o| o.layer_id == layer.id && o.visible && o.printable) {
            let ox = (obj.x_mm * ppm) as i64;
            let oy = (obj.y_mm * ppm) as i64;
            let ow = (obj.w_mm * ppm).max(1.0) as u32;
            let oh = (obj.h_mm * ppm).max(1.0) as u32;
            match &obj.kind {
                ObjectKind::Shape(sp) => {
                    if let Some(fill) = sp.fill {
                        fill_rect(&mut canvas, ox, oy, ow, oh, fill.to_rgba());
                    }
                    let sw = (sp.stroke_width_mm * ppm).round().max(1.0) as u32;
                    stroke_rect(&mut canvas, ox, oy, ow, oh, sw, sp.stroke.to_rgba());
                }
                ObjectKind::Line(lp) => {
                    let sw = (lp.stroke_width_mm * ppm).round().max(1.0) as u32;
                    fill_rect(&mut canvas, ox, oy + (oh as i64 / 2), ow, sw, lp.stroke.to_rgba());
                }
                ObjectKind::Barcode(bp) => {
                    let val = resolve_data_source(doc, db, &obj.data_source, &obj.transforms, row_idx, serial_index);
                    if let Ok(mat) = encode_barcode(bp.symbology, &val, bp.qr_ec, bp.quiet_zone_modules) {
                        fill_rect(&mut canvas, ox, oy, ow, oh, bp.bg_color.to_rgba());
                        if mat.is_2d {
                            let cell = (ow as f32 / mat.width as f32).min(oh as f32 / mat.height as f32);
                            let bx0 = ox as f32 + (ow as f32 - cell * mat.width as f32) * 0.5;
                            let by0 = oy as f32 + (oh as f32 - cell * mat.height as f32) * 0.5;
                            for ry in 0..mat.height {
                                for (rx, rw) in mat.row_runs(ry) {
                                    fill_rect(
                                        &mut canvas,
                                        (bx0 + rx as f32 * cell) as i64,
                                        (by0 + ry as f32 * cell) as i64,
                                        (rw as f32 * cell).ceil().max(1.0) as u32,
                                        cell.ceil().max(1.0) as u32,
                                        bp.fg_color.to_rgba(),
                                    );
                                }
                            }
                        } else {
                            let bw = ow as f32 / mat.width as f32;
                            for (rx, rw) in mat.row_runs(0) {
                                fill_rect(
                                    &mut canvas,
                                    (ox as f32 + rx as f32 * bw) as i64,
                                    oy,
                                    (rw as f32 * bw).ceil().max(1.0) as u32,
                                    oh,
                                    bp.fg_color.to_rgba(),
                                );
                            }
                        }
                    }
                }
                ObjectKind::Image(ip) => {
                    if let Some(img) = load_object_image(ip) {
                        let resized = img.resize_exact(ow, oh, imageops::FilterType::Triangle).to_rgba8();
                        imageops::overlay(&mut canvas, &resized, ox, oy);
                    }
                }
                _ => {}
            }
        }
    }

    if monochrome_dither {
        for px in canvas.pixels_mut() {
            let luma = (0.299 * px[0] as f32 + 0.587 * px[1] as f32 + 0.114 * px[2] as f32) as u8;
            let v = if luma >= 140 { 255 } else { 0 };
            *px = Rgba([v, v, v, 255]);
        }
    }

    canvas.save(out_path).map_err(|e| format!("Failed to save PNG: {e}"))
}

trait ToImageRgba {
    fn to_rgba(self) -> Rgba<u8>;
}
impl ToImageRgba for RgbaColor {
    fn to_rgba(self) -> Rgba<u8> { Rgba([self.r, self.g, self.b, self.a]) }
}

fn fill_rect(img: &mut RgbaImage, x: i64, y: i64, w: u32, h: u32, col: Rgba<u8>) {
    let iw = img.width() as i64;
    let ih = img.height() as i64;
    let x0 = x.max(0);
    let y0 = y.max(0);
    let x1 = (x + w as i64).min(iw);
    let y1 = (y + h as i64).min(ih);
    for py in y0..y1 {
        for px in x0..x1 {
            img.put_pixel(px as u32, py as u32, col);
        }
    }
}

fn stroke_rect(img: &mut RgbaImage, x: i64, y: i64, w: u32, h: u32, sw: u32, col: Rgba<u8>) {
    fill_rect(img, x, y, w, sw, col);
    fill_rect(img, x, y + h as i64 - sw as i64, w, sw, col);
    fill_rect(img, x, y, sw, h, col);
    fill_rect(img, x + w as i64 - sw as i64, y, sw, h, col);
}

/// Generate Zebra **ZPL II** command stream for direct thermal printing.
pub fn build_zpl(doc: &LabelDocument, db: &DatabaseConnection, items: &[PrintJobItem]) -> String {
    let dpmm = doc.page.dpi as f32 / 25.4;
    let pw = (doc.page.label_w_mm * dpmm).round() as u32;
    let ll = (doc.page.label_h_mm * dpmm).round() as u32;
    let job = if items.is_empty() {
        vec![PrintJobItem { row_idx: if db.is_connected() { Some(db.current_record_idx) } else { None }, serial_index: 0 }]
    } else { items.to_vec() };

    let mut out = String::new();
    for item in job {
        out.push_str(&format!("^XA\n^CI28\n^PW{pw}\n^LL{ll}\n^LH0,0\n"));
        for layer in &doc.layers {
            if !layer.visible || !layer.printable { continue; }
            for obj in doc.objects.iter().filter(|o| o.layer_id == layer.id && o.visible && o.printable) {
                let x = (obj.x_mm * dpmm).round() as i32;
                let y = (obj.y_mm * dpmm).round() as i32;
                let w = (obj.w_mm * dpmm).round().max(1.0) as u32;
                let h = (obj.h_mm * dpmm).round().max(1.0) as u32;
                match &obj.kind {
                    ObjectKind::Text(tp) => {
                        let val = resolve_data_source(doc, db, &obj.data_source, &obj.transforms, item.row_idx, item.serial_index);
                        let fh = ((tp.font_size_pt * 25.4 / 72.0) * dpmm).round().max(12.0) as u32;
                        let fw = (fh as f32 * 0.85) as u32;
                        out.push_str(&format!("^FO{x},{y}^A0N,{fh},{fw}^FB{w},4,0,{}^FD{}^FS\n",
                            match tp.align { TextAlign::Left => "L", TextAlign::Center => "C", TextAlign::Right => "R" },
                            sanitize_zpl_field(val.as_str()).replace('\n', "\\&")
                        ));
                    }
                    ObjectKind::Barcode(bp) => {
                        let val = sanitize_zpl_field(&resolve_data_source(doc, db, &obj.data_source, &obj.transforms, item.row_idx, item.serial_index));
                        match bp.symbology {
                            BarcodeSymbology::QrCode => {
                                let mag = (w.min(h) / 30).clamp(2, 10);
                                let ec = match bp.qr_ec { QrEcLevel::L => 'L', QrEcLevel::M => 'M', QrEcLevel::Q => 'Q', QrEcLevel::H => 'H' };
                                out.push_str(&format!("^FO{x},{y}^BQN,2,{mag}^FD{ec}A,{val}^FS\n"));
                            }
                            BarcodeSymbology::DataMatrix => {
                                let mod_sz = (w.min(h) / 18).clamp(2, 12);
                                out.push_str(&format!("^FO{x},{y}^BXN,{mod_sz},200^FD{val}^FS\n"));
                            }
                            BarcodeSymbology::Pdf417 => {
                                out.push_str(&format!("^FO{x},{y}^B7N,4,2,0,0,N^FD{val}^FS\n"));
                            }
                            BarcodeSymbology::Code39 => {
                                out.push_str(&format!("^FO{x},{y}^BY2,2,{h}^B3N,N,{h},{},N^FD{val}^FS\n", if bp.show_human_readable { "Y" } else { "N" }));
                            }
                            BarcodeSymbology::Ean13 => {
                                out.push_str(&format!("^FO{x},{y}^BY2,2,{h}^BEN,{h},{},N^FD{val}^FS\n", if bp.show_human_readable { "Y" } else { "N" }));
                            }
                            _ => {
                                let bh = if bp.show_human_readable { (h as f32 * 0.78) as u32 } else { h };
                                out.push_str(&format!("^FO{x},{y}^BY2,2,{bh}^BCN,{bh},{},N,N^FD{val}^FS\n", if bp.show_human_readable { "Y" } else { "N" }));
                            }
                        }
                    }
                    ObjectKind::Shape(sp) => {
                        let t = if sp.fill.is_some() { w.min(h) } else { (sp.stroke_width_mm * dpmm).round().max(1.0) as u32 };
                        out.push_str(&format!("^FO{x},{y}^GB{w},{h},{t}^FS\n"));
                    }
                    ObjectKind::Line(lp) => {
                        let t = (lp.stroke_width_mm * dpmm).round().max(2.0) as u32;
                        out.push_str(&format!("^FO{x},{y}^GB{w},{t},{t}^FS\n"));
                    }
                    _ => {}
                }
            }
        }
        out.push_str("^PQ1\n^XZ\n\n");
    }
    out
}

/// Generate **EPL2** command stream for Eltron / legacy Zebra thermal printers.
pub fn build_epl2(doc: &LabelDocument, db: &DatabaseConnection, items: &[PrintJobItem]) -> String {
    let dpmm = doc.page.dpi as f32 / 25.4;
    let pw = (doc.page.label_w_mm * dpmm).round() as u32;
    let ll = (doc.page.label_h_mm * dpmm).round() as u32;
    let job = if items.is_empty() {
        vec![PrintJobItem { row_idx: if db.is_connected() { Some(db.current_record_idx) } else { None }, serial_index: 0 }]
    } else { items.to_vec() };

    let mut out = String::new();
    for item in job {
        let gap_dots = (doc.page.gap_v_mm.max(0.0) * dpmm).round().max(16.0) as u32;
        out.push_str(&format!("N\nq{pw}\nQ{ll},{gap_dots}\n"));
        for obj in &doc.objects {
            if !doc.is_object_visible(obj) || !doc.is_object_printable(obj) { continue; }
            let x = (obj.x_mm * dpmm).round() as i32;
            let y = (obj.y_mm * dpmm).round() as i32;
            let w = (obj.w_mm * dpmm).round().max(1.0) as u32;
            let h = (obj.h_mm * dpmm).round().max(1.0) as u32;
            match &obj.kind {
                ObjectKind::Text(_) => {
                    let val = sanitize_quoted_cmd(&resolve_data_source(doc, db, &obj.data_source, &obj.transforms, item.row_idx, item.serial_index));
                    out.push_str(&format!("A{x},{y},0,3,1,1,N,\"{val}\"\n"));
                }
                ObjectKind::Barcode(bp) => {
                    let val = sanitize_quoted_cmd(&resolve_data_source(doc, db, &obj.data_source, &obj.transforms, item.row_idx, item.serial_index));
                    let hr = if bp.show_human_readable { "B" } else { "N" };
                    out.push_str(&format!("B{x},{y},0,1,2,4,{h},{hr},\"{val}\"\n"));
                }
                ObjectKind::Shape(sp) => {
                    let t = (sp.stroke_width_mm * dpmm).round().max(1.0) as u32;
                    out.push_str(&format!("X{x},{y},{t},{},{}\n", x + w as i32, y + h as i32));
                }
                ObjectKind::Line(lp) => {
                    let t = (lp.stroke_width_mm * dpmm).round().max(2.0) as u32;
                    out.push_str(&format!("LO{x},{y},{w},{t}\n"));
                }
                _ => {}
            }
        }
        out.push_str("P1\n\n");
    }
    out
}

/// Generate **TSPL2** command stream for TSC / Godex / Honeywell / Xprinter thermal printers.
pub fn build_tspl2(doc: &LabelDocument, db: &DatabaseConnection, items: &[PrintJobItem]) -> String {
    let dpmm = doc.page.dpi as f32 / 25.4;
    let job = if items.is_empty() {
        vec![PrintJobItem { row_idx: if db.is_connected() { Some(db.current_record_idx) } else { None }, serial_index: 0 }]
    } else { items.to_vec() };

    let mut out = String::new();
    for item in job {
        out.push_str(&format!(
            "SIZE {:.1} mm, {:.1} mm\nGAP {:.1} mm, 0 mm\nDIRECTION 1\nCLS\n",
            doc.page.label_w_mm, doc.page.label_h_mm, doc.page.gap_v_mm.max(0.0)
        ));
        for obj in &doc.objects {
            if !doc.is_object_visible(obj) || !doc.is_object_printable(obj) { continue; }
            let x = (obj.x_mm * dpmm).round() as i32;
            let y = (obj.y_mm * dpmm).round() as i32;
            let w = (obj.w_mm * dpmm).round().max(1.0) as u32;
            let h = (obj.h_mm * dpmm).round().max(1.0) as u32;
            match &obj.kind {
                ObjectKind::Text(_) => {
                    let val = sanitize_quoted_cmd(&resolve_data_source(doc, db, &obj.data_source, &obj.transforms, item.row_idx, item.serial_index));
                    out.push_str(&format!("TEXT {x},{y},\"3\",0,1,1,\"{val}\"\n"));
                }
                ObjectKind::Barcode(bp) => {
                    let val = sanitize_quoted_cmd(&resolve_data_source(doc, db, &obj.data_source, &obj.transforms, item.row_idx, item.serial_index));
                    match bp.symbology {
                        BarcodeSymbology::QrCode => {
                            out.push_str(&format!("QRCODE {x},{y},M,5,A,0,\"{val}\"\n"));
                        }
                        BarcodeSymbology::DataMatrix => {
                            out.push_str(&format!("DMATRIX {x},{y},{w},{h},\"{val}\"\n"));
                        }
                        _ => {
                            let hr = if bp.show_human_readable { 1 } else { 0 };
                            out.push_str(&format!("BARCODE {x},{y},\"128\",{h},{hr},0,2,2,\"{val}\"\n"));
                        }
                    }
                }
                ObjectKind::Shape(sp) => {
                    let t = (sp.stroke_width_mm * dpmm).round().max(1.0) as u32;
                    out.push_str(&format!("BOX {x},{y},{},{},{t}\n", x + w as i32, y + h as i32));
                }
                ObjectKind::Line(lp) => {
                    let t = (lp.stroke_width_mm * dpmm).round().max(2.0) as u32;
                    out.push_str(&format!("BAR {x},{y},{w},{t}\n"));
                }
                _ => {}
            }
        }
        out.push_str("PRINT 1,1\n\n");
    }
    out
}

/// Open a generated safe output file without invoking a command shell (OWASP A03 / CWE-78 safe).
pub fn open_file_in_os(path: &Path) {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();
    if !matches!(ext.as_str(), "pdf" | "png" | "svg" | "zpl" | "epl" | "tspl") || !path.is_file() {
        return;
    }
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let _ = Command::new("explorer.exe")
            .creation_flags(CREATE_NO_WINDOW)
            .arg(path)
            .spawn();
    }
}

pub fn dispatch_print_job(
    doc: &LabelDocument,
    db: &DatabaseConnection,
    items: &[PrintJobItem],
    printer_name: &str,
    language: PrinterLanguage,
    save_only_path: Option<&Path>,
) -> Result<String, String> {
    let temp_dir = std::env::temp_dir().join("label_studio_jobs");
    let _ = std::fs::create_dir_all(&temp_dir);
    let stamp = Local::now().format("%Y%m%d_%H%M%S");

    match language {
        PrinterLanguage::WindowsPdf => {
            let out_path = save_only_path
                .map(|p| p.to_path_buf())
                .unwrap_or_else(|| temp_dir.join(format!("label_job_{stamp}.pdf")));
            export_pdf(doc, db, items, &out_path)?;
            if save_only_path.is_none() {
                let is_pdf_printer = printer_name.to_lowercase().contains("pdf");
                if is_pdf_printer {
                    open_file_in_os(&out_path);
                    return Ok(format!(
                        "PDF generated ({} label(s)) and opened for printing/saving: {}",
                        items.len(),
                        out_path.display()
                    ));
                }
                #[cfg(target_os = "windows")]
                {
                    use std::os::windows::process::CommandExt;
                    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
                    // Validate against real installed Windows printers & pass arguments via env vars (no string interpolation — CWE-78 safe!).
                    let valid_printers = list_system_printers();
                    if !valid_printers.iter().any(|p| p == printer_name) {
                        open_file_in_os(&out_path);
                        return Ok(format!(
                            "Printer '{}' not found; generated PDF preview: {}",
                            printer_name,
                            out_path.display()
                        ));
                    }
                    let res = Command::new("powershell")
                        .creation_flags(CREATE_NO_WINDOW)
                        .env("LS_JOB_PATH", out_path.as_os_str())
                        .env("LS_PRINTER_NAME", printer_name)
                        .args([
                            "-NoProfile",
                            "-NonInteractive",
                            "-Command",
                            "Start-Process -LiteralPath $env:LS_JOB_PATH -Verb PrintTo -ArgumentList $env:LS_PRINTER_NAME -ErrorAction SilentlyContinue",
                        ])
                        .status();
                    open_file_in_os(&out_path);
                    return match res {
                        Ok(st) if st.success() => Ok(format!(
                            "Dispatched {} label(s) to '{}' via PDF driver ({})",
                            items.len(),
                            printer_name,
                            out_path.display()
                        )),
                        _ => Ok(format!(
                            "Generated ready-to-print PDF ({} label(s)) and opened it for '{}': {}",
                            items.len(),
                            printer_name,
                            out_path.display()
                        )),
                    };
                }
            }
            Ok(format!("Exported {} label(s) to PDF: {}", items.len(), out_path.display()))
        }
        PrinterLanguage::Zpl2
        | PrinterLanguage::BradyIndustrial
        | PrinterLanguage::Epl2
        | PrinterLanguage::Tspl2
        | PrinterLanguage::SatoSbpl
        | PrinterLanguage::HoneywellDpl => {
            let ext = language.extension();
            let payload = match language {
                PrinterLanguage::Zpl2 => build_zpl(doc, db, items),
                PrinterLanguage::BradyIndustrial => {
                    let mut hdr = String::from("^XA^PR4^MD18^MMT^MNW^XZ\n");
                    hdr.push_str(&build_zpl(doc, db, items));
                    hdr
                }
                PrinterLanguage::Epl2 => build_epl2(doc, db, items),
                PrinterLanguage::Tspl2 => build_tspl2(doc, db, items),
                PrinterLanguage::SatoSbpl => build_sato_sbpl(doc, db, items),
                PrinterLanguage::HoneywellDpl => build_honeywell_dpl(doc, db, items),
                _ => unreachable!(),
            };
            let out_path = save_only_path
                .map(|p| p.to_path_buf())
                .unwrap_or_else(|| temp_dir.join(format!("label_job_{stamp}.{ext}")));
            std::fs::write(&out_path, payload.as_bytes())
                .map_err(|e| format!("Failed to write {ext} stream: {e}"))?;
            Ok(format!(
                "Generated {} stream ({} label(s), {} bytes) > {}",
                language.label(),
                items.len(),
                payload.len(),
                out_path.display()
            ))
        }
    }
}

/// Generate **ZPL II** stream enriched with industrial Print Speed / Darkness / Mode / Media headers (Zebra & Brady BPL/ZPL).
pub fn build_zpl_with_settings(
    doc: &LabelDocument,
    db: &DatabaseConnection,
    items: &[PrintJobItem],
    speed_ips: u8,
    darkness: u8,
    mode: PrintMode,
    media: MediaType,
) -> String {
    let mode_code = match mode {
        PrintMode::TearOff => "T",
        PrintMode::PeelOff => "P",
        PrintMode::Cutter => "C",
        PrintMode::Rewind => "R",
        PrintMode::Batch => "T",
    };
    let media_code = match media {
        MediaType::ThermalTransfer => "T",
        MediaType::DirectThermal => "D",
        _ => "T",
    };
    let sensor_code = match media {
        MediaType::BlackMark => "M",
        MediaType::Continuous => "N",
        _ => "Y",
    };
    let speed = speed_ips.clamp(2, 14);
    let dark = darkness.clamp(0, 30);
    let mut out = format!("^XA\n^PR{speed},{speed},{speed}\n^MD{dark}\n^MM{mode_code}\n^MT{media_code}\n^MN{sensor_code}\n^XZ\n");
    out.push_str(&build_zpl(doc, db, items));
    out
}

/// Generate **SATO SBPL** thermal stream for SATO industrial label printers.
pub fn build_sato_sbpl(doc: &LabelDocument, db: &DatabaseConnection, items: &[PrintJobItem]) -> String {
    let dpmm = doc.page.dpi as f32 / 25.4;
    let job = if items.is_empty() {
        vec![PrintJobItem { row_idx: if db.is_connected() { Some(db.current_record_idx) } else { None }, serial_index: 0 }]
    } else { items.to_vec() };
    let mut out = String::new();
    for item in job {
        out.push_str("\x1BA\n");
        for obj in &doc.objects {
            if !doc.is_object_visible(obj) || !doc.is_object_printable(obj) { continue; }
            let x = (obj.x_mm * dpmm).round() as i32;
            let y = (obj.y_mm * dpmm).round() as i32;
            match &obj.kind {
                ObjectKind::Text(_) => {
                    let val = sanitize_quoted_cmd(&resolve_data_source(doc, db, &obj.data_source, &obj.transforms, item.row_idx, item.serial_index));
                    out.push_str(&format!("\x1BH{x:04}\x1BV{y:04}\x1BM{val}\n"));
                }
                ObjectKind::Barcode(_) => {
                    let val = sanitize_quoted_cmd(&resolve_data_source(doc, db, &obj.data_source, &obj.transforms, item.row_idx, item.serial_index));
                    out.push_str(&format!("\x1BH{x:04}\x1BV{y:04}\x1BBG02060{val}\n"));
                }
                _ => {}
            }
        }
        out.push_str("\x1BQ1\n\x1BZ\n");
    }
    out
}

/// Generate **Honeywell / Intermec / Datamax DPL** stream for industrial thermal printers.
pub fn build_honeywell_dpl(doc: &LabelDocument, db: &DatabaseConnection, items: &[PrintJobItem]) -> String {
    let job = if items.is_empty() {
        vec![PrintJobItem { row_idx: if db.is_connected() { Some(db.current_record_idx) } else { None }, serial_index: 0 }]
    } else { items.to_vec() };
    let mut out = String::new();
    for item in job {
        out.push_str("\x02L\nD11\nH14\n");
        for obj in &doc.objects {
            if !doc.is_object_visible(obj) || !doc.is_object_printable(obj) { continue; }
            let x = (obj.x_mm * 10.0).round() as i32;
            let y = (obj.y_mm * 10.0).round() as i32;
            match &obj.kind {
                ObjectKind::Text(_) => {
                    let val = sanitize_quoted_cmd(&resolve_data_source(doc, db, &obj.data_source, &obj.transforms, item.row_idx, item.serial_index));
                    out.push_str(&format!("1211000{y:04}{x:04}{val}\n"));
                }
                ObjectKind::Barcode(_) => {
                    let val = sanitize_quoted_cmd(&resolve_data_source(doc, db, &obj.data_source, &obj.transforms, item.row_idx, item.serial_index));
                    out.push_str(&format!("1E42040{y:04}{x:04}{val}\n"));
                }
                _ => {}
            }
        }
        out.push_str("E\n");
    }
    out
}
