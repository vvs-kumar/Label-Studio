use crate::model::*;

#[derive(Debug, Clone)]
pub struct TemplateInfo {
    pub id: &'static str,
    pub category: &'static str,
    pub name: &'static str,
    pub size_label: &'static str,
    pub description: &'static str,
}

pub fn catalog() -> &'static [TemplateInfo] {
    &[
        TemplateInfo {
            id: "product_4x2",
            category: "Retail & Inventory",
            name: "Product Barcode & QR Label",
            size_label: "4\" × 2\" (101.6 × 50.8 mm)",
            description: "Crisp SKU Code 128, Product Title, Price badge, QR code, and Batch/Expiry details. Pre-bound to sample Excel/CSV fields.",
        },
        TemplateInfo {
            id: "shipping_4x6",
            category: "Logistics & Shipping",
            name: "4×6 Express Shipping Label",
            size_label: "4\" × 6\" (101.6 × 152.4 mm)",
            description: "Classic carrier shipping layout with From/To addresses, Routing box, Code 128 Tracking barcode, QR code, and Order table.",
        },
        TemplateInfo {
            id: "warehouse_bin",
            category: "Warehouse & Assets",
            name: "Warehouse Rack / Bin Tag",
            size_label: "4\" × 3\" (101.6 × 76.2 mm)",
            description: "High-visibility bin location banner, Data Matrix ECC 200 code, Code 128 SKU, and supplier metadata.",
        },
        TemplateInfo {
            id: "retail_ean13",
            category: "Retail & Inventory",
            name: "Retail Price & EAN-13 Tag",
            size_label: "3\" × 2\" (76.2 × 50.8 mm)",
            description: "Clean retail shelf/item tag with bold price display, EAN-13 barcode, unit, and category header.",
        },
        TemplateInfo {
            id: "electronics_udi",
            category: "Compliance & Medical",
            name: "Electronics / UDI DataMatrix",
            size_label: "2.25\" × 1.25\" (57.2 × 31.8 mm)",
            description: "Compact industrial compliance label with ECC 200 Data Matrix, serialized lot number, and manufacturing date.",
        },
        TemplateInfo {
            id: "avery_5160",
            category: "Sheets (Multi-Up)",
            name: "Avery 5160 Address Sheet (30-Up)",
            size_label: "Letter 3×10 (66.7 × 25.4 mm)",
            description: "Multi-up Letter sheet ready for mail merge from Excel/CSV with 30 labels per page and crop guides.",
        },
        TemplateInfo {
            id: "id_badge",
            category: "Card / Badge",
            name: "CR80 Asset / Visitor Badge",
            size_label: "85.6 × 54.0 mm",
            description: "Rounded CR80 badge with header bar, QR verification code, logo box, and operator info.",
        },
        TemplateInfo {
            id: "blank",
            category: "Blank",
            name: "Blank Custom Label",
            size_label: "4\" × 2\" (101.6 × 50.8 mm)",
            description: "Clean empty canvas with Background and Variable Data layers ready to draw from scratch.",
        },
    ]
}

pub fn build_template(id: &str) -> LabelDocument {
    match id {
        "shipping_4x6" => build_shipping_4x6(),
        "warehouse_bin" => build_warehouse_bin(),
        "retail_ean13" => build_retail_ean13(),
        "electronics_udi" => build_electronics_udi(),
        "avery_5160" => build_avery_5160(),
        "id_badge" => build_id_badge(),
        "blank" => LabelDocument::default(),
        _ => build_product_4x2(),
    }
}

