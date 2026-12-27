use crate::app::{ActiveDialog, ExportCodeFormat, OpenTenderApp, RecordScope};
use crate::barcode::encode_barcode;
use crate::database::*;
use crate::model::*;
use crate::renderer::*;
use crate::templates;
use crate::ui::theme;
use egui::{Align2, Color32, CornerRadius, FontId, Pos2, Rect, RichText, Stroke, StrokeKind, Vec2};

pub fn draw_active_dialog(app: &mut OpenTenderApp, ctx: &egui::Context) {
    match app.active_dialog {
        ActiveDialog::None => {}
        ActiveDialog::DatabaseWizard => draw_database_wizard(app, ctx),
        ActiveDialog::NewDocumentWizard => draw_new_doc_wizard(app, ctx),
        ActiveDialog::PageSetup => draw_page_setup(app, ctx),
        ActiveDialog::Print => draw_print_dialog(app, ctx),
        ActiveDialog::PrintPreview => draw_print_preview(app, ctx),
        ActiveDialog::TemplateLibrary => draw_template_library(app, ctx),
        ActiveDialog::CodeExport => draw_code_export(app, ctx),
        ActiveDialog::NamedSources => draw_named_sources(app, ctx),
        ActiveDialog::DataEntryRunner => draw_data_entry_runner(app, ctx),
        ActiveDialog::About => draw_about_dialog(app, ctx),
    }

    // Floating Edit Data / Mapping Check popup (opened by right-clicking any QR or Barcode!)
    draw_mapping_check_popup(app, ctx);
}

fn draw_mapping_check_popup(app: &mut OpenTenderApp, ctx: &egui::Context) {
    let Some(oid) = app.mapping_check_obj_id.clone() else {
        return;
    };
    let mut open = true;
    let dark = app.dark_mode;
    let db_connected = app.db.is_connected();
    let db_name = app.db.display_name();
    let db_sheet = app.db.selected_sheet.clone();
    let db_cols = app.db.columns.clone();
    let db_rows = app.db.rows.len();
    let db_cur_row = app.db.current_record_idx + 1;
    let named_vars: Vec<String> = app.doc.named_sources.iter().map(|n| n.name.clone()).collect();
    let preview_val = app.doc.objects.iter().find(|o| o.id == oid).map(|o| {
        let row = if db_connected { Some(app.db.current_record_idx) } else { None };
        resolve_data_source(&app.doc, &app.db, &o.data_source, &o.transforms, row, 0)
    }).unwrap_or_default();

    egui::Window::new("Edit & Verify Field Mapping")
        .open(&mut open)
        .default_size([470.0, 380.0])
        .collapsible(false)
        .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
        .show(ctx, |ui| {
            let Some(obj) = app.doc.objects.iter_mut().find(|o| o.id == oid) else {
                ui.label("Object not found.");
                return;
            };
            ui.horizontal(|ui| {
                ui.label(RichText::new(format!("Object: {}", obj.name)).strong().size(13.0));
                ui.label(RichText::new(format!("({})", obj.kind.type_name())).color(theme::ACCENT).strong());
            });
            ui.separator();

            // Connected Excel / DB verification badge
            let badge_bg = if db_connected {
                if dark { theme::SUCCESS_BG_DARK } else { theme::SUCCESS_BG_LIGHT }
            } else {
                Color32::from_rgb(254, 243, 199)
            };
            let badge_fg = if db_connected {
                if dark { Color32::from_rgb(134, 239, 172) } else { Color32::from_rgb(21, 128, 61) }
            } else {
                Color32::from_rgb(146, 64, 14)
            };
            egui::Frame::NONE
                .fill(badge_bg)
                .corner_radius(CornerRadius::same(8))
                .inner_margin(egui::Margin::same(9))
                .show(ui, |ui| {
                    if db_connected {
                        ui.label(RichText::new(format!("Source Excel/DB:  {db_name}   [Sheet: {db_sheet}]")).strong().color(badge_fg).size(11.5));
                        ui.label(RichText::new(format!("Previewing Record #{db_cur_row} of {db_rows}")).size(10.5).color(theme::text_muted(dark)));
                    } else {
                        ui.label(RichText::new("No Excel/Database connected — using static value").color(badge_fg).strong());
                    }
                });
            ui.add_space(6.0);

            if let ObjectKind::Barcode(bp) = &mut obj.kind {
                ui.horizontal(|ui| {
                    ui.label("Symbology:");
                    egui::ComboBox::from_id_salt("mp_sym_cb").selected_text(bp.symbology.label()).width(220.0).show_ui(ui, |ui| {
                        for &sym in BarcodeSymbology::all() {
                            if ui.selectable_value(&mut bp.symbology, sym, sym.label()).changed() && sym.is_2d() {
                                bp.show_human_readable = false;
                            }
                        }
                    });
                });
            }

            ui.horizontal(|ui| {
                ui.label("Binding Type:");
                if ui.selectable_label(matches!(obj.data_source, DataSource::DatabaseField { .. }), "Excel Column").clicked() {
                    let c = db_cols.first().cloned().unwrap_or_else(|| "SKU".to_string());
                    obj.data_source = DataSource::DatabaseField { column: c, fallback: preview_val.clone() };
                }
                if ui.selectable_label(matches!(obj.data_source, DataSource::Embedded { .. }), "Fixed Text").clicked() {
                    obj.data_source = DataSource::Embedded { value: preview_val.clone() };
                }
                if ui.selectable_label(matches!(obj.data_source, DataSource::Named { .. }), "Variable").clicked() {
                    let n = named_vars.first().cloned().unwrap_or_else(|| "Operator".to_string());
                    obj.data_source = DataSource::Named { name: n };
                }
                if ui.selectable_label(matches!(obj.data_source, DataSource::Template { .. }), "Formula").clicked() {
                    obj.data_source = DataSource::Template { pattern: preview_val.clone() };
                }
            });
            ui.add_space(4.0);

            match &mut obj.data_source {
                DataSource::DatabaseField { column, fallback } => {
                    ui.label(format!("Select Column from {db_name}:"));
                    egui::ComboBox::from_id_salt("mp_col_cb").selected_text(column.as_str()).width(280.0).show_ui(ui, |ui| {
                        for c in &db_cols {
                            ui.selectable_value(column, c.clone(), c);
                        }
                    });
                    ui.horizontal(|ui| {
                        ui.label("Fallback:");
                        ui.text_edit_singleline(fallback);
                    });
                }
                DataSource::Embedded { value } => {
                    ui.label("Fixed Value:");
                    ui.add(egui::TextEdit::multiline(value).desired_rows(3).desired_width(f32::INFINITY));
                }
                DataSource::Named { name } => {
                    ui.label("Named Variable:");
                    egui::ComboBox::from_id_salt("mp_ns_cb").selected_text(name.as_str()).show_ui(ui, |ui| {
                        for n in &named_vars {
                            ui.selectable_value(name, n.clone(), n);
                        }
                    });
                }
                DataSource::Template { pattern } => {
                    ui.label("Multi-Part Formula (use {{Column}}):");
                    ui.add(egui::TextEdit::multiline(pattern).desired_rows(2).desired_width(f32::INFINITY));
                    ui.horizontal_wrapped(|ui| {
                        for c in &db_cols {
                            if ui.small_button(format!("+{c}")).clicked() {
                                pattern.push_str(&format!("{{{{{c}}}}}"));
                            }
                        }
                    });
                }
                DataSource::Clock { format } => {
                    ui.label("Date/Time Format:");
                    ui.text_edit_singleline(format);
                }
            }

            ui.add_space(6.0);
            ui.label(RichText::new("Live Resolved Barcode / Text Output:").size(10.5).color(theme::text_muted(dark)));
            egui::Frame::NONE
                .fill(theme::active_pill_bg(dark))
                .corner_radius(CornerRadius::same(8))
                .inner_margin(egui::Margin::same(10))
                .show(ui, |ui| {
                    ui.label(RichText::new(&preview_val).monospace().strong().size(13.0).color(theme::active_pill_fg(dark)));
                });
            ui.separator();
            ui.horizontal(|ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if theme::primary_btn(ui, "  Done  ").clicked() {
                        app.mapping_check_obj_id = None;
                    }
                });
            });
        });

    if !open {
        app.mapping_check_obj_id = None;
    }
}

