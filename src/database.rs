use calamine::{open_workbook_auto, Data, Reader};
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum DbSourceKind {
    #[default]
    Excel,
    CsvText,
    Json,
    BuiltInSample,
}

impl DbSourceKind {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Excel => "Microsoft Excel / ODS (.xlsx, .xls, .ods)",
            Self::CsvText => "Delimited Text / CSV (.csv, .tsv, .txt)",
            Self::Json => "JSON Record Array (.json)",
            Self::BuiltInSample => "Built-in Sample Dataset",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum FilterOp {
    #[default]
    Contains,
    Equals,
    StartsWith,
    NotEquals,
    GreaterThan,
    LessThan,
    IsNotEmpty,
}

impl FilterOp {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Contains => "contains",
            Self::Equals => "equals",
            Self::StartsWith => "starts with",
            Self::NotEquals => "not equals",
            Self::GreaterThan => "> (number)",
            Self::LessThan => "< (number)",
            Self::IsNotEmpty => "is not empty",
        }
    }

    pub fn all() -> &'static [FilterOp] {
        &[
            Self::Contains,
            Self::Equals,
            Self::StartsWith,
            Self::NotEquals,
            Self::GreaterThan,
            Self::LessThan,
            Self::IsNotEmpty,
        ]
    }
}

#[derive(Debug, Clone, Default)]
pub struct RecordFilter {
    pub enabled: bool,
    pub column: String,
    pub op: FilterOp,
    pub value: String,
}

#[derive(Debug, Clone, Default)]
pub struct SortConfig {
    pub enabled: bool,
    pub column: String,
    pub ascending: bool,
}

/// Active connected database table loaded in memory for instant preview & batch printing.
#[derive(Debug, Clone, Default)]
pub struct DatabaseConnection {
    pub source_kind: DbSourceKind,
    pub file_path: String,
    pub sheet_names: Vec<String>,
    pub selected_sheet: String,
    pub delimiter: char,
    pub has_header: bool,
    pub columns: Vec<String>,
    pub rows: Vec<Vec<String>>,
    /// Selection checkbox per raw row index (same length as `rows`).
    pub selected_rows: Vec<bool>,
    pub current_record_idx: usize,
    pub search_query: String,
    pub filter: RecordFilter,
    pub sort: SortConfig,
    pub copies_column: Option<String>,
}

impl DatabaseConnection {
    pub fn is_connected(&self) -> bool {
        !self.columns.is_empty()
    }

    /// Short friendly display name of the connected Excel/CSV/JSON file (without full directory path).
    pub fn display_name(&self) -> String {
        if !self.is_connected() {
            return "Not Connected".to_string();
        }
        if self.source_kind == DbSourceKind::BuiltInSample {
            return self
                .file_path
                .replace("Built-in: ", "")
                .trim()
                .to_string();
        }
        Path::new(&self.file_path)
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or(&self.file_path)
            .to_string()
    }

    /// Compact summary badge like `demo_inventory.xlsx [Products] • 10 rows`.
    pub fn summary_badge(&self) -> String {
        if !self.is_connected() {
            return "No Excel / DB".to_string();
        }
        let name = self.display_name();
        if self.selected_sheet.is_empty() {
            format!("{name}  •  {} rows", self.rows.len())
        } else {
            format!("{name} [{}]  •  {} rows", self.selected_sheet, self.rows.len())
        }
    }

    pub fn col_index(&self, name: &str) -> Option<usize> {
        self.columns
            .iter()
            .position(|c| c.eq_ignore_ascii_case(name))
    }

    pub fn cell(&self, row_idx: usize, col_name: &str) -> Option<&str> {
        let ci = self.col_index(col_name)?;
        self.rows
            .get(row_idx)
            .and_then(|r| r.get(ci))
            .map(|s| s.as_str())
    }

    pub fn sample_value(&self, col_name: &str) -> String {
        self.cell(self.current_record_idx, col_name)
            .or_else(|| self.cell(0, col_name))
            .unwrap_or("")
            .to_string()
    }

