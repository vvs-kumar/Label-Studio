use crate::app::{ActiveDialog, CanvasDragState, DrawTool, OpenTenderApp, WorkspaceMode};
use crate::barcode::encode_barcode;
use crate::model::*;
use crate::renderer::{expand_template, resolve_data_source};
use crate::ui::theme;
use egui::{Align2, Color32, CornerRadius, FontId, Pos2, Rect, Sense, Shape, Stroke, StrokeKind, Vec2};

const RULER_SIZE: f32 = 22.0;

pub fn draw_workspace(app: &mut OpenTenderApp, ui: &mut egui::Ui) {
    match app.workspace_mode {
        WorkspaceMode::TemplateDesign => {
            draw_template_canvas(app, ui);
        }
        WorkspaceMode::DataEntryForm => {
            draw_data_entry_form_designer(app, ui);
        }
    }

    // Bottom Template / Data Entry Form switcher + Record Preview Bar (exactly like BarTender!)
    draw_bottom_workspace_bar(app, ui);
}

fn draw_bottom_workspace_bar(app: &mut OpenTenderApp, ui: &mut egui::Ui) {
    // Bottom Template / Data Entry Form switcher + Record Preview Bar (curved modern Excel style)
    let dark = app.dark_mode;
    let bg = if dark { theme::RIBBON_BG_DARK } else { theme::RIBBON_BG_LIGHT };
    egui::Frame::NONE
        .fill(bg)
        .stroke(Stroke::new(1.0_f32, theme::border_col(dark)))
        .inner_margin(egui::Margin::symmetric(10, 4))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                if ui.selectable_label(app.workspace_mode == WorkspaceMode::TemplateDesign, "Template 1").clicked() {
                    app.workspace_mode = WorkspaceMode::TemplateDesign;
                }
                if ui.selectable_label(app.workspace_mode == WorkspaceMode::DataEntryForm, "Data Entry Form").clicked() {
                    app.workspace_mode = WorkspaceMode::DataEntryForm;
                }
                ui.separator();

                if app.db.is_connected() {
                    let filtered = app.db.filtered_indices();
                    let total = filtered.len();
                    let cur_pos = filtered.iter().position(|&r| r == app.db.current_record_idx).unwrap_or(0);
                    ui.label(egui::RichText::new(format!("{}:", app.db.display_name())).size(10.8).color(theme::ACCENT).strong());
                    if ui.small_button("|<").clicked() && total > 0 { app.db.current_record_idx = filtered[0]; }
                    if ui.small_button("<").clicked() && cur_pos > 0 { app.db.current_record_idx = filtered[cur_pos - 1]; }
                    ui.label(egui::RichText::new(format!("{} / {total}", if total == 0 { 0 } else { cur_pos + 1 })).size(11.0).strong());
                    if ui.small_button(">").clicked() && cur_pos + 1 < total { app.db.current_record_idx = filtered[cur_pos + 1]; }
                    if ui.small_button(">|").clicked() && total > 0 { app.db.current_record_idx = filtered[total - 1]; }
                    ui.add(egui::TextEdit::singleline(&mut app.db.search_query).hint_text("Filter records...").desired_width(115.0));
                } else {
                    if ui.small_button("+ Connect Excel / CSV").clicked() {
                        app.open_database_wizard();
                    }
                }

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.small_button("Fit").clicked() {
                        app.pan_offset = Vec2::ZERO;
                        app.zoom_px_per_mm = 6.2;
                    }
                    let pct = (app.zoom_px_per_mm / 3.78 * 100.0).round() as i32;
                    if ui.small_button("+").clicked() { app.zoom_px_per_mm = (app.zoom_px_per_mm * 1.15).min(24.0); }
                    ui.label(egui::RichText::new(format!("{pct}%")).size(11.0));
                    if ui.small_button("-").clicked() { app.zoom_px_per_mm = (app.zoom_px_per_mm * 0.85).max(1.2); }
                });
            });
        });
}

