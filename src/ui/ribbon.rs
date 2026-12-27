use crate::app::{ActiveDialog, AlignOp, DrawTool, ExportCodeFormat, OpenTenderApp, RibbonTab, WorkspaceMode};
use crate::model::*;
use crate::ui::theme::{self, mini_icon_btn, primary_btn, ribbon_btn, ribbon_group_sep, Icon};
use egui::{Color32, CornerRadius, RichText, Stroke};

pub fn draw_ribbon(app: &mut OpenTenderApp, ui: &mut egui::Ui) {
    let dark = app.dark_mode;
    let bar_bg = if dark { theme::RIBBON_BG_DARK } else { theme::RIBBON_BG_LIGHT };
    let card_fill = theme::card_bg(dark);
    let border = theme::border_col(dark);

    // 1. Compact Excel-style Icon-Only Quick Access Bar (NO text on New/Open/Save/Undo/Redo/Cut/Copy/Paste — hover tooltips!)
    egui::Frame::NONE
        .fill(bar_bg)
        .inner_margin(egui::Margin::symmetric(10, 3))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                // App badge
                egui::Frame::NONE
                    .fill(theme::ACCENT_DARK)
                    .corner_radius(CornerRadius::same(6))
                    .inner_margin(egui::Margin::symmetric(8, 2))
                    .show(ui, |ui| {
                        ui.label(RichText::new("Label Studio").strong().color(Color32::WHITE).size(11.5));
                    });
                ui.add_space(6.0);

                if mini_icon_btn(ui, Icon::NewDoc, "New Label (Ctrl+N)", false, dark).clicked() { app.active_dialog = ActiveDialog::NewDocumentWizard; }
                if mini_icon_btn(ui, Icon::Open, "Open (Ctrl+O)", false, dark).clicked() { app.open_document_dialog(); }
                if mini_icon_btn(ui, Icon::Save, "Save (Ctrl+S)", false, dark).clicked() { app.save_document_dialog(false); }
                ui.separator();
                if mini_icon_btn(ui, Icon::Undo, "Undo (Ctrl+Z)", false, dark).clicked() { app.undo(); }
                if mini_icon_btn(ui, Icon::Redo, "Redo (Ctrl+Y)", false, dark).clicked() { app.redo(); }
                ui.separator();
                if mini_icon_btn(ui, Icon::Cut, "Cut (Ctrl+X)", false, dark).clicked() { app.cut_selected(); }
                if mini_icon_btn(ui, Icon::Copy, "Copy (Ctrl+C)", false, dark).clicked() { app.copy_selected(); }
                if mini_icon_btn(ui, Icon::Paste, "Paste (Ctrl+V)", false, dark).clicked() { app.paste_clipboard(); }
                ui.separator();
                if mini_icon_btn(ui, Icon::ZoomOut, "Zoom Out (Ctrl+-)", false, dark).clicked() { app.zoom_px_per_mm = (app.zoom_px_per_mm * 0.85).max(1.2); }
                let pct = (app.zoom_px_per_mm / 3.78 * 100.0).round() as i32;
                if ui.add(egui::Button::new(RichText::new(format!("{pct}%")).size(10.5)).fill(Color32::TRANSPARENT)).on_hover_text("Click to Fit Label (Ctrl+0)").clicked() {
                    app.zoom_px_per_mm = 6.2;
                    app.pan_offset = egui::Vec2::ZERO;
                }
                if mini_icon_btn(ui, Icon::ZoomIn, "Zoom In (Ctrl++)", false, dark).clicked() { app.zoom_px_per_mm = (app.zoom_px_per_mm * 1.15).min(24.0); }

                ui.add_space(6.0);
                // Connected Excel / DB verification pill
                let db_ok = app.db.is_connected();
                let db_bg = if db_ok {
                    if dark { theme::SUCCESS_BG_DARK } else { theme::SUCCESS_BG_LIGHT }
                } else if dark {
                    Color32::from_rgb(48, 38, 28)
                } else {
                    Color32::from_rgb(254, 243, 199)
                };
                let db_fg = if db_ok {
                    if dark { Color32::from_rgb(134, 239, 172) } else { Color32::from_rgb(21, 128, 61) }
                } else if dark {
                    Color32::from_rgb(253, 224, 71)
                } else {
                    Color32::from_rgb(146, 64, 14)
                };
                if ui.add(
                    egui::Button::new(RichText::new(format!("DB: {}", app.db.summary_badge())).color(db_fg).size(10.3).strong())
                        .fill(db_bg)
                        .stroke(Stroke::new(0.8_f32, db_fg.gamma_multiply(0.4)))
                        .corner_radius(CornerRadius::same(10)),
                ).on_hover_text("Open Database Connection & Field Mapping Wizard").clicked() {
                    app.open_database_wizard();
                }

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;
                    if mini_icon_btn(ui, if dark { Icon::Sun } else { Icon::Moon }, if dark { "Switch to Light Theme" } else { "Switch to Dark Theme" }, false, dark).clicked() {
                        app.dark_mode = !app.dark_mode;
                    }
                    if primary_btn(ui, "Print").on_hover_text("Print Labels (Ctrl+P)").clicked() {
                        app.active_dialog = ActiveDialog::Print;
                        app.refresh_printers_async();
                    }
                    let dirty_mark = if app.dirty { " *" } else { "" };
                    ui.label(
                        RichText::new(format!("{}{dirty_mark}  |  {:.1} x {:.1} mm  |  {} DPI", app.doc.title, app.doc.page.label_w_mm, app.doc.page.label_h_mm, app.doc.page.dpi))
                            .color(theme::text_muted(dark))
                            .size(10.5),
                    );
                });
            });
        });

    // 2. Seamlessly Merged Excel Tab Bar + Compact Ribbon Body (ZERO gap between tab bar and strip!)
    egui::Frame::NONE
        .fill(bar_bg)
        .inner_margin(egui::Margin::symmetric(8, 0))
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            // Tab row sits flush on top of the ribbon surface!
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                let tabs = [
                    (RibbonTab::File, "File"),
                    (RibbonTab::Home, "Home"),
                    (RibbonTab::Insert, "Insert"),
                    (RibbonTab::Modify, "Modify"),
                    (RibbonTab::View, "View"),
                    (RibbonTab::Tools, "Tools"),
                ];
                for (tab, label) in tabs {
                    let active = app.ribbon_tab == tab;
                    let fill = if active { card_fill } else { Color32::TRANSPARENT };
                    let fg = if active {
                        if dark { Color32::WHITE } else { theme::ACCENT_DARK }
                    } else {
                        theme::text_muted(dark)
                    };
                    let top_r = CornerRadius { nw: 6, ne: 6, sw: 0, se: 0 };
                    let btn = egui::Button::new(RichText::new(label).color(fg).strong().size(11.3))
                        .fill(fill)
                        .stroke(if active { Stroke::new(1.0_f32, border) } else { Stroke::NONE })
                        .corner_radius(top_r)
                        .min_size(egui::vec2(56.0, 23.0));
                    if ui.add(btn).clicked() {
                        app.ribbon_tab = tab;
                    }
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.add(egui::Button::new(RichText::new("Templates").size(10.5)).fill(Color32::TRANSPARENT)).clicked() {
                        app.active_dialog = ActiveDialog::TemplateLibrary;
                    }
                    if ui.add(egui::Button::new(RichText::new("Preview").size(10.5)).fill(Color32::TRANSPARENT)).clicked() {
                        app.preview_page = 0;
                        app.active_dialog = ActiveDialog::PrintPreview;
                    }
                });
            });

            // Ribbon body merged flush underneath the active tab (zero vertical gap!)
            egui::Frame::NONE
                .fill(card_fill)
                .stroke(Stroke::new(1.0_f32, border))
                .corner_radius(CornerRadius { nw: 0, ne: 8, sw: 8, se: 8 })
                .inner_margin(egui::Margin::symmetric(8, 4))
                .show(ui, |ui| {
                    ui.set_min_height(50.0);
                    egui::ScrollArea::horizontal().id_salt("ribbon_scroll").show(ui, |ui| {
                        ui.horizontal(|ui| {
                            match app.ribbon_tab {
                                RibbonTab::File => draw_file_tab(app, ui, dark),
                                RibbonTab::Home => draw_home_tab(app, ui, dark),
                                RibbonTab::Insert => draw_insert_tab(app, ui, dark),
                                RibbonTab::Modify => draw_modify_tab(app, ui, dark),
                                RibbonTab::View => draw_view_tab(app, ui, dark),
                                RibbonTab::Tools => draw_tools_tab(app, ui, dark),
                            }
                        });
                    });
                });
        });
}