    /// Return ordered raw row indices passing the active filter, search query, and sort.
    pub fn filtered_indices(&self) -> Vec<usize> {
        let q = self.search_query.trim().to_lowercase();
        let mut indices: Vec<usize> = (0..self.rows.len())
            .filter(|&ri| {
                let row = &self.rows[ri];
                if !q.is_empty() && !row.iter().any(|c| c.to_lowercase().contains(&q)) {
                    return false;
                }
                if self.filter.enabled && !self.filter.column.is_empty() {
                    let val = self.cell(ri, &self.filter.column).unwrap_or("");
                    if !matches_filter(val, self.filter.op, &self.filter.value) {
                        return false;
                    }
                }
                true
            })
            .collect();

        if self.sort.enabled && !self.sort.column.is_empty() {
            if let Some(ci) = self.col_index(&self.sort.column) {
                let asc = self.sort.ascending;
                indices.sort_by(|&a, &b| {
                    let va = self.rows[a].get(ci).map(|s| s.as_str()).unwrap_or("");
                    let vb = self.rows[b].get(ci).map(|s| s.as_str()).unwrap_or("");
                    let ord = match (va.parse::<f64>(), vb.parse::<f64>()) {
                        (Ok(na), Ok(nb)) => na.partial_cmp(&nb).unwrap_or(std::cmp::Ordering::Equal),
                        _ => va.to_lowercase().cmp(&vb.to_lowercase()),
                    };
                    if asc { ord } else { ord.reverse() }
                });
            }
        }
        indices
    }

    pub fn checked_count(&self) -> usize {
        self.selected_rows.iter().filter(|&&b| b).count()
    }

    pub fn set_all_selected(&mut self, checked: bool) {
        self.selected_rows.fill(checked);
    }

    pub fn detect_copies_column(&mut self) {
        self.copies_column = self.columns.iter().find(|c| {
            let l = c.to_lowercase();
            l == "copies" || l == "printqty" || l == "labelqty" || l == "qty_labels"
        }).cloned();
    }

    pub fn record_copies(&self, row_idx: usize) -> usize {
        if let Some(col) = &self.copies_column {
            if let Some(s) = self.cell(row_idx, col) {
                if let Ok(n) = s.trim().parse::<usize>() {
                    return n.clamp(1, 500);
                }
            }
        }
        1
    }
}

fn matches_filter(val: &str, op: FilterOp, target: &str) -> bool {
    let vl = val.to_lowercase();
    let tl = target.to_lowercase();
    match op {
        FilterOp::Contains => vl.contains(&tl),
        FilterOp::Equals => vl == tl,
        FilterOp::StartsWith => vl.starts_with(&tl),
        FilterOp::NotEquals => vl != tl,
        FilterOp::IsNotEmpty => !val.trim().is_empty(),
        FilterOp::GreaterThan => match (val.trim().parse::<f64>(), target.trim().parse::<f64>()) {
            (Ok(a), Ok(b)) => a > b,
            _ => vl > tl,
        },
        FilterOp::LessThan => match (val.trim().parse::<f64>(), target.trim().parse::<f64>()) {
            (Ok(a), Ok(b)) => a < b,
            _ => vl < tl,
        },
    }
}

/// Maximum allowed spreadsheet/CSV/JSON input size (32 MB, CWE-400 protection).
const MAX_DB_FILE_BYTES: u64 = 32 * 1024 * 1024;

fn check_db_file_size(path: &Path) -> Result<(), String> {
    let meta = std::fs::metadata(path).map_err(|e| format!("Cannot access file: {e}"))?;
    if !meta.is_file() {
        return Err("Selected path is not a regular file.".to_string());
    }
    if meta.len() > MAX_DB_FILE_BYTES {
        return Err(format!("File exceeds maximum safe limit of {} MB.", MAX_DB_FILE_BYTES / (1024 * 1024)));
    }
    Ok(())
}

