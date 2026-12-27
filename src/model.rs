use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Measurement unit used across rulers, inspectors, and page setup.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum Unit {
    #[default]
    Millimeters,
    Inches,
    Points,
}

impl Unit {
    pub fn label(&self) -> &'static str {
        match self {
            Unit::Millimeters => "mm",
            Unit::Inches => "in",
            Unit::Points => "pt",
        }
    }

    pub fn from_mm(&self, mm: f32) -> f32 {
        match self {
            Unit::Millimeters => mm,
            Unit::Inches => mm / 25.4,
            Unit::Points => mm * 72.0 / 25.4,
        }
    }

    pub fn to_mm(&self, val: f32) -> f32 {
        match self {
            Unit::Millimeters => val,
            Unit::Inches => val * 25.4,
            Unit::Points => val * 25.4 / 72.0,
        }
    }

    pub fn all() -> &'static [Unit] {
        &[Unit::Millimeters, Unit::Inches, Unit::Points]
    }
}

/// Printer command language / driver mode (supports standard Windows & major industrial printers).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum PrinterLanguage {
    #[default]
    WindowsPdf,
    Zpl2,
    BradyIndustrial,
    Tspl2,
    SatoSbpl,
    HoneywellDpl,
    Epl2,
}

impl PrinterLanguage {
    pub fn label(&self) -> &'static str {
        match self {
            PrinterLanguage::WindowsPdf => "Windows Driver / PDF",
            PrinterLanguage::Zpl2 => "Zebra ZPL II",
            PrinterLanguage::BradyIndustrial => "Brady Industrial (BPL / ZPL)",
            PrinterLanguage::Tspl2 => "TSC / Godex TSPL2",
            PrinterLanguage::SatoSbpl => "SATO SBPL",
            PrinterLanguage::HoneywellDpl => "Honeywell / Intermec DPL",
            PrinterLanguage::Epl2 => "Eltron EPL2",
        }
    }

    pub fn extension(&self) -> &'static str {
        match self {
            PrinterLanguage::WindowsPdf => "pdf",
            PrinterLanguage::Zpl2 | PrinterLanguage::BradyIndustrial => "zpl",
            PrinterLanguage::Tspl2 => "tspl",
            PrinterLanguage::SatoSbpl => "sbpl",
            PrinterLanguage::HoneywellDpl => "dpl",
            PrinterLanguage::Epl2 => "epl",
        }
    }

    pub fn all() -> &'static [PrinterLanguage] {
        &[
            PrinterLanguage::WindowsPdf,
            PrinterLanguage::Zpl2,
            PrinterLanguage::BradyIndustrial,
            PrinterLanguage::Tspl2,
            PrinterLanguage::SatoSbpl,
            PrinterLanguage::HoneywellDpl,
            PrinterLanguage::Epl2,
        ]
    }
}

/// Industrial thermal print mode / finish style.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum PrintMode {
    #[default]
    TearOff,
    PeelOff,
    Cutter,
    Rewind,
    Batch,
}

impl PrintMode {
    pub fn label(&self) -> &'static str {
        match self {
            Self::TearOff => "Tear Off",
            Self::PeelOff => "Peel Off",
            Self::Cutter => "Auto Cutter",
            Self::Rewind => "Rewind",
            Self::Batch => "Batch",
        }
    }

    pub fn all() -> &'static [PrintMode] {
        &[Self::TearOff, Self::PeelOff, Self::Cutter, Self::Rewind, Self::Batch]
    }
}

/// Industrial thermal media / sensor type.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum MediaType {
    #[default]
    ThermalTransfer,
    DirectThermal,
    GapDieCut,
    BlackMark,
    Continuous,
}

impl MediaType {
    pub fn label(&self) -> &'static str {
        match self {
            Self::ThermalTransfer => "Thermal Transfer (Ribbon)",
            Self::DirectThermal => "Direct Thermal",
            Self::GapDieCut => "Gap / Die-Cut Roll",
            Self::BlackMark => "Black Mark Sensing",
            Self::Continuous => "Continuous Stock",
        }
    }

    pub fn all() -> &'static [MediaType] {
        &[Self::ThermalTransfer, Self::DirectThermal, Self::GapDieCut, Self::BlackMark, Self::Continuous]
    }
}