fn draw_database_wizard(app: &mut OpenTenderApp, ctx: &egui::Context) {
    let mut open = true;
    egui::Window::new("Database Connection & Field Mapping Wizard")
        .open(&mut open)
        .default_size([780.0, 540.0])
        .resizable(true)
        .collapsible(false)
        .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
        .show(ctx, |ui| {
            // Crisp high-contrast Step indicator pills (white text on active blue pill!)
            let dark = app.dark_mode;
            let steps = ["1. Source Type", "2. Select File", "3. Preview & Filter", "4. Map Fields", "5. Summary"];
            ui.horizontal(|ui| {
                for (idx, name) in steps.iter().enumerate() {
                    let active = app.db_wizard.step == idx;
                    let done = idx < app.db_wizard.step;
                    let (fill, fg) = if active {
                        (theme::ACCENT, Color32::WHITE)
                    } else if done {
                        (if dark { theme::SUCCESS_BG_DARK } else { theme::SUCCESS_BG_LIGHT }, if dark { Color32::from_rgb(134, 239, 172) } else { Color32::from_rgb(21, 128, 61) })
                    } else {
                        (Color32::TRANSPARENT, theme::text_muted(dark))
                    };
                    if ui.add(
                        egui::Button::new(RichText::new(*name).color(fg).strong().size(11.2))
                            .fill(fill)
                            .corner_radius(CornerRadius::same(7)),
                    ).clicked() {
                        if idx <= 1 || app.db_wizard.staging_db.is_some() {
                            app.db_wizard.step = idx;
                        }
                    }
                    if idx < steps.len() - 1 {
                        ui.label(RichText::new(">").color(theme::text_muted(dark)));
                    }
                }
            });
            ui.separator();

            if let Some(err) = &app.db_wizard.error {
                egui::Frame::NONE.fill(Color32::from_rgb(254, 226, 226)).inner_margin(egui::Margin::same(6)).show(ui, |ui| {
                    ui.label(RichText::new(err).color(Color32::from_rgb(153, 27, 27)));
                });
                ui.add_space(4.0);
            }

            let body_h = (ui.available_height() - 44.0).max(260.0);
            egui::ScrollArea::vertical().id_salt("dbwiz_body").max_height(body_h).show(ui, |ui| {
                match app.db_wizard.step {
                    0 => {
                        ui.label(RichText::new("Choose the database or spreadsheet platform to connect:").strong().size(13.0));
                        ui.add_space(8.0);
                        for kind in [DbSourceKind::Excel, DbSourceKind::CsvText, DbSourceKind::Json, DbSourceKind::BuiltInSample] {
                            let sel = app.db_wizard.source_kind == kind;
                            let desc = match kind {
                                DbSourceKind::Excel => "Native pure-Rust Excel reader — no Microsoft Office installation required! Multi-sheet selector included.",
                                DbSourceKind::CsvText => "Comma, tab, semicolon, or pipe-delimited files with UTF-8 support.",
                                DbSourceKind::Json => "REST API export or local JSON array of objects.",
                                DbSourceKind::BuiltInSample => "Instant demo inventory/shipping dataset for testing mapping & printing right away.",
                            };
                            egui::Frame::NONE
                                .fill(if sel { theme::active_pill_bg(dark) } else { theme::card_bg(dark) })
                                .stroke(Stroke::new(if sel { 1.5_f32 } else { 0.8_f32 }, if sel { theme::ACCENT } else { theme::border_col(dark) }))
                                .corner_radius(CornerRadius::same(9))
                                .inner_margin(egui::Margin::same(11))
                                .show(ui, |ui| {
                                    if ui.radio_value(&mut app.db_wizard.source_kind, kind, RichText::new(kind.label()).strong().color(theme::text_primary(dark))).clicked() {
                                        app.db_wizard.error = None;
                                    }
                                    ui.label(RichText::new(desc).size(10.5).color(theme::text_muted(dark)));
                                });
                            ui.add_space(5.0);
                        }
                    }
                    1 => {
                        ui.label(RichText::new("Specify File & Worksheet Details").strong().size(13.0));
                        ui.add_space(6.0);
                        if app.db_wizard.source_kind == DbSourceKind::BuiltInSample {
                            ui.horizontal(|ui| {
                                if ui.button("Load Products & Inventory Sample (8 rows)").clicked() {
                                    let s = built_in_products_sample();
                                    app.rebuild_wizard_mappings(&s);
                                    app.db_wizard.staging_db = Some(s);
                                    app.db_wizard.error = None;
                                    app.db_wizard.step = 2;
                                }
                                if ui.button("Load Shipping Labels Sample (4 rows)").clicked() {
                                    let s = built_in_shipping_sample();
                                    app.rebuild_wizard_mappings(&s);
                                    app.db_wizard.staging_db = Some(s);
                                    app.db_wizard.error = None;
                                    app.db_wizard.step = 2;
                                }
                            });
                        } else {
                            ui.horizontal(|ui| {
                                ui.add(egui::TextEdit::singleline(&mut app.db_wizard.file_path).desired_width(480.0).hint_text("Click Browse to pick an Excel, CSV, or JSON file…"));
                                if ui.button("Browse...").clicked() {
                                    let mut dlg = rfd::FileDialog::new();
                                    dlg = match app.db_wizard.source_kind {
                                        DbSourceKind::Excel => dlg.add_filter("Excel / ODS", &["xlsx", "xls", "xlsb", "ods"]),
                                        DbSourceKind::CsvText => dlg.add_filter("CSV / Text", &["csv", "tsv", "txt"]),
                                        DbSourceKind::Json => dlg.add_filter("JSON", &["json"]),
                                        _ => dlg,
                                    };
                                    if let Some(path) = dlg.pick_file() {
                                        app.db_wizard.file_path = path.to_string_lossy().to_string();
                                        app.db_wizard.error = None;
                                        if app.db_wizard.source_kind == DbSourceKind::Excel {
                                            match list_excel_sheets(&path) {
                                                Ok(sheets) => {
                                                    app.db_wizard.selected_sheet = sheets.first().cloned().unwrap_or_default();
                                                    app.db_wizard.sheet_names = sheets;
                                                }
                                                Err(e) => app.db_wizard.error = Some(e),
                                            }
                                        }
                                    }
                                }
                            });
                            ui.add_space(6.0);
                            ui.checkbox(&mut app.db_wizard.has_header, "First row contains column headers");
                            if app.db_wizard.source_kind == DbSourceKind::Excel && !app.db_wizard.sheet_names.is_empty() {
                                ui.horizontal(|ui| {
                                    ui.label("Worksheet:");
                                    egui::ComboBox::from_id_salt("wiz_sheet_combo")
                                        .selected_text(&app.db_wizard.selected_sheet)
                                        .show_ui(ui, |ui| {
                                            for sh in &app.db_wizard.sheet_names {
                                                ui.selectable_value(&mut app.db_wizard.selected_sheet, sh.clone(), sh);
                                            }
                                        });
                                });
                            }
                            if app.db_wizard.source_kind == DbSourceKind::CsvText {
                                ui.horizontal(|ui| {
                                    ui.label("Delimiter:");
                                    ui.selectable_value(&mut app.db_wizard.delimiter, ',', "Comma (,)");
                                    ui.selectable_value(&mut app.db_wizard.delimiter, ';', "Semicolon (;)");
                                    ui.selectable_value(&mut app.db_wizard.delimiter, '\t', "Tab");
                                    ui.selectable_value(&mut app.db_wizard.delimiter, '|', "Pipe (|)");
                                });
                            }
                            ui.add_space(8.0);
                            if ui.button(RichText::new("Load & Fetch Data >").strong()).clicked() {
                                let p = std::path::PathBuf::from(&app.db_wizard.file_path);
                                let res = match app.db_wizard.source_kind {
                                    DbSourceKind::Excel => load_excel(&p, Some(&app.db_wizard.selected_sheet), app.db_wizard.has_header),
                                    DbSourceKind::CsvText => load_csv(&p, app.db_wizard.delimiter, app.db_wizard.has_header),
                                    DbSourceKind::Json => load_json(&p),
                                    DbSourceKind::BuiltInSample => Ok(built_in_products_sample()),
                                };
                                match res {
                                    Ok(conn) => {
                                        app.db_wizard.error = None;
                                        app.rebuild_wizard_mappings(&conn);
                                        app.db_wizard.staging_db = Some(conn);
                                        app.db_wizard.step = 2;
                                    }
                                    Err(e) => app.db_wizard.error = Some(e),
                                }
                            }
                            ui.add_space(8.0);
                            ui.label(RichText::new("Quick tip: Look in sample_data/demo_inventory.xlsx (3 sheets!) or products.csv in the app folder.").size(10.5).weak());
                        }
                    }
                    2 => {
                        if let Some(st) = &mut app.db_wizard.staging_db {
                            ui.horizontal(|ui| {
                                ui.label(RichText::new(format!("Fetched {} record(s), {} column(s)", st.rows.len(), st.columns.len())).strong().color(theme::ACCENT));
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    if ui.small_button("Check None").clicked() { st.set_all_selected(false); }
                                    if ui.small_button("Check All").clicked() { st.set_all_selected(true); }
                                });
                            });
                            // Filter & Sort controls
                            ui.horizontal(|ui| {
                                ui.checkbox(&mut st.filter.enabled, "Filter:");
                                if st.filter.enabled {
                                    if st.filter.column.is_empty() { st.filter.column = st.columns.first().cloned().unwrap_or_default(); }
                                    egui::ComboBox::from_id_salt("wf_col").selected_text(&st.filter.column).width(100.0).show_ui(ui, |ui| {
                                        for c in &st.columns { ui.selectable_value(&mut st.filter.column, c.clone(), c); }
                                    });
                                    egui::ComboBox::from_id_salt("wf_op").selected_text(st.filter.op.label()).width(95.0).show_ui(ui, |ui| {
                                        for &op in FilterOp::all() { ui.selectable_value(&mut st.filter.op, op, op.label()); }
                                    });
                                    ui.add(egui::TextEdit::singleline(&mut st.filter.value).desired_width(110.0));
                                }
                                ui.separator();
                                ui.checkbox(&mut st.sort.enabled, "Sort:");
                                if st.sort.enabled {
                                    if st.sort.column.is_empty() { st.sort.column = st.columns.first().cloned().unwrap_or_default(); }
                                    egui::ComboBox::from_id_salt("ws_col").selected_text(&st.sort.column).width(100.0).show_ui(ui, |ui| {
                                        for c in &st.columns { ui.selectable_value(&mut st.sort.column, c.clone(), c); }
                                    });
                                    ui.checkbox(&mut st.sort.ascending, "Asc");
                                }
                            });
                            ui.add_space(4.0);
                            let idxs = st.filtered_indices();
                            egui::ScrollArea::horizontal().id_salt("wiz_tbl_h").show(ui, |ui| {
                                egui::Grid::new("wiz_data_grid").striped(true).spacing([10.0, 4.0]).show(ui, |ui| {
                                    ui.label(RichText::new("Print").strong());
                                    for col in &st.columns {
                                        ui.label(RichText::new(col).strong().size(11.0));
                                    }
                                    ui.end_row();
                                    for &ri in idxs.iter().take(40) {
                                        if let Some(chk) = st.selected_rows.get_mut(ri) {
                                            ui.checkbox(chk, "");
                                        }
                                        for val in &st.rows[ri] {
                                            ui.label(RichText::new(val).size(10.5));
                                        }
                                        ui.end_row();
                                    }
                                });
                            });
                        }
                    }
                    3 => {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("Visual Field Mapping Studio").strong().size(13.0));
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if ui.button("Auto-Create Missing").on_hover_text("Create smart Text/Barcode/QR objects for unmapped columns").clicked() {
                                    for (col, act) in &mut app.db_wizard.mappings {
                                        if *act == MappingAction::Skip {
                                            *act = suggest_action_for_column(col);
                                        }
                                    }
                                }
                                if ui.button("Auto-Map Matching").clicked() {
                                    if let Some(st) = app.db_wizard.staging_db.clone() {
                                        app.rebuild_wizard_mappings(&st);
                                    }
                                }
                            });
                        });
                        ui.label(RichText::new("Map every spreadsheet column to an existing canvas object OR auto-create a new Text, Code 128, QR, DataMatrix, or EAN-13 object!").size(10.5).weak());
                        ui.add_space(6.0);

                        let bindable: Vec<(String, String)> = app
                            .doc
                            .objects
                            .iter()
                            .filter(|o| o.kind.supports_data_source())
                            .map(|o| (o.id.clone(), format!("{} ({})", o.name, o.kind.type_name())))
                            .collect();
                        let sample_db = app.db_wizard.staging_db.clone();

                        egui::Grid::new("mapping_grid").striped(true).num_columns(3).spacing([14.0, 6.0]).show(ui, |ui| {
                            ui.label(RichText::new("Excel / DB Column").strong());
                            ui.label(RichText::new("Sample Value").strong());
                            ui.label(RichText::new("Target Canvas Object / Action").strong());
                            ui.end_row();

                            for (i, (col, action)) in app.db_wizard.mappings.iter_mut().enumerate() {
                                ui.label(RichText::new(format!("«{col}»")).strong().color(theme::ACCENT_DARK));
                                let sample = sample_db.as_ref().map(|d| d.sample_value(col)).unwrap_or_default();
                                let short = if sample.chars().count() > 24 { format!("{}…", sample.chars().take(23).collect::<String>()) } else { sample };
                                ui.label(RichText::new(short).size(10.5).weak());

                                let cur_label = match action {
                                    MappingAction::Skip => "(Skip)".to_string(),
                                    MappingAction::CreateText => "+ Create New Text Box".to_string(),
                                    MappingAction::CreateCode128 => "+ Create New Code 128".to_string(),
                                    MappingAction::CreateQrCode => "+ Create New QR Code".to_string(),
                                    MappingAction::CreateDataMatrix => "+ Create New Data Matrix".to_string(),
                                    MappingAction::CreateEan13 => "+ Create New EAN-13".to_string(),
                                    MappingAction::BindExisting(id) => bindable.iter().find(|(oid, _)| oid == id).map(|(_, n)| format!("Bind -> {n}")).unwrap_or_else(|| "Bind".to_string()),
                                };
                                egui::ComboBox::from_id_salt(format!("map_cb_{i}"))
                                    .selected_text(cur_label)
                                    .width(260.0)
                                    .show_ui(ui, |ui| {
                                        ui.selectable_value(action, MappingAction::Skip, "(Skip)");
                                        ui.separator();
                                        ui.label(RichText::new("Bind to Existing Object:").size(10.0).weak());
                                        for (oid, oname) in &bindable {
                                            ui.selectable_value(action, MappingAction::BindExisting(oid.clone()), format!("Bind -> {oname}"));
                                        }
                                        ui.separator();
                                        ui.label(RichText::new("Auto-Create New Object:").size(10.0).weak());
                                        ui.selectable_value(action, MappingAction::CreateText, "+ Create New Text Box");
                                        ui.selectable_value(action, MappingAction::CreateCode128, "+ Create New Code 128");
                                        ui.selectable_value(action, MappingAction::CreateQrCode, "+ Create New QR Code");
                                        ui.selectable_value(action, MappingAction::CreateDataMatrix, "+ Create New Data Matrix");
                                        ui.selectable_value(action, MappingAction::CreateEan13, "+ Create New EAN-13");
                                    });
                                ui.end_row();
                            }
                        });
                    }
                    _ => {
                        let mapped = app.db_wizard.mappings.iter().filter(|(_, a)| *a != MappingAction::Skip).count();
                        let rows = app.db_wizard.staging_db.as_ref().map(|d| d.rows.len()).unwrap_or(0);
                        ui.heading("Ready to Connect & Map!");
                        ui.add_space(6.0);
                        ui.label(format!("• Records ready: {rows}"));
                        ui.label(format!("• Mapped columns: {mapped} of {}", app.db_wizard.mappings.len()));
                        ui.add_space(8.0);
                        ui.label(RichText::new("Click Finish to bind all selected fields directly to your label template. You can re-run this wizard anytime or drag columns directly from Toolbox > Data Sources.").weak());
                    }
                }
            });

            ui.separator();
            ui.horizontal(|ui| {
                if ui.button("Cancel").clicked() { app.active_dialog = ActiveDialog::None; }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if app.db_wizard.step == 4 {
                        if theme::primary_btn(ui, "  Finish & Apply Mapping  ").clicked() {
                            app.apply_wizard_mappings();
                        }
                    } else if theme::primary_btn(ui, "  Next >  ").clicked() {
                        if app.db_wizard.step == 1 && app.db_wizard.staging_db.is_none() && app.db_wizard.source_kind == DbSourceKind::BuiltInSample {
                            let s = built_in_products_sample();
                            app.rebuild_wizard_mappings(&s);
                            app.db_wizard.staging_db = Some(s);
                        }
                        if app.db_wizard.step < 4 {
                            if app.db_wizard.step >= 1 && app.db_wizard.staging_db.is_none() {
                                app.db_wizard.error = Some("Please load a file or pick a sample dataset first.".to_string());
                            } else {
                                app.db_wizard.step += 1;
                            }
                        }
                    }
                    if app.db_wizard.step > 0 && ui.button("< Back").clicked() {
                        app.db_wizard.step -= 1;
                    }
                });
            });
        });
    if !open { app.active_dialog = ActiveDialog::None; }
}