/// Discover sheet names inside an Excel/ODS workbook without loading every row twice.
pub fn list_excel_sheets(path: &Path) -> Result<Vec<String>, String> {
    check_db_file_size(path)?;
    let wb = open_workbook_auto(path).map_err(|e| format!("Failed to open workbook: {e}"))?;
    Ok(wb.sheet_names().to_vec())
}

/// Load an Excel/ODS worksheet cleanly into a `DatabaseConnection`.
pub fn load_excel(path: &Path, sheet_name: Option<&str>, has_header: bool) -> Result<DatabaseConnection, String> {
    check_db_file_size(path)?;
    let mut wb = open_workbook_auto(path).map_err(|e| format!("Failed to open Excel file: {e}"))?;
    let sheets = wb.sheet_names().to_vec();
    if sheets.is_empty() {
        return Err("Workbook contains no worksheets.".to_string());
    }
    let chosen = sheet_name
        .filter(|s| sheets.iter().any(|x| x == s))
        .map(|s| s.to_string())
        .unwrap_or_else(|| sheets[0].clone());

    let range = wb
        .worksheet_range(&chosen)
        .map_err(|e| format!("Failed to read sheet '{chosen}': {e}"))?;

    let mut all_rows: Vec<Vec<String>> = Vec::new();
    for r in range.rows() {
        let converted: Vec<String> = r.iter().map(cell_data_to_string).collect();
        if converted.iter().any(|s| !s.trim().is_empty()) {
            all_rows.push(converted);
        }
    }

    if all_rows.is_empty() {
        return Err(format!("Worksheet '{chosen}' is empty."));
    }

    let max_cols = all_rows.iter().map(|r| r.len()).max().unwrap_or(0);
    let (columns, rows) = if has_header {
        let mut hdr = all_rows.remove(0);
        hdr.resize(max_cols, String::new());
        let cols: Vec<String> = hdr
            .into_iter()
            .enumerate()
            .map(|(i, s)| {
                let t = s.trim();
                if t.is_empty() { format!("Column_{}", i + 1) } else { t.to_string() }
            })
            .collect();
        (cols, all_rows)
    } else {
        let cols: Vec<String> = (0..max_cols).map(|i| format!("Column_{}", i + 1)).collect();
        (cols, all_rows)
    };

    let normalized_rows: Vec<Vec<String>> = rows
        .into_iter()
        .map(|mut r| {
            r.resize(max_cols, String::new());
            r
        })
        .collect();
    let count = normalized_rows.len();

    let mut conn = DatabaseConnection {
        source_kind: DbSourceKind::Excel,
        file_path: path.to_string_lossy().to_string(),
        sheet_names: sheets,
        selected_sheet: chosen,
        delimiter: ',',
        has_header,
        columns,
        rows: normalized_rows,
        selected_rows: vec![true; count],
        current_record_idx: 0,
        ..Default::default()
    };
    conn.detect_copies_column();
    Ok(conn)
}

fn cell_data_to_string(d: &Data) -> String {
    match d {
        Data::Empty => String::new(),
        Data::String(s) => s.trim().to_string(),
        Data::Float(f) => {
            if f.fract().abs() < 1e-9 && f.abs() < 1e15 {
                format!("{}", *f as i64)
            } else {
                format!("{f}")
            }
        }
        Data::Int(i) => i.to_string(),
        Data::Bool(b) => b.to_string(),
        Data::DateTime(dt) => format!("{dt}"),
        Data::DateTimeIso(s) | Data::DurationIso(s) => s.clone(),
        Data::Error(e) => format!("#ERR({e:?})"),
    }
}