/// Color stored as sRGBA bytes for easy serialization and rendering.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct RgbaColor {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl RgbaColor {
    pub const BLACK: Self = Self { r: 0, g: 0, b: 0, a: 255 };
    pub const WHITE: Self = Self { r: 255, g: 255, b: 255, a: 255 };
    pub const TRANSPARENT: Self = Self { r: 0, g: 0, b: 0, a: 0 };
    pub const NAVY: Self = Self { r: 15, g: 52, b: 96, a: 255 };
    pub const BLUE: Self = Self { r: 15, g: 108, b: 189, a: 255 };
    pub const RED: Self = Self { r: 196, g: 43, b: 28, a: 255 };
    pub const GREEN: Self = Self { r: 16, g: 124, b: 65, a: 255 };
    pub const AMBER: Self = Self { r: 217, g: 119, b: 6, a: 255 };
    pub const SLATE: Self = Self { r: 71, g: 85, b: 105, a: 255 };
    pub const LIGHT_GRAY: Self = Self { r: 241, g: 245, b: 249, a: 255 };
    pub const BORDER_GRAY: Self = Self { r: 203, g: 213, b: 225, a: 255 };

    pub fn new(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }

    pub fn to_egui(self) -> egui::Color32 {
        egui::Color32::from_rgba_unmultiplied(self.r, self.g, self.b, self.a)
    }

    pub fn from_egui(c: egui::Color32) -> Self {
        Self {
            r: c.r(),
            g: c.g(),
            b: c.b(),
            a: c.a(),
        }
    }

    pub fn to_hex(self) -> String {
        format!("#{:02X}{:02X}{:02X}", self.r, self.g, self.b)
    }

    pub fn to_pdf_rgb(self) -> (f32, f32, f32) {
        (self.r as f32 / 255.0, self.g as f32 / 255.0, self.b as f32 / 255.0)
    }
}

/// Stock layout presets mirroring BarTender's New Document Wizard stock picker.
#[derive(Debug, Clone)]
pub struct StockPreset {
    pub category: &'static str,
    pub name: &'static str,
    pub page_w_mm: f32,
    pub page_h_mm: f32,
    pub label_w_mm: f32,
    pub label_h_mm: f32,
    pub cols: usize,
    pub rows: usize,
    pub margin_left_mm: f32,
    pub margin_top_mm: f32,
    pub gap_h_mm: f32,
    pub gap_v_mm: f32,
    pub corner_radius_mm: f32,
    pub is_sheet: bool,
}

