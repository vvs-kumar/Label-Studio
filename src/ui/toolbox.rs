use crate::app::{ActiveDialog, OpenTenderApp, ToolboxTab};
use crate::model::*;
use crate::ui::theme::{self, paint_icon, Icon};
use egui::{Color32, CornerRadius, RichText, Stroke, StrokeKind, Vec2};

pub fn draw_toolbox(app: &mut OpenTenderApp, ui: &mut egui::Ui) {
    let dark = app.dark_mode;
    ui.horizontal(|ui| {
        for (tab, label) in [
            (ToolboxTab::DataSources, "Data Sources"),
            (ToolboxTab::Components, "Objects"),
            (ToolboxTab::Layers, "Layers"),
        ] {
            let active = app.toolbox_tab == tab;
            if ui.selectable_label(active, RichText::new(label).size(11.2).strong()).clicked() {
                app.toolbox_tab = tab;
            }
        }
    });
    ui.separator();

    egui::ScrollArea::vertical().id_salt("toolbox_scroll").show(ui, |ui| {
        match app.toolbox_tab {
            ToolboxTab::DataSources => draw_data_sources_pane(app, ui, dark),
            ToolboxTab::Components => draw_components_pane(app, ui, dark),
            ToolboxTab::Layers => draw_layers_pane(app, ui, dark),
        }
    });
}