/// Load a CSV, TSV, semicolon-delimited, or pipe-delimited text file.
pub fn load_csv(path: &Path, delimiter: char, has_header: bool) -> Result<DatabaseConnection, String> {
    check_db_file_size(path)?;
    let mut rdr = csv::ReaderBuilder::new()
        .delimiter(delimiter as u8)
        .has_headers(has_header)
        .flexible(true)
        .from_path(path)
        .map_err(|e| format!("Failed to open CSV/Text file: {e}"))?;

    let mut columns: Vec<String> = if has_header {
        rdr.headers()
            .map_err(|e| format!("Failed to parse headers: {e}"))?
            .iter()
            .enumerate()
            .map(|(i, s)| {
                let t = s.trim().trim_start_matches('\u{feff}');
                if t.is_empty() { format!("Column_{}", i + 1) } else { t.to_string() }
            })
            .collect()
    } else {
        Vec::new()
    };

    let mut rows: Vec<Vec<String>> = Vec::new();
    for rec in rdr.records() {
        let rec = rec.map_err(|e| format!("CSV row error: {e}"))?;
        let vals: Vec<String> = rec.iter().map(|s| s.trim().to_string()).collect();
        if vals.iter().any(|s| !s.is_empty()) {
            rows.push(vals);
        }
    }

    let max_cols = rows
        .iter()
        .map(|r| r.len())
        .max()
        .unwrap_or(0)
        .max(columns.len());
    if columns.is_empty() {
        columns = (0..max_cols).map(|i| format!("Column_{}", i + 1)).collect();
    } else {
        while columns.len() < max_cols {
            columns.push(format!("Column_{}", columns.len() + 1));
        }
    }
    for r in &mut rows {
        r.resize(max_cols, String::new());
    }
    let count = rows.len();

    let mut conn = DatabaseConnection {
        source_kind: DbSourceKind::CsvText,
        file_path: path.to_string_lossy().to_string(),
        sheet_names: vec!["Sheet1".to_string()],
        selected_sheet: "Sheet1".to_string(),
        delimiter,
        has_header,
        columns,
        rows,
        selected_rows: vec![true; count],
        current_record_idx: 0,
        ..Default::default()
    };
    conn.detect_copies_column();
    Ok(conn)
}

/// Load a JSON file containing an array of objects `[ { "SKU": "...", ... }, ... ]`.
pub fn load_json(path: &Path) -> Result<DatabaseConnection, String> {
    check_db_file_size(path)?;
    let text = std::fs::read_to_string(path).map_err(|e| format!("Failed to read JSON: {e}"))?;
    let val: serde_json::Value =
        serde_json::from_str(&text).map_err(|e| format!("Invalid JSON: {e}"))?;
    let arr = val
        .as_array()
        .ok_or_else(|| "JSON root must be an array of record objects.".to_string())?;
    let mut columns: Vec<String> = Vec::new();
    for item in arr {
        if let Some(map) = item.as_object() {
            for k in map.keys() {
                if !columns.contains(k) {
                    columns.push(k.clone());
                }
            }
        }
    }
    if columns.is_empty() {
        return Err("JSON array contained no object keys.".to_string());
    }
    let mut rows = Vec::new();
    for item in arr {
        if let Some(map) = item.as_object() {
            let row = columns
                .iter()
                .map(|k| match map.get(k) {
                    Some(serde_json::Value::String(s)) => s.clone(),
                    Some(serde_json::Value::Null) | None => String::new(),
                    Some(other) => other.to_string(),
                })
                .collect();
            rows.push(row);
        }
    }
    let count = rows.len();
    let mut conn = DatabaseConnection {
        source_kind: DbSourceKind::Json,
        file_path: path.to_string_lossy().to_string(),
        sheet_names: vec!["JSON".to_string()],
        selected_sheet: "JSON".to_string(),
        has_header: true,
        columns,
        rows,
        selected_rows: vec![true; count],
        current_record_idx: 0,
        ..Default::default()
    };
    conn.detect_copies_column();
    Ok(conn)
}

/// Auto-detect file kind from extension and load it immediately.
pub fn load_auto(path: &Path) -> Result<DatabaseConnection, String> {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();
    match ext.as_str() {
        "xlsx" | "xls" | "xlsb" | "ods" => load_excel(path, None, true),
        "tsv" => load_csv(path, '\t', true),
        "json" => load_json(path),
        _ => load_csv(path, ',', true),
    }
}