pub fn stock_presets() -> &'static [StockPreset] {
    &[
        StockPreset {
            category: "Thermal Roll",
            name: "4\" × 6\" Shipping Label (101.6 × 152.4 mm)",
            page_w_mm: 101.6,
            page_h_mm: 152.4,
            label_w_mm: 101.6,
            label_h_mm: 152.4,
            cols: 1,
            rows: 1,
            margin_left_mm: 0.0,
            margin_top_mm: 0.0,
            gap_h_mm: 0.0,
            gap_v_mm: 0.0,
            corner_radius_mm: 2.0,
            is_sheet: false,
        },
        StockPreset {
            category: "Thermal Roll",
            name: "4\" × 2\" Product Label (101.6 × 50.8 mm)",
            page_w_mm: 101.6,
            page_h_mm: 50.8,
            label_w_mm: 101.6,
            label_h_mm: 50.8,
            cols: 1,
            rows: 1,
            margin_left_mm: 0.0,
            margin_top_mm: 0.0,
            gap_h_mm: 0.0,
            gap_v_mm: 0.0,
            corner_radius_mm: 1.5,
            is_sheet: false,
        },
        StockPreset {
            category: "Thermal Roll",
            name: "3\" × 2\" Retail Barcode (76.2 × 50.8 mm)",
            page_w_mm: 76.2,
            page_h_mm: 50.8,
            label_w_mm: 76.2,
            label_h_mm: 50.8,
            cols: 1,
            rows: 1,
            margin_left_mm: 0.0,
            margin_top_mm: 0.0,
            gap_h_mm: 0.0,
            gap_v_mm: 0.0,
            corner_radius_mm: 1.5,
            is_sheet: false,
        },
        StockPreset {
            category: "Thermal Roll",
            name: "2.25\" × 1.25\" Zebra Asset (57.2 × 31.8 mm)",
            page_w_mm: 57.2,
            page_h_mm: 31.8,
            label_w_mm: 57.2,
            label_h_mm: 31.8,
            cols: 1,
            rows: 1,
            margin_left_mm: 0.0,
            margin_top_mm: 0.0,
            gap_h_mm: 0.0,
            gap_v_mm: 0.0,
            corner_radius_mm: 1.0,
            is_sheet: false,
        },
        StockPreset {
            category: "Thermal Roll",
            name: "2\" × 1\" Jewelry / Small Part (50.8 × 25.4 mm)",
            page_w_mm: 50.8,
            page_h_mm: 25.4,
            label_w_mm: 50.8,
            label_h_mm: 25.4,
            cols: 1,
            rows: 1,
            margin_left_mm: 0.0,
            margin_top_mm: 0.0,
            gap_h_mm: 0.0,
            gap_v_mm: 0.0,
            corner_radius_mm: 1.0,
            is_sheet: false,
        },
        StockPreset {
            category: "Thermal Roll",
            name: "4\" × 3\" Warehouse Bin (101.6 × 76.2 mm)",
            page_w_mm: 101.6,
            page_h_mm: 76.2,
            label_w_mm: 101.6,
            label_h_mm: 76.2,
            cols: 1,
            rows: 1,
            margin_left_mm: 0.0,
            margin_top_mm: 0.0,
            gap_h_mm: 0.0,
            gap_v_mm: 0.0,
            corner_radius_mm: 2.0,
            is_sheet: false,
        },
        StockPreset {
            category: "Thermal Roll",
            name: "50 × 25 mm Metric Dual-Up (2 across)",
            page_w_mm: 104.0,
            page_h_mm: 25.0,
            label_w_mm: 50.0,
            label_h_mm: 25.0,
            cols: 2,
            rows: 1,
            margin_left_mm: 1.0,
            margin_top_mm: 0.0,
            gap_h_mm: 2.0,
            gap_v_mm: 0.0,
            corner_radius_mm: 1.0,
            is_sheet: false,
        },
        StockPreset {
            category: "Avery / Sheet",
            name: "Avery 5160 Address — Letter (3×10 = 30 up)",
            page_w_mm: 215.9,
            page_h_mm: 279.4,
            label_w_mm: 66.675,
            label_h_mm: 25.4,
            cols: 3,
            rows: 10,
            margin_left_mm: 4.8,
            margin_top_mm: 12.7,
            gap_h_mm: 3.175,
            gap_v_mm: 0.0,
            corner_radius_mm: 1.5,
            is_sheet: true,
        },
        StockPreset {
            category: "Avery / Sheet",
            name: "Avery 5163 Shipping — Letter (2×5 = 10 up)",
            page_w_mm: 215.9,
            page_h_mm: 279.4,
            label_w_mm: 101.6,
            label_h_mm: 50.8,
            cols: 2,
            rows: 5,
            margin_left_mm: 4.0,
            margin_top_mm: 12.7,
            gap_h_mm: 4.7,
            gap_v_mm: 0.0,
            corner_radius_mm: 2.0,
            is_sheet: true,
        },
        StockPreset {
            category: "Avery / Sheet",
            name: "Avery L7160 — A4 (3×7 = 21 up)",
            page_w_mm: 210.0,
            page_h_mm: 297.0,
            label_w_mm: 63.5,
            label_h_mm: 38.1,
            cols: 3,
            rows: 7,
            margin_left_mm: 7.2,
            margin_top_mm: 15.1,
            gap_h_mm: 2.5,
            gap_v_mm: 0.0,
            corner_radius_mm: 1.5,
            is_sheet: true,
        },
        StockPreset {
            category: "Avery / Sheet",
            name: "A4 2×4 Parcel Sheet (8 up)",
            page_w_mm: 210.0,
            page_h_mm: 297.0,
            label_w_mm: 99.1,
            label_h_mm: 67.7,
            cols: 2,
            rows: 4,
            margin_left_mm: 4.7,
            margin_top_mm: 13.1,
            gap_h_mm: 2.4,
            gap_v_mm: 0.0,
            corner_radius_mm: 2.0,
            is_sheet: true,
        },
        StockPreset {
            category: "Card / Badge",
            name: "CR80 ID / Asset Badge (85.6 × 54.0 mm)",
            page_w_mm: 85.6,
            page_h_mm: 54.0,
            label_w_mm: 85.6,
            label_h_mm: 54.0,
            cols: 1,
            rows: 1,
            margin_left_mm: 0.0,
            margin_top_mm: 0.0,
            gap_h_mm: 0.0,
            gap_v_mm: 0.0,
            corner_radius_mm: 3.18,
            is_sheet: false,
        },
        StockPreset {
            category: "Brady / Industrial",
            name: "Brady B-423 2\" x 1\" Asset (50.8 x 25.4 mm)",
            page_w_mm: 50.8,
            page_h_mm: 25.4,
            label_w_mm: 50.8,
            label_h_mm: 25.4,
            cols: 1,
            rows: 1,
            margin_left_mm: 0.0,
            margin_top_mm: 0.0,
            gap_h_mm: 0.0,
            gap_v_mm: 0.0,
            corner_radius_mm: 1.2,
            is_sheet: false,
        },
        StockPreset {
            category: "Brady / Industrial",
            name: "Brady 3\" x 2\" Panel / Wire (76.2 x 50.8 mm)",
            page_w_mm: 76.2,
            page_h_mm: 50.8,
            label_w_mm: 76.2,
            label_h_mm: 50.8,
            cols: 1,
            rows: 1,
            margin_left_mm: 0.0,
            margin_top_mm: 0.0,
            gap_h_mm: 0.0,
            gap_v_mm: 0.0,
            corner_radius_mm: 1.5,
            is_sheet: false,
        },
        StockPreset {
            category: "Brady / Industrial",
            name: "Brady 1\" x 0.5\" PCB Component (25.4 x 12.7 mm)",
            page_w_mm: 25.4,
            page_h_mm: 12.7,
            label_w_mm: 25.4,
            label_h_mm: 12.7,
            cols: 1,
            rows: 1,
            margin_left_mm: 0.0,
            margin_top_mm: 0.0,
            gap_h_mm: 0.0,
            gap_v_mm: 0.0,
            corner_radius_mm: 0.8,
            is_sheet: false,
        },
        StockPreset {
            category: "Brady / Industrial",
            name: "Brady 4\" x 2\" Equipment ID (101.6 x 50.8 mm)",
            page_w_mm: 101.6,
            page_h_mm: 50.8,
            label_w_mm: 101.6,
            label_h_mm: 50.8,
            cols: 1,
            rows: 1,
            margin_left_mm: 0.0,
            margin_top_mm: 0.0,
            gap_h_mm: 0.0,
            gap_v_mm: 0.0,
            corner_radius_mm: 1.8,
            is_sheet: false,
        },
    ]
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum PrintOrder {
    #[default]
    LeftToRightTopToBottom,
    TopToBottomLeftToRight,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum LabelShape {
    #[default]
    RoundedRect,
    Rectangle,
    Ellipse,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PageSetup {
    pub stock_name: String,
    pub is_sheet: bool,
    pub page_w_mm: f32,
    pub page_h_mm: f32,
    pub label_w_mm: f32,
    pub label_h_mm: f32,
    pub cols: usize,
    pub rows: usize,
    pub margin_left_mm: f32,
    pub margin_top_mm: f32,
    pub margin_right_mm: f32,
    pub margin_bottom_mm: f32,
    pub gap_h_mm: f32,
    pub gap_v_mm: f32,
    pub unprintable_margin_mm: f32,
    pub corner_radius_mm: f32,
    pub shape: LabelShape,
    pub print_order: PrintOrder,
    pub background: RgbaColor,
    pub dpi: u32,
    pub printer_name: String,
    pub printer_language: PrinterLanguage,
    pub show_crop_marks: bool,
}

impl Default for PageSetup {
    fn default() -> Self {
        Self {
            stock_name: "4\" × 2\" Product Label (101.6 × 50.8 mm)".to_string(),
            is_sheet: false,
            page_w_mm: 101.6,
            page_h_mm: 50.8,
            label_w_mm: 101.6,
            label_h_mm: 50.8,
            cols: 1,
            rows: 1,
            margin_left_mm: 0.0,
            margin_top_mm: 0.0,
            margin_right_mm: 0.0,
            margin_bottom_mm: 0.0,
            gap_h_mm: 2.0,
            gap_v_mm: 3.0,
            unprintable_margin_mm: 2.0,
            corner_radius_mm: 1.5,
            shape: LabelShape::RoundedRect,
            print_order: PrintOrder::LeftToRightTopToBottom,
            background: RgbaColor::WHITE,
            dpi: 300,
            printer_name: "Microsoft Print to PDF".to_string(),
            printer_language: PrinterLanguage::WindowsPdf,
            show_crop_marks: false,
        }
    }
}

impl PageSetup {
    pub fn apply_preset(&mut self, p: &StockPreset) {
        self.stock_name = p.name.to_string();
        self.is_sheet = p.is_sheet;
        self.page_w_mm = p.page_w_mm;
        self.page_h_mm = p.page_h_mm;
        self.label_w_mm = p.label_w_mm;
        self.label_h_mm = p.label_h_mm;
        self.cols = p.cols.max(1);
        self.rows = p.rows.max(1);
        self.margin_left_mm = p.margin_left_mm;
        self.margin_top_mm = p.margin_top_mm;
        self.gap_h_mm = p.gap_h_mm;
        self.gap_v_mm = p.gap_v_mm;
        self.corner_radius_mm = p.corner_radius_mm;
    }

    pub fn labels_per_page(&self) -> usize {
        self.cols.max(1) * self.rows.max(1)
    }

    /// Vertical Pitch = Label Height + Vertical Gap between two consecutive labels on a roll.
    pub fn pitch_v_mm(&self) -> f32 {
        self.label_h_mm.max(1.0) + self.gap_v_mm.max(0.0)
    }

    /// Horizontal Pitch = Label Width + Horizontal Gap between two side-by-side labels.
    pub fn pitch_h_mm(&self) -> f32 {
        self.label_w_mm.max(1.0) + self.gap_h_mm.max(0.0)
    }

    pub fn label_origin_on_page(&self, slot_index: usize) -> (f32, f32) {
        let cols = self.cols.max(1);
        let rows = self.rows.max(1);
        let (c, r) = match self.print_order {
            PrintOrder::LeftToRightTopToBottom => (slot_index % cols, slot_index / cols),
            PrintOrder::TopToBottomLeftToRight => (slot_index / rows, slot_index % rows),
        };
        let x = self.margin_left_mm + c as f32 * (self.label_w_mm + self.gap_h_mm);
        let y = self.margin_top_mm + r as f32 * (self.label_h_mm + self.gap_v_mm);
        (x, y)
    }
}

/// Layer matching BarTender's Layers panel (visibility, printable, locked).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Layer {
    pub id: String,
    pub name: String,
    pub visible: bool,
    pub printable: bool,
    pub locked: bool,
}

impl Layer {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            name: name.into(),
            visible: true,
            printable: true,
            locked: false,
        }
    }
}