pub fn build_product_4x2() -> LabelDocument {
    let mut doc = LabelDocument::default();
    doc.title = "Product Barcode & QR Label".to_string();
    doc.description = "4x2 inch product identification label with Code 128, QR Code, price box, and batch table".to_string();
    doc.page.apply_preset(&stock_presets()[1]); // 4x2

    let bg = doc.layers[0].id.clone();
    let fg = doc.layers[1].id.clone();

    // Outer frame box
    doc.objects.push(LabelObject::new(
        "Outer Frame",
        &bg,
        2.0,
        2.0,
        97.6,
        46.8,
        ObjectKind::Shape(ShapeProps {
            kind: ShapeKind::RoundedRect,
            fill: None,
            stroke: RgbaColor::NAVY,
            stroke_width_mm: 0.45,
            corner_radius_mm: 1.5,
            line_style: LineStyle::Solid,
        }),
        DataSource::Embedded { value: String::new() },
    ));

    // Top dark header strip
    doc.objects.push(LabelObject::new(
        "Header Bar",
        &bg,
        2.0,
        2.0,
        97.6,
        8.5,
        ObjectKind::Shape(ShapeProps {
            kind: ShapeKind::Rectangle,
            fill: Some(RgbaColor::NAVY),
            stroke: RgbaColor::NAVY,
            stroke_width_mm: 0.1,
            corner_radius_mm: 0.0,
            line_style: LineStyle::Solid,
        }),
        DataSource::Embedded { value: String::new() },
    ));

    // Category / Company Header
    doc.objects.push(LabelObject::new(
        "Category",
        &fg,
        4.5,
        3.2,
        58.0,
        6.0,
        ObjectKind::Text(TextProps {
            font_size_pt: 8.5,
            bold: true,
            color: RgbaColor::WHITE,
            ..Default::default()
        }),
        DataSource::DatabaseField {
            column: "Category".to_string(),
            fallback: "MOTION CONTROL".to_string(),
        },
    ));

    // Price pill on header right
    doc.objects.push(LabelObject::new(
        "Price",
        &fg,
        68.0,
        2.9,
        29.0,
        6.6,
        ObjectKind::Text(TextProps {
            font_size_pt: 11.5,
            bold: true,
            color: RgbaColor::new(254, 240, 138, 255),
            align: TextAlign::Right,
            ..Default::default()
        }),
        DataSource::DatabaseField {
            column: "Price".to_string(),
            fallback: "$249.99".to_string(),
        },
    ));

    // Product Title
    doc.objects.push(LabelObject::new(
        "ProductName",
        &fg,
        4.5,
        12.0,
        67.0,
        10.5,
        ObjectKind::Text(TextProps {
            font_size_pt: 11.5,
            bold: true,
            color: RgbaColor::BLACK,
            wrap: true,
            ..Default::default()
        }),
        DataSource::DatabaseField {
            column: "ProductName".to_string(),
            fallback: "Industrial Servo Motor 750W".to_string(),
        },
    ));

    // Divider line
    doc.objects.push(LabelObject::new(
        "Divider",
        &bg,
        4.5,
        23.2,
        67.0,
        0.5,
        ObjectKind::Line(LineProps {
            stroke: RgbaColor::BORDER_GRAY,
            stroke_width_mm: 0.35,
            ..Default::default()
        }),
        DataSource::Embedded { value: String::new() },
    ));

    // Metadata line (Supplier / Bin)
    doc.objects.push(LabelObject::new(
        "SupplierInfo",
        &fg,
        4.5,
        24.6,
        67.0,
        4.5,
        ObjectKind::Text(TextProps {
            font_size_pt: 7.0,
            color: RgbaColor::SLATE,
            ..Default::default()
        }),
        DataSource::Template {
            pattern: "Bin: {{WarehouseBin}}  •  Batch: {{BatchNo}}  •  Exp: {{ExpiryDate}}".to_string(),
        },
    ));

    // Code 128 SKU Barcode
    doc.objects.push(LabelObject::new(
        "SKU Barcode",
        &fg,
        4.5,
        30.0,
        66.0,
        16.5,
        ObjectKind::Barcode(BarcodeProps {
            symbology: BarcodeSymbology::Code128,
            show_human_readable: true,
            hr_font_size_pt: 7.5,
            quiet_zone_modules: 2,
            ..Default::default()
        }),
        DataSource::DatabaseField {
            column: "SKU".to_string(),
            fallback: "OT-1001".to_string(),
        },
    ));

    // Right-side QR Code box
    doc.objects.push(LabelObject::new(
        "QR Box",
        &bg,
        73.5,
        12.5,
        23.8,
        23.8,
        ObjectKind::Shape(ShapeProps {
            kind: ShapeKind::RoundedRect,
            fill: Some(RgbaColor::WHITE),
            stroke: RgbaColor::BORDER_GRAY,
            stroke_width_mm: 0.25,
            corner_radius_mm: 1.0,
            line_style: LineStyle::Solid,
        }),
        DataSource::Embedded { value: String::new() },
    ));

    doc.objects.push(LabelObject::new(
        "QR Payload",
        &fg,
        74.7,
        13.7,
        21.4,
        21.4,
        ObjectKind::Barcode(BarcodeProps {
            symbology: BarcodeSymbology::QrCode,
            show_human_readable: false,
            quiet_zone_modules: 1,
            qr_ec: QrEcLevel::M,
            ..Default::default()
        }),
        DataSource::DatabaseField {
            column: "QRPayload".to_string(),
            fallback: "https://example.com/item/OT-1001".to_string(),
        },
    ));

    doc.objects.push(LabelObject::new(
        "Scan Label",
        &fg,
        73.5,
        37.2,
        23.8,
        4.2,
        ObjectKind::Text(TextProps {
            font_size_pt: 6.2,
            bold: true,
            color: RgbaColor::NAVY,
            align: TextAlign::Center,
            ..Default::default()
        }),
        DataSource::Embedded {
            value: "SCAN FOR SPECS".to_string(),
        },
    ));

    doc.objects.push(LabelObject::new(
        "Print Date",
        &fg,
        73.5,
        42.0,
        23.8,
        4.0,
        ObjectKind::Text(TextProps {
            font_size_pt: 5.8,
            color: RgbaColor::SLATE,
            align: TextAlign::Center,
            ..Default::default()
        }),
        DataSource::Clock {
            format: "%Y-%m-%d".to_string(),
        },
    ));

    doc
}