/// Live 2-label thermal ribbon preview showing exact Label Dimensions, Gap spacing, Pitch bracket, Border, and Multi-Up Grid.
fn draw_live_label_preview(ui: &mut egui::Ui, page: &PageSetup, dark: bool, width: f32, height: f32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, height), egui::Sense::hover());
    let p = ui.painter_at(rect);
    let bg = if dark { Color32::from_rgb(16, 19, 27) } else { Color32::from_rgb(232, 238, 246) };
    p.rect_filled(rect, CornerRadius::same(8), bg);
    p.rect_stroke(rect, CornerRadius::same(8), Stroke::new(0.8_f32, theme::border_col(dark)), StrokeKind::Inside);

    let lw = page.label_w_mm.max(5.0);
    let lh = page.label_h_mm.max(5.0);
    let cols = page.cols.max(1).min(4);
    // Always show at least 2 consecutive labels vertically on the ribbon liner so Gap & Pitch are clearly visible!
    let preview_rows = if page.rows <= 1 { 2 } else { page.rows.min(4) };
    let gap_h = page.gap_h_mm.max(0.0);
    let gap_v = page.gap_v_mm.max(0.0);
    let liner_pad = 3.0_f32;
    let total_w = cols as f32 * lw + (cols.saturating_sub(1) as f32) * gap_h + liner_pad * 2.0;
    let total_h = preview_rows as f32 * lh + (preview_rows.saturating_sub(1) as f32) * gap_v + liner_pad * 2.0;

    let pad_l = 48.0;
    let pad_r = 56.0;
    let pad_t = 26.0;
    let pad_b = 26.0;
    let scale = ((rect.width() - pad_l - pad_r) / total_w)
        .min((rect.height() - pad_t - pad_b) / total_h)
        .max(0.35);
    let draw_w = total_w * scale;
    let draw_h = total_h * scale;
    let lx0 = rect.left() + pad_l + ((rect.width() - pad_l - pad_r) - draw_w) * 0.5;
    let ly0 = rect.top() + pad_t + ((rect.height() - pad_t - pad_b) - draw_h) * 0.5;

    // Draw thermal ribbon backing liner
    let liner_rect = Rect::from_min_size(Pos2::new(lx0, ly0), Vec2::new(draw_w, draw_h));
    let liner_col = if dark { Color32::from_rgb(42, 48, 62) } else { Color32::from_rgb(208, 218, 232) };
    p.rect_filled(liner_rect, CornerRadius::same(3), liner_col);
    p.rect_stroke(liner_rect, CornerRadius::same(3), Stroke::new(0.8_f32, theme::border_col(dark)), StrokeKind::Inside);

    let ox = lx0 + liner_pad * scale;
    let oy = ly0 + liner_pad * scale;

    for r in 0..preview_rows {
        for c in 0..cols {
            let x = ox + c as f32 * (lw + gap_h) * scale;
            let y = oy + r as f32 * (lh + gap_v) * scale;
            let cell = Rect::from_min_size(Pos2::new(x, y), Vec2::new(lw * scale, lh * scale));
            let rad = (page.corner_radius_mm * scale).clamp(0.0, 14.0) as u8;
            if page.shape == LabelShape::Ellipse {
                p.add(egui::Shape::ellipse_filled(cell.center(), cell.size() * 0.5, page.background.to_egui()));
                p.add(egui::Shape::ellipse_stroke(cell.center(), cell.size() * 0.5, Stroke::new(1.2_f32, theme::ACCENT_DARK)));
            } else {
                p.rect_filled(cell, CornerRadius::same(rad), page.background.to_egui());
                p.rect_stroke(cell, CornerRadius::same(rad), Stroke::new(1.2_f32, theme::ACCENT_DARK), StrokeKind::Inside);
            }
            if page.unprintable_margin_mm > 0.1 && cell.width() > 14.0 && cell.height() > 12.0 {
                let m = (page.unprintable_margin_mm * scale).min(cell.width().min(cell.height()) * 0.25);
                p.rect_stroke(cell.shrink(m), CornerRadius::same(rad.saturating_sub(1)), Stroke::new(0.6_f32, Color32::from_rgba_unmultiplied(79, 134, 247, 125)), StrokeKind::Inside);
            }
            if cell.width() > 26.0 && cell.height() > 14.0 {
                let tag = if page.rows <= 1 && r == 1 { "Next Label" } else { "Label" };
                p.text(cell.center(), Align2::CENTER_CENTER, tag, FontId::proportional(8.8), Color32::from_rgb(100, 116, 139));
            }
        }
    }

    let dim_col = theme::text_primary(dark);
    let accent_c = Color32::from_rgb(234, 88, 12); // Crisp amber-orange for Gap & Pitch markers!
    let pitch_c = theme::ACCENT;

    // Top width bracket (Label 1)
    let w_y = ly0 - 8.0;
    let l1_w = lw * scale;
    p.line_segment([Pos2::new(ox, w_y), Pos2::new(ox + l1_w, w_y)], Stroke::new(1.0_f32, dim_col));
    p.line_segment([Pos2::new(ox, w_y - 3.5), Pos2::new(ox, w_y + 3.5)], Stroke::new(1.0_f32, dim_col));
    p.line_segment([Pos2::new(ox + l1_w, w_y - 3.5), Pos2::new(ox + l1_w, w_y + 3.5)], Stroke::new(1.0_f32, dim_col));
    p.text(Pos2::new(ox + l1_w * 0.5, w_y - 8.0), Align2::CENTER_CENTER, format!("W {lw:.1} mm"), FontId::proportional(9.0), dim_col);

    // Left height bracket (Label 1)
    let h_x = lx0 - 8.0;
    let l1_h = lh * scale;
    p.line_segment([Pos2::new(h_x, oy), Pos2::new(h_x, oy + l1_h)], Stroke::new(1.0_f32, dim_col));
    p.line_segment([Pos2::new(h_x - 3.5, oy), Pos2::new(h_x + 3.5, oy)], Stroke::new(1.0_f32, dim_col));
    p.line_segment([Pos2::new(h_x - 3.5, oy + l1_h), Pos2::new(h_x + 3.5, oy + l1_h)], Stroke::new(1.0_f32, dim_col));
    p.text(Pos2::new(h_x - 20.0, oy + l1_h * 0.5), Align2::CENTER_CENTER, format!("{lh:.1}"), FontId::proportional(9.0), dim_col);

    // Gap indicator strip between Label 1 & Label 2 (shaded amber band!)
    if preview_rows >= 2 {
        let g_y0 = oy + l1_h;
        let g_y1 = g_y0 + gap_v * scale;
        if gap_v > 0.05 {
            p.rect_filled(Rect::from_min_max(Pos2::new(ox, g_y0), Pos2::new(ox + draw_w - liner_pad * 2.0 * scale, g_y1)), CornerRadius::ZERO, Color32::from_rgba_unmultiplied(234, 88, 12, 72));
        }
        let mid_g = (g_y0 + g_y1) * 0.5;
        p.text(Pos2::new(lx0 + draw_w + 5.0, mid_g), Align2::LEFT_CENTER, format!("Gap {gap_v:.1}"), FontId::proportional(8.8), accent_c);

        // Right-side PITCH bracket (top of Label 1 -> top of Label 2 = H + Gap!)
        let px = lx0 + draw_w + 46.0;
        let py_end = oy + (lh + gap_v) * scale;
        p.line_segment([Pos2::new(px, oy), Pos2::new(px, py_end)], Stroke::new(1.2_f32, pitch_c));
        p.line_segment([Pos2::new(px - 4.0, oy), Pos2::new(px + 2.0, oy)], Stroke::new(1.2_f32, pitch_c));
        p.line_segment([Pos2::new(px - 4.0, py_end), Pos2::new(px + 2.0, py_end)], Stroke::new(1.2_f32, pitch_c));
        p.text(Pos2::new(px - 22.0, oy - 7.0), Align2::CENTER_CENTER, format!("Pitch {:.1}", page.pitch_v_mm()), FontId::proportional(8.8), pitch_c);
    }

    // Bottom concise summary
    p.text(
        Pos2::new(rect.center().x, rect.bottom() - 10.0),
        Align2::CENTER_CENTER,
        format!("{}x{}  |  Pitch V {:.1} mm  |  Gap {:.1} mm  |  {} DPI", page.cols.max(1), page.rows.max(1), page.pitch_v_mm(), gap_v, page.dpi),
        FontId::proportional(9.0),
        theme::text_muted(dark),
    );
}