fn draw_data_sources_pane(app: &mut OpenTenderApp, ui: &mut egui::Ui, dark: bool) {
    ui.horizontal(|ui| {
        ui.label(RichText::new("Database Fields").strong().size(12.0));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.small_button("Connect...").on_hover_text("Open Database Connection & Field Mapping Wizard").clicked() {
                app.open_database_wizard();
            }
        });
    });

    if app.db.is_connected() {
        // Clear connected Excel / DB verification badge card
        let bg_card = if dark { theme::SUCCESS_BG_DARK } else { theme::SUCCESS_BG_LIGHT };
        let fg_card = if dark { Color32::from_rgb(134, 239, 172) } else { Color32::from_rgb(21, 128, 61) };
        egui::Frame::NONE
            .fill(bg_card)
            .corner_radius(CornerRadius::same(7))
            .inner_margin(egui::Margin::same(7))
            .show(ui, |ui| {
                ui.label(RichText::new(app.db.display_name()).strong().size(11.0).color(fg_card));
                ui.label(RichText::new(format!("Sheet: {}  •  {} rows", app.db.selected_sheet, app.db.rows.len())).size(10.0).color(theme::text_muted(dark)));
            });
        ui.add_space(4.0);
        ui.label(RichText::new("Drag any field onto the label or an object to map it!").size(9.8).color(theme::text_muted(dark)));
        ui.add_space(4.0);

        for col in app.db.columns.clone() {
            let used_count = app
                .doc
                .objects
                .iter()
                .filter(|o| o.data_source.linked_column().map(|c| c.eq_ignore_ascii_case(&col)).unwrap_or(false))
                .count();
            let sample = app.db.sample_value(&col);
            let bg = theme::card_bg(dark);
            let border = if used_count > 0 { theme::ACCENT } else { theme::border_col(dark) };

            let (rect, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 36.0), egui::Sense::click_and_drag());
            ui.painter().rect_filled(rect, CornerRadius::same(7), bg);
            ui.painter().rect_stroke(rect, CornerRadius::same(7), Stroke::new(if used_count > 0 { 1.2_f32 } else { 0.8_f32 }, border), StrokeKind::Inside);

            let ic_rect = egui::Rect::from_min_size(rect.min + Vec2::new(7.0, 10.0), Vec2::splat(16.0));
            paint_icon(ui.painter(), ic_rect, Icon::Database, if used_count > 0 { theme::ACCENT } else { theme::text_muted(dark) });
            ui.painter().text(
                rect.min + Vec2::new(28.0, 11.0),
                egui::Align2::LEFT_CENTER,
                &col,
                egui::FontId::proportional(11.5),
                theme::text_primary(dark),
            );
            let truncated = if sample.chars().count() > 26 {
                format!("{}...", sample.chars().take(25).collect::<String>())
            } else {
                sample
            };
            ui.painter().text(
                rect.min + Vec2::new(28.0, 26.0),
                egui::Align2::LEFT_CENTER,
                truncated,
                egui::FontId::proportional(9.5),
                theme::text_muted(dark),
            );
            if used_count > 0 {
                let badge = egui::Rect::from_center_size(rect.right_center() + Vec2::new(-16.0, 0.0), Vec2::new(20.0, 16.0));
                ui.painter().rect_filled(badge, CornerRadius::same(8), theme::ACCENT);
                ui.painter().text(badge.center(), egui::Align2::CENTER_CENTER, format!("{used_count}"), egui::FontId::proportional(9.5), Color32::WHITE);
            }

            if resp.drag_started() {
                app.dragging_db_column = Some(col.clone());
                app.dragging_named_source = None;
            }
            if resp.double_clicked() {
                let sample_val = app.db.sample_value(&col);
                let y = 6.0 + (app.doc.objects.len() % 6) as f32 * 6.5;
                let obj = LabelObject::new(
                    col.clone(),
                    app.target_layer_id(),
                    5.0,
                    y.min(app.doc.page.label_h_mm - 7.0),
                    42.0,
                    6.0,
                    ObjectKind::Text(TextProps { font_size_pt: 9.0, ..Default::default() }),
                    DataSource::DatabaseField { column: col.clone(), fallback: sample_val },
                );
                app.add_object(obj);
                app.set_status(format!("Added text field bound to [{col}]."), false);
            }
            resp.on_hover_text("Drag onto label or object to map  |  Double-click to insert");
        }
    } else {
        ui.label(RichText::new("No database connected yet.").color(theme::text_muted(dark)).size(11.0));
        if ui.button("Connect Excel / CSV / JSON...").clicked() {
            app.open_database_wizard();
        }
    }

    ui.add_space(10.0);
    ui.separator();
    ui.horizontal(|ui| {
        ui.label(RichText::new("Named Variables").strong().size(12.0));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.small_button("Manage...").clicked() { app.active_dialog = ActiveDialog::NamedSources; }
        });
    });

    for ns in app.doc.named_sources.clone() {
        let (rect, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 29.0), egui::Sense::click_and_drag());
        ui.painter().rect_filled(rect, CornerRadius::same(6), theme::card_bg(dark));
        ui.painter().rect_stroke(rect, CornerRadius::same(6), Stroke::new(0.8_f32, theme::border_col(dark)), StrokeKind::Inside);
        ui.painter().text(
            rect.min + Vec2::new(9.0, 14.5),
            egui::Align2::LEFT_CENTER,
            format!("{}  =  {}", ns.name, ns.value),
            egui::FontId::proportional(10.5),
            theme::text_primary(dark),
        );
        if resp.drag_started() {
            app.dragging_named_source = Some(ns.name.clone());
            app.dragging_db_column = None;
        }
        if resp.double_clicked() {
            app.add_object(LabelObject::new(
                ns.name.clone(), app.target_layer_id(), 5.0, 5.0, 38.0, 6.0,
                ObjectKind::Text(TextProps { font_size_pt: 9.0, ..Default::default() }),
                DataSource::Named { name: ns.name.clone() },
            ));
        }
    }
}