/// Built-in sample dataset so users can explore Excel/CSV mapping without picking a file first.
pub fn built_in_products_sample() -> DatabaseConnection {
    let columns = vec![
        "SKU", "ProductName", "Category", "Price", "Unit", "BatchNo", "ExpiryDate", "Supplier", "WarehouseBin", "BarcodeEAN13", "QRPayload", "Copies",
    ]
    .into_iter()
    .map(String::from)
    .collect();

    let raw = [
        ["OT-1001", "Industrial Servo Motor 750W", "Motion Control", "$249.99", "EA", "B2612-A1", "2029-12-01", "Apex Automation", "A-01-04", "5901234123457", "https://example.com/item/OT-1001", "2"],
        ["OT-1002", "Stainless Pressure Valve 1/2\"", "Hydraulics", "$42.50", "EA", "B2612-A2", "2031-12-02", "FlowTech Corp", "B-03-11", "4006381333931", "https://example.com/item/OT-1002", "1"],
        ["OT-1003", "Optical Barcode Scanner Pro", "Peripherals", "$129.00", "EA", "B2612-B1", "2028-12-03", "ScanWave Labs", "C-02-07", "9780201379624", "https://example.com/item/OT-1003", "3"],
        ["OT-1004", "Thermal Transfer Ribbon 110x300m", "Consumables", "$18.75", "RL", "B2612-B5", "2028-06-04", "PrintCore Ind", "D-04-02", "012345678905", "https://example.com/item/OT-1004", "2"],
        ["OT-1005", "4x6 Shipping Labels (500ct)", "Consumables", "$14.95", "BX", "B2612-C3", "2030-12-05", "PrintCore Ind", "D-04-09", "8901030895559", "https://example.com/item/OT-1005", "1"],
        ["OT-1006", "CNC Carbide End Mill 10mm 4FL", "Tooling", "$36.20", "EA", "B2612-D1", "2035-12-06", "Vektor Tools", "E-01-12", "5012345678900", "https://example.com/item/OT-1006", "4"],
        ["OT-1007", "DIN Rail Power Supply 24V 10A", "Electrical", "$68.40", "EA", "B2612-D4", "2030-12-07", "VoltEdge Systems", "F-02-05", "4902778913833", "https://example.com/item/OT-1007", "1"],
        ["OT-1008", "Linear Ball Bearing LM12UU", "Mechanical", "$9.80", "PK", "B2612-E2", "2036-12-08", "Precision Motion", "A-04-08", "7351353700018", "https://example.com/item/OT-1008", "5"],
    ];

    let rows: Vec<Vec<String>> = raw.iter().map(|r| r.iter().map(|s| s.to_string()).collect()).collect();
    let count = rows.len();
    let mut conn = DatabaseConnection {
        source_kind: DbSourceKind::BuiltInSample,
        file_path: "Built-in: Products & Inventory Sample".to_string(),
        sheet_names: vec!["Products".to_string()],
        selected_sheet: "Products".to_string(),
        has_header: true,
        columns,
        rows,
        selected_rows: vec![true; count],
        current_record_idx: 0,
        ..Default::default()
    };
    conn.detect_copies_column();
    conn
}