fn draw_template_canvas(app: &mut OpenTenderApp, ui: &mut egui::Ui) {
    let dark = app.dark_mode;
    let desk_bg = if dark { theme::DESK_BG_DARK } else { theme::DESK_BG_LIGHT };
    let ruler_off = if app.show_rulers { RULER_SIZE } else { 0.0 };

    let avail_h = (ui.available_height() - 30.0).max(200.0);
    let (full_rect, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), avail_h), Sense::click_and_drag());
    let canvas_rect = Rect::from_min_max(full_rect.min + Vec2::splat(ruler_off), full_rect.max);

    let painter = ui.painter_at(full_rect);
    painter.rect_filled(full_rect, CornerRadius::ZERO, desk_bg);

    // Handle Ctrl+Wheel zoom & Middle/Pan drag
    let pointer_pos = ui.input(|i| i.pointer.hover_pos());
    let zoom_delta = ui.input(|i| if i.modifiers.ctrl || i.modifiers.command { i.smooth_scroll_delta.y } else { 0.0 });
    if zoom_delta.abs() > 0.1 && full_rect.contains(pointer_pos.unwrap_or(Pos2::ZERO)) {
        let factor = (1.0 + zoom_delta * 0.0025).clamp(0.8, 1.25);
        app.zoom_px_per_mm = (app.zoom_px_per_mm * factor).clamp(1.2, 24.0);
    }
    let mid_drag = ui.input(|i| i.pointer.middle_down());
    if (app.draw_tool == DrawTool::Pan || mid_drag) && resp.dragged() {
        app.pan_offset += ui.input(|i| i.pointer.delta());
    }

    let z = app.zoom_px_per_mm;
    let lw = app.doc.page.label_w_mm.max(5.0);
    let lh = app.doc.page.label_h_mm.max(5.0);
    let label_px = Vec2::new(lw * z, lh * z);
    let label_origin = canvas_rect.center() - label_px * 0.5 + app.pan_offset;
    let label_rect = Rect::from_min_size(label_origin, label_px);

    let to_screen = |x_mm: f32, y_mm: f32| Pos2::new(label_origin.x + x_mm * z, label_origin.y + y_mm * z);
    let to_mm = |p: Pos2| Pos2::new((p.x - label_origin.x) / z, (p.y - label_origin.y) / z);
    let snap = |v: f32, enabled: bool, step: f32| {
        if enabled && step > 0.0 { (v / step).round() * step } else { v }
    };

    if let Some(pp) = pointer_pos {
        if canvas_rect.contains(pp) {
            app.cursor_mm = to_mm(pp);
        }
    }

    // Drop shadow + label stock card
    let cr = (app.doc.page.corner_radius_mm * z).clamp(0.0, 24.0);
    let shadow_rect = label_rect.translate(Vec2::new(4.0, 5.0));
    let canvas_painter = ui.painter_at(canvas_rect);
    canvas_painter.rect_filled(shadow_rect, CornerRadius::same(cr as u8), Color32::from_rgba_unmultiplied(0, 0, 0, 48));
    if app.doc.page.shape == LabelShape::Ellipse {
        canvas_painter.add(Shape::ellipse_filled(label_rect.center(), label_rect.size() * 0.5, app.doc.page.background.to_egui()));
        canvas_painter.add(Shape::ellipse_stroke(label_rect.center(), label_rect.size() * 0.5, Stroke::new(1.0, Color32::from_rgb(130, 140, 155))));
    } else {
        canvas_painter.rect_filled(label_rect, CornerRadius::same(cr as u8), app.doc.page.background.to_egui());
        canvas_painter.rect_stroke(label_rect, CornerRadius::same(cr as u8), Stroke::new(1.0, Color32::from_rgb(130, 140, 155)), StrokeKind::Outside);
    }

    // Grid overlay
    if app.show_grid && app.grid_spacing_mm * z >= 6.0 {
        let step = app.grid_spacing_mm;
        let dot_col = Color32::from_rgba_unmultiplied(120, 138, 160, 72);
        let mut x = step;
        while x < lw {
            let mut y = step;
            while y < lh {
                canvas_painter.circle_filled(to_screen(x, y), 0.9, dot_col);
                y += step;
            }
            x += step;
        }
    }

    // Unprintable safe margin dashed guide
    if app.show_margins && app.doc.page.unprintable_margin_mm > 0.1 {
        let m = app.doc.page.unprintable_margin_mm * z;
        let mr = label_rect.shrink(m);
        if mr.width() > 4.0 && mr.height() > 4.0 {
            draw_dashed_rect(&canvas_painter, mr, Stroke::new(0.8, Color32::from_rgba_unmultiplied(15, 108, 189, 105)));
        }
    }

    // Draw all visible objects in layer order
    let row_idx = if app.db.is_connected() { Some(app.db.current_record_idx) } else { None };
    let layer_ids: Vec<String> = app.doc.layers.iter().filter(|l| l.visible).map(|l| l.id.clone()).collect();
    let mut img_requests: Vec<(String, ImageProps, Rect)> = Vec::new();
    let drag_hover_target = if app.dragging_db_column.is_some() || app.dragging_named_source.is_some() {
        pointer_pos.and_then(|pp| hit_test_object(app, to_mm(pp)))
    } else {
        None
    };

    for lid in &layer_ids {
        for obj in app.doc.objects.iter().filter(|o| &o.layer_id == lid && o.visible) {
            let orect = Rect::from_min_size(to_screen(obj.x_mm, obj.y_mm), Vec2::new(obj.w_mm * z, obj.h_mm * z));
            match &obj.kind {
                ObjectKind::Shape(sp) => {
                    let sw = (sp.stroke_width_mm * z).max(0.6);
                    let stroke = Stroke::new(sw, sp.stroke.to_egui());
                    match sp.kind {
                        ShapeKind::Rectangle => {
                            if let Some(fill) = sp.fill { canvas_painter.rect_filled(orect, CornerRadius::ZERO, fill.to_egui()); }
                            if sp.stroke.a > 0 && sp.stroke_width_mm > 0.0 {
                                if sp.line_style == LineStyle::Dashed {
                                    draw_dashed_rect(&canvas_painter, orect, stroke);
                                } else {
                                    canvas_painter.rect_stroke(orect, CornerRadius::ZERO, stroke, StrokeKind::Inside);
                                }
                            }
                        }
                        ShapeKind::RoundedRect => {
                            let r = (sp.corner_radius_mm * z).clamp(0.0, orect.width().min(orect.height()) * 0.45) as u8;
                            if let Some(fill) = sp.fill { canvas_painter.rect_filled(orect, CornerRadius::same(r), fill.to_egui()); }
                            if sp.stroke.a > 0 && sp.stroke_width_mm > 0.0 {
                                canvas_painter.rect_stroke(orect, CornerRadius::same(r), stroke, StrokeKind::Inside);
                            }
                        }
                        ShapeKind::Ellipse => {
                            if let Some(fill) = sp.fill { canvas_painter.add(Shape::ellipse_filled(orect.center(), orect.size() * 0.5, fill.to_egui())); }
                            if sp.stroke.a > 0 && sp.stroke_width_mm > 0.0 {
                                canvas_painter.add(Shape::ellipse_stroke(orect.center(), orect.size() * 0.5, stroke));
                            }
                        }
                        ShapeKind::Triangle => {
                            let pts = vec![Pos2::new(orect.center().x, orect.top()), orect.right_bottom(), orect.left_bottom()];
                            canvas_painter.add(Shape::convex_polygon(pts, sp.fill.map(|c| c.to_egui()).unwrap_or(Color32::TRANSPARENT), stroke));
                        }
                        ShapeKind::Diamond => {
                            let pts = vec![
                                Pos2::new(orect.center().x, orect.top()),
                                Pos2::new(orect.right(), orect.center().y),
                                Pos2::new(orect.center().x, orect.bottom()),
                                Pos2::new(orect.left(), orect.center().y),
                            ];
                            canvas_painter.add(Shape::convex_polygon(pts, sp.fill.map(|c| c.to_egui()).unwrap_or(Color32::TRANSPARENT), stroke));
                        }
                    }
                }
                ObjectKind::Line(lp) => {
                    let sw = (lp.stroke_width_mm * z).max(1.0);
                    let stroke = Stroke::new(sw, lp.stroke.to_egui());
                    let (p1, p2) = if lp.flip_vertical {
                        (orect.left_bottom(), orect.right_top())
                    } else if obj.h_mm < obj.w_mm * 0.15 {
                        (Pos2::new(orect.left(), orect.center().y), Pos2::new(orect.right(), orect.center().y))
                    } else if obj.w_mm < obj.h_mm * 0.15 {
                        (Pos2::new(orect.center().x, orect.top()), Pos2::new(orect.center().x, orect.bottom()))
                    } else {
                        (orect.left_top(), orect.right_bottom())
                    };
                    canvas_painter.line_segment([p1, p2], stroke);
                }
                ObjectKind::Text(tp) => {
                    if let Some(bgc) = tp.inverse_bg {
                        canvas_painter.rect_filled(orect, CornerRadius::ZERO, bgc.to_egui());
                    }
                    let text = if app.show_field_names && !matches!(obj.data_source, DataSource::Embedded { .. }) {
                        obj.data_source.display_token()
                    } else {
                        resolve_data_source(&app.doc, &app.db, &obj.data_source, &obj.transforms, row_idx, 0)
                    };
                    let font_px = (tp.font_size_pt * (25.4 / 72.0) * z).clamp(5.0, 220.0);
                    let font_id = if tp.bold {
                        FontId::proportional(font_px)
                    } else {
                        FontId::proportional(font_px)
                    };
                    let align = match tp.align {
                        TextAlign::Left => Align2::LEFT_TOP,
                        TextAlign::Center => Align2::CENTER_TOP,
                        TextAlign::Right => Align2::RIGHT_TOP,
                    };
                    let anchor_x = match tp.align {
                        TextAlign::Left => orect.left(),
                        TextAlign::Center => orect.center().x,
                        TextAlign::Right => orect.right(),
                    };
                    let galley = canvas_painter.layout(
                        text,
                        font_id,
                        tp.color.to_egui(),
                        if tp.wrap { orect.width().max(12.0) } else { f32::INFINITY },
                    );
                    let gsize = galley.size();
                    let gx = match align {
                        Align2::LEFT_TOP => anchor_x,
                        Align2::CENTER_TOP => anchor_x - gsize.x * 0.5,
                        _ => anchor_x - gsize.x,
                    };
                    let tp_painter = canvas_painter.with_clip_rect(orect.expand(2.0));
                    tp_painter.galley(Pos2::new(gx, orect.top()), galley, tp.color.to_egui());
                    // Crisp bold simulation for screen display
                    if tp.bold {
                        let g2 = canvas_painter.layout(
                            if app.show_field_names && !matches!(obj.data_source, DataSource::Embedded { .. }) {
                                obj.data_source.display_token()
                            } else {
                                resolve_data_source(&app.doc, &app.db, &obj.data_source, &obj.transforms, row_idx, 0)
                            },
                            FontId::proportional(font_px),
                            tp.color.to_egui(),
                            if tp.wrap { orect.width().max(12.0) } else { f32::INFINITY },
                        );
                        tp_painter.galley(Pos2::new(gx + 0.55, orect.top()), g2, tp.color.to_egui());
                    }
                    if tp.underline {
                        canvas_painter.line_segment(
                            [Pos2::new(gx, orect.top() + font_px + 1.0), Pos2::new(gx + gsize.x.min(orect.width()), orect.top() + font_px + 1.0)],
                            Stroke::new((font_px * 0.08).max(1.0), tp.color.to_egui()),
                        );
                    }
                }
                ObjectKind::Barcode(bp) => {
                    if bp.bg_color.a > 0 {
                        canvas_painter.rect_filled(orect, CornerRadius::ZERO, bp.bg_color.to_egui());
                    }
                    let val = resolve_data_source(&app.doc, &app.db, &obj.data_source, &obj.transforms, row_idx, 0);
                    match encode_barcode(bp.symbology, &val, bp.qr_ec, bp.quiet_zone_modules) {
                        Ok(mat) => {
                            let hr_gap_px = if bp.show_human_readable && !mat.is_2d { (1.2_f32 * z * 0.5).max(3.0) } else { 0.0 };
                            let hr_px = if bp.show_human_readable && !mat.is_2d {
                                (bp.hr_font_size_pt * 25.4 / 72.0 * z * 1.35 + hr_gap_px).min(orect.height() * 0.42)
                            } else {
                                0.0
                            };
                            let ch = (orect.height() - hr_px).max(4.0);
                            if mat.is_2d {
                                let cell = (orect.width() / mat.width as f32).min(ch / mat.height as f32);
                                let ox = orect.left() + (orect.width() - cell * mat.width as f32) * 0.5;
                                let oy = orect.top() + (ch - cell * mat.height as f32) * 0.5;
                                for ry in 0..mat.height {
                                    for (rx, rw) in mat.row_runs(ry) {
                                        let r = Rect::from_min_size(
                                            Pos2::new(ox + rx as f32 * cell, oy + ry as f32 * cell),
                                            Vec2::new(rw as f32 * cell + 0.3, cell + 0.3),
                                        );
                                        canvas_painter.rect_filled(r, CornerRadius::ZERO, bp.fg_color.to_egui());
                                    }
                                }
                            } else {
                                let bar_w = orect.width() / mat.width as f32;
                                for (rx, rw) in mat.row_runs(0) {
                                    let r = Rect::from_min_size(
                                        Pos2::new(orect.left() + rx as f32 * bar_w, orect.top()),
                                        Vec2::new((rw as f32 * bar_w).max(0.7), ch),
                                    );
                                    canvas_painter.rect_filled(r, CornerRadius::ZERO, bp.fg_color.to_egui());
                                }
                            }
                            if bp.show_human_readable && !mat.is_2d {
                                let fs = (bp.hr_font_size_pt * 25.4 / 72.0 * z).clamp(6.0, 28.0);
                                let text_y = orect.bottom() - (hr_px - hr_gap_px) * 0.45;
                                canvas_painter.text(
                                    Pos2::new(orect.center().x, text_y),
                                    Align2::CENTER_CENTER,
                                    &mat.encoded_text,
                                    FontId::monospace(fs),
                                    bp.fg_color.to_egui(),
                                );
                            }
                        }
                        Err(err) => {
                            canvas_painter.rect_stroke(orect, CornerRadius::ZERO, Stroke::new(1.0, Color32::RED), StrokeKind::Inside);
                            canvas_painter.text(orect.center(), Align2::CENTER_CENTER, format!("Barcode Err\n{err}"), FontId::proportional(9.5), Color32::RED);
                        }
                    }
                    if bp.show_border {
                        canvas_painter.rect_stroke(orect, CornerRadius::ZERO, Stroke::new(1.0, bp.fg_color.to_egui()), StrokeKind::Inside);
                    }
                }
                ObjectKind::Image(ip) => {
                    img_requests.push((obj.id.clone(), ip.clone(), orect));
                }
                ObjectKind::Table(tp) => {
                    let rows = tp.rows.max(1);
                    let cols = tp.cols.max(1);
                    let cw = orect.width() / cols as f32;
                    let rh = orect.height() / rows as f32;
                    let sw = (tp.border_width_mm * z).max(0.8);
                    let fs = (tp.font_size_pt * 25.4 / 72.0 * z).clamp(5.5, 22.0);
                    for r in 0..rows {
                        for c in 0..cols {
                            let cr = Rect::from_min_size(Pos2::new(orect.left() + c as f32 * cw, orect.top() + r as f32 * rh), Vec2::new(cw, rh));
                            if r == 0 && tp.header_row {
                                canvas_painter.rect_filled(cr, CornerRadius::ZERO, tp.header_bg.to_egui());
                            }
                            canvas_painter.rect_stroke(cr, CornerRadius::ZERO, Stroke::new(sw, tp.border_color.to_egui()), StrokeKind::Inside);
                            let raw = tp.cells.get(r).and_then(|row| row.get(c)).map(|s| s.as_str()).unwrap_or("");
                            let txt = expand_template(&app.doc, &app.db, raw, row_idx);
                            let fg = if r == 0 && tp.header_row { tp.header_fg.to_egui() } else { Color32::BLACK };
                            canvas_painter.text(Pos2::new(cr.left() + 3.0, cr.center().y), Align2::LEFT_CENTER, txt, FontId::proportional(fs), fg);
                        }
                    }
                }
            }

            // Highlight target object during field drag-and-drop mapping!
            if drag_hover_target.as_deref() == Some(obj.id.as_str()) && obj.kind.supports_data_source() {
                canvas_painter.rect_stroke(orect.expand(2.0), CornerRadius::same(2), Stroke::new(2.5, Color32::from_rgb(16, 185, 129)), StrokeKind::Outside);
                canvas_painter.text(orect.center_top() + Vec2::new(0.0, -10.0), Align2::CENTER_CENTER, "Drop to Map Field!", FontId::proportional(10.5), Color32::from_rgb(5, 120, 80));
            }
        }
    }

    // Paint decoded images (outside immutable borrow of app.doc)
    for (oid, ip, orect) in img_requests {
        if let Some(tex) = app.get_or_load_texture(ui.ctx(), &oid, &ip) {
            let tint = Color32::from_rgba_unmultiplied(255, 255, 255, (ip.opacity.clamp(0.0, 1.0) * 255.0) as u8);
            canvas_painter.image(tex.id(), orect, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), tint);
        } else {
            canvas_painter.rect_filled(orect, CornerRadius::ZERO, Color32::from_rgb(235, 240, 248));
            canvas_painter.rect_stroke(orect, CornerRadius::ZERO, Stroke::new(1.0, theme::ACCENT), StrokeKind::Inside);
            canvas_painter.text(orect.center(), Align2::CENTER_CENTER, "Picture\n(Click Browse)", FontId::proportional(10.0), theme::ACCENT);
        }
        if ip.border {
            canvas_painter.rect_stroke(orect, CornerRadius::ZERO, Stroke::new(1.0, Color32::BLACK), StrokeKind::Inside);
        }
    }

    // Draw smart snap guides (magenta lines!)
    for gx in &app.snap_guides_x {
        let sx = label_origin.x + gx * z;
        canvas_painter.line_segment([Pos2::new(sx, label_rect.top() - 12.0), Pos2::new(sx, label_rect.bottom() + 12.0)], Stroke::new(1.0, Color32::from_rgb(236, 72, 153)));
    }
    for gy in &app.snap_guides_y {
        let sy = label_origin.y + gy * z;
        canvas_painter.line_segment([Pos2::new(label_rect.left() - 12.0, sy), Pos2::new(label_rect.right() + 12.0, sy)], Stroke::new(1.0, Color32::from_rgb(236, 72, 153)));
    }

    // Draw selection box & 8 resize handles + dimension badge
    for sid in &app.selected_ids {
        if let Some(obj) = app.doc.objects.iter().find(|o| &o.id == sid) {
            let r = Rect::from_min_size(to_screen(obj.x_mm, obj.y_mm), Vec2::new(obj.w_mm * z, obj.h_mm * z));
            let col = if app.doc.is_object_locked(obj) { Color32::from_rgb(234, 88, 12) } else { theme::ACCENT };
            canvas_painter.rect_stroke(r.expand(1.0), CornerRadius::ZERO, Stroke::new(1.4, col), StrokeKind::Outside);
            if app.selected_ids.len() == 1 && !app.doc.is_object_locked(obj) {
                for hp in resize_handles(r) {
                    let hr = Rect::from_center_size(hp, Vec2::splat(7.0));
                    canvas_painter.rect_filled(hr, CornerRadius::ZERO, Color32::WHITE);
                    canvas_painter.rect_stroke(hr, CornerRadius::ZERO, Stroke::new(1.2, col), StrokeKind::Inside);
                }
                let dim = format!("{:.1} × {:.1} mm", obj.w_mm, obj.h_mm);
                canvas_painter.text(
                    Pos2::new(r.center().x, r.bottom() + 11.0),
                    Align2::CENTER_CENTER,
                    dim,
                    FontId::proportional(9.5),
                    theme::ACCENT_DARK,
                );
            }
        }
    }

    // Active drag preview (draw-create box or rubber band)
    if let Some(CanvasDragState::DrawCreate { start_mm, curr_mm }) = &app.active_drag {
        let p1 = to_screen(start_mm.x.min(curr_mm.x), start_mm.y.min(curr_mm.y));
        let p2 = to_screen(start_mm.x.max(curr_mm.x), start_mm.y.max(curr_mm.y));
        let rr = Rect::from_min_max(p1, p2);
        canvas_painter.rect_filled(rr, CornerRadius::ZERO, Color32::from_rgba_unmultiplied(15, 108, 189, 32));
        canvas_painter.rect_stroke(rr, CornerRadius::ZERO, Stroke::new(1.4, theme::ACCENT), StrokeKind::Inside);
    }
    if let Some(CanvasDragState::RubberBand { start_mm, curr_mm }) = &app.active_drag {
        let p1 = to_screen(start_mm.x.min(curr_mm.x), start_mm.y.min(curr_mm.y));
        let p2 = to_screen(start_mm.x.max(curr_mm.x), start_mm.y.max(curr_mm.y));
        let rr = Rect::from_min_max(p1, p2);
        canvas_painter.rect_filled(rr, CornerRadius::ZERO, Color32::from_rgba_unmultiplied(15, 108, 189, 25));
        draw_dashed_rect(&canvas_painter, rr, Stroke::new(1.0, theme::ACCENT));
    }

    // Handle drop from Toolbox > Data Sources onto canvas or existing object!
    if ui.input(|i| i.pointer.any_released()) {
        if let Some(col) = app.dragging_db_column.take() {
            if let Some(pp) = pointer_pos {
                if canvas_rect.contains(pp) {
                    let mm = to_mm(pp);
                    let sample = app.db.sample_value(&col);
                    if let Some(oid) = hit_test_object(app, mm) {
                        if let Some(obj) = app.doc.objects.iter().find(|o| o.id == oid).cloned() {
                            if obj.kind.supports_data_source() {
                                app.push_undo();
                                if let Some(m) = app.doc.objects.iter_mut().find(|o| o.id == oid) {
                                    m.data_source = DataSource::DatabaseField { column: col.clone(), fallback: sample };
                                }
                                app.selected_ids = vec![oid];
                                app.set_status(format!("Mapped column «{col}» to selected object!"), false);
                            }
                        }
                    } else {
                        let is_qr = col.to_lowercase().contains("qr");
                        let is_bc = col.to_lowercase().contains("sku") || col.to_lowercase().contains("tracking") || col.to_lowercase().contains("ean");
                        let (kind, w, h) = if is_qr {
                            (ObjectKind::Barcode(BarcodeProps { symbology: BarcodeSymbology::QrCode, show_human_readable: false, quiet_zone_modules: 1, ..Default::default() }), 20.0, 20.0)
                        } else if is_bc {
                            let sym = if col.to_lowercase().contains("ean") { BarcodeSymbology::Ean13 } else { BarcodeSymbology::Code128 };
                            (ObjectKind::Barcode(BarcodeProps { symbology: sym, ..Default::default() }), 52.0, 15.0)
                        } else {
                            (ObjectKind::Text(TextProps { font_size_pt: 9.5, ..Default::default() }), 44.0, 6.5)
                        };
                        let obj = LabelObject::new(
                            col.clone(),
                            app.target_layer_id(),
                            snap(mm.x, app.snap_to_grid, app.grid_spacing_mm).clamp(0.0, (lw - w).max(0.0)),
                            snap(mm.y, app.snap_to_grid, app.grid_spacing_mm).clamp(0.0, (lh - h).max(0.0)),
                            w,
                            h,
                            kind,
                            DataSource::DatabaseField { column: col.clone(), fallback: sample },
                        );
                        app.add_object(obj);
                        app.set_status(format!("Dropped «{col}» onto label!"), false);
                    }
                }
            }
        }
        if let Some(ns_name) = app.dragging_named_source.take() {
            if let Some(pp) = pointer_pos {
                if canvas_rect.contains(pp) {
                    let mm = to_mm(pp);
                    if let Some(oid) = hit_test_object(app, mm) {
                        app.push_undo();
                        if let Some(m) = app.doc.objects.iter_mut().find(|o| o.id == oid) {
                            m.data_source = DataSource::Named { name: ns_name.clone() };
                        }
                        app.selected_ids = vec![oid];
                        app.set_status(format!("Mapped Named Source ⟨{ns_name}⟩!"), false);
                    } else {
                        let obj = LabelObject::new(
                            ns_name.clone(),
                            app.target_layer_id(),
                            mm.x.clamp(0.0, lw - 30.0),
                            mm.y.clamp(0.0, lh - 6.0),
                            36.0,
                            6.5,
                            ObjectKind::Text(TextProps { font_size_pt: 9.5, ..Default::default() }),
                            DataSource::Named { name: ns_name.clone() },
                        );
                        app.add_object(obj);
                    }
                }
            }
        }
    }

    // Pointer interaction: Select / Move / Resize / Draw Create / Rubber-band
    app.snap_guides_x.clear();
    app.snap_guides_y.clear();
    let shift_held = ui.input(|i| i.modifiers.shift);

    if resp.double_clicked() {
        if let Some(pp) = pointer_pos {
            if let Some(oid) = hit_test_object(app, to_mm(pp)) {
                app.selected_ids = vec![oid];
                app.show_inspector = true;
                app.inspector_tab = crate::app::InspectorTab::DataSource;
            }
        }
    }

    if resp.drag_started() && !mid_drag && app.draw_tool != DrawTool::Pan {
        if let Some(pp) = ui.input(|i| i.pointer.press_origin()) {
            let start_mm = to_mm(pp);
            if app.draw_tool == DrawTool::Select {
                // Check resize handles first
                let mut started_resize = false;
                if app.selected_ids.len() == 1 {
                    let sid = app.selected_ids[0].clone();
                    if let Some(obj) = app.doc.objects.iter().find(|o| o.id == sid).cloned() {
                        if !app.doc.is_object_locked(&obj) {
                            let r = Rect::from_min_size(to_screen(obj.x_mm, obj.y_mm), Vec2::new(obj.w_mm * z, obj.h_mm * z));
                            for (hi, hp) in resize_handles(r).into_iter().enumerate() {
                                if pp.distance(hp) < 8.5 {
                                    app.push_undo();
                                    app.active_drag = Some(CanvasDragState::Resize {
                                        obj_id: sid,
                                        handle: hi,
                                        start_mouse_mm: start_mm,
                                        orig_x: obj.x_mm,
                                        orig_y: obj.y_mm,
                                        orig_w: obj.w_mm,
                                        orig_h: obj.h_mm,
                                    });
                                    started_resize = true;
                                    break;
                                }
                            }
                        }
                    }
                }
                if !started_resize {
                    if let Some(oid) = hit_test_object(app, start_mm) {
                        if !app.selected_ids.contains(&oid) {
                            if shift_held { app.selected_ids.push(oid.clone()); } else { app.selected_ids = vec![oid.clone()]; }
                        }
                        let origins: Vec<(String, f32, f32)> = app
                            .doc
                            .objects
                            .iter()
                            .filter(|o| app.selected_ids.contains(&o.id) && !app.doc.is_object_locked(o))
                            .map(|o| (o.id.clone(), o.x_mm, o.y_mm))
                            .collect();
                        if !origins.is_empty() {
                            app.push_undo();
                            app.active_drag = Some(CanvasDragState::Move { start_mouse_mm: start_mm, origins });
                        }
                    } else {
                        app.selected_ids.clear();
                        app.active_drag = Some(CanvasDragState::RubberBand { start_mm, curr_mm: start_mm });
                    }
                }
            } else {
                app.active_drag = Some(CanvasDragState::DrawCreate { start_mm, curr_mm: start_mm });
            }
        }
    }

    if resp.dragged() {
        if let Some(pp) = pointer_pos {
            let curr_mm = to_mm(pp);
            match app.active_drag.clone() {
                Some(CanvasDragState::Move { start_mouse_mm, origins }) => {
                    let dx = curr_mm.x - start_mouse_mm.x;
                    let dy = curr_mm.y - start_mouse_mm.y;
                    let snap_grid = app.snap_to_grid;
                    let snap_obj = app.snap_to_objects;
                    let step = app.grid_spacing_mm;
                    let moving_ids: Vec<String> = origins.iter().map(|(id, _, _)| id.clone()).collect();

                    for (id, ox, oy) in &origins {
                        let mut nx = snap(ox + dx, snap_grid, step);
                        let mut ny = snap(oy + dy, snap_grid, step);
                        if snap_obj && origins.len() == 1 {
                            if let Some(obj_w_h) = app.doc.objects.iter().find(|o| &o.id == id).map(|o| (o.w_mm, o.h_mm)) {
                                let tol = 1.1;
                                // Snap to label center
                                if ((nx + obj_w_h.0 * 0.5) - lw * 0.5).abs() < tol {
                                    nx = lw * 0.5 - obj_w_h.0 * 0.5;
                                    app.snap_guides_x.push(lw * 0.5);
                                }
                                if ((ny + obj_w_h.1 * 0.5) - lh * 0.5).abs() < tol {
                                    ny = lh * 0.5 - obj_w_h.1 * 0.5;
                                    app.snap_guides_y.push(lh * 0.5);
                                }
                                for other in app.doc.objects.iter().filter(|o| !moving_ids.contains(&o.id) && o.visible) {
                                    if (nx - other.x_mm).abs() < tol { nx = other.x_mm; app.snap_guides_x.push(other.x_mm); }
                                    if (ny - other.y_mm).abs() < tol { ny = other.y_mm; app.snap_guides_y.push(other.y_mm); }
                                    if ((nx + obj_w_h.0) - (other.x_mm + other.w_mm)).abs() < tol {
                                        nx = other.x_mm + other.w_mm - obj_w_h.0;
                                        app.snap_guides_x.push(other.x_mm + other.w_mm);
                                    }
                                    if ((ny + obj_w_h.1) - (other.y_mm + other.h_mm)).abs() < tol {
                                        ny = other.y_mm + other.h_mm - obj_w_h.1;
                                        app.snap_guides_y.push(other.y_mm + other.h_mm);
                                    }
                                }
                            }
                        }
                        if let Some(o) = app.doc.objects.iter_mut().find(|o| &o.id == id) {
                            o.x_mm = nx;
                            o.y_mm = ny;
                        }
                    }
                }
                Some(CanvasDragState::Resize { obj_id, handle, start_mouse_mm, orig_x, orig_y, orig_w, orig_h }) => {
                    let dx = curr_mm.x - start_mouse_mm.x;
                    let dy = curr_mm.y - start_mouse_mm.y;
                    let (mut nx, mut ny, mut nw, mut nh) = (orig_x, orig_y, orig_w, orig_h);
                    match handle {
                        0 => { nx += dx; ny += dy; nw -= dx; nh -= dy; }
                        1 => { ny += dy; nh -= dy; }
                        2 => { ny += dy; nw += dx; nh -= dy; }
                        3 => { nw += dx; }
                        4 => { nw += dx; nh += dy; }
                        5 => { nh += dy; }
                        6 => { nx += dx; nw -= dx; nh += dy; }
                        7 => { nx += dx; nw -= dx; }
                        _ => {}
                    }
                    if nw < 2.0 { nw = 2.0; }
                    if nh < 0.8 { nh = 0.8; }
                    if let Some(o) = app.doc.objects.iter_mut().find(|o| o.id == obj_id) {
                        // Lock exact HD aspect ratio for images when enabled!
                        if let ObjectKind::Image(ip) = &o.kind {
                            if ip.lock_aspect_ratio && ip.natural_h_px > 0 && orig_h > 0.0 {
                                let ar = ip.natural_w_px as f32 / ip.natural_h_px as f32;
                                if dx.abs() >= dy.abs() {
                                    nh = (nw / ar).max(2.0);
                                } else {
                                    nw = (nh * ar).max(2.0);
                                }
                            }
                        }
                        o.x_mm = snap(nx, app.snap_to_grid, app.grid_spacing_mm * 0.5);
                        o.y_mm = snap(ny, app.snap_to_grid, app.grid_spacing_mm * 0.5);
                        o.w_mm = snap(nw, app.snap_to_grid, app.grid_spacing_mm * 0.5).max(2.0);
                        o.h_mm = snap(nh, app.snap_to_grid, app.grid_spacing_mm * 0.5).max(0.8);
                    }
                }
                Some(CanvasDragState::DrawCreate { start_mm, .. }) => {
                    app.active_drag = Some(CanvasDragState::DrawCreate { start_mm, curr_mm });
                }
                Some(CanvasDragState::RubberBand { start_mm, .. }) => {
                    app.active_drag = Some(CanvasDragState::RubberBand { start_mm, curr_mm });
                }
                _ => {}
            }
        }
    }

    if resp.drag_stopped() {
        match app.active_drag.take() {
            Some(CanvasDragState::DrawCreate { start_mm, curr_mm }) => {
                let x = snap(start_mm.x.min(curr_mm.x), app.snap_to_grid, app.grid_spacing_mm);
                let y = snap(start_mm.y.min(curr_mm.y), app.snap_to_grid, app.grid_spacing_mm);
                let w = (start_mm.x - curr_mm.x).abs().max(if matches!(app.draw_tool, DrawTool::Line) { 18.0 } else { 18.0 });
                let h = (start_mm.y - curr_mm.y).abs().max(if matches!(app.draw_tool, DrawTool::Line) { 0.8 } else { 8.0 });
                spawn_tool_object(app, app.draw_tool, x, y, w, h);
            }
            Some(CanvasDragState::RubberBand { start_mm, curr_mm }) => {
                let rx = Rect::from_min_max(
                    Pos2::new(start_mm.x.min(curr_mm.x), start_mm.y.min(curr_mm.y)),
                    Pos2::new(start_mm.x.max(curr_mm.x), start_mm.y.max(curr_mm.y)),
                );
                app.selected_ids = app
                    .doc
                    .objects
                    .iter()
                    .filter(|o| {
                        app.doc.is_object_visible(o)
                            && !app.doc.is_object_locked(o)
                            && rx.intersects(Rect::from_min_size(Pos2::new(o.x_mm, o.y_mm), Vec2::new(o.w_mm, o.h_mm)))
                    })
                    .map(|o| o.id.clone())
                    .collect();
            }
            _ => {}
        }
    } else if resp.clicked() && !mid_drag {
        if let Some(pp) = pointer_pos {
            let mm = to_mm(pp);
            if app.draw_tool == DrawTool::Select {
                if let Some(oid) = hit_test_object(app, mm) {
                    if shift_held {
                        if !app.selected_ids.contains(&oid) { app.selected_ids.push(oid); }
                    } else {
                        app.selected_ids = vec![oid];
                    }
                } else if !shift_held {
                    app.selected_ids.clear();
                }
            } else if app.draw_tool != DrawTool::Pan {
                spawn_tool_object(app, app.draw_tool, mm.x, mm.y, 0.0, 0.0);
            }
        }
    }

    // Select object on right-click before opening context menu!
    if resp.secondary_clicked() {
        if let Some(pp) = pointer_pos {
            if let Some(oid) = hit_test_object(app, to_mm(pp)) {
                if !app.selected_ids.contains(&oid) {
                    app.selected_ids = vec![oid];
                }
            }
        }
    }

    // Rich BarTender-style right-click context menu on QR, Barcode, Image, Text & multi-selection!
    resp.context_menu(|ui| {
        if app.selected_ids.is_empty() {
            ui.label(egui::RichText::new("Canvas Actions").strong().size(11.0));
            ui.separator();
            if ui.button("Insert Text Box").clicked() {
                spawn_tool_object(app, DrawTool::Text, app.cursor_mm.x, app.cursor_mm.y, 0.0, 0.0);
                ui.close_menu();
            }
            if ui.button("Insert Code 128 Barcode").clicked() {
                spawn_tool_object(app, DrawTool::Barcode(BarcodeSymbology::Code128), app.cursor_mm.x, app.cursor_mm.y, 0.0, 0.0);
                ui.close_menu();
            }
            if ui.button("Insert QR Code (2D)").clicked() {
                spawn_tool_object(app, DrawTool::Barcode(BarcodeSymbology::QrCode), app.cursor_mm.x, app.cursor_mm.y, 0.0, 0.0);
                ui.close_menu();
            }
            if ui.button("Insert HD Image...").clicked() {
                app.insert_image_from_file_dialog();
                ui.close_menu();
            }
            if ui.button("Connect Excel / Database...").clicked() {
                app.open_database_wizard();
                ui.close_menu();
            }
        } else if app.selected_ids.len() == 1 {
            let oid = app.selected_ids[0].clone();
            let obj_info = app.doc.objects.iter().find(|o| o.id == oid).map(|o| (o.name.clone(), o.kind.type_name().to_string(), o.kind.supports_data_source(), matches!(o.kind, ObjectKind::Barcode(_))));
            if let Some((oname, otype, has_ds, is_bc)) = obj_info {
                ui.label(egui::RichText::new(format!("{oname}  ({otype})")).strong().size(11.5).color(theme::ACCENT));
                ui.separator();
                if has_ds {
                    if ui.button("Edit Data / Check Mapping...").clicked() {
                        app.mapping_check_obj_id = Some(oid.clone());
                        ui.close_menu();
                    }
                    if ui.button("Inspect in Right Panel").clicked() {
                        app.show_inspector = true;
                        app.inspector_tab = crate::app::InspectorTab::DataSource;
                        ui.close_menu();
                    }
                }
                if is_bc {
                    ui.menu_button("Convert Barcode Type", |ui| {
                        for &sym in BarcodeSymbology::all() {
                            if ui.button(sym.label()).clicked() {
                                app.push_undo();
                                if let Some(o) = app.doc.objects.iter_mut().find(|x| x.id == oid) {
                                    if let ObjectKind::Barcode(bp) = &mut o.kind {
                                        bp.symbology = sym;
                                        if sym.is_2d() { bp.show_human_readable = false; }
                                    }
                                }
                                ui.close_menu();
                            }
                        }
                    });
                }
                ui.separator();
                if ui.button("Center on Label").clicked() {
                    app.align_selected(crate::app::AlignOp::LabelCenterH);
                    app.align_selected(crate::app::AlignOp::LabelCenterV);
                    ui.close_menu();
                }
                if ui.button("Duplicate (Ctrl+D)").clicked() { app.duplicate_selected(); ui.close_menu(); }
                if ui.button("Bring to Front").clicked() { app.z_order_selected(true, true); ui.close_menu(); }
                if ui.button("Send to Back").clicked() { app.z_order_selected(false, true); ui.close_menu(); }
                ui.separator();
                if ui.button("Delete").clicked() { app.delete_selected(); ui.close_menu(); }
            }
        } else {
            ui.label(egui::RichText::new(format!("{} Objects Selected", app.selected_ids.len())).strong().color(theme::ACCENT));
            ui.separator();
            if ui.button("Match Width").clicked() { app.align_selected(crate::app::AlignOp::MatchWidth); ui.close_menu(); }
            if ui.button("Match Height").clicked() { app.align_selected(crate::app::AlignOp::MatchHeight); ui.close_menu(); }
            if ui.button("Match Same Width & Height").clicked() { app.align_selected(crate::app::AlignOp::MatchSize); ui.close_menu(); }
            ui.separator();
            if ui.button("Space Evenly Horizontally").clicked() { app.align_selected(crate::app::AlignOp::DistributeH); ui.close_menu(); }
            if ui.button("Space Evenly Vertically").clicked() { app.align_selected(crate::app::AlignOp::DistributeV); ui.close_menu(); }
            ui.separator();
            if ui.button("Align Left").clicked() { app.align_selected(crate::app::AlignOp::Left); ui.close_menu(); }
            if ui.button("Align Center H").clicked() { app.align_selected(crate::app::AlignOp::CenterH); ui.close_menu(); }
            if ui.button("Align Top").clicked() { app.align_selected(crate::app::AlignOp::Top); ui.close_menu(); }
            if ui.button("Align Middle V").clicked() { app.align_selected(crate::app::AlignOp::CenterV); ui.close_menu(); }
            ui.separator();
            if ui.button("Group (Ctrl+G)").clicked() { app.group_selected(); ui.close_menu(); }
            if ui.button("Delete Selected").clicked() { app.delete_selected(); ui.close_menu(); }
        }
    });

    // Crisp Horizontal & Vertical Rulers
    if app.show_rulers {
        draw_rulers(&painter, full_rect, label_origin, lw, lh, z, app.unit, app.cursor_mm, dark);
    }
}

