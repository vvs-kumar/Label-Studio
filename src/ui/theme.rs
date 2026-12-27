use egui::{Color32, CornerRadius, Pos2, Rect, Stroke, StrokeKind, Vec2};

// Antigravity + Modern Excel curved palette
pub const ACCENT: Color32 = Color32::from_rgb(79, 134, 247); // Antigravity crisp blue
pub const ACCENT_DARK: Color32 = Color32::from_rgb(47, 98, 210);
pub const ACCENT_LIGHT: Color32 = Color32::from_rgb(232, 240, 254);
pub const ACCENT_DARK_BG: Color32 = Color32::from_rgb(38, 60, 102);

pub const SUCCESS: Color32 = Color32::from_rgb(22, 163, 74);
pub const SUCCESS_BG_LIGHT: Color32 = Color32::from_rgb(220, 252, 231);
pub const SUCCESS_BG_DARK: Color32 = Color32::from_rgb(20, 56, 36);

// Light surfaces (Latest Excel / Win11 Fluent — clean crisp pure white contrast!)
pub const RIBBON_BG_LIGHT: Color32 = Color32::from_rgb(240, 244, 249);
pub const PANEL_BG_LIGHT: Color32 = Color32::from_rgb(248, 250, 253);
pub const CARD_BG_LIGHT: Color32 = Color32::from_rgb(255, 255, 255);
pub const DESK_BG_LIGHT: Color32 = Color32::from_rgb(222, 229, 238);
pub const BORDER_LIGHT: Color32 = Color32::from_rgb(206, 215, 228);
pub const TEXT_LIGHT: Color32 = Color32::from_rgb(17, 24, 39);
pub const TEXT_MUTED_LIGHT: Color32 = Color32::from_rgb(86, 99, 118);

// Antigravity Dark surfaces (Deep obsidian slate, high-contrast crisp text)
pub const RIBBON_BG_DARK: Color32 = Color32::from_rgb(19, 22, 30);
pub const PANEL_BG_DARK: Color32 = Color32::from_rgb(22, 26, 36);
pub const CARD_BG_DARK: Color32 = Color32::from_rgb(30, 35, 48);
pub const DESK_BG_DARK: Color32 = Color32::from_rgb(13, 16, 23);
pub const BORDER_DARK: Color32 = Color32::from_rgb(48, 56, 74);
pub const TEXT_DARK: Color32 = Color32::from_rgb(236, 241, 248);
pub const TEXT_MUTED_DARK: Color32 = Color32::from_rgb(156, 168, 190);

pub fn text_primary(dark: bool) -> Color32 {
    if dark { TEXT_DARK } else { TEXT_LIGHT }
}

pub fn text_muted(dark: bool) -> Color32 {
    if dark { TEXT_MUTED_DARK } else { TEXT_MUTED_LIGHT }
}

pub fn card_bg(dark: bool) -> Color32 {
    if dark { CARD_BG_DARK } else { CARD_BG_LIGHT }
}

pub fn panel_bg(dark: bool) -> Color32 {
    if dark { PANEL_BG_DARK } else { PANEL_BG_LIGHT }
}

pub fn border_col(dark: bool) -> Color32 {
    if dark { BORDER_DARK } else { BORDER_LIGHT }
}

pub fn active_pill_bg(dark: bool) -> Color32 {
    if dark { ACCENT_DARK_BG } else { ACCENT_LIGHT }
}

pub fn active_pill_fg(dark: bool) -> Color32 {
    if dark { Color32::from_rgb(190, 218, 255) } else { ACCENT_DARK }
}