fn draw_components_pane(app: &mut OpenTenderApp, ui: &mut egui::Ui, dark: bool) {
    ui.label(RichText::new("Quick Insert").strong().size(12.0));
    ui.label(RichText::new("Click any item to place on label").size(10.0).color(theme::text_muted(dark)));
    ui.add_space(4.0);

    let btn = |ui: &mut egui::Ui, icon: Icon, label: &str| -> bool {
        let (rect, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 30.0), egui::Sense::click());
        let bg = if resp.hovered() { theme::active_pill_bg(dark) } else { theme::card_bg(dark) };
        ui.painter().rect_filled(rect, CornerRadius::same(7), bg);
        ui.painter().rect_stroke(rect, CornerRadius::same(7), Stroke::new(0.8_f32, if resp.hovered() { theme::ACCENT } else { theme::border_col(dark) }), StrokeKind::Inside);
        paint_icon(ui.painter(), egui::Rect::from_min_size(rect.min + Vec2::new(7.0, 7.0), Vec2::splat(16.0)), icon, theme::ACCENT);
        ui.painter().text(rect.min + Vec2::new(29.0, 15.0), egui::Align2::LEFT_CENTER, label, egui::FontId::proportional(11.0), theme::text_primary(dark));
        resp.clicked()
    };

    let lyr = app.target_layer_id();
    if btn(ui, Icon::Text, "Heading Title (Bold 14pt)") {
        app.add_object(LabelObject::new("Heading", lyr.clone(), 4.0, 4.0, 56.0, 8.0, ObjectKind::Text(TextProps { font_size_pt: 14.0, bold: true, ..Default::default() }), DataSource::Embedded { value: "PRODUCT TITLE".to_string() }));
    }
    if btn(ui, Icon::Text, "Body Text (Wrapped 9pt)") {
        app.add_object(LabelObject::new("Body Text", lyr.clone(), 4.0, 14.0, 52.0, 10.0, ObjectKind::Text(TextProps { font_size_pt: 9.0, wrap: true, ..Default::default() }), DataSource::Embedded { value: "Description goes here...".to_string() }));
    }
    if btn(ui, Icon::Barcode1D, "Code 128 Barcode") {
        app.add_object(LabelObject::new("Code 128", lyr.clone(), 4.0, 26.0, 54.0, 16.0, ObjectKind::Barcode(BarcodeProps::default()), DataSource::Embedded { value: "OT-2026-001".to_string() }));
    }
    if btn(ui, Icon::Barcode1D, "EAN-13 Retail Barcode") {
        app.add_object(LabelObject::new("EAN-13", lyr.clone(), 4.0, 26.0, 48.0, 16.0, ObjectKind::Barcode(BarcodeProps { symbology: BarcodeSymbology::Ean13, ..Default::default() }), DataSource::Embedded { value: "5901234123457".to_string() }));
    }
    if btn(ui, Icon::QrCode, "QR Code (2D)") {
        app.add_object(LabelObject::new("QR Code", lyr.clone(), 66.0, 8.0, 22.0, 22.0, ObjectKind::Barcode(BarcodeProps { symbology: BarcodeSymbology::QrCode, show_human_readable: false, quiet_zone_modules: 1, ..Default::default() }), DataSource::Embedded { value: "https://example.com".to_string() }));
    }
    if btn(ui, Icon::DataMatrix, "Data Matrix ECC 200") {
        app.add_object(LabelObject::new("DataMatrix", lyr.clone(), 66.0, 8.0, 20.0, 20.0, ObjectKind::Barcode(BarcodeProps { symbology: BarcodeSymbology::DataMatrix, show_human_readable: false, quiet_zone_modules: 1, ..Default::default() }), DataSource::Embedded { value: "(01)00812345678901".to_string() }));
    }
    if btn(ui, Icon::Pdf417, "PDF417 Stacked 2D") {
        app.add_object(LabelObject::new("PDF417", lyr.clone(), 4.0, 26.0, 60.0, 14.0, ObjectKind::Barcode(BarcodeProps { symbology: BarcodeSymbology::Pdf417, show_human_readable: false, quiet_zone_modules: 1, ..Default::default() }), DataSource::Embedded { value: "ORDER:101|QTY:5".to_string() }));
    }
    if btn(ui, Icon::Picture, "HD Picture / Logo...") {
        app.insert_image_from_file_dialog();
    }
    if btn(ui, Icon::RoundRect, "Rounded Outline Box") {
        app.add_object(LabelObject::new("Box", lyr.clone(), 3.0, 3.0, 40.0, 20.0, ObjectKind::Shape(ShapeProps { kind: ShapeKind::RoundedRect, ..Default::default() }), DataSource::Embedded { value: String::new() }));
    }
    if btn(ui, Icon::Rect, "Dark Banner Bar") {
        app.add_object(LabelObject::new("Banner", lyr.clone(), 0.0, 0.0, app.doc.page.label_w_mm, 8.0, ObjectKind::Shape(ShapeProps { kind: ShapeKind::Rectangle, fill: Some(RgbaColor::NAVY), stroke: RgbaColor::NAVY, stroke_width_mm: 0.1, ..Default::default() }), DataSource::Embedded { value: String::new() }));
    }
    if btn(ui, Icon::Line, "Horizontal Divider Line") {
        app.add_object(LabelObject::new("Divider", lyr.clone(), 4.0, 22.0, app.doc.page.label_w_mm - 8.0, 0.5, ObjectKind::Line(LineProps::default()), DataSource::Embedded { value: String::new() }));
    }
    if btn(ui, Icon::Table, "Data Table (3x2)") {
        app.add_object(LabelObject::new("Table", lyr.clone(), 4.0, 16.0, 56.0, 18.0, ObjectKind::Table(TableProps::default()), DataSource::Embedded { value: String::new() }));
    }
    if btn(ui, Icon::Clock, "Live Date Stamp") {
        app.add_object(LabelObject::new("Date", lyr.clone(), 4.0, 40.0, 30.0, 5.5, ObjectKind::Text(TextProps { font_size_pt: 8.0, ..Default::default() }), DataSource::Clock { format: "%Y-%m-%d".to_string() }));
    }
    if btn(ui, Icon::Serial, "Serialized Counter (0001)") {
        let mut o = LabelObject::new("Serial", lyr, 4.0, 40.0, 30.0, 6.0, ObjectKind::Text(TextProps { font_size_pt: 9.5, bold: true, ..Default::default() }), DataSource::Embedded { value: "SN-0001".to_string() });
        o.transforms.serialization.enabled = true;
        app.add_object(o);
    }
}