fn draw_new_doc_wizard(app: &mut OpenTenderApp, ctx: &egui::Context) {
    let mut open = true;
    let dark = app.dark_mode;
    egui::Window::new("New Document Wizard")
        .open(&mut open)
        .default_size([720.0, 460.0])
        .collapsible(false)
        .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                for (i, n) in ["1. Start", "2. Stock Preset", "3. Dimensions", "4. Finish"].iter().enumerate() {
                    let active = app.new_doc_wizard.step == i;
                    let fill = if active { theme::ACCENT_DARK } else { Color32::TRANSPARENT };
                    let fg = if active { Color32::WHITE } else { theme::text_muted(dark) };
                    if ui.add(egui::Button::new(RichText::new(*n).color(fg).strong()).fill(fill).corner_radius(CornerRadius::same(7))).clicked() {
                        app.new_doc_wizard.step = i;
                    }
                    if i < 3 { ui.label(">"); }
                }
            });
            ui.separator();

            match app.new_doc_wizard.step {
                0 => {
                    ui.label("Document Title:");
                    ui.text_edit_singleline(&mut app.new_doc_wizard.draft_title);
                    ui.add_space(6.0);
                    ui.label("Starting Point:");
                    egui::ScrollArea::vertical().max_height(220.0).show(ui, |ui| {
                        for t in templates::catalog() {
                            ui.radio_value(&mut app.new_doc_wizard.selected_template_id, t.id.to_string(), format!("{} — {}", t.name, t.size_label));
                        }
                    });
                }
                1 => {
                    egui::ScrollArea::vertical().max_height(215.0).show(ui, |ui| {
                        for (i, p) in stock_presets().iter().enumerate() {
                            if ui.radio_value(&mut app.new_doc_wizard.selected_preset_idx, i, format!("[{}]  {}", p.category, p.name)).clicked() {
                                app.new_doc_wizard.draft_page.apply_preset(p);
                                if app.new_doc_wizard.draft_page.gap_v_mm == 0.0 && !p.is_sheet {
                                    app.new_doc_wizard.draft_page.gap_v_mm = 3.0;
                                }
                            }
                        }
                        for (ci, cr) in app.new_doc_wizard.custom_rolls.iter().enumerate() {
                            let idx = 1000 + ci;
                            if ui.radio_value(&mut app.new_doc_wizard.selected_preset_idx, idx, format!("[Custom Roll]  {} ({:.1}x{:.1}, Gap {:.1})", cr.name, cr.label_w_mm, cr.label_h_mm, cr.gap_v_mm)).clicked() {
                                app.new_doc_wizard.draft_page.stock_name = cr.name.clone();
                                app.new_doc_wizard.draft_page.label_w_mm = cr.label_w_mm;
                                app.new_doc_wizard.draft_page.label_h_mm = cr.label_h_mm;
                                app.new_doc_wizard.draft_page.cols = cr.cols;
                                app.new_doc_wizard.draft_page.rows = cr.rows;
                                app.new_doc_wizard.draft_page.gap_h_mm = cr.gap_h_mm;
                                app.new_doc_wizard.draft_page.gap_v_mm = cr.gap_v_mm;
                                app.new_doc_wizard.draft_page.corner_radius_mm = cr.corner_radius_mm;
                                app.new_doc_wizard.draft_page.is_sheet = false;
                            }
                        }
                    });
                    ui.separator();
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Custom Thermal Roll:").strong().size(11.0));
                        ui.add(egui::TextEdit::singleline(&mut app.new_doc_wizard.custom_roll_name).desired_width(180.0));
                        if ui.button("+ Add Custom Roll").clicked() {
                            let dp = &app.new_doc_wizard.draft_page;
                            let name = if app.new_doc_wizard.custom_roll_name.trim().is_empty() { "Custom Roll".to_string() } else { app.new_doc_wizard.custom_roll_name.trim().to_string() };
                            app.new_doc_wizard.custom_rolls.push(crate::app::CustomRollPreset {
                                name: name.clone(),
                                label_w_mm: dp.label_w_mm,
                                label_h_mm: dp.label_h_mm,
                                cols: dp.cols,
                                rows: 1,
                                gap_h_mm: dp.gap_h_mm.max(2.0),
                                gap_v_mm: dp.gap_v_mm.max(3.0),
                                corner_radius_mm: dp.corner_radius_mm,
                            });
                            app.new_doc_wizard.draft_page.stock_name = name;
                            app.new_doc_wizard.draft_page.is_sheet = false;
                            app.new_doc_wizard.selected_preset_idx = 1000 + app.new_doc_wizard.custom_rolls.len() - 1;
                            app.new_doc_wizard.step = 2;
                        }
                    });
                }
                2 => {
                    ui.horizontal_top(|ui| {
                        let p = &mut app.new_doc_wizard.draft_page;
                        egui::Grid::new("ndw_dim").num_columns(2).spacing([10.0, 5.0]).show(ui, |ui| {
                            ui.label("Label Width (mm):"); ui.add(egui::DragValue::new(&mut p.label_w_mm).range(5.0..=400.0).speed(0.5)); ui.end_row();
                            ui.label("Label Height (mm):"); ui.add(egui::DragValue::new(&mut p.label_h_mm).range(5.0..=400.0).speed(0.5)); ui.end_row();
                            ui.label("Columns (Across):"); ui.add(egui::DragValue::new(&mut p.cols).range(1..=12)); ui.end_row();
                            ui.label("Rows (Down):"); ui.add(egui::DragValue::new(&mut p.rows).range(1..=25)); ui.end_row();
                            ui.label("Gap Horizontal (mm):"); ui.add(egui::DragValue::new(&mut p.gap_h_mm).range(0.0..=25.0).speed(0.2)); ui.end_row();
                            ui.label("Gap Vertical (mm):"); ui.add(egui::DragValue::new(&mut p.gap_v_mm).range(0.0..=25.0).speed(0.2)); ui.end_row();
                            ui.label("Pitch (V = H + Gap):"); ui.label(RichText::new(format!("{:.1} mm", p.pitch_v_mm())).strong().color(theme::ACCENT)); ui.end_row();
                            ui.label("Corner Radius (mm):"); ui.add(egui::DragValue::new(&mut p.corner_radius_mm).range(0.0..=20.0).speed(0.2)); ui.end_row();
                            ui.label("Printer DPI:");
                            egui::ComboBox::from_id_salt("ndw_dpi").selected_text(format!("{} DPI", p.dpi)).show_ui(ui, |ui| {
                                for d in [203u32, 300, 600, 900] { ui.selectable_value(&mut p.dpi, d, format!("{d} DPI")); }
                            });
                            ui.end_row();
                        });
                        ui.add_space(12.0);
                        ui.vertical(|ui| {
                            ui.label(RichText::new("2-Label Ribbon Preview (Gap & Pitch)").strong().size(11.0).color(theme::ACCENT));
                            draw_live_label_preview(ui, p, dark, 310.0, 235.0);
                        });
                    });
                }
                _ => {
                    ui.horizontal_top(|ui| {
                        ui.vertical(|ui| {
                            ui.heading("Summary");
                            ui.add_space(6.0);
                            ui.label(format!("Title: {}", app.new_doc_wizard.draft_title));
                            ui.label(format!("Stock: {}", app.new_doc_wizard.draft_page.stock_name));
                            ui.label(format!("Label: {:.1} x {:.1} mm", app.new_doc_wizard.draft_page.label_w_mm, app.new_doc_wizard.draft_page.label_h_mm));
                            ui.label(format!("Gap V / H: {:.1} / {:.1} mm", app.new_doc_wizard.draft_page.gap_v_mm, app.new_doc_wizard.draft_page.gap_h_mm));
                            ui.label(RichText::new(format!("Pitch V: {:.1} mm  |  Pitch H: {:.1} mm", app.new_doc_wizard.draft_page.pitch_v_mm(), app.new_doc_wizard.draft_page.pitch_h_mm())).strong().color(theme::ACCENT));
                            ui.label(format!("Resolution: {} DPI", app.new_doc_wizard.draft_page.dpi));
                        });
                        ui.add_space(16.0);
                        ui.vertical(|ui| {
                            ui.label(RichText::new("2-Label Ribbon Preview").strong().size(11.0).color(theme::ACCENT));
                            draw_live_label_preview(ui, &app.new_doc_wizard.draft_page, dark, 310.0, 215.0);
                        });
                    });
                }
            }

            ui.separator();
            ui.horizontal(|ui| {
                if ui.button("Cancel").clicked() { app.active_dialog = ActiveDialog::None; }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if app.new_doc_wizard.step == 3 {
                        if theme::primary_btn(ui, "  Create Label  ").clicked() {
                            let tid = app.new_doc_wizard.selected_template_id.clone();
                            let draft_page = app.new_doc_wizard.draft_page.clone();
                            let title = app.new_doc_wizard.draft_title.clone();
                            app.load_sample_template(&tid);
                            if tid == "blank" {
                                app.doc.page = draft_page;
                            }
                            app.doc.title = title;
                            app.active_dialog = ActiveDialog::None;
                        }
                    } else if theme::primary_btn(ui, "  Next >  ").clicked() {
                        app.new_doc_wizard.step += 1;
                    }
                    if app.new_doc_wizard.step > 0 && ui.button("< Back").clicked() {
                        app.new_doc_wizard.step -= 1;
                    }
                });
            });
        });
    if !open { app.active_dialog = ActiveDialog::None; }
}