pub fn apply_theme(ctx: &egui::Context, dark: bool) {
    let mut visuals = if dark {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };

    visuals.selection.bg_fill = ACCENT;
    visuals.selection.stroke = Stroke::new(1.0_f32, Color32::WHITE);
    visuals.widgets.active.bg_fill = if dark { ACCENT_DARK } else { ACCENT_LIGHT };
    // Keep active.fg_stroke matching the theme text color because egui::RichText::strong() reads active.fg_stroke!
    visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, if dark { TEXT_DARK } else { TEXT_LIGHT });
    visuals.widgets.active.corner_radius = CornerRadius::same(7);
    visuals.widgets.hovered.corner_radius = CornerRadius::same(7);
    visuals.widgets.inactive.corner_radius = CornerRadius::same(7);
    visuals.widgets.noninteractive.corner_radius = CornerRadius::same(7);
    visuals.window_corner_radius = CornerRadius::same(12);
    visuals.menu_corner_radius = CornerRadius::same(10);

    if dark {
        visuals.panel_fill = PANEL_BG_DARK;
        visuals.window_fill = Color32::from_rgb(24, 28, 39);
        visuals.extreme_bg_color = Color32::from_rgb(15, 18, 25);
        visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, BORDER_DARK);
        visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, TEXT_DARK);
        visuals.widgets.inactive.bg_fill = Color32::from_rgb(35, 41, 56);
        visuals.widgets.inactive.bg_stroke = Stroke::new(0.8_f32, BORDER_DARK);
        visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, TEXT_DARK);
        visuals.widgets.hovered.bg_fill = Color32::from_rgb(46, 55, 75);
        visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, ACCENT);
        visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, Color32::WHITE);
        visuals.window_stroke = Stroke::new(1.0_f32, BORDER_DARK);
        visuals.window_shadow = egui::epaint::Shadow {
            offset: [0, 10],
            blur: 28,
            spread: 0,
            color: Color32::from_rgba_unmultiplied(0, 0, 0, 140),
        };
    } else {
        visuals.panel_fill = PANEL_BG_LIGHT;
        visuals.window_fill = Color32::WHITE;
        visuals.extreme_bg_color = Color32::from_rgb(245, 248, 252);
        // NOTE: Do NOT set override_text_color in Light mode so white text on primary blue buttons stays pure white!
        visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, BORDER_LIGHT);
        visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, TEXT_LIGHT);
        visuals.widgets.inactive.bg_fill = Color32::from_rgb(236, 241, 248);
        visuals.widgets.inactive.bg_stroke = Stroke::new(0.8_f32, Color32::from_rgb(206, 215, 228));
        visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, TEXT_LIGHT);
        visuals.widgets.hovered.bg_fill = Color32::from_rgb(220, 232, 252);
        visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, ACCENT);
        visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, ACCENT_DARK);
        visuals.window_stroke = Stroke::new(1.0_f32, BORDER_LIGHT);
        visuals.window_shadow = egui::epaint::Shadow {
            offset: [0, 8],
            blur: 24,
            spread: 0,
            color: Color32::from_rgba_unmultiplied(15, 23, 42, 42),
        };
    }

    visuals.dark_mode = dark;
    ctx.set_theme(if dark { egui::Theme::Dark } else { egui::Theme::Light });
    ctx.set_visuals_of(egui::Theme::Dark, visuals.clone());
    ctx.set_visuals_of(egui::Theme::Light, visuals.clone());
    ctx.set_visuals(visuals);

    let mut style = (*ctx.style()).clone();
    style.spacing.item_spacing = Vec2::new(6.0, 5.0);
    style.spacing.button_padding = Vec2::new(9.0, 5.0);
    style.spacing.window_margin = egui::Margin::same(14);
    ctx.set_style(style);
}

#[derive(Debug, Clone, Copy)]
pub enum Icon {
    Pointer,
    Text,
    Barcode1D,
    QrCode,
    DataMatrix,
    Pdf417,
    Picture,
    Rect,
    RoundRect,
    Ellipse,
    Line,
    Triangle,
    Diamond,
    Table,
    Database,
    Print,
    Preview,
    NewDoc,
    Open,
    Save,
    Copy,
    Paste,
    Duplicate,
    Delete,
    Clock,
    Serial,
    PageSetup,
    Code,
    Forms,
    Templates,
    AlignL,
    AlignC,
    AlignR,
    AlignT,
    AlignM,
    AlignB,
    Rotate,
    Lock,
    Sparkle,
    MatchSize,
    SpaceH,
    SpaceV,
    Cut,
    Undo,
    Redo,
    ZoomIn,
    ZoomOut,
    Sun,
    Moon,
    BringFront,
    SendBack,
    Group,
    Ungroup,
    CenterH,
    CenterV,
}