fn draw_layers_pane(app: &mut OpenTenderApp, ui: &mut egui::Ui, dark: bool) {
    ui.horizontal(|ui| {
        ui.label(RichText::new("Layers").strong().size(12.0));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.small_button("+ Add").clicked() {
                let n = app.doc.layers.len() + 1;
                app.push_undo();
                let l = Layer::new(format!("Layer {n}"));
                app.active_layer_id = l.id.clone();
                app.doc.layers.push(l);
            }
        });
    });
    ui.add_space(4.0);

    let layer_count = app.doc.layers.len();
    for i in (0..layer_count).rev() {
        let lid = app.doc.layers[i].id.clone();
        let is_active = app.active_layer_id == lid;
        let bg = if is_active { theme::active_pill_bg(dark) } else { theme::card_bg(dark) };
        egui::Frame::NONE
            .fill(bg)
            .stroke(Stroke::new(0.8_f32, if is_active { theme::ACCENT } else { theme::border_col(dark) }))
            .corner_radius(CornerRadius::same(7))
            .inner_margin(egui::Margin::same(6))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.checkbox(&mut app.doc.layers[i].visible, "").on_hover_text("Visible on Canvas");
                    let prn = &mut app.doc.layers[i].printable;
                    if ui.small_button(if *prn { "Prn" } else { "Off" }).on_hover_text("Printable toggle").clicked() { *prn = !*prn; }
                    let lck = &mut app.doc.layers[i].locked;
                    if ui.small_button(if *lck { "Lck" } else { "Unl" }).on_hover_text("Lock layer").clicked() { *lck = !*lck; }
                    let r = ui.text_edit_singleline(&mut app.doc.layers[i].name);
                    if r.clicked() { app.active_layer_id = lid.clone(); }
                });
                let objs: Vec<(String, String, String)> = app
                    .doc
                    .objects
                    .iter()
                    .filter(|o| o.layer_id == lid)
                    .rev()
                    .map(|o| (o.id.clone(), o.name.clone(), o.kind.type_name().to_string()))
                    .collect();
                for (oid, oname, otype) in objs {
                    let sel = app.selected_ids.contains(&oid);
                    if ui.selectable_label(sel, RichText::new(format!("  - {oname}  ({otype})")).size(10.5)).clicked() {
                        app.selected_ids = vec![oid];
                        app.active_layer_id = lid.clone();
                    }
                }
            });
        ui.add_space(4.0);
    }
}