fn draw_page_setup(app: &mut OpenTenderApp, ctx: &egui::Context) {
    let mut open = true;
    egui::Window::new("Page Setup & Label Dimensions")
        .open(&mut open)
        .default_size([520.0, 440.0])
        .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
        .show(ctx, |ui| {
            ui.label(RichText::new("Quick Stock Preset:").strong());
            egui::ComboBox::from_id_salt("ps_preset_cb")
                .selected_text(&app.doc.page.stock_name)
                .width(ui.available_width())
                .show_ui(ui, |ui| {
                    for p in stock_presets() {
                        if ui.selectable_label(app.doc.page.stock_name == p.name, p.name).clicked() {
                            app.doc.page.apply_preset(p);
                        }
                    }
                });
            ui.separator();
            let p = &mut app.doc.page;
            egui::Grid::new("ps_grid").num_columns(4).spacing([8.0, 6.0]).show(ui, |ui| {
                ui.label("Page W (mm):"); ui.add(egui::DragValue::new(&mut p.page_w_mm).range(10.0..=500.0).speed(0.5));
                ui.label("Page H (mm):"); ui.add(egui::DragValue::new(&mut p.page_h_mm).range(10.0..=500.0).speed(0.5));
                ui.end_row();
                ui.label("Label W (mm):"); ui.add(egui::DragValue::new(&mut p.label_w_mm).range(10.0..=500.0).speed(0.5));
                ui.label("Label H (mm):"); ui.add(egui::DragValue::new(&mut p.label_h_mm).range(5.0..=500.0).speed(0.5));
                ui.end_row();
                ui.label("Columns:"); ui.add(egui::DragValue::new(&mut p.cols).range(1..=12));
                ui.label("Rows:"); ui.add(egui::DragValue::new(&mut p.rows).range(1..=25));
                ui.end_row();
                ui.label("Margin L:"); ui.add(egui::DragValue::new(&mut p.margin_left_mm).range(0.0..=50.0).speed(0.2));
                ui.label("Margin T:"); ui.add(egui::DragValue::new(&mut p.margin_top_mm).range(0.0..=50.0).speed(0.2));
                ui.end_row();
                ui.label("Gap H:"); ui.add(egui::DragValue::new(&mut p.gap_h_mm).range(0.0..=30.0).speed(0.2));
                ui.label("Gap V:"); ui.add(egui::DragValue::new(&mut p.gap_v_mm).range(0.0..=30.0).speed(0.2));
                ui.end_row();
                ui.label("Pitch H:"); ui.label(RichText::new(format!("{:.1} mm", p.pitch_h_mm())).strong().color(theme::ACCENT));
                ui.label("Pitch V:"); ui.label(RichText::new(format!("{:.1} mm", p.pitch_v_mm())).strong().color(theme::ACCENT));
                ui.end_row();
                ui.label("Safe Margin:"); ui.add(egui::DragValue::new(&mut p.unprintable_margin_mm).range(0.0..=20.0).speed(0.2));
                ui.label("Corner Rad:"); ui.add(egui::DragValue::new(&mut p.corner_radius_mm).range(0.0..=20.0).speed(0.2));
                ui.end_row();
            });
            ui.horizontal(|ui| {
                ui.label("Label Shape:");
                ui.selectable_value(&mut p.shape, LabelShape::RoundedRect, "Rounded");
                ui.selectable_value(&mut p.shape, LabelShape::Rectangle, "Rectangle");
                ui.selectable_value(&mut p.shape, LabelShape::Ellipse, "Ellipse / Circle");
            });
            ui.horizontal(|ui| {
                ui.label("Background:");
                let mut bg = p.background.to_egui();
                if ui.color_edit_button_srgba(&mut bg).changed() { p.background = RgbaColor::from_egui(bg); }
                ui.checkbox(&mut p.show_crop_marks, "Print Crop/Cut Marks");
                ui.label("DPI:");
                egui::ComboBox::from_id_salt("ps_dpi").selected_text(format!("{}", p.dpi)).show_ui(ui, |ui| {
                    for d in [203u32, 300, 600, 900] { ui.selectable_value(&mut p.dpi, d, format!("{d} DPI")); }
                });
            });
            ui.add_space(6.0);
            draw_live_label_preview(ui, p, app.dark_mode, 480.0, 175.0);
            ui.separator();
            if theme::primary_btn(ui, "  Done  ").clicked() {
                app.active_dialog = ActiveDialog::None;
            }
        });
    if !open { app.active_dialog = ActiveDialog::None; }
}