/// Crisp vector icon painter — zero missing Unicode glyphs at any DPI.
pub fn paint_icon(painter: &egui::Painter, rect: Rect, icon: Icon, color: Color32) {
    let c = rect.center();
    let s = rect.width().min(rect.height()) * 0.42;
    let stroke = Stroke::new(1.5_f32, color);
    let thin = Stroke::new(1.1_f32, color);

    match icon {
        Icon::Pointer => {
            let pts = vec![
                c + Vec2::new(-s * 0.5, -s * 0.9),
                c + Vec2::new(-s * 0.5, s * 0.8),
                c + Vec2::new(-s * 0.05, s * 0.35),
                c + Vec2::new(s * 0.45, s * 0.9),
                c + Vec2::new(s * 0.65, s * 0.72),
                c + Vec2::new(s * 0.2, s * 0.2),
                c + Vec2::new(s * 0.72, s * 0.2),
            ];
            painter.add(egui::Shape::convex_polygon(pts, color, Stroke::NONE));
        }
        Icon::Text => {
            painter.line_segment([c + Vec2::new(-s * 0.65, s * 0.8), c + Vec2::new(0.0, -s * 0.85)], Stroke::new(1.8_f32, color));
            painter.line_segment([c + Vec2::new(0.0, -s * 0.85), c + Vec2::new(s * 0.65, s * 0.8)], Stroke::new(1.8_f32, color));
            painter.line_segment([c + Vec2::new(-s * 0.4, s * 0.25), c + Vec2::new(s * 0.4, s * 0.25)], Stroke::new(1.5_f32, color));
        }
        Icon::Barcode1D => {
            let bars: &[(f32, f32)] = &[
                (-0.9, 1.8), (-0.55, 1.0), (-0.25, 2.2), (0.2, 1.0), (0.48, 1.7), (0.85, 1.1),
            ];
            for (fx, w) in bars {
                let x = c.x + fx * s;
                painter.line_segment([Pos2::new(x, c.y - s * 0.75), Pos2::new(x, c.y + s * 0.5)], Stroke::new(*w, color));
            }
            painter.line_segment([Pos2::new(c.x - s * 0.85, c.y + s * 0.82), Pos2::new(c.x + s * 0.85, c.y + s * 0.82)], thin);
        }
        Icon::QrCode => {
            let q = s * 0.38;
            let p1 = Rect::from_min_size(c + Vec2::new(-s, -s), Vec2::splat(q * 2.0));
            let p2 = Rect::from_min_size(c + Vec2::new(s - q * 2.0, -s), Vec2::splat(q * 2.0));
            let p3 = Rect::from_min_size(c + Vec2::new(-s, s - q * 2.0), Vec2::splat(q * 2.0));
            for r in [p1, p2, p3] {
                painter.rect_stroke(r, CornerRadius::ZERO, thin, StrokeKind::Inside);
                painter.rect_filled(r.shrink(r.width() * 0.3), CornerRadius::ZERO, color);
            }
            painter.rect_filled(Rect::from_min_size(c + Vec2::new(s * 0.2, s * 0.2), Vec2::splat(s * 0.35)), CornerRadius::ZERO, color);
            painter.rect_filled(Rect::from_min_size(c + Vec2::new(s * 0.6, s * 0.6), Vec2::splat(s * 0.35)), CornerRadius::ZERO, color);
            painter.rect_filled(Rect::from_min_size(c + Vec2::new(s * 0.15, s * 0.65), Vec2::splat(s * 0.25)), CornerRadius::ZERO, color);
        }
        Icon::DataMatrix => {
            let box_r = Rect::from_center_size(c, Vec2::splat(s * 1.8));
            painter.line_segment([box_r.left_top(), box_r.left_bottom()], Stroke::new(2.0_f32, color));
            painter.line_segment([box_r.left_bottom(), box_r.right_bottom()], Stroke::new(2.0_f32, color));
            let step = box_r.width() / 4.0;
            for r in 0..4 {
                for col in 0..4 {
                    if (r + col) % 2 == 0 {
                        let cell = Rect::from_min_size(box_r.min + Vec2::new(col as f32 * step, r as f32 * step), Vec2::splat(step * 0.85));
                        painter.rect_filled(cell, CornerRadius::ZERO, color);
                    }
                }
            }
        }
        Icon::Pdf417 => {
            let box_r = Rect::from_center_size(c, Vec2::new(s * 2.0, s * 1.1));
            for row in 0..3 {
                let y = box_r.top() + (row as f32 + 0.5) * box_r.height() / 3.0;
                painter.line_segment([Pos2::new(box_r.left(), y), Pos2::new(box_r.left() + 3.0, y)], Stroke::new(2.2_f32, color));
                painter.line_segment([Pos2::new(box_r.left() + 5.0, y), Pos2::new(box_r.right() - 4.0, y)], Stroke::new(1.5_f32, color));
                painter.line_segment([Pos2::new(box_r.right() - 2.0, y), Pos2::new(box_r.right(), y)], Stroke::new(2.0_f32, color));
            }
        }
        Icon::Picture => {
            let r = Rect::from_center_size(c, Vec2::new(s * 1.9, s * 1.55));
            painter.rect_stroke(r, CornerRadius::same(2), stroke, StrokeKind::Inside);
            painter.circle_filled(r.left_top() + Vec2::new(r.width() * 0.3, r.height() * 0.32), s * 0.2, color);
            let pts = vec![
                r.left_bottom() + Vec2::new(2.0, -1.5),
                r.center() + Vec2::new(-s * 0.15, -s * 0.05),
                r.center() + Vec2::new(s * 0.15, s * 0.25),
                r.center() + Vec2::new(s * 0.5, -s * 0.15),
                r.right_bottom() + Vec2::new(-2.0, -1.5),
            ];
            painter.add(egui::Shape::line(pts, stroke));
        }
        Icon::Rect => {
            painter.rect_stroke(Rect::from_center_size(c, Vec2::new(s * 1.9, s * 1.4)), CornerRadius::same(1), stroke, StrokeKind::Inside);
        }
        Icon::RoundRect => {
            painter.rect_stroke(Rect::from_center_size(c, Vec2::new(s * 1.9, s * 1.4)), CornerRadius::same(4), stroke, StrokeKind::Inside);
        }
        Icon::Ellipse => {
            painter.circle_stroke(c, s * 0.85, stroke);
        }
        Icon::Line => {
            painter.line_segment([c + Vec2::new(-s * 0.9, s * 0.7), c + Vec2::new(s * 0.9, -s * 0.7)], Stroke::new(2.0_f32, color));
        }
        Icon::Triangle => {
            let pts = vec![c + Vec2::new(0.0, -s * 0.85), c + Vec2::new(s * 0.95, s * 0.8), c + Vec2::new(-s * 0.95, s * 0.8)];
            painter.add(egui::Shape::closed_line(pts, stroke));
        }
        Icon::Diamond => {
            let pts = vec![c + Vec2::new(0.0, -s * 0.9), c + Vec2::new(s * 0.9, 0.0), c + Vec2::new(0.0, s * 0.9), c + Vec2::new(-s * 0.9, 0.0)];
            painter.add(egui::Shape::closed_line(pts, stroke));
        }
        Icon::Table => {
            let r = Rect::from_center_size(c, Vec2::new(s * 1.9, s * 1.6));
            painter.rect_stroke(r, CornerRadius::same(1), stroke, StrokeKind::Inside);
            painter.line_segment([Pos2::new(r.left(), r.top() + r.height() * 0.35), Pos2::new(r.right(), r.top() + r.height() * 0.35)], stroke);
            painter.line_segment([Pos2::new(r.left(), r.top() + r.height() * 0.68), Pos2::new(r.right(), r.top() + r.height() * 0.68)], thin);
            painter.line_segment([Pos2::new(r.center().x, r.top()), Pos2::new(r.center().x, r.bottom())], thin);
        }
        Icon::Database => {
            let top = c + Vec2::new(0.0, -s * 0.55);
            let bot = c + Vec2::new(0.0, s * 0.55);
            let rx = s * 0.78;
            let ry = s * 0.28;
            painter.rect_stroke(Rect::from_min_max(Pos2::new(c.x - rx, top.y), Pos2::new(c.x + rx, bot.y)), CornerRadius::same(2), stroke, StrokeKind::Inside);
            painter.add(egui::Shape::ellipse_stroke(top, Vec2::new(rx, ry), stroke));
            painter.add(egui::Shape::ellipse_stroke(c, Vec2::new(rx, ry * 0.8), thin));
        }
        Icon::Print => {
            let body = Rect::from_center_size(c + Vec2::new(0.0, s * 0.1), Vec2::new(s * 1.9, s * 0.95));
            let top = Rect::from_center_size(c + Vec2::new(0.0, -s * 0.62), Vec2::new(s * 1.25, s * 0.55));
            let paper = Rect::from_center_size(c + Vec2::new(0.0, s * 0.65), Vec2::new(s * 1.2, s * 0.6));
            painter.rect_stroke(top, CornerRadius::ZERO, thin, StrokeKind::Inside);
            painter.rect_filled(body, CornerRadius::same(2), color);
            painter.rect_filled(paper, CornerRadius::ZERO, Color32::WHITE);
            painter.rect_stroke(paper, CornerRadius::ZERO, thin, StrokeKind::Inside);
        }
        Icon::Preview => {
            let doc = Rect::from_center_size(c + Vec2::new(-s * 0.2, 0.0), Vec2::new(s * 1.25, s * 1.7));
            painter.rect_stroke(doc, CornerRadius::same(2), thin, StrokeKind::Inside);
            painter.circle_stroke(c + Vec2::new(s * 0.32, s * 0.22), s * 0.42, stroke);
            painter.line_segment([c + Vec2::new(s * 0.6, s * 0.52), c + Vec2::new(s * 0.95, s * 0.88)], Stroke::new(1.8_f32, color));
        }
        Icon::NewDoc => {
            let doc = Rect::from_center_size(c, Vec2::new(s * 1.35, s * 1.8));
            painter.rect_stroke(doc, CornerRadius::same(2), stroke, StrokeKind::Inside);
            painter.line_segment([c + Vec2::new(-s * 0.35, 0.0), c + Vec2::new(s * 0.35, 0.0)], stroke);
            painter.line_segment([c + Vec2::new(0.0, -s * 0.35), c + Vec2::new(0.0, s * 0.35)], stroke);
        }
        Icon::Open => {
            let folder = Rect::from_center_size(c + Vec2::new(0.0, s * 0.15), Vec2::new(s * 1.8, s * 1.25));
            painter.rect_stroke(folder, CornerRadius::same(2), stroke, StrokeKind::Inside);
            painter.line_segment([folder.left_top(), folder.left_top() + Vec2::new(s * 0.7, -s * 0.3)], stroke);
        }
        Icon::Save => {
            let r = Rect::from_center_size(c, Vec2::splat(s * 1.75));
            painter.rect_stroke(r, CornerRadius::same(2), stroke, StrokeKind::Inside);
            painter.rect_filled(Rect::from_min_size(r.left_top() + Vec2::new(s * 0.32, 0.0), Vec2::new(s * 1.0, s * 0.55)), CornerRadius::ZERO, color);
            painter.rect_stroke(Rect::from_center_size(c + Vec2::new(0.0, s * 0.38), Vec2::new(s * 1.05, s * 0.65)), CornerRadius::ZERO, thin, StrokeKind::Inside);
        }
        Icon::Copy | Icon::Duplicate => {
            let b = Rect::from_center_size(c + Vec2::new(-s * 0.22, -s * 0.22), Vec2::new(s * 1.1, s * 1.25));
            let f = Rect::from_center_size(c + Vec2::new(s * 0.25, s * 0.25), Vec2::new(s * 1.1, s * 1.25));
            painter.rect_stroke(b, CornerRadius::same(1), thin, StrokeKind::Inside);
            painter.rect_stroke(f, CornerRadius::same(1), stroke, StrokeKind::Inside);
        }
        Icon::Paste => {
            let board = Rect::from_center_size(c + Vec2::new(0.0, s * 0.1), Vec2::new(s * 1.4, s * 1.6));
            painter.rect_stroke(board, CornerRadius::same(2), stroke, StrokeKind::Inside);
            painter.rect_filled(Rect::from_center_size(c + Vec2::new(0.0, -s * 0.72), Vec2::new(s * 0.8, s * 0.32)), CornerRadius::same(1), color);
        }
        Icon::Delete => {
            let b = Rect::from_center_size(c + Vec2::new(0.0, s * 0.15), Vec2::new(s * 1.2, s * 1.4));
            painter.rect_stroke(b, CornerRadius::same(1), stroke, StrokeKind::Inside);
            painter.line_segment([c + Vec2::new(-s * 0.85, -s * 0.55), c + Vec2::new(s * 0.85, -s * 0.55)], stroke);
            painter.line_segment([c + Vec2::new(-s * 0.25, -s * 0.2), c + Vec2::new(-s * 0.25, s * 0.55)], thin);
            painter.line_segment([c + Vec2::new(s * 0.25, -s * 0.2), c + Vec2::new(s * 0.25, s * 0.55)], thin);
        }
        Icon::Clock => {
            painter.circle_stroke(c, s * 0.85, stroke);
            painter.line_segment([c, c + Vec2::new(0.0, -s * 0.5)], stroke);
            painter.line_segment([c, c + Vec2::new(s * 0.4, s * 0.15)], stroke);
        }
        Icon::Serial => {
            painter.text(c, egui::Align2::CENTER_CENTER, "123", egui::FontId::proportional(s * 1.05), color);
        }
        Icon::PageSetup => {
            let r = Rect::from_center_size(c, Vec2::new(s * 1.45, s * 1.85));
            painter.rect_stroke(r, CornerRadius::same(2), stroke, StrokeKind::Inside);
            painter.line_segment([Pos2::new(r.left() + 3.0, r.top() + 4.0), Pos2::new(r.right() - 3.0, r.top() + 4.0)], thin);
            painter.line_segment([Pos2::new(r.left() + 3.0, r.top() + 4.0), Pos2::new(r.left() + 3.0, r.bottom() - 4.0)], thin);
        }
        Icon::Code => {
            painter.add(egui::Shape::line(vec![c + Vec2::new(-s * 0.3, -s * 0.55), c + Vec2::new(-s * 0.85, 0.0), c + Vec2::new(-s * 0.3, s * 0.55)], stroke));
            painter.add(egui::Shape::line(vec![c + Vec2::new(s * 0.3, -s * 0.55), c + Vec2::new(s * 0.85, 0.0), c + Vec2::new(s * 0.3, s * 0.55)], stroke));
        }
        Icon::Forms => {
            let r = Rect::from_center_size(c, Vec2::new(s * 1.9, s * 1.6));
            painter.rect_stroke(r, CornerRadius::same(2), stroke, StrokeKind::Inside);
            painter.rect_filled(Rect::from_min_size(r.left_top() + Vec2::new(2.0, 3.0), Vec2::new(r.width() - 4.0, 3.0)), CornerRadius::ZERO, color);
            painter.rect_stroke(Rect::from_min_size(r.left_top() + Vec2::new(3.0, 8.0), Vec2::new(r.width() - 6.0, 4.0)), CornerRadius::ZERO, thin, StrokeKind::Inside);
        }
        Icon::Templates => {
            let q = s * 0.82;
            painter.rect_stroke(Rect::from_min_size(c + Vec2::new(-s, -s), Vec2::splat(q)), CornerRadius::same(2), thin, StrokeKind::Inside);
            painter.rect_stroke(Rect::from_min_size(c + Vec2::new(s * 0.1, -s), Vec2::splat(q)), CornerRadius::same(2), thin, StrokeKind::Inside);
            painter.rect_stroke(Rect::from_min_size(c + Vec2::new(-s, s * 0.1), Vec2::splat(q)), CornerRadius::same(2), thin, StrokeKind::Inside);
            painter.rect_filled(Rect::from_min_size(c + Vec2::new(s * 0.1, s * 0.1), Vec2::splat(q)), CornerRadius::same(2), color);
        }
        Icon::AlignL => {
            painter.line_segment([c + Vec2::new(-s * 0.8, -s * 0.8), c + Vec2::new(-s * 0.8, s * 0.8)], stroke);
            painter.rect_filled(Rect::from_min_size(c + Vec2::new(-s * 0.55, -s * 0.5), Vec2::new(s * 1.3, s * 0.35)), CornerRadius::same(1), color);
            painter.rect_filled(Rect::from_min_size(c + Vec2::new(-s * 0.55, s * 0.1), Vec2::new(s * 0.85, s * 0.35)), CornerRadius::same(1), color);
        }
        Icon::AlignC => {
            painter.line_segment([c + Vec2::new(0.0, -s * 0.85), c + Vec2::new(0.0, s * 0.85)], thin);
            painter.rect_filled(Rect::from_center_size(c + Vec2::new(0.0, -s * 0.32), Vec2::new(s * 1.5, s * 0.35)), CornerRadius::same(1), color);
            painter.rect_filled(Rect::from_center_size(c + Vec2::new(0.0, s * 0.3), Vec2::new(s * 0.95, s * 0.35)), CornerRadius::same(1), color);
        }
        Icon::AlignR => {
            painter.line_segment([c + Vec2::new(s * 0.8, -s * 0.8), c + Vec2::new(s * 0.8, s * 0.8)], stroke);
            painter.rect_filled(Rect::from_min_size(c + Vec2::new(-s * 0.75, -s * 0.5), Vec2::new(s * 1.3, s * 0.35)), CornerRadius::same(1), color);
            painter.rect_filled(Rect::from_min_size(c + Vec2::new(-s * 0.3, s * 0.1), Vec2::new(s * 0.85, s * 0.35)), CornerRadius::same(1), color);
        }
        Icon::AlignT => {
            painter.line_segment([c + Vec2::new(-s * 0.8, -s * 0.8), c + Vec2::new(s * 0.8, -s * 0.8)], stroke);
            painter.rect_filled(Rect::from_min_size(c + Vec2::new(-s * 0.5, -s * 0.55), Vec2::new(s * 0.35, s * 1.3)), CornerRadius::same(1), color);
            painter.rect_filled(Rect::from_min_size(c + Vec2::new(s * 0.1, -s * 0.55), Vec2::new(s * 0.35, s * 0.85)), CornerRadius::same(1), color);
        }
        Icon::AlignM => {
            painter.line_segment([c + Vec2::new(-s * 0.85, 0.0), c + Vec2::new(s * 0.85, 0.0)], thin);
            painter.rect_filled(Rect::from_center_size(c + Vec2::new(-s * 0.32, 0.0), Vec2::new(s * 0.35, s * 1.5)), CornerRadius::same(1), color);
            painter.rect_filled(Rect::from_center_size(c + Vec2::new(s * 0.3, 0.0), Vec2::new(s * 0.35, s * 0.95)), CornerRadius::same(1), color);
        }
        Icon::AlignB => {
            painter.line_segment([c + Vec2::new(-s * 0.8, s * 0.8), c + Vec2::new(s * 0.8, s * 0.8)], stroke);
            painter.rect_filled(Rect::from_min_size(c + Vec2::new(-s * 0.5, -s * 0.75), Vec2::new(s * 0.35, s * 1.3)), CornerRadius::same(1), color);
            painter.rect_filled(Rect::from_min_size(c + Vec2::new(s * 0.1, -s * 0.3), Vec2::new(s * 0.35, s * 0.85)), CornerRadius::same(1), color);
        }
        Icon::Rotate => {
            painter.circle_stroke(c, s * 0.65, stroke);
            painter.line_segment([c + Vec2::new(s * 0.35, -s * 0.75), c + Vec2::new(s * 0.85, -s * 0.3)], stroke);
            painter.line_segment([c + Vec2::new(s * 0.35, -s * 0.75), c + Vec2::new(s * 0.2, -s * 0.25)], stroke);
        }
        Icon::Lock => {
            painter.rect_stroke(Rect::from_center_size(c + Vec2::new(0.0, s * 0.25), Vec2::new(s * 1.3, s * 1.0)), CornerRadius::same(2), stroke, StrokeKind::Inside);
            painter.circle_stroke(c + Vec2::new(0.0, -s * 0.4), s * 0.35, thin);
        }
        Icon::Sparkle => {
            painter.line_segment([c + Vec2::new(0.0, -s * 0.9), c + Vec2::new(0.0, s * 0.9)], stroke);
            painter.line_segment([c + Vec2::new(-s * 0.9, 0.0), c + Vec2::new(s * 0.9, 0.0)], stroke);
            painter.line_segment([c + Vec2::new(-s * 0.5, -s * 0.5), c + Vec2::new(s * 0.5, s * 0.5)], thin);
            painter.line_segment([c + Vec2::new(s * 0.5, -s * 0.5), c + Vec2::new(-s * 0.5, s * 0.5)], thin);
        }
        Icon::MatchSize => {
            let r1 = Rect::from_min_size(c + Vec2::new(-s * 0.9, -s * 0.65), Vec2::new(s * 0.75, s * 1.3));
            let r2 = Rect::from_min_size(c + Vec2::new(s * 0.15, -s * 0.65), Vec2::new(s * 0.75, s * 1.3));
            painter.rect_stroke(r1, CornerRadius::same(1), stroke, StrokeKind::Inside);
            painter.rect_stroke(r2, CornerRadius::same(1), stroke, StrokeKind::Inside);
            painter.line_segment([c + Vec2::new(-s * 0.15, 0.0), c + Vec2::new(s * 0.15, 0.0)], thin);
        }
        Icon::SpaceH => {
            painter.rect_filled(Rect::from_center_size(c + Vec2::new(-s * 0.72, 0.0), Vec2::new(s * 0.32, s * 1.4)), CornerRadius::same(1), color);
            painter.rect_filled(Rect::from_center_size(c, Vec2::new(s * 0.32, s * 1.4)), CornerRadius::same(1), color);
            painter.rect_filled(Rect::from_center_size(c + Vec2::new(s * 0.72, 0.0), Vec2::new(s * 0.32, s * 1.4)), CornerRadius::same(1), color);
        }
        Icon::SpaceV => {
            painter.rect_filled(Rect::from_center_size(c + Vec2::new(0.0, -s * 0.72), Vec2::new(s * 1.4, s * 0.32)), CornerRadius::same(1), color);
            painter.rect_filled(Rect::from_center_size(c, Vec2::new(s * 1.4, s * 0.32)), CornerRadius::same(1), color);
            painter.rect_filled(Rect::from_center_size(c + Vec2::new(0.0, s * 0.72), Vec2::new(s * 1.4, s * 0.32)), CornerRadius::same(1), color);
        }
        Icon::Cut => {
            painter.circle_stroke(c + Vec2::new(-s * 0.48, s * 0.52), s * 0.3, thin);
            painter.circle_stroke(c + Vec2::new(s * 0.48, s * 0.52), s * 0.3, thin);
            painter.line_segment([c + Vec2::new(-s * 0.32, s * 0.25), c + Vec2::new(s * 0.52, -s * 0.78)], stroke);
            painter.line_segment([c + Vec2::new(s * 0.32, s * 0.25), c + Vec2::new(-s * 0.52, -s * 0.78)], stroke);
        }
        Icon::Undo => {
            painter.add(egui::Shape::line(vec![
                c + Vec2::new(-s * 0.72, -s * 0.22),
                c + Vec2::new(s * 0.28, -s * 0.22),
                c + Vec2::new(s * 0.72, s * 0.2),
                c + Vec2::new(s * 0.25, s * 0.65),
            ], stroke));
            painter.line_segment([c + Vec2::new(-s * 0.72, -s * 0.22), c + Vec2::new(-s * 0.32, -s * 0.62)], stroke);
            painter.line_segment([c + Vec2::new(-s * 0.72, -s * 0.22), c + Vec2::new(-s * 0.32, s * 0.18)], stroke);
        }
        Icon::Redo => {
            painter.add(egui::Shape::line(vec![
                c + Vec2::new(s * 0.72, -s * 0.22),
                c + Vec2::new(-s * 0.28, -s * 0.22),
                c + Vec2::new(-s * 0.72, s * 0.2),
                c + Vec2::new(-s * 0.25, s * 0.65),
            ], stroke));
            painter.line_segment([c + Vec2::new(s * 0.72, -s * 0.22), c + Vec2::new(s * 0.32, -s * 0.62)], stroke);
            painter.line_segment([c + Vec2::new(s * 0.72, -s * 0.22), c + Vec2::new(s * 0.32, s * 0.18)], stroke);
        }
        Icon::ZoomIn => {
            painter.circle_stroke(c + Vec2::new(-s * 0.15, -s * 0.15), s * 0.58, stroke);
            painter.line_segment([c + Vec2::new(s * 0.28, s * 0.28), c + Vec2::new(s * 0.85, s * 0.85)], Stroke::new(1.8_f32, color));
            painter.line_segment([c + Vec2::new(-s * 0.42, -s * 0.15), c + Vec2::new(s * 0.12, -s * 0.15)], thin);
            painter.line_segment([c + Vec2::new(-s * 0.15, -s * 0.42), c + Vec2::new(-s * 0.15, s * 0.12)], thin);
        }
        Icon::ZoomOut => {
            painter.circle_stroke(c + Vec2::new(-s * 0.15, -s * 0.15), s * 0.58, stroke);
            painter.line_segment([c + Vec2::new(s * 0.28, s * 0.28), c + Vec2::new(s * 0.85, s * 0.85)], Stroke::new(1.8_f32, color));
            painter.line_segment([c + Vec2::new(-s * 0.42, -s * 0.15), c + Vec2::new(s * 0.12, -s * 0.15)], thin);
        }
        Icon::Sun => {
            painter.circle_stroke(c, s * 0.42, stroke);
            for k in 0..8 {
                let a = k as f32 * std::f32::consts::TAU / 8.0;
                let dir = Vec2::new(a.cos(), a.sin());
                painter.line_segment([c + dir * (s * 0.62), c + dir * (s * 0.9)], thin);
            }
        }
        Icon::Moon => {
            painter.circle_stroke(c, s * 0.65, stroke);
            painter.circle_filled(c + Vec2::new(s * 0.28, -s * 0.2), s * 0.45, Color32::from_rgb(35, 41, 56));
        }
        Icon::BringFront => {
            let back = Rect::from_center_size(c + Vec2::new(-s * 0.28, s * 0.28), Vec2::splat(s * 1.05));
            let front = Rect::from_center_size(c + Vec2::new(s * 0.22, -s * 0.22), Vec2::splat(s * 1.05));
            painter.rect_stroke(back, CornerRadius::same(1), thin, StrokeKind::Inside);
            painter.rect_filled(front, CornerRadius::same(2), color);
        }
        Icon::SendBack => {
            let back = Rect::from_center_size(c + Vec2::new(-s * 0.22, s * 0.22), Vec2::splat(s * 1.05));
            let front = Rect::from_center_size(c + Vec2::new(s * 0.28, -s * 0.28), Vec2::splat(s * 1.05));
            painter.rect_filled(back, CornerRadius::same(2), color);
            painter.rect_stroke(front, CornerRadius::same(1), thin, StrokeKind::Inside);
        }
        Icon::Group => {
            let r = Rect::from_center_size(c, Vec2::splat(s * 1.8));
            painter.rect_stroke(r, CornerRadius::same(2), thin, StrokeKind::Inside);
            painter.rect_filled(Rect::from_center_size(c + Vec2::new(-s * 0.28, -s * 0.28), Vec2::splat(s * 0.65)), CornerRadius::same(1), color);
            painter.rect_filled(Rect::from_center_size(c + Vec2::new(s * 0.28, s * 0.28), Vec2::splat(s * 0.65)), CornerRadius::same(1), color);
        }
        Icon::Ungroup => {
            painter.rect_stroke(Rect::from_center_size(c + Vec2::new(-s * 0.35, -s * 0.35), Vec2::splat(s * 0.85)), CornerRadius::same(1), stroke, StrokeKind::Inside);
            painter.rect_stroke(Rect::from_center_size(c + Vec2::new(s * 0.35, s * 0.35), Vec2::splat(s * 0.85)), CornerRadius::same(1), stroke, StrokeKind::Inside);
        }
        Icon::CenterH => {
            painter.line_segment([c + Vec2::new(0.0, -s * 0.9), c + Vec2::new(0.0, s * 0.9)], stroke);
            painter.rect_filled(Rect::from_center_size(c, Vec2::new(s * 1.5, s * 0.65)), CornerRadius::same(1), color);
        }
        Icon::CenterV => {
            painter.line_segment([c + Vec2::new(-s * 0.9, 0.0), c + Vec2::new(s * 0.9, 0.0)], stroke);
            painter.rect_filled(Rect::from_center_size(c, Vec2::new(s * 0.65, s * 1.5)), CornerRadius::same(1), color);
        }
    }
}

