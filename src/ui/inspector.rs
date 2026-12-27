use crate::app::{ActiveDialog, AlignOp, InspectorTab, OpenTenderApp};
use crate::model::*;
use crate::renderer::resolve_data_source;
use crate::ui::theme;
use egui::{Color32, CornerRadius, RichText, Stroke};

pub fn draw_inspector(app: &mut OpenTenderApp, ui: &mut egui::Ui) {
    let dark = app.dark_mode;
    ui.horizontal(|ui| {
        for (tab, label) in [
            (InspectorTab::Properties, "Position"),
            (InspectorTab::DataSource, "Data"),
            (InspectorTab::Style, "Style"),
            (InspectorTab::Transforms, "Serial/Xf"),
        ] {
            if ui.selectable_label(app.inspector_tab == tab, RichText::new(label).size(11.0).strong()).clicked() {
                app.inspector_tab = tab;
            }
        }
    });
    ui.separator();

    if app.selected_ids.is_empty() {
        draw_document_summary(app, ui, dark);
        return;
    }

    if app.selected_ids.len() > 1 {
        ui.label(RichText::new(format!("{} objects selected", app.selected_ids.len())).strong().size(13.0));
        ui.add_space(6.0);
        ui.label(RichText::new("Match Size & Spacing").strong().size(11.5).color(theme::ACCENT));
        ui.horizontal(|ui| {
            if ui.button("Match Width").clicked() { app.align_selected(AlignOp::MatchWidth); }
            if ui.button("Match Height").clicked() { app.align_selected(AlignOp::MatchHeight); }
        });
        if ui.button("Match Same Width & Height").clicked() { app.align_selected(AlignOp::MatchSize); }
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            if ui.button("Space Evenly H").on_hover_text("Evenly space 3+ objects horizontally").clicked() { app.align_selected(AlignOp::DistributeH); }
            if ui.button("Space Evenly V").on_hover_text("Evenly space 3+ objects vertically").clicked() { app.align_selected(AlignOp::DistributeV); }
        });
        ui.add_space(4.0);
        ui.label(RichText::new("Align Selection").strong().size(11.5).color(theme::ACCENT));
        ui.horizontal(|ui| {
            if ui.small_button("Left").clicked() { app.align_selected(AlignOp::Left); }
            if ui.small_button("Center H").clicked() { app.align_selected(AlignOp::CenterH); }
            if ui.small_button("Right").clicked() { app.align_selected(AlignOp::Right); }
        });
        ui.horizontal(|ui| {
            if ui.small_button("Top").clicked() { app.align_selected(AlignOp::Top); }
            if ui.small_button("Middle V").clicked() { app.align_selected(AlignOp::CenterV); }
            if ui.small_button("Bottom").clicked() { app.align_selected(AlignOp::Bottom); }
        });
        ui.separator();
        ui.horizontal(|ui| {
            if ui.button("Group").clicked() { app.group_selected(); }
            if ui.button("Ungroup").clicked() { app.ungroup_selected(); }
            if ui.button("Delete").clicked() { app.delete_selected(); }
        });
        return;
    }

    let oid = app.selected_ids[0].clone();
    let unit = app.unit;
    let db_cols = app.db.columns.clone();
    let db_connected = app.db.is_connected();
    let db_name = app.db.display_name();
    let db_sheet = app.db.selected_sheet.clone();
    let db_rows = app.db.rows.len();
    let db_cur_row = app.db.current_record_idx + 1;
    let named_vars: Vec<String> = app.doc.named_sources.iter().map(|n| n.name.clone()).collect();
    let layer_list: Vec<(String, String)> = app.doc.layers.iter().map(|l| (l.id.clone(), l.name.clone())).collect();
    let preview_val = app.doc.objects.iter().find(|o| o.id == oid).map(|o| {
        let row = if db_connected { Some(app.db.current_record_idx) } else { None };
        resolve_data_source(&app.doc, &app.db, &o.data_source, &o.transforms, row, 0)
    }).unwrap_or_default();

    let mut request_delete = false;
    let mut request_dup = false;
    let mut request_image_pick = false;
    let mut request_db_wizard = false;
    let mut request_mapping_popup = false;

    egui::ScrollArea::vertical().id_salt("inspector_scroll").show(ui, |ui| {
        if let Some(obj) = app.doc.objects.iter_mut().find(|o| o.id == oid) {
            ui.horizontal(|ui| {
                ui.label(RichText::new(obj.kind.type_name()).strong().color(theme::ACCENT).size(12.5));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.small_button("Del").clicked() { request_delete = true; }
                    if ui.small_button("Dup").clicked() { request_dup = true; }
                });
            });
            ui.add_space(4.0);

            match app.inspector_tab {
                InspectorTab::Properties => {
                    ui.label(RichText::new("Name").size(10.5).color(theme::text_muted(dark)));
                    ui.text_edit_singleline(&mut obj.name);
                    ui.add_space(4.0);

                    let ul = unit.label();
                    let mut x = unit.from_mm(obj.x_mm);
                    let mut y = unit.from_mm(obj.y_mm);
                    let mut w = unit.from_mm(obj.w_mm);
                    let mut h = unit.from_mm(obj.h_mm);
                    let lock_img_aspect = match &obj.kind {
                        ObjectKind::Image(ip) if ip.lock_aspect_ratio && ip.natural_h_px > 0 => {
                            Some(ip.natural_w_px as f32 / ip.natural_h_px as f32)
                        }
                        _ => None,
                    };
                    egui::Grid::new("pos_grid").num_columns(2).spacing([8.0, 6.0]).show(ui, |ui| {
                        ui.label("X:");
                        if ui.add(egui::DragValue::new(&mut x).speed(0.2).suffix(format!(" {ul}"))).changed() { obj.x_mm = unit.to_mm(x); }
                        ui.end_row();
                        ui.label("Y:");
                        if ui.add(egui::DragValue::new(&mut y).speed(0.2).suffix(format!(" {ul}"))).changed() { obj.y_mm = unit.to_mm(y); }
                        ui.end_row();
                        ui.label("Width:");
                        if ui.add(egui::DragValue::new(&mut w).range(0.5..=500.0).speed(0.2).suffix(format!(" {ul}"))).changed() {
                            let new_w = unit.to_mm(w).max(1.0);
                            if let Some(ar) = lock_img_aspect {
                                obj.h_mm = (new_w / ar).max(1.0);
                            }
                            obj.w_mm = new_w;
                        }
                        ui.end_row();
                        ui.label("Height:");
                        if ui.add(egui::DragValue::new(&mut h).range(0.2..=500.0).speed(0.2).suffix(format!(" {ul}"))).changed() {
                            let new_h = unit.to_mm(h).max(0.4);
                            if let Some(ar) = lock_img_aspect {
                                obj.w_mm = (new_h * ar).max(1.0);
                            }
                            obj.h_mm = new_h;
                        }
                        ui.end_row();
                        ui.label("Rotation:");
                        ui.add(egui::DragValue::new(&mut obj.rotation_deg).speed(1.0).suffix(" deg"));
                        ui.end_row();
                    });

                    ui.separator();
                    ui.label(RichText::new("Layer").size(10.5).color(theme::text_muted(dark)));
                    let cur_ln = layer_list.iter().find(|(id, _)| id == &obj.layer_id).map(|(_, n)| n.as_str()).unwrap_or("Layer");
                    egui::ComboBox::from_id_salt("obj_layer_combo").selected_text(cur_ln).show_ui(ui, |ui| {
                        for (lid, lname) in &layer_list {
                            ui.selectable_value(&mut obj.layer_id, lid.clone(), lname);
                        }
                    });
                    ui.checkbox(&mut obj.visible, "Visible");
                    ui.checkbox(&mut obj.printable, "Printable");
                    ui.checkbox(&mut obj.locked, "Locked");
                }
                InspectorTab::DataSource => {
                    // Prominent Connected Excel / Database Verification Card!
                    let card_bg = if db_connected {
                        if dark { theme::SUCCESS_BG_DARK } else { theme::SUCCESS_BG_LIGHT }
                    } else if dark {
                        Color32::from_rgb(48, 38, 28)
                    } else {
                        Color32::from_rgb(254, 243, 199)
                    };
                    let card_fg = if db_connected {
                        if dark { Color32::from_rgb(134, 239, 172) } else { Color32::from_rgb(21, 128, 61) }
                    } else if dark {
                        Color32::from_rgb(253, 224, 71)
                    } else {
                        Color32::from_rgb(146, 64, 14)
                    };
                    egui::Frame::NONE
                        .fill(card_bg)
                        .stroke(Stroke::new(0.8_f32, card_fg.gamma_multiply(0.45)))
                        .corner_radius(CornerRadius::same(8))
                        .inner_margin(egui::Margin::same(8))
                        .show(ui, |ui| {
                            if db_connected {
                                ui.label(RichText::new("Connected Excel / DB").size(10.0).color(card_fg).strong());
                                ui.label(RichText::new(&db_name).strong().size(11.5).color(theme::text_primary(dark)));
                                ui.label(RichText::new(format!("Sheet: {db_sheet}  |  Row {db_cur_row} of {db_rows}")).size(10.0).color(theme::text_muted(dark)));
                            } else {
                                ui.label(RichText::new("No Excel / DB Connected").size(11.0).color(card_fg).strong());
                                if ui.small_button("Connect Excel / CSV...").clicked() { request_db_wizard = true; }
                            }
                        });
                    ui.add_space(6.0);

                    if !obj.kind.supports_data_source() {
                        ui.label(RichText::new("Shapes, Lines, and Tables use Style / Cell editors.").color(theme::text_muted(dark)).size(11.0));
                        if let ObjectKind::Table(tp) = &mut obj.kind {
                            ui.horizontal(|ui| {
                                ui.label("Rows:");
                                if ui.add(egui::DragValue::new(&mut tp.rows).range(1..=12)).changed() { tp.ensure_size(); }
                                ui.label("Cols:");
                                if ui.add(egui::DragValue::new(&mut tp.cols).range(1..=8)).changed() { tp.ensure_size(); }
                            });
                            ui.checkbox(&mut tp.header_row, "Shaded Header Row");
                            ui.label(RichText::new("Tip: Use {{ColumnName}} inside cells!").size(10.0).color(theme::text_muted(dark)));
                            for r in 0..tp.rows {
                                ui.horizontal(|ui| {
                                    for c in 0..tp.cols {
                                        if let Some(cell) = tp.cells.get_mut(r).and_then(|row| row.get_mut(c)) {
                                            ui.add(egui::TextEdit::singleline(cell).desired_width(68.0));
                                        }
                                    }
                                });
                            }
                        }
                        return;
                    }

                    ui.label(RichText::new("Data Source Type").size(10.5).color(theme::text_muted(dark)));
                    let cur_kind = match &obj.data_source {
                        DataSource::DatabaseField { .. } if db_connected => format!("DB: {db_name} [{db_sheet}]"),
                        other => other.kind_label().to_string(),
                    };
                    egui::ComboBox::from_id_salt("ds_kind_combo").selected_text(cur_kind).width(ui.available_width()).show_ui(ui, |ui| {
                        if ui.selectable_label(matches!(obj.data_source, DataSource::Embedded { .. }), "Embedded Data (Fixed)").clicked() {
                            obj.data_source = DataSource::Embedded { value: preview_val.clone() };
                        }
                        let db_opt_label = if db_connected {
                            format!("Database Field — {db_name} [{db_sheet}]")
                        } else {
                            "Database Field (Excel / CSV)".to_string()
                        };
                        if ui.selectable_label(matches!(obj.data_source, DataSource::DatabaseField { .. }), db_opt_label).clicked() {
                            let first = db_cols.first().cloned().unwrap_or_else(|| "SKU".to_string());
                            obj.data_source = DataSource::DatabaseField { column: first, fallback: preview_val.clone() };
                        }
                        if ui.selectable_label(matches!(obj.data_source, DataSource::Named { .. }), "Named Data Source").clicked() {
                            let first = named_vars.first().cloned().unwrap_or_else(|| "Operator".to_string());
                            obj.data_source = DataSource::Named { name: first };
                        }
                        if ui.selectable_label(matches!(obj.data_source, DataSource::Clock { .. }), "Clock / Date / Time").clicked() {
                            obj.data_source = DataSource::Clock { format: "%Y-%m-%d %H:%M".to_string() };
                        }
                        if ui.selectable_label(matches!(obj.data_source, DataSource::Template { .. }), "Multi-Part / Formula").clicked() {
                            obj.data_source = DataSource::Template { pattern: preview_val.clone() };
                        }
                    });
                    ui.add_space(6.0);

                    match &mut obj.data_source {
                        DataSource::Embedded { value } => {
                            ui.label("Text / Barcode Value:");
                            ui.add(egui::TextEdit::multiline(value).desired_rows(3).desired_width(f32::INFINITY));
                        }
                        DataSource::DatabaseField { column, fallback } => {
                            ui.label(format!("Mapped Column (from {db_name}):"));
                            egui::ComboBox::from_id_salt("ds_db_col").selected_text(column.as_str()).width(ui.available_width()).show_ui(ui, |ui| {
                                for c in &db_cols {
                                    ui.selectable_value(column, c.clone(), c);
                                }
                            });
                            ui.label("Fallback (if blank):");
                            ui.text_edit_singleline(fallback);
                        }
                        DataSource::Named { name } => {
                            ui.label("Shared Variable:");
                            egui::ComboBox::from_id_salt("ds_ns_col").selected_text(name.as_str()).width(ui.available_width()).show_ui(ui, |ui| {
                                for n in &named_vars {
                                    ui.selectable_value(name, n.clone(), n);
                                }
                            });
                        }
                        DataSource::Clock { format } => {
                            ui.label("strftime Format:");
                            ui.text_edit_singleline(format);
                            ui.horizontal_wrapped(|ui| {
                                for (lbl, fmt) in [("Date", "%Y-%m-%d"), ("US Date", "%m/%d/%Y"), ("Time", "%H:%M:%S"), ("Full", "%Y-%m-%d %H:%M")] {
                                    if ui.small_button(lbl).clicked() { *format = fmt.to_string(); }
                                }
                            });
                        }
                        DataSource::Template { pattern } => {
                            ui.label("Formula (use {{Column}}):");
                            ui.add(egui::TextEdit::multiline(pattern).desired_rows(3).desired_width(f32::INFINITY));
                            if !db_cols.is_empty() {
                                ui.label(RichText::new("Quick Insert Field:").size(10.0).color(theme::text_muted(dark)));
                                ui.horizontal_wrapped(|ui| {
                                    for c in &db_cols {
                                        if ui.small_button(format!("+{c}")).clicked() {
                                            pattern.push_str(&format!("{{{{{c}}}}}"));
                                        }
                                    }
                                });
                            }
                        }
                    }

                    ui.separator();
                    ui.label(RichText::new("Live Resolved Value:").size(10.0).color(theme::text_muted(dark)));
                    egui::Frame::NONE
                        .fill(theme::active_pill_bg(dark))
                        .corner_radius(CornerRadius::same(7))
                        .inner_margin(egui::Margin::same(8))
                        .show(ui, |ui| {
                            ui.label(RichText::new(&preview_val).monospace().strong().size(11.5).color(theme::active_pill_fg(dark)));
                        });
                    ui.add_space(4.0);
                    if ui.button("Open Mapping Verification Popup...").clicked() {
                        request_mapping_popup = true;
                    }
                }
                InspectorTab::Style => {
                    match &mut obj.kind {
                        ObjectKind::Text(tp) => {
                            ui.label("Font Size:");
                            ui.add(egui::DragValue::new(&mut tp.font_size_pt).range(4.0..=72.0).speed(0.5).suffix(" pt"));
                            ui.horizontal(|ui| {
                                ui.checkbox(&mut tp.bold, "Bold");
                                ui.checkbox(&mut tp.italic, "Italic");
                                ui.checkbox(&mut tp.underline, "Under");
                            });
                            ui.horizontal(|ui| {
                                ui.label("Color:");
                                let mut c = tp.color.to_egui();
                                if ui.color_edit_button_srgba(&mut c).changed() { tp.color = RgbaColor::from_egui(c); }
                            });
                            ui.horizontal(|ui| {
                                ui.label("Align:");
                                ui.selectable_value(&mut tp.align, TextAlign::Left, "Left");
                                ui.selectable_value(&mut tp.align, TextAlign::Center, "Center");
                                ui.selectable_value(&mut tp.align, TextAlign::Right, "Right");
                            });
                            ui.checkbox(&mut tp.wrap, "Word Wrap");
                            ui.horizontal(|ui| {
                                let mut has_bg = tp.inverse_bg.is_some();
                                if ui.checkbox(&mut has_bg, "Inverse Box BG").changed() {
                                    tp.inverse_bg = if has_bg { Some(RgbaColor::BLACK) } else { None };
                                }
                                if let Some(bgc) = &mut tp.inverse_bg {
                                    let mut c = bgc.to_egui();
                                    if ui.color_edit_button_srgba(&mut c).changed() { *bgc = RgbaColor::from_egui(c); }
                                }
                            });
                        }
                        ObjectKind::Barcode(bp) => {
                            ui.label("Symbology (1D / 2D):");
                            egui::ComboBox::from_id_salt("bc_sym_combo").selected_text(bp.symbology.label()).width(ui.available_width()).show_ui(ui, |ui| {
                                for &sym in BarcodeSymbology::all() {
                                    if ui.selectable_value(&mut bp.symbology, sym, sym.label()).changed() {
                                        if sym.is_2d() { bp.show_human_readable = false; }
                                    }
                                }
                            });
                            if bp.symbology == BarcodeSymbology::QrCode {
                                ui.label("QR Error Correction:");
                                egui::ComboBox::from_id_salt("qr_ec_combo").selected_text(bp.qr_ec.label()).show_ui(ui, |ui| {
                                    for ec in [QrEcLevel::L, QrEcLevel::M, QrEcLevel::Q, QrEcLevel::H] {
                                        ui.selectable_value(&mut bp.qr_ec, ec, ec.label());
                                    }
                                });
                            }
                            if !bp.symbology.is_2d() {
                                ui.checkbox(&mut bp.show_human_readable, "Show Human-Readable Text");
                                ui.horizontal(|ui| {
                                    ui.label("Text pt:");
                                    ui.add(egui::DragValue::new(&mut bp.hr_font_size_pt).range(4.0..=20.0).speed(0.5));
                                });
                            }
                            ui.horizontal(|ui| {
                                ui.label("Quiet Zone:");
                                ui.add(egui::DragValue::new(&mut bp.quiet_zone_modules).range(0..=8));
                            });
                            ui.horizontal(|ui| {
                                ui.label("Bars:");
                                let mut fc = bp.fg_color.to_egui();
                                if ui.color_edit_button_srgba(&mut fc).changed() { bp.fg_color = RgbaColor::from_egui(fc); }
                                ui.label("BG:");
                                let mut bc = bp.bg_color.to_egui();
                                if ui.color_edit_button_srgba(&mut bc).changed() { bp.bg_color = RgbaColor::from_egui(bc); }
                            });
                            ui.checkbox(&mut bp.show_border, "Border Frame");
                        }
                        ObjectKind::Shape(sp) => {
                            ui.label("Shape:");
                            egui::ComboBox::from_id_salt("shape_kind_c").selected_text(format!("{:?}", sp.kind)).show_ui(ui, |ui| {
                                for k in [ShapeKind::Rectangle, ShapeKind::RoundedRect, ShapeKind::Ellipse, ShapeKind::Triangle, ShapeKind::Diamond] {
                                    ui.selectable_value(&mut sp.kind, k, format!("{k:?}"));
                                }
                            });
                            let mut filled = sp.fill.is_some();
                            if ui.checkbox(&mut filled, "Fill Color").changed() {
                                sp.fill = if filled { Some(RgbaColor::LIGHT_GRAY) } else { None };
                            }
                            if let Some(f) = &mut sp.fill {
                                let mut c = f.to_egui();
                                if ui.color_edit_button_srgba(&mut c).changed() { *f = RgbaColor::from_egui(c); }
                            }
                            ui.horizontal(|ui| {
                                ui.label("Border:");
                                let mut c = sp.stroke.to_egui();
                                if ui.color_edit_button_srgba(&mut c).changed() { sp.stroke = RgbaColor::from_egui(c); }
                                ui.add(egui::DragValue::new(&mut sp.stroke_width_mm).range(0.0..=5.0).speed(0.1).suffix(" mm"));
                            });
                            if sp.kind == ShapeKind::RoundedRect {
                                ui.horizontal(|ui| {
                                    ui.label("Radius:");
                                    ui.add(egui::DragValue::new(&mut sp.corner_radius_mm).range(0.0..=15.0).speed(0.2).suffix(" mm"));
                                });
                            }
                        }
                        ObjectKind::Line(lp) => {
                            ui.horizontal(|ui| {
                                ui.label("Color:");
                                let mut c = lp.stroke.to_egui();
                                if ui.color_edit_button_srgba(&mut c).changed() { lp.stroke = RgbaColor::from_egui(c); }
                            });
                            ui.horizontal(|ui| {
                                ui.label("Thickness:");
                                ui.add(egui::DragValue::new(&mut lp.stroke_width_mm).range(0.1..=5.0).speed(0.1).suffix(" mm"));
                            });
                            ui.checkbox(&mut lp.flip_vertical, "Flip Diagonal");
                        }
                        ObjectKind::Image(ip) => {
                            if ui.button("Replace HD Image...").clicked() { request_image_pick = true; }
                            if ip.natural_w_px > 0 {
                                ui.label(RichText::new(format!("Original: {} x {} px", ip.natural_w_px, ip.natural_h_px)).size(10.5).color(theme::ACCENT));
                            }
                            ui.label(RichText::new(&ip.path).size(9.5).color(theme::text_muted(dark)));
                            ui.checkbox(&mut ip.lock_aspect_ratio, "Lock HD Aspect Ratio");
                            ui.checkbox(&mut ip.hd_quality, "HD Smooth Scaling");
                            if ip.natural_w_px > 0 && ip.natural_h_px > 0 {
                                if ui.small_button("Reset to Natural Ratio").clicked() {
                                    let ar = ip.natural_w_px as f32 / ip.natural_h_px as f32;
                                    obj.h_mm = (obj.w_mm / ar).max(2.0);
                                }
                            }
                            ui.horizontal(|ui| {
                                ui.label("Fit:");
                                ui.selectable_value(&mut ip.fit, ImageFit::Contain, "Contain");
                                ui.selectable_value(&mut ip.fit, ImageFit::Cover, "Cover");
                                ui.selectable_value(&mut ip.fit, ImageFit::Stretch, "Stretch");
                            });
                            ui.checkbox(&mut ip.grayscale, "Grayscale");
                            ui.checkbox(&mut ip.threshold_thermal, "Thermal B&W Dither");
                            if ip.threshold_thermal {
                                ui.add(egui::Slider::new(&mut ip.threshold_level, 20..=235).text("Threshold"));
                            }
                            ui.add(egui::Slider::new(&mut ip.opacity, 0.1..=1.0).text("Opacity"));
                            ui.checkbox(&mut ip.border, "Border Frame");
                        }
                        ObjectKind::Table(tp) => {
                            ui.horizontal(|ui| {
                                ui.label("Font:");
                                ui.add(egui::DragValue::new(&mut tp.font_size_pt).range(4.0..=24.0).speed(0.5).suffix(" pt"));
                            });
                            ui.horizontal(|ui| {
                                ui.label("Header BG:");
                                let mut c = tp.header_bg.to_egui();
                                if ui.color_edit_button_srgba(&mut c).changed() { tp.header_bg = RgbaColor::from_egui(c); }
                            });
                        }
                    }
                }
                InspectorTab::Transforms => {
                    ui.label(RichText::new("Serialization").strong().size(12.0));
                    ui.checkbox(&mut obj.transforms.serialization.enabled, "Enable Sequential Numbering");
                    if obj.transforms.serialization.enabled {
                        egui::Grid::new("ser_grid").num_columns(2).show(ui, |ui| {
                            ui.label("Step:");
                            ui.add(egui::DragValue::new(&mut obj.transforms.serialization.step).range(-100..=100));
                            ui.end_row();
                            ui.label("Pad Digits:");
                            ui.add(egui::DragValue::new(&mut obj.transforms.serialization.pad_width).range(1..=12));
                            ui.end_row();
                            ui.label("Reset After:");
                            ui.add(egui::DragValue::new(&mut obj.transforms.serialization.reset_after).range(0..=99999));
                            ui.end_row();
                        });
                        ui.label(RichText::new("Next 3: ").size(10.5).color(theme::text_muted(dark)));
                        let s0 = obj.transforms.apply(&preview_val, 0);
                        let s1 = obj.transforms.apply(&preview_val, 1);
                        let s2 = obj.transforms.apply(&preview_val, 2);
                        ui.label(RichText::new(format!("{s0}  >  {s1}  >  {s2}")).monospace().size(10.0).color(theme::ACCENT));
                    }
                    ui.separator();
                    ui.label(RichText::new("String Transforms").strong().size(12.0));
                    egui::Grid::new("xf_grid").num_columns(2).show(ui, |ui| {
                        ui.label("Prefix:"); ui.text_edit_singleline(&mut obj.transforms.prefix); ui.end_row();
                        ui.label("Suffix:"); ui.text_edit_singleline(&mut obj.transforms.suffix); ui.end_row();
                        ui.label("Find:"); ui.text_edit_singleline(&mut obj.transforms.find_text); ui.end_row();
                        ui.label("Replace:"); ui.text_edit_singleline(&mut obj.transforms.replace_text); ui.end_row();
                        ui.label("Substr Start:"); ui.add(egui::DragValue::new(&mut obj.transforms.substring_start).range(0..=200)); ui.end_row();
                        ui.label("Substr Len:"); ui.add(egui::DragValue::new(&mut obj.transforms.substring_len).range(0..=200)); ui.end_row();
                    });
                    ui.horizontal(|ui| {
                        ui.label("Case:");
                        ui.selectable_value(&mut obj.transforms.case, CaseTransform::None, "Keep");
                        ui.selectable_value(&mut obj.transforms.case, CaseTransform::Upper, "ABC");
                        ui.selectable_value(&mut obj.transforms.case, CaseTransform::Lower, "abc");
                        ui.selectable_value(&mut obj.transforms.case, CaseTransform::Title, "Abc");
                    });
                    ui.checkbox(&mut obj.transforms.trim, "Trim Whitespace");
                }
            }
        }
    });

    if request_delete { app.delete_selected(); }
    if request_dup { app.duplicate_selected(); }
    if request_db_wizard { app.open_database_wizard(); }
    if request_mapping_popup { app.mapping_check_obj_id = Some(oid.clone()); }
    if request_image_pick {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("Images (HD)", &["png", "jpg", "jpeg", "bmp", "gif", "webp", "tif", "tiff"])
            .pick_file()
        {
            let raw_bytes = std::fs::read(&path).ok();
            let (nat_w, nat_h) = raw_bytes
                .as_ref()
                .and_then(|b| image::load_from_memory(b).ok())
                .map(|img| (img.width(), img.height()))
                .unwrap_or((1, 1));
            let b64 = raw_bytes
                .filter(|b| b.len() < 12 * 1024 * 1024)
                .map(|b| base64::Engine::encode(&base64::engine::general_purpose::STANDARD, b));
            if let Some(obj) = app.doc.objects.iter_mut().find(|o| o.id == oid) {
                if let ObjectKind::Image(ip) = &mut obj.kind {
                    ip.path = path.to_string_lossy().to_string();
                    ip.embedded_base64 = b64;
                    ip.natural_w_px = nat_w;
                    ip.natural_h_px = nat_h;
                    if ip.lock_aspect_ratio && nat_h > 0 {
                        obj.h_mm = (obj.w_mm / (nat_w as f32 / nat_h as f32)).max(2.0);
                    }
                }
            }
            app.texture_cache.remove(&oid);
        }
    }
}

