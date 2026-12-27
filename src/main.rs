#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod barcode;
mod database;
mod model;
mod renderer;
mod templates;
mod ui;

use app::OpenTenderApp;
use egui::{Color32, RichText, Stroke};

impl eframe::App for OpenTenderApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        ui::theme::apply_theme(ctx, self.dark_mode);
        self.handle_shortcuts(ctx);
        self.poll_background_tasks(ctx);

        // Top Curved Ribbon & Quick Access Bar (auto height — never clips!)
        egui::TopBottomPanel::top("ribbon_panel")
            .resizable(false)
            .frame(egui::Frame::NONE)
            .show(ctx, |ui| {
                ui::ribbon::draw_ribbon(self, ui);
            });

        // Bottom Status Bar
        let status_bg = if self.dark_mode { ui::theme::RIBBON_BG_DARK } else { ui::theme::RIBBON_BG_LIGHT };
        let status_border = ui::theme::border_col(self.dark_mode);
        egui::TopBottomPanel::bottom("status_bar")
            .exact_height(26.0)
            .frame(
                egui::Frame::NONE
                    .fill(status_bg)
                    .stroke(Stroke::new(1.0_f32, status_border))
                    .inner_margin(egui::Margin::symmetric(10, 4)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    let msg_col = if self.status_is_error {
                        Color32::from_rgb(239, 68, 68)
                    } else {
                        ui::theme::text_primary(self.dark_mode)
                    };
                    ui.label(RichText::new(&self.status_message).size(11.0).color(msg_col));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let u = self.unit;
                        ui.label(
                            RichText::new(format!(
                                "X: {:.1}{}  Y: {:.1}{}   |   {}   |   {}",
                                u.from_mm(self.cursor_mm.x),
                                u.label(),
                                u.from_mm(self.cursor_mm.y),
                                u.label(),
                                self.print_settings.printer_name,
                                self.db.display_name(),
                            ))
                            .size(10.5)
                            .color(ui::theme::text_muted(self.dark_mode)),
                        );
                    });
                });
            });

        // Left Dockable Toolbox (Data Sources / Objects / Layers)
        if self.show_toolbox {
            egui::SidePanel::left("toolbox_panel")
                .resizable(true)
                .default_width(250.0)
                .width_range(190.0..=360.0)
                .show(ctx, |ui| {
                    ui::toolbox::draw_toolbox(self, ui);
                });
        }

        // Right Dockable Object Properties & Mapping Inspector
        if self.show_inspector {
            egui::SidePanel::right("inspector_panel")
                .resizable(true)
                .default_width(265.0)
                .width_range(210.0..=390.0)
                .show(ctx, |ui| {
                    ui::inspector::draw_inspector(self, ui);
                });
        }

        // Central WYSIWYG Label Canvas / Data Entry Form Designer
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE)
            .show(ctx, |ui| {
                ui::canvas::draw_workspace(self, ui);
            });

        // Modal Wizards & Dialogs
        ui::wizards::draw_active_dialog(self, ctx);

        // Sleek faded background loading overlay with animated spinner (e.g. while detecting Brady/Zebra/Windows printers!)
        if self.is_loading_printers || self.loading_message.is_some() {
            let msg = self.loading_message.clone().unwrap_or_else(|| "Loading...".to_string());
            egui::Area::new(egui::Id::new("loading_overlay"))
                .order(egui::Order::Foreground)
                .fixed_pos(egui::Pos2::ZERO)
                .show(ctx, |ui| {
                    let screen = ctx.screen_rect();
                    ui.painter().rect_filled(screen, egui::CornerRadius::ZERO, Color32::from_rgba_unmultiplied(15, 23, 42, 110));
                    let card_rect = egui::Rect::from_center_size(screen.center(), egui::vec2(370.0, 92.0));
                    ui.painter().rect_filled(card_rect, egui::CornerRadius::same(12), ui::theme::card_bg(self.dark_mode));
                    ui.painter().rect_stroke(card_rect, egui::CornerRadius::same(12), Stroke::new(1.0_f32, ui::theme::ACCENT), egui::StrokeKind::Inside);
                    let spin_c = egui::pos2(card_rect.left() + 36.0, card_rect.center().y);
                    let angle = (ctx.input(|i| i.time) * 5.0) as f32;
                    for k in 0..8 {
                        let a = angle + k as f32 * std::f32::consts::TAU / 8.0;
                        let alpha = ((k as f32 / 7.0) * 230.0 + 25.0) as u8;
                        let dot = spin_c + egui::vec2(a.cos() * 14.0, a.sin() * 14.0);
                        ui.painter().circle_filled(dot, 3.0, Color32::from_rgba_unmultiplied(79, 134, 247, alpha));
                    }
                    ui.painter().text(
                        egui::pos2(card_rect.left() + 66.0, card_rect.center().y - 6.0),
                        egui::Align2::LEFT_CENTER,
                        "Please wait...",
                        egui::FontId::proportional(13.0),
                        ui::theme::text_primary(self.dark_mode),
                    );
                    ui.painter().text(
                        egui::pos2(card_rect.left() + 66.0, card_rect.center().y + 12.0),
                        egui::Align2::LEFT_CENTER,
                        msg,
                        egui::FontId::proportional(10.5),
                        ui::theme::text_muted(self.dark_mode),
                    );
                });
            ctx.request_repaint();
        }
    }
}