fn draw_print_dialog(app: &mut OpenTenderApp, ctx: &egui::Context) {
    let mut open = true;
    egui::Window::new("Print Labels")
        .open(&mut open)
        .default_size([560.0, 440.0])
        .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
        .show(ctx, |ui| {
            ui.label(RichText::new("Destination Printer").strong());
            ui.horizontal(|ui| {
                egui::ComboBox::from_id_salt("prn_sel_cb")
                    .selected_text(&app.print_settings.printer_name)
                    .width(340.0)
                    .show_ui(ui, |ui| {
                        for p in &app.printers {
                            if ui.selectable_label(&app.print_settings.printer_name == p, p).clicked() {
                                app.print_settings.printer_name = p.clone();
                                app.doc.page.printer_name = p.clone();
                            }
                        }
                    });
                if ui.button("Refresh").clicked() {
                    app.refresh_printers_async();
                }
            });
            ui.horizontal(|ui| {
                ui.label("Driver / Language:");
                egui::ComboBox::from_id_salt("prn_lang_cb")
                    .selected_text(app.print_settings.language.label())
                    .width(220.0)
                    .show_ui(ui, |ui| {
                        for &l in PrinterLanguage::all() {
                            ui.selectable_value(&mut app.print_settings.language, l, l.label());
                        }
                    });
                ui.label("DPI:");
                egui::ComboBox::from_id_salt("prn_dpi_cb").selected_text(format!("{}", app.doc.page.dpi)).width(84.0).show_ui(ui, |ui| {
                    for d in [203u32, 300, 600, 900] { ui.selectable_value(&mut app.doc.page.dpi, d, format!("{d} DPI")); }
                });
            });

            // Industrial Printer Driver Settings (Brady, Zebra, SATO, Honeywell, TSC, Eltron)
            if app.print_settings.language != PrinterLanguage::WindowsPdf {
                ui.add_space(4.0);
                egui::Frame::NONE
                    .fill(theme::active_pill_bg(app.dark_mode))
                    .corner_radius(CornerRadius::same(8))
                    .inner_margin(egui::Margin::same(8))
                    .show(ui, |ui| {
                        ui.label(RichText::new("Industrial Printer Settings (Speed / Darkness / Style / Media)").strong().size(11.0).color(theme::active_pill_fg(app.dark_mode)));
                        egui::Grid::new("ind_prn_grid").num_columns(4).spacing([8.0, 5.0]).show(ui, |ui| {
                            ui.label("Speed (ips):");
                            ui.add(egui::Slider::new(&mut app.print_settings.print_speed_ips, 2..=14));
                            ui.label("Darkness:");
                            ui.add(egui::Slider::new(&mut app.print_settings.darkness, 0..=30));
                            ui.end_row();
                            ui.label("Print Mode:");
                            egui::ComboBox::from_id_salt("prn_mode_cb").selected_text(app.print_settings.print_mode.label()).width(120.0).show_ui(ui, |ui| {
                                for &m in PrintMode::all() { ui.selectable_value(&mut app.print_settings.print_mode, m, m.label()); }
                            });
                            ui.label("Media Type:");
                            egui::ComboBox::from_id_salt("prn_media_cb").selected_text(app.print_settings.media_type.label()).width(165.0).show_ui(ui, |ui| {
                                for &m in MediaType::all() { ui.selectable_value(&mut app.print_settings.media_type, m, m.label()); }
                            });
                            ui.end_row();
                        });
                    });
            }

            ui.separator();
            ui.label(RichText::new("Database Record Selection").strong());
            if app.db.is_connected() {
                let filt = app.db.filtered_indices().len();
                let chkd = app.db.checked_count();
                ui.radio_value(&mut app.print_settings.scope, RecordScope::AllFiltered, format!("All Filtered Records ({filt})"));
                ui.radio_value(&mut app.print_settings.scope, RecordScope::CurrentRecord, format!("Current Record Only (#{})", app.db.current_record_idx + 1));
                ui.radio_value(&mut app.print_settings.scope, RecordScope::CheckedOnly, format!("Checked Records Only ({chkd})"));
                ui.horizontal(|ui| {
                    ui.radio_value(&mut app.print_settings.scope, RecordScope::Range, "Range:");
                    ui.add(egui::DragValue::new(&mut app.print_settings.range_start).range(1..=filt.max(1)));
                    ui.label("to");
                    ui.add(egui::DragValue::new(&mut app.print_settings.range_end).range(1..=filt.max(1)));
                });
            } else {
                ui.label(RichText::new("No database connected — prints static / serialized labels.").weak());
            }

            ui.separator();
            ui.label(RichText::new("Quantity & Serialization").strong());
            egui::Grid::new("prn_qty").num_columns(2).spacing([10.0, 5.0]).show(ui, |ui| {
                ui.label("Identical Copies per Record:");
                ui.add(egui::DragValue::new(&mut app.print_settings.copies_per_record).range(1..=500));
                ui.end_row();
                ui.label("Serialized Labels:");
                ui.add(egui::DragValue::new(&mut app.print_settings.serialized_qty).range(1..=500));
                ui.end_row();
                ui.label("Start Serial Offset:");
                ui.add(egui::DragValue::new(&mut app.print_settings.start_serial_offset).range(0..=999999));
                ui.end_row();
            });
            if app.db.copies_column.is_some() {
                ui.checkbox(&mut app.print_settings.use_copies_column, "Read copies per row from database 'Copies' column");
            }

            let items = app.build_print_items();
            let pages = (items.len() + app.doc.page.labels_per_page() - 1) / app.doc.page.labels_per_page();
            ui.add_space(6.0);
            egui::Frame::NONE.fill(theme::active_pill_bg(app.dark_mode)).inner_margin(egui::Margin::same(8)).corner_radius(CornerRadius::same(7)).show(ui, |ui| {
                ui.label(RichText::new(format!("Print Job Summary:  {} label(s)  across  {} page(s)  |  {} ({})", items.len(), pages.max(1), app.print_settings.printer_name, app.print_settings.language.label())).strong().color(theme::active_pill_fg(app.dark_mode)));
            });

            ui.separator();
            ui.horizontal(|ui| {
                if ui.button("Preview Sheet").clicked() {
                    app.preview_page = 0;
                    app.active_dialog = ActiveDialog::PrintPreview;
                }
                if ui.button("Save Output File...").clicked() {
                    let ext = app.print_settings.language.extension();
                    if let Some(path) = rfd::FileDialog::new()
                        .set_file_name(&format!("{}.{ext}", app.doc.title.replace(' ', "_")))
                        .add_filter("Print Output", &[ext])
                        .save_file()
                    {
                        match dispatch_print_job(&app.doc, &app.db, &items, &app.print_settings.printer_name, app.print_settings.language, Some(&path)) {
                            Ok(msg) => { app.set_status(msg, false); app.active_dialog = ActiveDialog::None; }
                            Err(e) => app.set_status(e, true),
                        }
                    }
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if theme::primary_btn(ui, "  Print Now  ").clicked() {
                        let res = if matches!(app.print_settings.language, PrinterLanguage::Zpl2 | PrinterLanguage::BradyIndustrial) {
                            let z = build_zpl_with_settings(
                                &app.doc, &app.db, &items,
                                app.print_settings.print_speed_ips,
                                app.print_settings.darkness,
                                app.print_settings.print_mode,
                                app.print_settings.media_type,
                            );
                            let temp_dir = std::env::temp_dir().join("label_studio_jobs");
                            let _ = std::fs::create_dir_all(&temp_dir);
                            let p = temp_dir.join(format!("label_industrial_{}.zpl", chrono::Local::now().format("%Y%m%d_%H%M%S")));
                            std::fs::write(&p, z.as_bytes()).map(|_| format!("Generated {} stream (speed {} ips, darkness {}, {}) > {}", app.print_settings.language.label(), app.print_settings.print_speed_ips, app.print_settings.darkness, app.print_settings.print_mode.label(), p.display())).map_err(|e| e.to_string())
                        } else {
                            dispatch_print_job(&app.doc, &app.db, &items, &app.print_settings.printer_name, app.print_settings.language, None)
                        };
                        match res {
                            Ok(msg) => { app.set_status(msg, false); app.active_dialog = ActiveDialog::None; }
                            Err(e) => app.set_status(e, true),
                        }
                    }
                    if ui.button("Close").clicked() { app.active_dialog = ActiveDialog::None; }
                });
            });
        });
    if !open { app.active_dialog = ActiveDialog::None; }
}