fn draw_file_tab(app: &mut OpenTenderApp, ui: &mut egui::Ui, dark: bool) {
    if ribbon_btn(ui, Icon::NewDoc, "New", false, dark).clicked() { app.active_dialog = ActiveDialog::NewDocumentWizard; }
    if ribbon_btn(ui, Icon::Templates, "Templates", false, dark).clicked() { app.active_dialog = ActiveDialog::TemplateLibrary; }
    if ribbon_btn(ui, Icon::Open, "Open", false, dark).clicked() { app.open_document_dialog(); }
    if ribbon_btn(ui, Icon::Save, "Save", false, dark).clicked() { app.save_document_dialog(false); }
    if ribbon_btn(ui, Icon::Save, "Save As", false, dark).clicked() { app.save_document_dialog(true); }
    ribbon_group_sep(ui, "Setup", dark);
    if ribbon_btn(ui, Icon::PageSetup, "Page Setup", false, dark).clicked() { app.active_dialog = ActiveDialog::PageSetup; }
    if ribbon_btn(ui, Icon::Database, "Excel / DB", false, dark).clicked() { app.open_database_wizard(); }
    ribbon_group_sep(ui, "Output", dark);
    if ribbon_btn(ui, Icon::Preview, "Preview", false, dark).clicked() { app.preview_page = 0; app.active_dialog = ActiveDialog::PrintPreview; }
    if ribbon_btn(ui, Icon::Print, "Print", false, dark).clicked() {
        app.active_dialog = ActiveDialog::Print;
        app.refresh_printers_async();
    }
    if ribbon_btn(ui, Icon::Code, "Export", false, dark).clicked() { app.active_dialog = ActiveDialog::CodeExport; }
    ribbon_group_sep(ui, "Files", dark);
    ui.vertical(|ui| {
        if ui.small_button("Export PDF...").clicked() {
            if let Some(path) = rfd::FileDialog::new()
                .set_file_name(&format!("{}.pdf", app.doc.title.replace(' ', "_")))
                .add_filter("PDF Document (*.pdf)", &["pdf"])
                .save_file()
            {
                let items = app.build_print_items();
                match crate::renderer::export_pdf(&app.doc, &app.db, &items, &path) {
                    Ok(()) => app.set_status(format!("Exported PDF ({} labels) to {}", items.len(), path.display()), false),
                    Err(e) => app.set_status(e, true),
                }
            }
        }
        if ui.small_button("Export PNG...").clicked() {
            if let Some(path) = rfd::FileDialog::new()
                .set_file_name(&format!("{}.png", app.doc.title.replace(' ', "_")))
                .add_filter("PNG Image (*.png)", &["png"])
                .save_file()
            {
                let row = if app.db.is_connected() { Some(app.db.current_record_idx) } else { None };
                match crate::renderer::export_png(&app.doc, &app.db, row, 0, app.doc.page.dpi.min(600), false, &path) {
                    Ok(()) => app.set_status(format!("Saved PNG to {}", path.display()), false),
                    Err(e) => app.set_status(e, true),
                }
            }
        }
    });
}