/// Primary solid blue action button guaranteed to have crisp pure-white text in BOTH Light & Dark themes.
pub fn primary_btn(ui: &mut egui::Ui, label: &str) -> egui::Response {
    ui.add(
        egui::Button::new(egui::RichText::new(label).color(Color32::WHITE).strong())
            .fill(ACCENT_DARK)
            .stroke(Stroke::new(1.0_f32, ACCENT_DARK))
            .corner_radius(CornerRadius::same(7)),
    )
}

/// Compact ribbon button (shorter height so the ribbon fits tightly like modern Excel!).
pub fn ribbon_btn(ui: &mut egui::Ui, icon: Icon, label: &str, active: bool, dark: bool) -> egui::Response {
    let size = Vec2::new(54.0, 48.0);
    let (rect, resp) = ui.allocate_exact_size(size, egui::Sense::click());
    let bg = if active {
        active_pill_bg(dark)
    } else if resp.hovered() {
        if dark { Color32::from_rgb(42, 50, 68) } else { Color32::from_rgb(230, 238, 252) }
    } else {
        Color32::TRANSPARENT
    };
    let fg = if active {
        active_pill_fg(dark)
    } else {
        text_primary(dark)
    };
    ui.painter().rect_filled(rect, CornerRadius::same(6), bg);
    if active {
        ui.painter().rect_stroke(rect, CornerRadius::same(6), Stroke::new(1.0_f32, ACCENT), StrokeKind::Inside);
    }
    let icon_rect = Rect::from_center_size(Pos2::new(rect.center().x, rect.top() + 17.0), Vec2::splat(20.0));
    paint_icon(ui.painter(), icon_rect, icon, fg);
    ui.painter().text(
        Pos2::new(rect.center().x, rect.bottom() - 10.0),
        egui::Align2::CENTER_CENTER,
        label,
        egui::FontId::proportional(10.0),
        fg,
    );
    resp
}