fn draw_print_preview(app: &mut OpenTenderApp, ctx: &egui::Context) {
    let mut open = true;
    let items = app.build_print_items();
    let per_page = app.doc.page.labels_per_page();
    let total_pages = (items.len() + per_page - 1).max(1) / per_page;
    let total_pages = total_pages.max(1);
    app.preview_page = app.preview_page.min(total_pages - 1);

    egui::Window::new("Print Preview — Multi-Up Sheet & Live Records")
        .open(&mut open)
        .default_size([780.0, 560.0])
        .resizable(true)
        .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                if ui.button("|<").clicked() { app.preview_page = 0; }
                if ui.button("< Prev").clicked() && app.preview_page > 0 { app.preview_page -= 1; }
                ui.label(RichText::new(format!("Page {} of {total_pages}   ({} total labels)", app.preview_page + 1, items.len())).strong());
                if ui.button("Next >").clicked() && app.preview_page + 1 < total_pages { app.preview_page += 1; }
                if ui.button(">|").clicked() { app.preview_page = total_pages - 1; }
                ui.separator();
                ui.label("Zoom:");
                ui.add(egui::Slider::new(&mut app.preview_zoom, 0.5..=2.0));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if theme::primary_btn(ui, "Print...").clicked() {
                        app.active_dialog = ActiveDialog::Print;
                        app.refresh_printers_async();
                    }
                    if ui.button("Export PDF...").clicked() {
                        if let Some(path) = rfd::FileDialog::new()
                            .set_file_name(&format!("{}.pdf", app.doc.title.replace(' ', "_")))
                            .add_filter("PDF", &["pdf"])
                            .save_file()
                        {
                            match export_pdf(&app.doc, &app.db, &items, &path) {
                                Ok(()) => {
                                    open_file_in_os(&path);
                                    app.set_status(format!("Exported PDF preview to {}", path.display()), false);
                                }
                                Err(e) => app.set_status(e, true),
                            }
                        }
                    }
                });
            });
            ui.separator();

            let area = ui.available_size();
            let (rect, _) = ui.allocate_exact_size(area, egui::Sense::hover());
            let painter = ui.painter_at(rect);
            painter.rect_filled(rect, CornerRadius::ZERO, Color32::from_rgb(208, 214, 222));

            let pw = app.doc.page.page_w_mm.max(10.0);
            let ph = app.doc.page.page_h_mm.max(10.0);
            let base_scale = ((rect.width() - 48.0) / pw).min((rect.height() - 40.0) / ph);
            let s = (base_scale * app.preview_zoom).max(0.8);
            let sheet_size = Vec2::new(pw * s, ph * s);
            let sheet_origin = rect.center() - sheet_size * 0.5;
            let sheet_rect = Rect::from_min_size(sheet_origin, sheet_size);

            painter.rect_filled(sheet_rect.translate(Vec2::new(4.0, 5.0)), CornerRadius::ZERO, Color32::from_rgba_unmultiplied(0, 0, 0, 55));
            painter.rect_filled(sheet_rect, CornerRadius::ZERO, Color32::WHITE);
            painter.rect_stroke(sheet_rect, CornerRadius::ZERO, Stroke::new(1.0, Color32::GRAY), StrokeKind::Outside);

            let start = app.preview_page * per_page;
            let end = (start + per_page).min(items.len());
            for (slot, item) in items[start..end].iter().enumerate() {
                let (ox_mm, oy_mm) = app.doc.page.label_origin_on_page(slot);
                let l_origin = sheet_origin + Vec2::new(ox_mm * s, oy_mm * s);
                let l_rect = Rect::from_min_size(l_origin, Vec2::new(app.doc.page.label_w_mm * s, app.doc.page.label_h_mm * s));
                painter.rect_filled(l_rect, CornerRadius::same((app.doc.page.corner_radius_mm * s) as u8), app.doc.page.background.to_egui());
                painter.rect_stroke(l_rect, CornerRadius::same((app.doc.page.corner_radius_mm * s) as u8), Stroke::new(0.6, Color32::from_rgb(180, 190, 205)), StrokeKind::Inside);

                for layer in &app.doc.layers {
                    if !layer.visible || !layer.printable { continue; }
                    for obj in app.doc.objects.iter().filter(|o| o.layer_id == layer.id && o.visible && o.printable) {
                        let orect = Rect::from_min_size(l_origin + Vec2::new(obj.x_mm * s, obj.y_mm * s), Vec2::new(obj.w_mm * s, obj.h_mm * s));
                        match &obj.kind {
                            ObjectKind::Shape(sp) => {
                                if let Some(f) = sp.fill { painter.rect_filled(orect, CornerRadius::same((sp.corner_radius_mm * s) as u8), f.to_egui()); }
                                if sp.stroke_width_mm > 0.0 { painter.rect_stroke(orect, CornerRadius::same((sp.corner_radius_mm * s) as u8), Stroke::new((sp.stroke_width_mm * s).max(0.5), sp.stroke.to_egui()), StrokeKind::Inside); }
                            }
                            ObjectKind::Line(lp) => {
                                painter.line_segment([Pos2::new(orect.left(), orect.center().y), Pos2::new(orect.right(), orect.center().y)], Stroke::new((lp.stroke_width_mm * s).max(0.6), lp.stroke.to_egui()));
                            }
                            ObjectKind::Text(tp) => {
                                let txt = resolve_data_source(&app.doc, &app.db, &obj.data_source, &obj.transforms, item.row_idx, item.serial_index);
                                let fs = (tp.font_size_pt * 25.4 / 72.0 * s).clamp(4.0, 96.0);
                                let cp = painter.with_clip_rect(orect);
                                cp.text(orect.left_top(), Align2::LEFT_TOP, txt, FontId::proportional(fs), tp.color.to_egui());
                            }
                            ObjectKind::Barcode(bp) => {
                                let val = resolve_data_source(&app.doc, &app.db, &obj.data_source, &obj.transforms, item.row_idx, item.serial_index);
                                if let Ok(mat) = encode_barcode(bp.symbology, &val, bp.qr_ec, bp.quiet_zone_modules) {
                                    if mat.is_2d {
                                        let cell = (orect.width() / mat.width as f32).min(orect.height() / mat.height as f32);
                                        let bx = orect.left() + (orect.width() - cell * mat.width as f32) * 0.5;
                                        let by = orect.top() + (orect.height() - cell * mat.height as f32) * 0.5;
                                        for ry in 0..mat.height {
                                            for (rx, rw) in mat.row_runs(ry) {
                                                painter.rect_filled(Rect::from_min_size(Pos2::new(bx + rx as f32 * cell, by + ry as f32 * cell), Vec2::new(rw as f32 * cell + 0.2, cell + 0.2)), CornerRadius::ZERO, bp.fg_color.to_egui());
                                            }
                                        }
                                    } else {
                                        let bw = orect.width() / mat.width as f32;
                                        let ch = if bp.show_human_readable { orect.height() * 0.78 } else { orect.height() };
                                        for (rx, rw) in mat.row_runs(0) {
                                            painter.rect_filled(Rect::from_min_size(Pos2::new(orect.left() + rx as f32 * bw, orect.top()), Vec2::new((rw as f32 * bw).max(0.5), ch)), CornerRadius::ZERO, bp.fg_color.to_egui());
                                        }
                                    }
                                }
                            }
                            ObjectKind::Table(tp) => {
                                painter.rect_stroke(orect, CornerRadius::ZERO, Stroke::new(0.6, tp.border_color.to_egui()), StrokeKind::Inside);
                            }
                            ObjectKind::Image(_) => {
                                painter.rect_filled(orect, CornerRadius::ZERO, Color32::from_rgb(230, 236, 245));
                            }
                        }
                    }
                }
            }
        });
    if !open { app.active_dialog = ActiveDialog::None; }
}