pub fn build_shipping_4x6() -> LabelDocument {
    let mut doc = LabelDocument::default();
    doc.title = "4×6 Express Shipping Label".to_string();
    doc.description = "Industry-standard 4x6 thermal shipping label with carrier banner, addresses, tracking barcode, QR, and order grid".to_string();
    doc.page.apply_preset(&stock_presets()[0]); // 4x6

    let bg = doc.layers[0].id.clone();
    let fg = doc.layers[1].id.clone();

    // Outer frame
    doc.objects.push(LabelObject::new(
        "Label Border",
        &bg,
        2.5,
        2.5,
        96.6,
        147.4,
        ObjectKind::Shape(ShapeProps {
            kind: ShapeKind::Rectangle,
            fill: None,
            stroke: RgbaColor::BLACK,
            stroke_width_mm: 0.6,
            corner_radius_mm: 0.0,
            line_style: LineStyle::Solid,
        }),
        DataSource::Embedded { value: String::new() },
    ));

    // Carrier Top Banner
    doc.objects.push(LabelObject::new(
        "Carrier Banner",
        &bg,
        2.5,
        2.5,
        96.6,
        17.5,
        ObjectKind::Shape(ShapeProps {
            kind: ShapeKind::Rectangle,
            fill: Some(RgbaColor::BLACK),
            stroke: RgbaColor::BLACK,
            stroke_width_mm: 0.1,
            ..Default::default()
        }),
        DataSource::Embedded { value: String::new() },
    ));

    doc.objects.push(LabelObject::new(
        "Service Level",
        &fg,
        6.0,
        5.0,
        60.0,
        12.0,
        ObjectKind::Text(TextProps {
            font_size_pt: 14.0,
            bold: true,
            color: RgbaColor::WHITE,
            wrap: true,
            ..Default::default()
        }),
        DataSource::DatabaseField {
            column: "Service".to_string(),
            fallback: "EXPRESS OVERNIGHT".to_string(),
        },
    ));

    doc.objects.push(LabelObject::new(
        "Carrier Badge",
        &fg,
        67.0,
        5.5,
        29.0,
        11.0,
        ObjectKind::Text(TextProps {
            font_size_pt: 15.0,
            bold: true,
            color: RgbaColor::WHITE,
            align: TextAlign::Right,
            ..Default::default()
        }),
        DataSource::DatabaseField {
            column: "Carrier".to_string(),
            fallback: "FASTEX".to_string(),
        },
    ));

    // FROM section
    doc.objects.push(LabelObject::new(
        "From Tag",
        &fg,
        5.0,
        22.5,
        58.0,
        4.0,
        ObjectKind::Text(TextProps {
            font_size_pt: 6.5,
            bold: true,
            color: RgbaColor::SLATE,
            ..Default::default()
        }),
        DataSource::Embedded { value: "FROM:".to_string() },
    ));
    doc.objects.push(LabelObject::new(
        "ShipFrom",
        &fg,
        5.0,
        26.5,
        60.0,
        14.0,
        ObjectKind::Text(TextProps {
            font_size_pt: 8.5,
            wrap: true,
            ..Default::default()
        }),
        DataSource::Template {
            pattern: "{{ShipFromName}}\n{{ShipFromAddr}}".to_string(),
        },
    ));

    // Weight / Package Box
    doc.objects.push(LabelObject::new(
        "Meta Box",
        &bg,
        67.0,
        22.5,
        29.5,
        19.0,
        ObjectKind::Shape(ShapeProps {
            kind: ShapeKind::Rectangle,
            fill: Some(RgbaColor::LIGHT_GRAY),
            stroke: RgbaColor::BLACK,
            stroke_width_mm: 0.35,
            ..Default::default()
        }),
        DataSource::Embedded { value: String::new() },
    ));
    doc.objects.push(LabelObject::new(
        "WeightText",
        &fg,
        68.5,
        24.5,
        26.5,
        15.0,
        ObjectKind::Text(TextProps {
            font_size_pt: 8.5,
            bold: true,
            align: TextAlign::Center,
            wrap: true,
            ..Default::default()
        }),
        DataSource::Template {
            pattern: "WT: {{WeightKg}} kg\nPKG {{PackageNo}} / {{TotalPackages}}".to_string(),
        },
    ));

    // Horizontal divider
    doc.objects.push(LabelObject::new(
        "Div 1",
        &bg,
        2.5,
        44.0,
        96.6,
        0.5,
        ObjectKind::Line(LineProps { stroke_width_mm: 0.5, ..Default::default() }),
        DataSource::Embedded { value: String::new() },
    ));

    // SHIP TO section
    doc.objects.push(LabelObject::new(
        "ShipTo Label",
        &fg,
        5.0,
        46.5,
        30.0,
        4.5,
        ObjectKind::Text(TextProps {
            font_size_pt: 7.5,
            bold: true,
            color: RgbaColor::BLACK,
            ..Default::default()
        }),
        DataSource::Embedded { value: "SHIP TO:".to_string() },
    ));
    doc.objects.push(LabelObject::new(
        "ShipTo Address",
        &fg,
        8.0,
        52.0,
        88.0,
        24.0,
        ObjectKind::Text(TextProps {
            font_size_pt: 12.0,
            bold: true,
            wrap: true,
            line_height: 1.25,
            ..Default::default()
        }),
        DataSource::Template {
            pattern: "{{ShipToName}}\n{{ShipToCompany}}\n{{ShipToAddr}}\n{{ShipToCityStateZip}}".to_string(),
        },
    ));

    // Divider 2
    doc.objects.push(LabelObject::new(
        "Div 2",
        &bg,
        2.5,
        79.0,
        96.6,
        0.5,
        ObjectKind::Line(LineProps { stroke_width_mm: 0.5, ..Default::default() }),
        DataSource::Embedded { value: String::new() },
    ));

    // Routing Code + QR
    doc.objects.push(LabelObject::new(
        "RoutingCode",
        &fg,
        5.5,
        83.0,
        62.0,
        15.0,
        ObjectKind::Text(TextProps {
            font_size_pt: 22.0,
            bold: true,
            ..Default::default()
        }),
        DataSource::DatabaseField {
            column: "RoutingCode".to_string(),
            fallback: "CA-SJC-04".to_string(),
        },
    ));
    doc.objects.push(LabelObject::new(
        "RoutingQR",
        &fg,
        72.0,
        81.5,
        23.5,
        23.5,
        ObjectKind::Barcode(BarcodeProps {
            symbology: BarcodeSymbology::QrCode,
            show_human_readable: false,
            quiet_zone_modules: 1,
            ..Default::default()
        }),
        DataSource::DatabaseField {
            column: "TrackingNo".to_string(),
            fallback: "1Z999AA10123456784".to_string(),
        },
    ));

    // Order Table
    doc.objects.push(LabelObject::new(
        "Order Table",
        &fg,
        5.5,
        98.0,
        62.0,
        15.0,
        ObjectKind::Table(TableProps {
            rows: 2,
            cols: 2,
            cells: vec![
                vec!["ORDER #".to_string(), "PO NUMBER".to_string()],
                vec!["{{OrderNo}}".to_string(), "{{PONumber}}".to_string()],
            ],
            header_row: true,
            header_bg: RgbaColor::BLACK,
            header_fg: RgbaColor::WHITE,
            border_color: RgbaColor::BLACK,
            border_width_mm: 0.25,
            font_size_pt: 7.5,
        }),
        DataSource::Embedded { value: String::new() },
    ));

    // Bottom Divider
    doc.objects.push(LabelObject::new(
        "Div 3",
        &bg,
        2.5,
        116.5,
        96.6,
        0.5,
        ObjectKind::Line(LineProps { stroke_width_mm: 0.7, ..Default::default() }),
        DataSource::Embedded { value: String::new() },
    ));

    // Big Tracking Barcode
    doc.objects.push(LabelObject::new(
        "Tracking Barcode",
        &fg,
        6.0,
        119.5,
        89.6,
        26.5,
        ObjectKind::Barcode(BarcodeProps {
            symbology: BarcodeSymbology::Code128,
            show_human_readable: true,
            hr_font_size_pt: 9.0,
            quiet_zone_modules: 2,
            ..Default::default()
        }),
        DataSource::DatabaseField {
            column: "TrackingNo".to_string(),
            fallback: "1Z999AA10123456784".to_string(),
        },
    ));

    doc
}