fn spawn_tool_object(app: &mut OpenTenderApp, tool: DrawTool, x: f32, y: f32, w: f32, h: f32) {
    let lyr = app.target_layer_id();
    let obj = match tool {
        DrawTool::Text => LabelObject::new(
            "Text",
            lyr,
            x,
            y,
            if w > 1.0 { w } else { 42.0 },
            if h > 1.0 { h } else { 7.0 },
            ObjectKind::Text(TextProps { font_size_pt: 10.0, ..Default::default() }),
            DataSource::Embedded { value: "Double-click to edit / map".to_string() },
        ),
        DrawTool::Barcode(sym) => {
            let dw = if sym.is_square_2d() { 20.0 } else { 50.0 };
            let dh = if sym.is_square_2d() { 20.0 } else { 15.0 };
            LabelObject::new(
                sym.label(),
                lyr,
                x,
                y,
                if w > 1.0 { w } else { dw },
                if h > 1.0 { h } else { dh },
                ObjectKind::Barcode(BarcodeProps {
                    symbology: sym,
                    show_human_readable: !sym.is_2d(),
                    quiet_zone_modules: if sym.is_2d() { 1 } else { 2 },
                    ..Default::default()
                }),
                DataSource::Embedded { value: sym.default_sample().to_string() },
            )
        }
        DrawTool::Shape(kind) => LabelObject::new(
            "Shape",
            lyr,
            x,
            y,
            if w > 1.0 { w } else { 28.0 },
            if h > 1.0 { h } else { 16.0 },
            ObjectKind::Shape(ShapeProps { kind, ..Default::default() }),
            DataSource::Embedded { value: String::new() },
        ),
        DrawTool::Line => LabelObject::new(
            "Line",
            lyr,
            x,
            y,
            if w > 1.0 { w } else { 40.0 },
            if h > 0.5 { h } else { 0.8 },
            ObjectKind::Line(LineProps::default()),
            DataSource::Embedded { value: String::new() },
        ),
        DrawTool::Table => LabelObject::new(
            "Table",
            lyr,
            x,
            y,
            if w > 1.0 { w } else { 54.0 },
            if h > 1.0 { h } else { 18.0 },
            ObjectKind::Table(TableProps::default()),
            DataSource::Embedded { value: String::new() },
        ),
        DrawTool::Image => {
            app.insert_image_from_file_dialog();
            return;
        }
        _ => return,
    };
    app.add_object(obj);
}