fn draw_home_tab(app: &mut OpenTenderApp, ui: &mut egui::Ui, dark: bool) {
    if ribbon_btn(ui, Icon::Print, "Print", false, dark).clicked() {
        app.active_dialog = ActiveDialog::Print;
        app.refresh_printers_async();
    }
    if ribbon_btn(ui, Icon::Preview, "Preview", false, dark).clicked() { app.preview_page = 0; app.active_dialog = ActiveDialog::PrintPreview; }
    if ribbon_btn(ui, Icon::Database, "Excel/DB", false, dark).clicked() { app.open_database_wizard(); }
    ribbon_group_sep(ui, "Clip", dark);
    if ribbon_btn(ui, Icon::Duplicate, "Dup", false, dark).on_hover_text("Duplicate (Ctrl+D)").clicked() { app.duplicate_selected(); }
    if ribbon_btn(ui, Icon::Delete, "Delete", false, dark).on_hover_text("Delete Selected").clicked() { app.delete_selected(); }
    ribbon_group_sep(ui, "Tools", dark);
    if ribbon_btn(ui, Icon::Pointer, "Select", app.draw_tool == DrawTool::Select, dark).clicked() { app.draw_tool = DrawTool::Select; }
    if ribbon_btn(ui, Icon::Text, "Text", app.draw_tool == DrawTool::Text, dark).clicked() { app.draw_tool = DrawTool::Text; }
    if ribbon_btn(ui, Icon::Barcode1D, "Barcode", matches!(app.draw_tool, DrawTool::Barcode(b) if !b.is_2d()), dark).clicked() {
        app.draw_tool = DrawTool::Barcode(BarcodeSymbology::Code128);
    }
    if ribbon_btn(ui, Icon::QrCode, "QR Code", app.draw_tool == DrawTool::Barcode(BarcodeSymbology::QrCode), dark).clicked() {
        app.draw_tool = DrawTool::Barcode(BarcodeSymbology::QrCode);
    }
    if ribbon_btn(ui, Icon::Rect, "Box", app.draw_tool == DrawTool::Shape(ShapeKind::Rectangle), dark).clicked() {
        app.draw_tool = DrawTool::Shape(ShapeKind::Rectangle);
    }
    if ribbon_btn(ui, Icon::Picture, "Image", false, dark).on_hover_text("Insert HD Image (aspect ratio locked)").clicked() {
        app.insert_image_from_file_dialog();
    }
    ribbon_group_sep(ui, "Font", dark);
    ui.vertical(|ui| {
        if let Some(obj) = app.selected_object_mut() {
            if let ObjectKind::Text(tp) = &mut obj.kind {
                ui.horizontal(|ui| {
                    ui.add(egui::DragValue::new(&mut tp.font_size_pt).range(4.0..=72.0).speed(0.5).suffix("pt"));
                    if ui.selectable_label(tp.bold, RichText::new("B").strong()).clicked() { tp.bold = !tp.bold; }
                    if ui.selectable_label(tp.italic, RichText::new("I").italics()).clicked() { tp.italic = !tp.italic; }
                    if ui.selectable_label(tp.underline, RichText::new("U").underline()).clicked() { tp.underline = !tp.underline; }
                    let mut c = tp.color.to_egui();
                    if ui.color_edit_button_srgba(&mut c).changed() { tp.color = RgbaColor::from_egui(c); }
                });
                ui.horizontal(|ui| {
                    if ui.selectable_label(tp.align == TextAlign::Left, "L").clicked() { tp.align = TextAlign::Left; }
                    if ui.selectable_label(tp.align == TextAlign::Center, "C").clicked() { tp.align = TextAlign::Center; }
                    if ui.selectable_label(tp.align == TextAlign::Right, "R").clicked() { tp.align = TextAlign::Right; }
                    ui.checkbox(&mut tp.wrap, "Wrap");
                });
            } else {
                ui.label(RichText::new("Select Text\nfor Font").size(10.0).color(theme::text_muted(dark)));
            }
        } else {
            ui.label(RichText::new("Select object\nto format").size(10.0).color(theme::text_muted(dark)));
        }
    });
    ribbon_group_sep(ui, "Align", dark);
    ui.vertical(|ui| {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            if mini_icon_btn(ui, Icon::AlignL, "Align Left", false, dark).clicked() { app.align_selected(AlignOp::Left); }
            if mini_icon_btn(ui, Icon::AlignC, "Align Center H", false, dark).clicked() { app.align_selected(AlignOp::CenterH); }
            if mini_icon_btn(ui, Icon::AlignR, "Align Right", false, dark).clicked() { app.align_selected(AlignOp::Right); }
            if mini_icon_btn(ui, Icon::MatchSize, "Match Same Width & Height", false, dark).clicked() { app.align_selected(AlignOp::MatchSize); }
            if mini_icon_btn(ui, Icon::SpaceH, "Space Evenly H (3+)", false, dark).clicked() { app.align_selected(AlignOp::DistributeH); }
        });
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            if mini_icon_btn(ui, Icon::AlignT, "Align Top", false, dark).clicked() { app.align_selected(AlignOp::Top); }
            if mini_icon_btn(ui, Icon::AlignM, "Align Middle V", false, dark).clicked() { app.align_selected(AlignOp::CenterV); }
            if mini_icon_btn(ui, Icon::AlignB, "Align Bottom", false, dark).clicked() { app.align_selected(AlignOp::Bottom); }
            if mini_icon_btn(ui, Icon::Rotate, "Rotate 90 deg", false, dark).clicked() { app.rotate_selected(90.0); }
            if mini_icon_btn(ui, Icon::SpaceV, "Space Evenly V (3+)", false, dark).clicked() { app.align_selected(AlignOp::DistributeV); }
        });
    });
}