pub fn build_warehouse_bin() -> LabelDocument {
    let mut doc = LabelDocument::default();
    doc.title = "Warehouse Rack / Bin Tag".to_string();
    doc.page.apply_preset(&stock_presets()[5]); // 4x3
    let bg = doc.layers[0].id.clone();
    let fg = doc.layers[1].id.clone();

    doc.objects.push(LabelObject::new(
        "Bin Banner",
        &bg,
        3.0,
        3.0,
        95.6,
        24.0,
        ObjectKind::Shape(ShapeProps {
            kind: ShapeKind::RoundedRect,
            fill: Some(RgbaColor::AMBER),
            stroke: RgbaColor::BLACK,
            stroke_width_mm: 0.6,
            corner_radius_mm: 2.0,
            line_style: LineStyle::Solid,
        }),
        DataSource::Embedded { value: String::new() },
    ));
    doc.objects.push(LabelObject::new(
        "WarehouseBin",
        &fg,
        6.0,
        7.0,
        89.6,
        16.0,
        ObjectKind::Text(TextProps {
            font_size_pt: 28.0,
            bold: true,
            color: RgbaColor::BLACK,
            align: TextAlign::Center,
            ..Default::default()
        }),
        DataSource::DatabaseField {
            column: "WarehouseBin".to_string(),
            fallback: "A-01-04".to_string(),
        },
    ));
    doc.objects.push(LabelObject::new(
        "DataMatrix",
        &fg,
        4.5,
        31.0,
        32.0,
        32.0,
        ObjectKind::Barcode(BarcodeProps {
            symbology: BarcodeSymbology::DataMatrix,
            show_human_readable: false,
            quiet_zone_modules: 2,
            ..Default::default()
        }),
        DataSource::DatabaseField {
            column: "SKU".to_string(),
            fallback: "OT-1001".to_string(),
        },
    ));
    doc.objects.push(LabelObject::new(
        "ProductName",
        &fg,
        40.0,
        31.0,
        58.0,
        12.0,
        ObjectKind::Text(TextProps {
            font_size_pt: 12.0,
            bold: true,
            wrap: true,
            ..Default::default()
        }),
        DataSource::DatabaseField {
            column: "ProductName".to_string(),
            fallback: "Industrial Servo Motor 750W".to_string(),
        },
    ));
    doc.objects.push(LabelObject::new(
        "SKU Barcode",
        &fg,
        40.0,
        46.0,
        57.0,
        20.0,
        ObjectKind::Barcode(BarcodeProps {
            symbology: BarcodeSymbology::Code128,
            show_human_readable: true,
            hr_font_size_pt: 8.5,
            ..Default::default()
        }),
        DataSource::DatabaseField {
            column: "SKU".to_string(),
            fallback: "OT-1001".to_string(),
        },
    ));
    doc
}