fn hit_test_object(app: &OpenTenderApp, mm: Pos2) -> Option<String> {
    for layer in app.doc.layers.iter().rev() {
        if !layer.visible { continue; }
        for obj in app.doc.objects.iter().rev().filter(|o| o.layer_id == layer.id && o.visible) {
            let r = Rect::from_min_size(Pos2::new(obj.x_mm, obj.y_mm), Vec2::new(obj.w_mm.max(2.0), obj.h_mm.max(2.0)));
            if r.expand(0.8).contains(mm) {
                return Some(obj.id.clone());
            }
        }
    }
    None
}

fn resize_handles(r: Rect) -> [Pos2; 8] {
    [
        r.left_top(),
        Pos2::new(r.center().x, r.top()),
        r.right_top(),
        Pos2::new(r.right(), r.center().y),
        r.right_bottom(),
        Pos2::new(r.center().x, r.bottom()),
        r.left_bottom(),
        Pos2::new(r.left(), r.center().y),
    ]
}

fn draw_dashed_rect(painter: &egui::Painter, rect: Rect, stroke: Stroke) {
    let seg = 4.0f32;
    let mut x = rect.left();
    while x < rect.right() {
        let nx = (x + seg).min(rect.right());
        painter.line_segment([Pos2::new(x, rect.top()), Pos2::new(nx, rect.top())], stroke);
        painter.line_segment([Pos2::new(x, rect.bottom()), Pos2::new(nx, rect.bottom())], stroke);
        x += seg * 2.0;
    }
    let mut y = rect.top();
    while y < rect.bottom() {
        let ny = (y + seg).min(rect.bottom());
        painter.line_segment([Pos2::new(rect.left(), y), Pos2::new(rect.left(), ny)], stroke);
        painter.line_segment([Pos2::new(rect.right(), y), Pos2::new(rect.right(), ny)], stroke);
        y += seg * 2.0;
    }
}