fn draw_insert_tab(app: &mut OpenTenderApp, ui: &mut egui::Ui, dark: bool) {
    if ribbon_btn(ui, Icon::Text, "Text", app.draw_tool == DrawTool::Text, dark).clicked() { app.draw_tool = DrawTool::Text; }
    if ribbon_btn(ui, Icon::Picture, "HD Image", false, dark).clicked() { app.insert_image_from_file_dialog(); }
    if ribbon_btn(ui, Icon::Table, "Table", app.draw_tool == DrawTool::Table, dark).clicked() { app.draw_tool = DrawTool::Table; }
    ribbon_group_sep(ui, "Barcodes", dark);
    if ribbon_btn(ui, Icon::Barcode1D, "Code 128", app.draw_tool == DrawTool::Barcode(BarcodeSymbology::Code128), dark).clicked() { app.draw_tool = DrawTool::Barcode(BarcodeSymbology::Code128); }
    if ribbon_btn(ui, Icon::Barcode1D, "EAN-13", app.draw_tool == DrawTool::Barcode(BarcodeSymbology::Ean13), dark).clicked() { app.draw_tool = DrawTool::Barcode(BarcodeSymbology::Ean13); }
    if ribbon_btn(ui, Icon::QrCode, "QR Code", app.draw_tool == DrawTool::Barcode(BarcodeSymbology::QrCode), dark).clicked() { app.draw_tool = DrawTool::Barcode(BarcodeSymbology::QrCode); }
    if ribbon_btn(ui, Icon::DataMatrix, "DataMatrix", app.draw_tool == DrawTool::Barcode(BarcodeSymbology::DataMatrix), dark).clicked() { app.draw_tool = DrawTool::Barcode(BarcodeSymbology::DataMatrix); }
    if ribbon_btn(ui, Icon::Pdf417, "PDF417", app.draw_tool == DrawTool::Barcode(BarcodeSymbology::Pdf417), dark).clicked() { app.draw_tool = DrawTool::Barcode(BarcodeSymbology::Pdf417); }
    ui.vertical(|ui| {
        ui.label(RichText::new("More:").size(10.0).color(theme::text_muted(dark)));
        egui::ComboBox::from_id_salt("more_barcodes_combo").selected_text("1D / 2D...").width(120.0).show_ui(ui, |ui| {
            for &sym in BarcodeSymbology::all() {
                if ui.selectable_label(app.draw_tool == DrawTool::Barcode(sym), sym.label()).clicked() {
                    app.draw_tool = DrawTool::Barcode(sym);
                }
            }
        });
    });
    ribbon_group_sep(ui, "Shapes", dark);
    if ribbon_btn(ui, Icon::Rect, "Rect", app.draw_tool == DrawTool::Shape(ShapeKind::Rectangle), dark).clicked() { app.draw_tool = DrawTool::Shape(ShapeKind::Rectangle); }
    if ribbon_btn(ui, Icon::RoundRect, "Round", app.draw_tool == DrawTool::Shape(ShapeKind::RoundedRect), dark).clicked() { app.draw_tool = DrawTool::Shape(ShapeKind::RoundedRect); }
    if ribbon_btn(ui, Icon::Ellipse, "Ellipse", app.draw_tool == DrawTool::Shape(ShapeKind::Ellipse), dark).clicked() { app.draw_tool = DrawTool::Shape(ShapeKind::Ellipse); }
    if ribbon_btn(ui, Icon::Triangle, "Triangle", app.draw_tool == DrawTool::Shape(ShapeKind::Triangle), dark).clicked() { app.draw_tool = DrawTool::Shape(ShapeKind::Triangle); }
    if ribbon_btn(ui, Icon::Diamond, "Diamond", app.draw_tool == DrawTool::Shape(ShapeKind::Diamond), dark).clicked() { app.draw_tool = DrawTool::Shape(ShapeKind::Diamond); }
    if ribbon_btn(ui, Icon::Line, "Line", app.draw_tool == DrawTool::Line, dark).clicked() { app.draw_tool = DrawTool::Line; }
    ribbon_group_sep(ui, "Smart", dark);
    if ribbon_btn(ui, Icon::Clock, "Clock", false, dark).clicked() {
        app.add_object(LabelObject::new("Clock Stamp", app.target_layer_id(), 5.0, 5.0, 34.0, 6.0, ObjectKind::Text(TextProps { font_size_pt: 8.5, ..Default::default() }), DataSource::Clock { format: "%Y-%m-%d %H:%M".to_string() }));
    }
    if ribbon_btn(ui, Icon::Serial, "Serial", false, dark).clicked() {
        let mut obj = LabelObject::new("Serial Number", app.target_layer_id(), 5.0, 12.0, 32.0, 7.0, ObjectKind::Text(TextProps { font_size_pt: 10.0, bold: true, ..Default::default() }), DataSource::Embedded { value: "SN-0001".to_string() });
        obj.transforms.serialization.enabled = true;
        obj.transforms.serialization.pad_width = 4;
        app.add_object(obj);
    }
}