pub fn build_retail_ean13() -> LabelDocument {
    let mut doc = LabelDocument::default();
    doc.title = "Retail Price & EAN-13 Tag".to_string();
    doc.page.apply_preset(&stock_presets()[2]); // 3x2
    let bg = doc.layers[0].id.clone();
    let fg = doc.layers[1].id.clone();

    doc.objects.push(LabelObject::new(
        "Border",
        &bg,
        2.0,
        2.0,
        72.2,
        46.8,
        ObjectKind::Shape(ShapeProps {
            kind: ShapeKind::RoundedRect,
            fill: None,
            stroke: RgbaColor::BLACK,
            stroke_width_mm: 0.4,
            corner_radius_mm: 2.0,
            line_style: LineStyle::Solid,
        }),
        DataSource::Embedded { value: String::new() },
    ));
    doc.objects.push(LabelObject::new(
        "ProductName",
        &fg,
        4.5,
        4.0,
        67.2,
        10.0,
        ObjectKind::Text(TextProps {
            font_size_pt: 10.5,
            bold: true,
            align: TextAlign::Center,
            wrap: true,
            ..Default::default()
        }),
        DataSource::DatabaseField {
            column: "ProductName".to_string(),
            fallback: "Optical Barcode Scanner Pro".to_string(),
        },
    ));
    doc.objects.push(LabelObject::new(
        "Price",
        &fg,
        4.5,
        14.0,
        67.2,
        11.0,
        ObjectKind::Text(TextProps {
            font_size_pt: 20.0,
            bold: true,
            color: RgbaColor::RED,
            align: TextAlign::Center,
            ..Default::default()
        }),
        DataSource::DatabaseField {
            column: "Price".to_string(),
            fallback: "$129.00".to_string(),
        },
    ));
    doc.objects.push(LabelObject::new(
        "EAN-13 Barcode",
        &fg,
        7.5,
        27.0,
        61.2,
        19.0,
        ObjectKind::Barcode(BarcodeProps {
            symbology: BarcodeSymbology::Ean13,
            show_human_readable: true,
            hr_font_size_pt: 8.5,
            ..Default::default()
        }),
        DataSource::DatabaseField {
            column: "BarcodeEAN13".to_string(),
            fallback: "5901234123457".to_string(),
        },
    ));
    doc
}