fn draw_rulers(
    painter: &egui::Painter,
    full_rect: Rect,
    label_origin: Pos2,
    lw_mm: f32,
    lh_mm: f32,
    z: f32,
    unit: Unit,
    cursor_mm: Pos2,
    dark: bool,
) {
    let bg = if dark { Color32::from_rgb(42, 47, 56) } else { Color32::from_rgb(243, 245, 249) };
    let line_c = if dark { Color32::from_rgb(120, 130, 145) } else { Color32::from_rgb(110, 120, 135) };
    let txt_c = if dark { Color32::from_rgb(200, 210, 224) } else { Color32::from_rgb(55, 65, 80) };

    let top_r = Rect::from_min_max(Pos2::new(full_rect.left() + RULER_SIZE, full_rect.top()), Pos2::new(full_rect.right(), full_rect.top() + RULER_SIZE));
    let left_r = Rect::from_min_max(Pos2::new(full_rect.left(), full_rect.top() + RULER_SIZE), Pos2::new(full_rect.left() + RULER_SIZE, full_rect.bottom()));
    let corner_r = Rect::from_min_size(full_rect.min, Vec2::splat(RULER_SIZE));

    painter.rect_filled(top_r, CornerRadius::ZERO, bg);
    painter.rect_filled(left_r, CornerRadius::ZERO, bg);
    painter.rect_filled(corner_r, CornerRadius::ZERO, bg);
    painter.text(corner_r.center(), Align2::CENTER_CENTER, unit.label(), FontId::proportional(9.0), txt_c);

    let step_mm = match unit {
        Unit::Millimeters => if z >= 7.0 { 5.0 } else if z >= 3.0 { 10.0 } else { 20.0 },
        Unit::Inches => 12.7,
        Unit::Points => 10.0,
    };

    let top_p = painter.with_clip_rect(top_r);
    let mut xm = 0.0f32;
    while xm <= lw_mm + 40.0 {
        let sx = label_origin.x + xm * z;
        if sx >= top_r.left() && sx <= top_r.right() {
            top_p.line_segment([Pos2::new(sx, top_r.bottom() - 8.0), Pos2::new(sx, top_r.bottom())], Stroke::new(1.0, line_c));
            top_p.text(Pos2::new(sx + 2.0, top_r.top() + 2.0), Align2::LEFT_TOP, format!("{:.0}", unit.from_mm(xm)), FontId::proportional(8.5), txt_c);
        }
        xm += step_mm;
    }
    let cx = label_origin.x + cursor_mm.x * z;
    if top_r.x_range().contains(cx) {
        top_p.line_segment([Pos2::new(cx, top_r.top()), Pos2::new(cx, top_r.bottom())], Stroke::new(1.2, theme::ACCENT));
    }

    let left_p = painter.with_clip_rect(left_r);
    let mut ym = 0.0f32;
    while ym <= lh_mm + 40.0 {
        let sy = label_origin.y + ym * z;
        if sy >= left_r.top() && sy <= left_r.bottom() {
            left_p.line_segment([Pos2::new(left_r.right() - 8.0, sy), Pos2::new(left_r.right(), sy)], Stroke::new(1.0, line_c));
            left_p.text(Pos2::new(left_r.left() + 2.0, sy + 2.0), Align2::LEFT_TOP, format!("{:.0}", unit.from_mm(ym)), FontId::proportional(8.0), txt_c);
        }
        ym += step_mm;
    }
    let cy = label_origin.y + cursor_mm.y * z;
    if left_r.y_range().contains(cy) {
        left_p.line_segment([Pos2::new(left_r.left(), cy), Pos2::new(left_r.right(), cy)], Stroke::new(1.2, theme::ACCENT));
    }
}