fn draw_modify_tab(app: &mut OpenTenderApp, ui: &mut egui::Ui, dark: bool) {
    if ribbon_btn(ui, Icon::MatchSize, "Match W", false, dark).on_hover_text("Match Width").clicked() { app.align_selected(AlignOp::MatchWidth); }
    if ribbon_btn(ui, Icon::MatchSize, "Match H", false, dark).on_hover_text("Match Height").clicked() { app.align_selected(AlignOp::MatchHeight); }
    if ribbon_btn(ui, Icon::MatchSize, "Same Size", false, dark).on_hover_text("Match Width & Height").clicked() { app.align_selected(AlignOp::MatchSize); }
    if ribbon_btn(ui, Icon::SpaceH, "Space H", false, dark).on_hover_text("Space Evenly Horizontal (3+)").clicked() { app.align_selected(AlignOp::DistributeH); }
    if ribbon_btn(ui, Icon::SpaceV, "Space V", false, dark).on_hover_text("Space Evenly Vertical (3+)").clicked() { app.align_selected(AlignOp::DistributeV); }
    ribbon_group_sep(ui, "Order", dark);
    ui.vertical(|ui| {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            if mini_icon_btn(ui, Icon::BringFront, "Bring to Front", false, dark).clicked() { app.z_order_selected(true, true); }
            if mini_icon_btn(ui, Icon::SendBack, "Send to Back", false, dark).clicked() { app.z_order_selected(false, true); }
        });
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            if mini_icon_btn(ui, Icon::AlignT, "Bring Forward", false, dark).clicked() { app.z_order_selected(true, false); }
            if mini_icon_btn(ui, Icon::AlignB, "Send Backward", false, dark).clicked() { app.z_order_selected(false, false); }
        });
    });
    ribbon_group_sep(ui, "Group", dark);
    ui.vertical(|ui| {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            if mini_icon_btn(ui, Icon::Group, "Group Selected (Ctrl+G)", false, dark).clicked() { app.group_selected(); }
            if mini_icon_btn(ui, Icon::Ungroup, "Ungroup (Ctrl+Shift+G)", false, dark).clicked() { app.ungroup_selected(); }
        });
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            if mini_icon_btn(ui, Icon::CenterH, "Center Horizontally on Label", false, dark).clicked() { app.align_selected(AlignOp::LabelCenterH); }
            if mini_icon_btn(ui, Icon::CenterV, "Center Vertically on Label", false, dark).clicked() { app.align_selected(AlignOp::LabelCenterV); }
        });
    });
    ribbon_group_sep(ui, "Lock", dark);
    if ribbon_btn(ui, Icon::Lock, "Lock", false, dark).on_hover_text("Toggle Lock").clicked() {
        let ids = app.selected_ids.clone();
        if !ids.is_empty() {
            app.push_undo();
            for o in &mut app.doc.objects {
                if ids.contains(&o.id) { o.locked = !o.locked; }
            }
        }
    }
    if ribbon_btn(ui, Icon::Rotate, "Rot 90", false, dark).on_hover_text("Rotate 90°").clicked() { app.rotate_selected(90.0); }
}