pub fn build_electronics_udi() -> LabelDocument {
    let mut doc = LabelDocument::default();
    doc.title = "Electronics / UDI DataMatrix".to_string();
    doc.page.apply_preset(&stock_presets()[3]); // 2.25 x 1.25
    let fg = doc.layers[1].id.clone();

    doc.objects.push(LabelObject::new(
        "UDI DataMatrix",
        &fg,
        2.5,
        3.5,
        23.0,
        23.0,
        ObjectKind::Barcode(BarcodeProps {
            symbology: BarcodeSymbology::DataMatrix,
            show_human_readable: false,
            quiet_zone_modules: 2,
            ..Default::default()
        }),
        DataSource::DatabaseField {
            column: "SKU".to_string(),
            fallback: "OT-1001".to_string(),
        },
    ));
    doc.objects.push(LabelObject::new(
        "Lot",
        &fg,
        27.5,
        4.0,
        27.5,
        6.0,
        ObjectKind::Text(TextProps { font_size_pt: 7.5, bold: true, ..Default::default() }),
        DataSource::Named { name: "LotNumber".to_string() },
    ));
    doc.objects.push(LabelObject::new(
        "Info",
        &fg,
        27.5,
        11.0,
        27.5,
        16.0,
        ObjectKind::Text(TextProps { font_size_pt: 6.5, wrap: true, ..Default::default() }),
        DataSource::Template { pattern: "SKU: {{SKU}}\nEXP: {{ExpiryDate}}\nBIN: {{WarehouseBin}}".to_string() },
    ));
    doc
}