fn draw_data_entry_form_designer(app: &mut OpenTenderApp, ui: &mut egui::Ui) {
    let avail_h = (ui.available_height() - 30.0).max(200.0);
    egui::Frame::NONE
        .fill(if app.dark_mode { theme::DESK_BG_DARK } else { Color32::from_rgb(235, 240, 246) })
        .inner_margin(egui::Margin::same(18))
        .show(ui, |ui| {
            ui.set_min_height(avail_h);
            ui.horizontal(|ui| {
                ui.heading("Data Entry Form Designer");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("Test Run Form").clicked() {
                        app.active_dialog = ActiveDialog::DataEntryRunner;
                    }
                    if ui.button("+ Add Dropdown").clicked() {
                        let y = 32.0 + app.doc.form_controls.len() as f32 * 56.0;
                        app.doc.form_controls.push(FormControl::new(FormControlKind::Dropdown, "Service Type", "Operator", 32.0, y));
                    }
                    if ui.button("+ Add Text Input").clicked() {
                        let y = 32.0 + app.doc.form_controls.len() as f32 * 56.0;
                        app.doc.form_controls.push(FormControl::new(FormControlKind::TextInput, "Custom Prompt", "LotNumber", 32.0, y));
                    }
                });
            });
            ui.label(egui::RichText::new("Operators fill this form automatically before printing. Controls bind directly to Named Data Sources and Database Record Selection.").weak().size(11.5));
            ui.add_space(10.0);

            egui::ScrollArea::vertical().show(ui, |ui| {
                egui::Frame::NONE
                    .fill(Color32::WHITE)
                    .stroke(Stroke::new(1.0, theme::BORDER_LIGHT))
                    .corner_radius(CornerRadius::same(6))
                    .inner_margin(egui::Margin::same(18))
                    .show(ui, |ui| {
                        let mut remove_idx = None;
                        let ns_names: Vec<String> = app.doc.named_sources.iter().map(|n| n.name.clone()).collect();
                        for (i, ctrl) in app.doc.form_controls.iter_mut().enumerate() {
                            ui.group(|ui| {
                                ui.horizontal(|ui| {
                                    ui.label(egui::RichText::new(ctrl.kind.label()).strong().color(theme::ACCENT));
                                    ui.text_edit_singleline(&mut ctrl.label);
                                    if ctrl.kind != FormControlKind::RecordPicker {
                                        ui.label("→ Variable:");
                                        egui::ComboBox::from_id_salt(format!("fc_ns_{i}"))
                                            .selected_text(&ctrl.linked_named_source)
                                            .show_ui(ui, |ui| {
                                                for name in &ns_names {
                                                    ui.selectable_value(&mut ctrl.linked_named_source, name.clone(), name);
                                                }
                                            });
                                    }
                                    if ui.small_button("Remove").clicked() {
                                        remove_idx = Some(i);
                                    }
                                });
                            });
                            ui.add_space(4.0);
                        }
                        if let Some(i) = remove_idx {
                            app.doc.form_controls.remove(i);
                        }
                    });
            });
        });
}