fn draw_template_library(app: &mut OpenTenderApp, ctx: &egui::Context) {
    let mut open = true;
    let mut chosen: Option<String> = None;
    egui::Window::new("Template Library")
        .open(&mut open)
        .default_size([640.0, 460.0])
        .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
        .show(ctx, |ui| {
            ui.label(RichText::new("Start instantly with a production-ready label template:").weak());
            ui.add_space(6.0);
            egui::ScrollArea::vertical().show(ui, |ui| {
                for t in templates::catalog() {
                    egui::Frame::NONE
                        .fill(theme::card_bg(app.dark_mode))
                        .stroke(Stroke::new(0.8_f32, theme::border_col(app.dark_mode)))
                        .corner_radius(CornerRadius::same(9))
                        .inner_margin(egui::Margin::same(11))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.vertical(|ui| {
                                    ui.label(RichText::new(format!("{}  |  {}", t.name, t.size_label)).strong().size(12.5).color(theme::text_primary(app.dark_mode)));
                                    ui.label(RichText::new(t.category).size(10.0).color(theme::ACCENT));
                                    ui.label(RichText::new(t.description).size(10.5).color(theme::text_muted(app.dark_mode)));
                                });
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    if ui.button(RichText::new("Use Template").strong()).clicked() {
                                        chosen = Some(t.id.to_string());
                                    }
                                });
                            });
                        });
                    ui.add_space(5.0);
                }
            });
        });
    if let Some(id) = chosen {
        app.load_sample_template(&id);
        app.active_dialog = ActiveDialog::None;
    }
    if !open { app.active_dialog = ActiveDialog::None; }
}

fn draw_code_export(app: &mut OpenTenderApp, ctx: &egui::Context) {
    let mut open = true;
    egui::Window::new("Printer Command & Vector Code Export")
        .open(&mut open)
        .default_size([680.0, 480.0])
        .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                for (fmt, lbl) in [
                    (ExportCodeFormat::Zpl2, "ZPL II (Zebra)"),
                    (ExportCodeFormat::Epl2, "EPL2"),
                    (ExportCodeFormat::Tspl2, "TSPL2 (TSC)"),
                    (ExportCodeFormat::Svg, "SVG Vector"),
                    (ExportCodeFormat::JsonTemplate, "OpenTender JSON"),
                ] {
                    ui.selectable_value(&mut app.code_format, fmt, lbl);
                }
            });
            ui.separator();
            let row = if app.db.is_connected() { Some(app.db.current_record_idx) } else { None };
            let one = vec![PrintJobItem { row_idx: row, serial_index: 0 }];
            let mut text = match app.code_format {
                ExportCodeFormat::Zpl2 => build_zpl(&app.doc, &app.db, &one),
                ExportCodeFormat::Epl2 => build_epl2(&app.doc, &app.db, &one),
                ExportCodeFormat::Tspl2 => build_tspl2(&app.doc, &app.db, &one),
                ExportCodeFormat::Svg => build_svg(&app.doc, &app.db, row, 0),
                ExportCodeFormat::JsonTemplate => serde_json::to_string_pretty(&app.doc).unwrap_or_default(),
            };
            ui.horizontal(|ui| {
                if ui.button("Copy Code").clicked() {
                    ui.ctx().copy_text(text.clone());
                    app.set_status("Copied code to clipboard!", false);
                }
                if ui.button("Save to File...").clicked() {
                    let ext = match app.code_format {
                        ExportCodeFormat::Zpl2 => "zpl",
                        ExportCodeFormat::Epl2 => "epl",
                        ExportCodeFormat::Tspl2 => "tspl",
                        ExportCodeFormat::Svg => "svg",
                        ExportCodeFormat::JsonTemplate => "otd",
                    };
                    if let Some(p) = rfd::FileDialog::new().set_file_name(&format!("label.{ext}")).add_filter("Output", &[ext]).save_file() {
                        match std::fs::write(&p, text.as_bytes()) {
                            Ok(()) => app.set_status(format!("Saved {}", p.display()), false),
                            Err(e) => app.set_status(format!("Write error: {e}"), true),
                        }
                    }
                }
            });
            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.add(egui::TextEdit::multiline(&mut text).font(egui::TextStyle::Monospace).desired_width(f32::INFINITY).desired_rows(22));
            });
        });
    if !open { app.active_dialog = ActiveDialog::None; }
}

fn draw_named_sources(app: &mut OpenTenderApp, ctx: &egui::Context) {
    let mut open = true;
    egui::Window::new("Named Data Sources (Global Variables)")
        .open(&mut open)
        .default_size([520.0, 340.0])
        .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
        .show(ctx, |ui| {
            ui.label(RichText::new("Share variables across multiple Text, Barcode, and Data Entry Form objects.").weak().size(11.0));
            let mut rm = None;
            egui::Grid::new("ns_mgr").num_columns(4).spacing([8.0, 5.0]).show(ui, |ui| {
                ui.label(RichText::new("Name").strong());
                ui.label(RichText::new("Current Value").strong());
                ui.label(RichText::new("Description").strong());
                ui.label("");
                ui.end_row();
                for (i, ns) in app.doc.named_sources.iter_mut().enumerate() {
                    ui.add(egui::TextEdit::singleline(&mut ns.name).desired_width(110.0));
                    ui.add(egui::TextEdit::singleline(&mut ns.value).desired_width(140.0));
                    ui.add(egui::TextEdit::singleline(&mut ns.description).desired_width(160.0));
                    if ui.small_button("X").clicked() { rm = Some(i); }
                    ui.end_row();
                }
            });
            if let Some(i) = rm { app.doc.named_sources.remove(i); }
            ui.add_space(6.0);
            if ui.button("+ Add Variable").clicked() {
                app.doc.named_sources.push(NamedDataSource {
                    name: format!("Var{}", app.doc.named_sources.len() + 1),
                    value: "Value".to_string(),
                    description: String::new(),
                });
            }
        });
    if !open { app.active_dialog = ActiveDialog::None; }
}

fn draw_data_entry_runner(app: &mut OpenTenderApp, ctx: &egui::Context) {
    let mut open = true;
    egui::Window::new("Print-Time Data Entry Form")
        .open(&mut open)
        .default_size([520.0, 420.0])
        .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
        .show(ctx, |ui| {
            ui.label(RichText::new("Enter operator values before printing:").strong());
            ui.separator();
            for ctrl in &app.doc.form_controls {
                match ctrl.kind {
                    FormControlKind::RecordPicker => {
                        ui.label(RichText::new(&ctrl.label).strong());
                        if app.db.is_connected() {
                            let filt = app.db.filtered_indices();
                            egui::ScrollArea::vertical().max_height(140.0).show(ui, |ui| {
                                for ri in filt.into_iter().take(20) {
                                    let preview = app.db.rows[ri].iter().take(3).cloned().collect::<Vec<_>>().join("  |  ");
                                    if let Some(chk) = app.db.selected_rows.get_mut(ri) {
                                        ui.checkbox(chk, preview);
                                    }
                                }
                            });
                        }
                    }
                    _ => {
                        if let Some(ns) = app.doc.named_sources.iter_mut().find(|n| n.name == ctrl.linked_named_source) {
                            ui.horizontal(|ui| {
                                ui.label(&ctrl.label);
                                ui.text_edit_singleline(&mut ns.value);
                            });
                        }
                    }
                }
            }
            ui.separator();
            if theme::primary_btn(ui, "Continue to Print >").clicked() {
                app.active_dialog = ActiveDialog::Print;
                app.refresh_printers_async();
            }
        });
    if !open { app.active_dialog = ActiveDialog::None; }
}

fn draw_about_dialog(app: &mut OpenTenderApp, ctx: &egui::Context) {
    let mut open = true;
    egui::Window::new("About Label Studio")
        .open(&mut open)
        .default_size([460.0, 240.0])
        .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
        .show(ctx, |ui| {
            ui.heading("Label Studio v0.2.0");
            ui.label(RichText::new("Fast Desktop Label Designer & Printing Studio").color(theme::ACCENT));
            ui.add_space(6.0);
            ui.label("- Barcodes: Code 128, GS1-128, Code 39/93, EAN-13/8, UPC-A/E, ITF, Codabar, QR Code, Data Matrix ECC 200, PDF417, Aztec");
            ui.label("- Databases: Excel (.xlsx/.xls/.xlsb/.ods), CSV/TSV/Text, JSON");
            ui.label("- Output: Windows Printers / Vector PDF, PNG (300 DPI), SVG, ZPL II, EPL2, TSPL2");
            ui.separator();
            if ui.button("Close").clicked() { app.active_dialog = ActiveDialog::None; }
        });
    if !open { app.active_dialog = ActiveDialog::None; }
}