fn draw_document_summary(app: &mut OpenTenderApp, ui: &mut egui::Ui, dark: bool) {
    ui.label(RichText::new("Label Summary").strong().size(13.0));
    ui.add_space(6.0);
    egui::Grid::new("doc_sum_grid").num_columns(2).spacing([8.0, 6.0]).show(ui, |ui| {
        ui.label(RichText::new("Stock:").color(theme::text_muted(dark)));
        ui.label(RichText::new(&app.doc.page.stock_name).size(11.0));
        ui.end_row();
        ui.label(RichText::new("Size:").color(theme::text_muted(dark)));
        ui.label(format!("{:.1} x {:.1} mm", app.doc.page.label_w_mm, app.doc.page.label_h_mm));
        ui.end_row();
        ui.label(RichText::new("Layout:").color(theme::text_muted(dark)));
        ui.label(format!("{} x {} ({} up)", app.doc.page.cols, app.doc.page.rows, app.doc.page.labels_per_page()));
        ui.end_row();
        ui.label(RichText::new("Objects:").color(theme::text_muted(dark)));
        ui.label(format!("{}", app.doc.objects.len()));
        ui.end_row();
        ui.label(RichText::new("Printer:").color(theme::text_muted(dark)));
        ui.label(RichText::new(&app.print_settings.printer_name).size(10.5));
        ui.end_row();
        ui.label(RichText::new("Excel / DB:").color(theme::text_muted(dark)));
        ui.label(RichText::new(app.db.summary_badge()).color(if app.db.is_connected() { theme::SUCCESS } else { theme::text_muted(dark) }).strong().size(10.5));
        ui.end_row();
    });
    ui.add_space(12.0);
    if ui.button("Page Setup & Dimensions...").clicked() { app.active_dialog = ActiveDialog::PageSetup; }
    if ui.button("Connect Excel / Mapping Wizard...").clicked() { app.open_database_wizard(); }
    if ui.button("Insert HD Image...").clicked() { app.insert_image_from_file_dialog(); }
    if ui.button("Preview & Print...").clicked() {
        app.preview_page = 0;
        app.active_dialog = ActiveDialog::PrintPreview;
    }
}