fn draw_view_tab(app: &mut OpenTenderApp, ui: &mut egui::Ui, dark: bool) {
    if ribbon_btn(ui, Icon::Templates, "Template", app.workspace_mode == WorkspaceMode::TemplateDesign, dark).clicked() { app.workspace_mode = WorkspaceMode::TemplateDesign; }
    if ribbon_btn(ui, Icon::Forms, "Data Form", app.workspace_mode == WorkspaceMode::DataEntryForm, dark).clicked() { app.workspace_mode = WorkspaceMode::DataEntryForm; }
    ribbon_group_sep(ui, "Guides", dark);
    ui.vertical(|ui| {
        ui.horizontal(|ui| {
            ui.checkbox(&mut app.show_rulers, "Rulers");
            ui.checkbox(&mut app.show_grid, "Grid");
            ui.checkbox(&mut app.show_margins, "Margins");
        });
        ui.horizontal(|ui| {
            ui.checkbox(&mut app.snap_to_grid, "Snap Grid");
            ui.checkbox(&mut app.snap_to_objects, "Snap Obj");
            ui.checkbox(&mut app.show_field_names, "[Fields]");
        });
    });
    ribbon_group_sep(ui, "Units", dark);
    ui.vertical(|ui| {
        ui.horizontal(|ui| {
            for &u in Unit::all() {
                if ui.selectable_label(app.unit == u, u.label()).clicked() { app.unit = u; }
            }
        });
        ui.horizontal(|ui| {
            ui.checkbox(&mut app.show_toolbox, "Toolbox");
            ui.checkbox(&mut app.show_inspector, "Inspector");
        });
    });
    ribbon_group_sep(ui, "Zoom", dark);
    ui.vertical(|ui| {
        ui.horizontal(|ui| {
            if mini_icon_btn(ui, Icon::ZoomOut, "Zoom Out", false, dark).clicked() { app.zoom_px_per_mm = (app.zoom_px_per_mm * 0.85).max(1.2); }
            ui.add(egui::Slider::new(&mut app.zoom_px_per_mm, 1.5..=20.0).show_value(false));
            if mini_icon_btn(ui, Icon::ZoomIn, "Zoom In", false, dark).clicked() { app.zoom_px_per_mm = (app.zoom_px_per_mm * 1.15).min(24.0); }
        });
    });
}