/// Supported 1D and 2D barcode symbologies.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum BarcodeSymbology {
    #[default]
    Code128,
    Gs1_128,
    Code39,
    Code93,
    Ean13,
    Ean8,
    UpcA,
    UpcE,
    Itf,
    Codabar,
    QrCode,
    DataMatrix,
    Pdf417,
    Aztec,
}

impl BarcodeSymbology {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Code128 => "Code 128",
            Self::Gs1_128 => "GS1-128",
            Self::Code39 => "Code 39",
            Self::Code93 => "Code 93",
            Self::Ean13 => "EAN-13",
            Self::Ean8 => "EAN-8",
            Self::UpcA => "UPC-A",
            Self::UpcE => "UPC-E",
            Self::Itf => "ITF / Interleaved 2 of 5",
            Self::Codabar => "Codabar",
            Self::QrCode => "QR Code (2D)",
            Self::DataMatrix => "Data Matrix ECC 200 (2D)",
            Self::Pdf417 => "PDF417 (2D Stacked)",
            Self::Aztec => "Aztec Code (2D)",
        }
    }

    pub fn is_2d(&self) -> bool {
        matches!(self, Self::QrCode | Self::DataMatrix | Self::Pdf417 | Self::Aztec)
    }

    pub fn is_square_2d(&self) -> bool {
        matches!(self, Self::QrCode | Self::DataMatrix | Self::Aztec)
    }

    pub fn default_sample(&self) -> &'static str {
        match self {
            Self::Code128 => "OT-2026-001",
            Self::Gs1_128 => "0101234567890128",
            Self::Code39 => "ITEM-1234",
            Self::Code93 => "CODE93TEST",
            Self::Ean13 => "5901234123457",
            Self::Ean8 => "96385074",
            Self::UpcA => "012345678905",
            Self::UpcE => "01234565",
            Self::Itf => "1234567890",
            Self::Codabar => "A123456B",
            Self::QrCode => "https://example.com/item/1001",
            Self::DataMatrix => "(01)00812345678901",
            Self::Pdf417 => "OPENTENDER|ORDER:88401|QTY:24",
            Self::Aztec => "OPENTENDER-AZTEC-2026",
        }
    }

    pub fn all() -> &'static [BarcodeSymbology] {
        &[
            Self::Code128,
            Self::Gs1_128,
            Self::Code39,
            Self::Code93,
            Self::Ean13,
            Self::Ean8,
            Self::UpcA,
            Self::UpcE,
            Self::Itf,
            Self::Codabar,
            Self::QrCode,
            Self::DataMatrix,
            Self::Pdf417,
            Self::Aztec,
        ]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum QrEcLevel {
    L,
    #[default]
    M,
    Q,
    H,
}