/// Built-in shipping dataset for the 4x6 Shipping Label template.
pub fn built_in_shipping_sample() -> DatabaseConnection {
    let columns = vec![
        "OrderNo", "TrackingNo", "Carrier", "Service", "ShipFromName", "ShipFromAddr",
        "ShipToName", "ShipToCompany", "ShipToAddr", "ShipToCityStateZip", "WeightKg",
        "PackageNo", "TotalPackages", "RoutingCode", "PONumber",
    ]
    .into_iter()
    .map(String::from)
    .collect();

    let raw = [
        ["ORD-88401", "1Z999AA10123456784", "FASTEX", "EXPRESS OVERNIGHT", "OpenTender Fulfillment", "450 Industrial Pkwy, Austin TX 78701", "Elena Rostova", "Nova Robotics Inc", "1280 Innovation Blvd Ste 400", "San Jose, CA 95134", "4.2", "1", "2", "CA-SJC-04", "PO-2026-7712"],
        ["ORD-88402", "1Z999AA10987654321", "FASTEX", "GROUND 2-DAY", "OpenTender Fulfillment", "450 Industrial Pkwy, Austin TX 78701", "Marcus Vance", "Vance Engineering", "782 Harbor View Dr", "Seattle, WA 98101", "11.8", "1", "1", "WA-SEA-11", "PO-2026-7715"],
        ["ORD-88403", "1Z999AA10456123789", "GLOBALAIR", "PRIORITY FREIGHT", "OpenTender Fulfillment", "450 Industrial Pkwy, Austin TX 78701", "Priya Nair", "Precision Optics Ltd", "19 Tech Park Rd", "Boston, MA 02116", "2.5", "1", "3", "MA-BOS-02", "PO-2026-7720"],
        ["ORD-88404", "1Z999AA10741852963", "FASTEX", "STANDARD GROUND", "OpenTender Fulfillment", "450 Industrial Pkwy, Austin TX 78701", "Kenji Takahashi", "Kuroda Automation", "510 Lakefront Ave", "Chicago, IL 60601", "8.0", "1", "1", "IL-CHI-09", "PO-2026-7729"],
    ];

    let rows: Vec<Vec<String>> = raw.iter().map(|r| r.iter().map(|s| s.to_string()).collect()).collect();
    let count = rows.len();
    DatabaseConnection {
        source_kind: DbSourceKind::BuiltInSample,
        file_path: "Built-in: Shipping Labels Sample".to_string(),
        sheet_names: vec!["Shipping".to_string()],
        selected_sheet: "Shipping".to_string(),
        has_header: true,
        columns,
        rows,
        selected_rows: vec![true; count],
        current_record_idx: 0,
        ..Default::default()
    }
}

/// Wizard mapping action for each database column.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MappingAction {
    Skip,
    BindExisting(String), // Object ID
    CreateText,
    CreateCode128,
    CreateQrCode,
    CreateDataMatrix,
    CreateEan13,
}

/// Compute a normalized similarity score between a column header and an object name.
pub fn fuzzy_match_score(col: &str, obj_name: &str) -> u32 {
    let c = col.to_lowercase().replace(['_', '-', ' '], "");
    let o = obj_name.to_lowercase().replace(['_', '-', ' '], "");
    if c.is_empty() || o.is_empty() {
        return 0;
    }
    if c == o {
        return 100;
    }
    if o.contains(&c) || c.contains(&o) {
        return 75;
    }
    // Common alias groups
    let aliases: &[&[&str]] = &[
        &["sku", "partno", "partnumber", "itemcode", "productid", "code", "barcode"],
        &["productname", "itemname", "title", "description", "name", "product"],
        &["price", "cost", "rate", "amount", "mrp"],
        &["qr", "qrpayload", "url", "link", "qrcode"],
        &["ean", "ean13", "upc", "gtin"],
        &["batch", "batchno", "lot", "lotno"],
        &["exp", "expiry", "expirydate", "bestbefore"],
        &["tracking", "trackingno", "awb", "waybill"],
        &["order", "orderno", "orderid", "po"],
        &["bin", "location", "warehousebin", "rack", "shelf"],
    ];
    for grp in aliases {
        let ch = grp.iter().any(|a| c.contains(a));
        let oh = grp.iter().any(|a| o.contains(a));
        if ch && oh {
            return 60;
        }
    }
    0
}

/// Suggest the best smart default action for a column when auto-generating a label.
pub fn suggest_action_for_column(col: &str) -> MappingAction {
    let l = col.to_lowercase();
    if l.contains("qr") || l.contains("url") || l.contains("link") {
        MappingAction::CreateQrCode
    } else if l.contains("ean") {
        MappingAction::CreateEan13
    } else if l.contains("datamatrix") || l.contains("udi") || l.contains("dm_") {
        MappingAction::CreateDataMatrix
    } else if l.contains("sku") || l.contains("tracking") || l.contains("serial") || l.contains("barcode") {
        MappingAction::CreateCode128
    } else if l == "copies" || l == "printqty" {
        MappingAction::Skip
    } else {
        MappingAction::CreateText
    }
}