fn draw_tools_tab(app: &mut OpenTenderApp, ui: &mut egui::Ui, dark: bool) {
    if ribbon_btn(ui, Icon::Sparkle, "New Wiz", false, dark).clicked() { app.active_dialog = ActiveDialog::NewDocumentWizard; }
    if ribbon_btn(ui, Icon::Database, "DB Wizard", false, dark).clicked() { app.open_database_wizard(); }
    if ribbon_btn(ui, Icon::PageSetup, "Page", false, dark).clicked() { app.active_dialog = ActiveDialog::PageSetup; }
    ribbon_group_sep(ui, "Data", dark);
    if ribbon_btn(ui, Icon::Serial, "Vars", false, dark).clicked() { app.active_dialog = ActiveDialog::NamedSources; }
    if ribbon_btn(ui, Icon::Forms, "Run Form", false, dark).clicked() { app.active_dialog = ActiveDialog::DataEntryRunner; }
    ribbon_group_sep(ui, "Printer", dark);
    if ribbon_btn(ui, Icon::Code, "ZPL/BPL", false, dark).clicked() { app.code_format = ExportCodeFormat::Zpl2; app.active_dialog = ActiveDialog::CodeExport; }
    if ribbon_btn(ui, Icon::Code, "SVG/JSON", false, dark).clicked() { app.code_format = ExportCodeFormat::Svg; app.active_dialog = ActiveDialog::CodeExport; }
    if ribbon_btn(ui, Icon::Templates, "Library", false, dark).clicked() { app.active_dialog = ActiveDialog::TemplateLibrary; }
    ribbon_group_sep(ui, "Active", dark);
    ui.vertical(|ui| {
        ui.label(RichText::new("Printer Profile:").size(10.0).color(theme::text_muted(dark)));
        egui::ComboBox::from_id_salt("tools_lang_combo")
            .selected_text(app.print_settings.language.label())
            .width(175.0)
            .show_ui(ui, |ui| {
                for &l in PrinterLanguage::all() {
                    ui.selectable_value(&mut app.print_settings.language, l, l.label());
                }
            });
    });
}