impl QrEcLevel {
    pub fn label(&self) -> &'static str {
        match self {
            Self::L => "L (7%)",
            Self::M => "M (15%)",
            Self::Q => "Q (25%)",
            Self::H => "H (30%)",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum TextAlign {
    #[default]
    Left,
    Center,
    Right,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum ShapeKind {
    #[default]
    Rectangle,
    RoundedRect,
    Ellipse,
    Triangle,
    Diamond,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum LineStyle {
    #[default]
    Solid,
    Dashed,
    Dotted,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum ImageFit {
    #[default]
    Contain,
    Cover,
    Stretch,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum CaseTransform {
    #[default]
    None,
    Upper,
    Lower,
    Title,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum SerialIncrementMode {
    #[default]
    PerLabel,
    PerCopy,
    PerRecord,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SerializationConfig {
    pub enabled: bool,
    pub step: i64,
    pub pad_width: usize,
    pub pad_char: char,
    pub reset_after: u32,
    pub mode: SerialIncrementMode,
    pub preserve_prefix: bool,
}

impl Default for SerializationConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            step: 1,
            pad_width: 4,
            pad_char: '0',
            reset_after: 0,
            mode: SerialIncrementMode::PerLabel,
            preserve_prefix: true,
        }
    }
}

/// Data transforms matching BarTender's Transforms tab.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DataTransforms {
    pub prefix: String,
    pub suffix: String,
    pub case: CaseTransform,
    pub trim: bool,
    pub strip_non_alnum: bool,
    pub find_text: String,
    pub replace_text: String,
    pub substring_start: usize,
    pub substring_len: usize, // 0 = full remaining string
    pub serialization: SerializationConfig,
}

impl DataTransforms {
    pub fn apply(&self, input: &str, serial_index: i64) -> String {
        let mut s = input.to_string();

        if self.serialization.enabled {
            let step = self.serialization.step;
            let offset = serial_index * step;
            if let Some(pos) = s.rfind(|c: char| !c.is_ascii_digit()) {
                let (pre, num_str) = s.split_at(pos + 1);
                if let Ok(base) = num_str.parse::<i64>() {
                    let mut next = base + offset;
                    if self.serialization.reset_after > 0 {
                        let r = self.serialization.reset_after as i64;
                        next = base + ((serial_index % r) * step);
                    }
                    let width = self.serialization.pad_width.max(num_str.len());
                    if self.serialization.preserve_prefix {
                        s = format!("{pre}{:0>width$}", next.max(0), width = width);
                    } else {
                        s = format!("{:0>width$}", next.max(0), width = width);
                    }
                }
            } else if let Ok(base) = s.parse::<i64>() {
                let mut next = base + offset;
                if self.serialization.reset_after > 0 {
                    let r = self.serialization.reset_after as i64;
                    next = base + ((serial_index % r) * step);
                }
                let width = self.serialization.pad_width.max(s.len());
                s = format!("{:0>width$}", next.max(0), width = width);
            }
        }

        if self.trim {
            s = s.trim().to_string();
        }
        if !self.find_text.is_empty() {
            s = s.replace(&self.find_text, &self.replace_text);
        }
        if self.strip_non_alnum {
            s = s.chars().filter(|c| c.is_alphanumeric() || *c == '-' || *c == ' ').collect();
        }
        if self.substring_start > 0 || self.substring_len > 0 {
            let chars: Vec<char> = s.chars().collect();
            let start = self.substring_start.min(chars.len());
            let end = if self.substring_len > 0 {
                (start + self.substring_len).min(chars.len())
            } else {
                chars.len()
            };
            s = chars[start..end].iter().collect();
        }
        s = match self.case {
            CaseTransform::None => s,
            CaseTransform::Upper => s.to_uppercase(),
            CaseTransform::Lower => s.to_lowercase(),
            CaseTransform::Title => to_title_case(&s),
        };
        if !self.prefix.is_empty() || !self.suffix.is_empty() {
            s = format!("{}{}{}", self.prefix, s, self.suffix);
        }
        s
    }
}

fn to_title_case(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut new_word = true;
    for c in s.chars() {
        if c.is_whitespace() || c == '-' || c == '_' {
            out.push(c);
            new_word = true;
        } else if new_word {
            out.extend(c.to_uppercase());
            new_word = false;
        } else {
            out.extend(c.to_lowercase());
        }
    }
    out
}

/// Source binding for any text, barcode, table cell, or image path object.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum DataSource {
    Embedded { value: String },
    DatabaseField { column: String, fallback: String },
    Named { name: String },
    Clock { format: String },
    /// Composite template like "SKU: {{SKU}} | Qty: {{Copies}}"
    Template { pattern: String },
}

impl Default for DataSource {
    fn default() -> Self {
        Self::Embedded {
            value: "Sample Text".to_string(),
        }
    }
}

impl DataSource {
    pub fn kind_label(&self) -> &'static str {
        match self {
            Self::Embedded { .. } => "Embedded Data",
            Self::DatabaseField { .. } => "Database Field",
            Self::Named { .. } => "Named Data Source",
            Self::Clock { .. } => "Clock / Date / Time",
            Self::Template { .. } => "Multi-Part / Formula",
        }
    }

    pub fn display_token(&self) -> String {
        match self {
            Self::Embedded { value } => value.clone(),
            Self::DatabaseField { column, .. } => format!("«{column}»"),
            Self::Named { name } => format!("⟨{name}⟩"),
            Self::Clock { format } => format!("[Clock: {format}]"),
            Self::Template { pattern } => pattern.clone(),
        }
    }

    pub fn linked_column(&self) -> Option<&str> {
        match self {
            Self::DatabaseField { column, .. } => Some(column.as_str()),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TextProps {
    pub font_family: String,
    pub font_size_pt: f32,
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
    pub color: RgbaColor,
    pub align: TextAlign,
    pub wrap: bool,
    pub auto_fit: bool,
    pub line_height: f32,
    pub inverse_bg: Option<RgbaColor>,
}

impl Default for TextProps {
    fn default() -> Self {
        Self {
            font_family: "Segoe UI".to_string(),
            font_size_pt: 10.0,
            bold: false,
            italic: false,
            underline: false,
            color: RgbaColor::BLACK,
            align: TextAlign::Left,
            wrap: true,
            auto_fit: false,
            line_height: 1.2,
            inverse_bg: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BarcodeProps {
    pub symbology: BarcodeSymbology,
    pub show_human_readable: bool,
    pub hr_font_size_pt: f32,
    pub quiet_zone_modules: u32,
    pub fg_color: RgbaColor,
    pub bg_color: RgbaColor,
    pub qr_ec: QrEcLevel,
    pub show_border: bool,
}

impl Default for BarcodeProps {
    fn default() -> Self {
        Self {
            symbology: BarcodeSymbology::Code128,
            show_human_readable: true,
            hr_font_size_pt: 8.0,
            quiet_zone_modules: 2,
            fg_color: RgbaColor::BLACK,
            bg_color: RgbaColor::WHITE,
            qr_ec: QrEcLevel::M,
            show_border: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShapeProps {
    pub kind: ShapeKind,
    pub fill: Option<RgbaColor>,
    pub stroke: RgbaColor,
    pub stroke_width_mm: f32,
    pub corner_radius_mm: f32,
    pub line_style: LineStyle,
}

impl Default for ShapeProps {
    fn default() -> Self {
        Self {
            kind: ShapeKind::Rectangle,
            fill: None,
            stroke: RgbaColor::BLACK,
            stroke_width_mm: 0.4,
            corner_radius_mm: 1.5,
            line_style: LineStyle::Solid,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LineProps {
    pub stroke: RgbaColor,
    pub stroke_width_mm: f32,
    pub line_style: LineStyle,
    /// When true, draws from bottom-left to top-right inside bounding box; else top-left to bottom-right.
    pub flip_vertical: bool,
}

impl Default for LineProps {
    fn default() -> Self {
        Self {
            stroke: RgbaColor::BLACK,
            stroke_width_mm: 0.45,
            line_style: LineStyle::Solid,
            flip_vertical: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImageProps {
    pub path: String,
    /// Optional embedded PNG bytes in base64 so template files remain self-contained.
    pub embedded_base64: Option<String>,
    pub fit: ImageFit,
    pub grayscale: bool,
    pub threshold_thermal: bool,
    pub threshold_level: u8,
    pub opacity: f32,
    pub border: bool,
    #[serde(default = "default_true")]
    pub lock_aspect_ratio: bool,
    #[serde(default)]
    pub natural_w_px: u32,
    #[serde(default)]
    pub natural_h_px: u32,
    #[serde(default = "default_true")]
    pub hd_quality: bool,
}

fn default_true() -> bool {
    true
}

impl Default for ImageProps {
    fn default() -> Self {
        Self {
            path: String::new(),
            embedded_base64: None,
            fit: ImageFit::Contain,
            grayscale: false,
            threshold_thermal: false,
            threshold_level: 128,
            opacity: 1.0,
            border: false,
            lock_aspect_ratio: true,
            natural_w_px: 0,
            natural_h_px: 0,
            hd_quality: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TableProps {
    pub rows: usize,
    pub cols: usize,
    pub cells: Vec<Vec<String>>,
    pub header_row: bool,
    pub header_bg: RgbaColor,
    pub header_fg: RgbaColor,
    pub border_color: RgbaColor,
    pub border_width_mm: f32,
    pub font_size_pt: f32,
}

impl Default for TableProps {
    fn default() -> Self {
        Self {
            rows: 3,
            cols: 2,
            cells: vec![
                vec!["Field".to_string(), "Value".to_string()],
                vec!["Batch".to_string(), "{{BatchNo}}".to_string()],
                vec!["Expiry".to_string(), "{{ExpiryDate}}".to_string()],
            ],
            header_row: true,
            header_bg: RgbaColor::NAVY,
            header_fg: RgbaColor::WHITE,
            border_color: RgbaColor::BLACK,
            border_width_mm: 0.25,
            font_size_pt: 7.5,
        }
    }
}

impl TableProps {
    pub fn ensure_size(&mut self) {
        self.rows = self.rows.clamp(1, 20);
        self.cols = self.cols.clamp(1, 10);
        self.cells.resize_with(self.rows, || vec![String::new(); self.cols]);
        for row in &mut self.cells {
            row.resize(self.cols, String::new());
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ObjectKind {
    Text(TextProps),
    Barcode(BarcodeProps),
    Shape(ShapeProps),
    Line(LineProps),
    Image(ImageProps),
    Table(TableProps),
}

impl ObjectKind {
    pub fn type_name(&self) -> &'static str {
        match self {
            Self::Text(_) => "Text",
            Self::Barcode(b) => b.symbology.label(),
            Self::Shape(s) => match s.kind {
                ShapeKind::Rectangle => "Rectangle",
                ShapeKind::RoundedRect => "Rounded Box",
                ShapeKind::Ellipse => "Ellipse",
                ShapeKind::Triangle => "Triangle",
                ShapeKind::Diamond => "Diamond",
            },
            Self::Line(_) => "Line",
            Self::Image(_) => "Picture",
            Self::Table(_) => "Table",
        }
    }

    pub fn supports_data_source(&self) -> bool {
        matches!(self, Self::Text(_) | Self::Barcode(_) | Self::Image(_))
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LabelObject {
    pub id: String,
    pub name: String,
    pub layer_id: String,
    pub x_mm: f32,
    pub y_mm: f32,
    pub w_mm: f32,
    pub h_mm: f32,
    pub rotation_deg: f32,
    pub visible: bool,
    pub printable: bool,
    pub locked: bool,
    pub group_id: Option<String>,
    pub kind: ObjectKind,
    pub data_source: DataSource,
    pub transforms: DataTransforms,
}

impl LabelObject {
    pub fn new(
        name: impl Into<String>,
        layer_id: impl Into<String>,
        x_mm: f32,
        y_mm: f32,
        w_mm: f32,
        h_mm: f32,
        kind: ObjectKind,
        data_source: DataSource,
    ) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            name: name.into(),
            layer_id: layer_id.into(),
            x_mm,
            y_mm,
            w_mm: w_mm.max(1.0),
            h_mm: h_mm.max(0.5),
            rotation_deg: 0.0,
            visible: true,
            printable: true,
            locked: false,
            group_id: None,
            kind,
            data_source,
            transforms: DataTransforms::default(),
        }
    }
}

/// Global Named Data Source (shared variable across objects and Data Entry Forms).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NamedDataSource {
    pub name: String,
    pub value: String,
    pub description: String,
}

/// Control types for BarTender-style print-time Data Entry Forms.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum FormControlKind {
    #[default]
    TextInput,
    NumberInput,
    Dropdown,
    Checkbox,
    RecordPicker,
    DateInput,
    StaticLabel,
}

impl FormControlKind {
    pub fn label(&self) -> &'static str {
        match self {
            Self::TextInput => "Text Input Box",
            Self::NumberInput => "Number Input",
            Self::Dropdown => "Dropdown List",
            Self::Checkbox => "Checkbox",
            Self::RecordPicker => "Record Picker",
            Self::DateInput => "Date Picker",
            Self::StaticLabel => "Form Label",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FormControl {
    pub id: String,
    pub kind: FormControlKind,
    pub label: String,
    pub linked_named_source: String,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub options: Vec<String>,
    pub required: bool,
    pub helper_text: String,
}

impl FormControl {
    pub fn new(kind: FormControlKind, label: impl Into<String>, linked: impl Into<String>, x: f32, y: f32) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            kind,
            label: label.into(),
            linked_named_source: linked.into(),
            x,
            y,
            w: if kind == FormControlKind::RecordPicker { 480.0 } else { 260.0 },
            h: if kind == FormControlKind::RecordPicker { 180.0 } else { 54.0 },
            options: if kind == FormControlKind::Dropdown {
                vec!["Standard".to_string(), "Express".to_string(), "Priority".to_string()]
            } else {
                Vec::new()
            },
            required: false,
            helper_text: String::new(),
        }
    }
}

/// Complete saved OpenTender label document (`.otd` JSON format).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LabelDocument {
    pub schema_version: u32,
    pub title: String,
    pub description: String,
    pub page: PageSetup,
    pub layers: Vec<Layer>,
    pub objects: Vec<LabelObject>,
    pub named_sources: Vec<NamedDataSource>,
    pub form_controls: Vec<FormControl>,
    pub linked_database_path: Option<String>,
    pub linked_sheet_name: Option<String>,
}

impl Default for LabelDocument {
    fn default() -> Self {
        let l1 = Layer::new("Background & Boxes");
        let l2 = Layer::new("Variable Data & Barcodes");
        let _l1_id = l1.id.clone();
        let _l2_id = l2.id.clone();
        Self {
            schema_version: 1,
            title: "Untitled Label".to_string(),
            description: String::new(),
            page: PageSetup::default(),
            layers: vec![l1, l2],
            objects: Vec::new(),
            named_sources: vec![
                NamedDataSource {
                    name: "Operator".to_string(),
                    value: "Operator 1".to_string(),
                    description: "Name printed on batch labels".to_string(),
                },
                NamedDataSource {
                    name: "CompanyName".to_string(),
                    value: "OpenTender Systems".to_string(),
                    description: "Organization header".to_string(),
                },
                NamedDataSource {
                    name: "LotNumber".to_string(),
                    value: "LOT-2026-0001".to_string(),
                    description: "Serialized lot identifier".to_string(),
                },
            ],
            form_controls: vec![
                FormControl::new(FormControlKind::TextInput, "Operator Name", "Operator", 32.0, 32.0),
                FormControl::new(FormControlKind::TextInput, "Starting Lot Number", "LotNumber", 320.0, 32.0),
                FormControl::new(FormControlKind::RecordPicker, "Select Database Records to Print", "", 32.0, 112.0),
            ],
            linked_database_path: None,
            linked_sheet_name: None,
        }
    }
}

impl LabelDocument {
    pub fn primary_layer_id(&self) -> String {
        self.layers
            .last()
            .map(|l| l.id.clone())
            .unwrap_or_else(|| "default".to_string())
    }

    pub fn layer_by_id(&self, id: &str) -> Option<&Layer> {
        self.layers.iter().find(|l| l.id == id)
    }

    pub fn is_object_visible(&self, obj: &LabelObject) -> bool {
        obj.visible && self.layer_by_id(&obj.layer_id).map(|l| l.visible).unwrap_or(true)
    }

    pub fn is_object_printable(&self, obj: &LabelObject) -> bool {
        obj.printable && self.layer_by_id(&obj.layer_id).map(|l| l.printable).unwrap_or(true)
    }

    pub fn is_object_locked(&self, obj: &LabelObject) -> bool {
        obj.locked || self.layer_by_id(&obj.layer_id).map(|l| l.locked).unwrap_or(false)
    }
}