pub fn build_avery_5160() -> LabelDocument {
    let mut doc = LabelDocument::default();
    doc.title = "Avery 5160 Address Sheet (30-Up)".to_string();
    doc.page.apply_preset(&stock_presets()[7]); // Avery 5160
    doc.page.show_crop_marks = true;
    let fg = doc.layers[1].id.clone();

    doc.objects.push(LabelObject::new(
        "Address Block",
        &fg,
        3.5,
        3.0,
        44.0,
        19.0,
        ObjectKind::Text(TextProps { font_size_pt: 8.0, wrap: true, line_height: 1.2, ..Default::default() }),
        DataSource::Template { pattern: "{{ProductName}}\nBin: {{WarehouseBin}}\n{{Supplier}}".to_string() },
    ));
    doc.objects.push(LabelObject::new(
        "Mini QR",
        &fg,
        48.5,
        4.2,
        15.0,
        15.0,
        ObjectKind::Barcode(BarcodeProps {
            symbology: BarcodeSymbology::QrCode,
            show_human_readable: false,
            quiet_zone_modules: 1,
            ..Default::default()
        }),
        DataSource::DatabaseField {
            column: "SKU".to_string(),
            fallback: "OT-1001".to_string(),
        },
    ));
    doc
}

pub fn build_id_badge() -> LabelDocument {
    let mut doc = LabelDocument::default();
    doc.title = "CR80 Asset / Visitor Badge".to_string();
    doc.page.apply_preset(&stock_presets()[11]); // CR80
    let bg = doc.layers[0].id.clone();
    let fg = doc.layers[1].id.clone();

    doc.objects.push(LabelObject::new(
        "Top Strip",
        &bg,
        0.0,
        0.0,
        85.6,
        14.0,
        ObjectKind::Shape(ShapeProps {
            kind: ShapeKind::Rectangle,
            fill: Some(RgbaColor::BLUE),
            stroke: RgbaColor::BLUE,
            stroke_width_mm: 0.1,
            ..Default::default()
        }),
        DataSource::Embedded { value: String::new() },
    ));
    doc.objects.push(LabelObject::new(
        "Org Title",
        &fg,
        4.5,
        3.8,
        76.0,
        7.0,
        ObjectKind::Text(TextProps {
            font_size_pt: 11.0,
            bold: true,
            color: RgbaColor::WHITE,
            ..Default::default()
        }),
        DataSource::Named { name: "CompanyName".to_string() },
    ));
    doc.objects.push(LabelObject::new(
        "Operator",
        &fg,
        4.5,
        19.0,
        48.0,
        10.0,
        ObjectKind::Text(TextProps { font_size_pt: 13.5, bold: true, ..Default::default() }),
        DataSource::Named { name: "Operator".to_string() },
    ));
    doc.objects.push(LabelObject::new(
        "Subtitle",
        &fg,
        4.5,
        31.0,
        48.0,
        12.0,
        ObjectKind::Text(TextProps { font_size_pt: 8.0, color: RgbaColor::SLATE, wrap: true, ..Default::default() }),
        DataSource::Template { pattern: "Lot: {{LotNumber}}\nIssued: {{SKU}}".to_string() },
    ));
    doc.objects.push(LabelObject::new(
        "Badge QR",
        &fg,
        56.5,
        19.0,
        24.0,
        24.0,
        ObjectKind::Barcode(BarcodeProps {
            symbology: BarcodeSymbology::QrCode,
            show_human_readable: false,
            quiet_zone_modules: 1,
            ..Default::default()
        }),
        DataSource::Named { name: "Operator".to_string() },
    ));
    doc
}