/// Compact curved icon button used inside ribbon groups.
pub fn mini_icon_btn(ui: &mut egui::Ui, icon: Icon, tooltip: &str, active: bool, dark: bool) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(27.0), egui::Sense::click());
    let bg = if active {
        active_pill_bg(dark)
    } else if resp.hovered() {
        if dark { Color32::from_rgb(42, 50, 68) } else { Color32::from_rgb(228, 236, 250) }
    } else {
        Color32::TRANSPARENT
    };
    let fg = if active { active_pill_fg(dark) } else { text_primary(dark) };
    ui.painter().rect_filled(rect, CornerRadius::same(6), bg);
    if active {
        ui.painter().rect_stroke(rect, CornerRadius::same(6), Stroke::new(1.0_f32, ACCENT), StrokeKind::Inside);
    }
    paint_icon(ui.painter(), rect.shrink(5.0), icon, fg);
    resp.on_hover_text(tooltip)
}

pub fn ribbon_group_sep(ui: &mut egui::Ui, _group_name: &str, dark: bool) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(8.0, 48.0), egui::Sense::hover());
    ui.painter().line_segment(
        [Pos2::new(rect.center().x, rect.top() + 6.0), Pos2::new(rect.center().x, rect.bottom() - 6.0)],
        Stroke::new(1.0_f32, border_col(dark)),
    );
}