fn main() -> eframe::Result<()> {
    let icon_rgba = include_bytes!("../assets/icon_64.rgba").to_vec();
    let app_icon = egui::IconData {
        rgba: icon_rgba,
        width: 64,
        height: 64,
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Label Studio")
            .with_icon(std::sync::Arc::new(app_icon))
            .with_inner_size([1380.0, 840.0])
            .with_min_inner_size([980.0, 640.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Label Studio",
        options,
        Box::new(|cc| Ok(Box::new(OpenTenderApp::new(cc)))),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn test_all_barcode_symbologies_encode() {
        for &sym in model::BarcodeSymbology::all() {
            let mat = barcode::encode_barcode(sym, sym.default_sample(), model::QrEcLevel::M, 1)
                .unwrap_or_else(|e| panic!("Failed to encode {:?}: {e}", sym));
            assert!(mat.width > 0 && mat.height > 0);
            assert!(mat.modules.iter().any(|&b| b), "{:?} produced empty matrix", sym);
        }
    }

    #[test]
    fn test_excel_multisheet_and_csv_loading() {
        let xlsx = Path::new("sample_data/demo_inventory.xlsx");
        let sheets = database::list_excel_sheets(xlsx).expect("list sheets");
        assert_eq!(sheets.len(), 3);
        let conn = database::load_excel(xlsx, Some("Products"), true).expect("load Products sheet");
        assert_eq!(conn.rows.len(), 10);
        assert!(conn.col_index("SKU").is_some());
        let csv_conn = database::load_csv(Path::new("sample_data/shipping_labels.csv"), ',', true).expect("load csv");
        assert_eq!(csv_conn.rows.len(), 5);
    }

    #[test]
    fn test_transforms_and_serialization() {
        let mut xf = model::DataTransforms::default();
        xf.prefix = "TAG-".to_string();
        xf.case = model::CaseTransform::Upper;
        xf.serialization.enabled = true;
        xf.serialization.pad_width = 4;
        xf.serialization.step = 2;
        assert_eq!(xf.apply("sn-0010", 0), "TAG-SN-0010");
        assert_eq!(xf.apply("sn-0010", 3), "TAG-SN-0016");
    }

    #[test]
    fn test_pdf_svg_and_thermal_generation() {
        let doc = templates::build_product_4x2();
        let db = database::built_in_products_sample();
        let items = vec![
            renderer::PrintJobItem { row_idx: Some(0), serial_index: 0 },
            renderer::PrintJobItem { row_idx: Some(1), serial_index: 1 },
        ];
        let pdf = renderer::build_pdf_bytes(&doc, &db, &items).expect("pdf bytes");
        assert!(pdf.starts_with(b"%PDF-1.4"));
        assert!(pdf.windows(5).any(|w| w == b"%%EOF"));
        let svg = renderer::build_svg(&doc, &db, Some(0), 0);
        assert!(svg.contains("<svg") && svg.contains("</svg>"));
        let zpl = renderer::build_zpl(&doc, &db, &items);
        assert!(zpl.contains("^XA") && zpl.contains("^XZ"));
        let epl = renderer::build_epl2(&doc, &db, &items);
        assert!(epl.contains("P1"));
        let tspl = renderer::build_tspl2(&doc, &db, &items);
        assert!(tspl.contains("PRINT 1,1"));
    }

    #[test]
    fn test_pdf_multi_up_avery_5160() {
        let doc = templates::build_avery_5160();
        assert_eq!(doc.page.labels_per_page(), 30);
        let db = database::built_in_products_sample();
        let items: Vec<_> = (0..35)
            .map(|i| renderer::PrintJobItem { row_idx: Some(i % db.rows.len()), serial_index: i as i64 })
            .collect();
        let pdf = renderer::build_pdf_bytes(&doc, &db, &items).expect("multi-up pdf");
        let text = String::from_utf8_lossy(&pdf);
        assert!(text.contains("/Count 2"), "35 labels at 30-up must produce 2 PDF pages");
    }

    #[test]
    fn test_security_sanitization_zpl_epl_svg() {
        let mut doc = templates::build_product_4x2();
        let evil = "OK^FS^XZ^XA<script>\"alert\"</script>\r\n~HS";
        if let Some(obj) = doc.objects.iter_mut().find(|o| matches!(o.kind, model::ObjectKind::Text(_))) {
            obj.data_source = model::DataSource::Embedded { value: evil.to_string() };
        }
        let db = database::DatabaseConnection::default();
        let one = vec![renderer::PrintJobItem { row_idx: None, serial_index: 0 }];
        let zpl = renderer::build_zpl(&doc, &db, &one);
        assert!(!zpl.contains("^FS^XZ^XA"), "ZPL injection must be stripped");
        assert!(!zpl.contains("~HS"), "ZPL tilde command must be stripped");
        let epl = renderer::build_epl2(&doc, &db, &one);
        assert!(!epl.contains("\"alert\""), "EPL2 quotes must be sanitized");
        let svg = renderer::build_svg(&doc, &db, None, 0);
        assert!(!svg.contains("<script>"), "SVG markup must be XML-escaped");
    }
}
