use crate::database::*;
use crate::model::*;
use crate::renderer::*;
use crate::templates;
use egui::{ColorImage, TextureHandle, TextureOptions};
use std::collections::HashMap;
use std::path::PathBuf;
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RibbonTab {
    File,
    #[default]
    Home,
    Insert,
    Modify,
    View,
    Tools,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum WorkspaceMode {
    #[default]
    TemplateDesign,
    DataEntryForm,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ToolboxTab {
    #[default]
    Components,
    DataSources,
    Layers,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum InspectorTab {
    #[default]
    Properties,
    DataSource,
    Style,
    Transforms,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DrawTool {
    #[default]
    Select,
    Pan,
    Text,
    Barcode(BarcodeSymbology),
    Shape(ShapeKind),
    Line,
    Image,
    Table,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ActiveDialog {
    #[default]
    None,
    NewDocumentWizard,
    DatabaseWizard,
    PageSetup,
    Print,
    PrintPreview,
    TemplateLibrary,
    CodeExport,
    NamedSources,
    DataEntryRunner,
    About,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecordScope {
    CurrentRecord,
    AllFiltered,
    CheckedOnly,
    Range,
}

#[derive(Debug, Clone)]
pub struct PrintSettings {
    pub printer_name: String,
    pub language: PrinterLanguage,
    pub print_speed_ips: u8, // 2..=14 ips (industrial thermal printers)
    pub darkness: u8,        // 0..=30 heat level
    pub print_mode: PrintMode,
    pub media_type: MediaType,
    pub scope: RecordScope,
    pub range_start: usize,
    pub range_end: usize,
    pub copies_per_record: usize,
    pub use_copies_column: bool,
    pub serialized_qty: usize,
    pub start_serial_offset: i64,
    pub prompt_data_entry_form: bool,
    pub show_crop_marks: bool,
}

impl Default for PrintSettings {
    fn default() -> Self {
        Self {
            printer_name: "Microsoft Print to PDF".to_string(),
            language: PrinterLanguage::WindowsPdf,
            print_speed_ips: 4,
            darkness: 18,
            print_mode: PrintMode::TearOff,
            media_type: MediaType::ThermalTransfer,
            scope: RecordScope::AllFiltered,
            range_start: 1,
            range_end: 5,
            copies_per_record: 1,
            use_copies_column: false,
            serialized_qty: 1,
            start_serial_offset: 0,
            prompt_data_entry_form: false,
            show_crop_marks: false,
        }
    }
}

#[derive(Debug, Clone)]
pub struct DbWizardState {
    pub step: usize, // 0..=4
    pub source_kind: DbSourceKind,
    pub file_path: String,
    pub sheet_names: Vec<String>,
    pub selected_sheet: String,
    pub delimiter: char,
    pub has_header: bool,
    pub staging_db: Option<DatabaseConnection>,
    pub mappings: Vec<(String, MappingAction)>,
    pub error: Option<String>,
}

impl Default for DbWizardState {
    fn default() -> Self {
        Self {
            step: 0,
            source_kind: DbSourceKind::Excel,
            file_path: String::new(),
            sheet_names: Vec::new(),
            selected_sheet: String::new(),
            delimiter: ',',
            has_header: true,
            staging_db: None,
            mappings: Vec::new(),
            error: None,
        }
    }
}

#[derive(Debug, Clone)]
pub struct CustomRollPreset {
    pub name: String,
    pub label_w_mm: f32,
    pub label_h_mm: f32,
    pub cols: usize,
    pub rows: usize,
    pub gap_h_mm: f32,
    pub gap_v_mm: f32,
    pub corner_radius_mm: f32,
}

#[derive(Debug, Clone)]
pub struct NewDocWizardState {
    pub step: usize, // 0..=3
    pub selected_template_id: String,
    pub selected_preset_idx: usize,
    pub draft_page: PageSetup,
    pub draft_title: String,
    pub custom_roll_name: String,
    pub custom_rolls: Vec<CustomRollPreset>,
}

impl Default for NewDocWizardState {
    fn default() -> Self {
        let mut p = PageSetup::default();
        p.apply_preset(&stock_presets()[1]);
        p.gap_v_mm = 3.0;
        p.gap_h_mm = 2.0;
        Self {
            step: 0,
            selected_template_id: "blank".to_string(),
            selected_preset_idx: 1,
            draft_page: p,
            draft_title: "New Label".to_string(),
            custom_roll_name: "My Thermal Roll".to_string(),
            custom_rolls: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExportCodeFormat {
    Zpl2,
    Epl2,
    Tspl2,
    Svg,
    JsonTemplate,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AlignOp {
    Left,
    CenterH,
    Right,
    Top,
    CenterV,
    Bottom,
    LabelCenterH,
    LabelCenterV,
    DistributeH,
    DistributeV,
    MatchWidth,
    MatchHeight,
    MatchSize,
}

pub struct OpenTenderApp {
    pub doc: LabelDocument,
    pub current_file_path: Option<PathBuf>,
    pub dirty: bool,
    pub db: DatabaseConnection,

    // UI state
    pub ribbon_tab: RibbonTab,
    pub workspace_mode: WorkspaceMode,
    pub toolbox_tab: ToolboxTab,
    pub inspector_tab: InspectorTab,
    pub active_dialog: ActiveDialog,
    pub draw_tool: DrawTool,
    pub dark_mode: bool,

    // Side panels
    pub show_toolbox: bool,
    pub show_inspector: bool,
    pub show_rulers: bool,
    pub show_grid: bool,
    pub snap_to_grid: bool,
    pub snap_to_objects: bool,
    pub show_margins: bool,
    pub show_field_names: bool,
    pub show_record_bar: bool,
    pub grid_spacing_mm: f32,
    pub unit: Unit,

    // Canvas camera
    pub zoom_px_per_mm: f32,
    pub pan_offset: egui::Vec2,
    pub cursor_mm: egui::Pos2,
    pub drag_start_mm: Option<egui::Pos2>,
    pub rubber_band_start: Option<egui::Pos2>,
    pub active_drag: Option<CanvasDragState>,
    pub snap_guides_x: Vec<f32>,
    pub snap_guides_y: Vec<f32>,

    // Selection & clipboard & undo
    pub selected_ids: Vec<String>,
    pub active_layer_id: String,
    pub clipboard: Vec<LabelObject>,
    pub undo_stack: Vec<LabelDocument>,
    pub redo_stack: Vec<LabelDocument>,
    /// Dedicated quick edit & mapping check popup opened from right-clicking a barcode/QR/object.
    pub mapping_check_obj_id: Option<String>,

    // Drag-and-drop field mapping payload
    pub dragging_db_column: Option<String>,
    pub dragging_named_source: Option<String>,

    // Printers & dialogs
    pub printers: Vec<String>,
    pub print_settings: PrintSettings,
    pub is_loading_printers: bool,
    pub loading_message: Option<String>,
    pub printer_rx: Option<std::sync::mpsc::Receiver<Vec<String>>>,
    pub preview_page: usize,
    pub preview_zoom: f32,
    pub db_wizard: DbWizardState,
    pub new_doc_wizard: NewDocWizardState,
    pub code_format: ExportCodeFormat,
    pub status_message: String,
    pub status_is_error: bool,
    pub recent_files: Vec<String>,

    // Cached image textures keyed by object id + path signature
    pub texture_cache: HashMap<String, (String, TextureHandle)>,
}

#[derive(Debug, Clone)]
pub enum CanvasDragState {
    Move {
        start_mouse_mm: egui::Pos2,
        origins: Vec<(String, f32, f32)>,
    },
    Resize {
        obj_id: String,
        handle: usize, // 0..8 clockwise starting top-left
        start_mouse_mm: egui::Pos2,
        orig_x: f32,
        orig_y: f32,
        orig_w: f32,
        orig_h: f32,
    },
    Rotate {
        obj_id: String,
        center_mm: egui::Pos2,
    },
    DrawCreate {
        start_mm: egui::Pos2,
        curr_mm: egui::Pos2,
    },
    RubberBand {
        start_mm: egui::Pos2,
        curr_mm: egui::Pos2,
    },
}

impl OpenTenderApp {
    pub fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        let doc = templates::build_product_4x2();
        let active_layer_id = doc.primary_layer_id();
        let db = built_in_products_sample();
        let printers = list_system_printers();
        let default_printer = printers
            .iter()
            .find(|p| p.to_lowercase().contains("pdf"))
            .or_else(|| printers.first())
            .cloned()
            .unwrap_or_else(|| "Microsoft Print to PDF".to_string());

        let mut print_settings = PrintSettings::default();
        print_settings.printer_name = default_printer.clone();
        let mut doc = doc;
        doc.page.printer_name = default_printer;

        Self {
            doc,
            current_file_path: None,
            dirty: false,
            db,
            ribbon_tab: RibbonTab::Home,
            workspace_mode: WorkspaceMode::TemplateDesign,
            toolbox_tab: ToolboxTab::DataSources,
            inspector_tab: InspectorTab::Properties,
            active_dialog: ActiveDialog::None,
            draw_tool: DrawTool::Select,
            dark_mode: false,
            show_toolbox: true,
            show_inspector: true,
            show_rulers: true,
            show_grid: true,
            snap_to_grid: true,
            snap_to_objects: true,
            show_margins: true,
            show_field_names: false,
            show_record_bar: true,
            grid_spacing_mm: 2.0,
            unit: Unit::Millimeters,
            zoom_px_per_mm: 6.2,
            pan_offset: egui::Vec2::ZERO,
            cursor_mm: egui::Pos2::ZERO,
            drag_start_mm: None,
            rubber_band_start: None,
            active_drag: None,
            snap_guides_x: Vec::new(),
            snap_guides_y: Vec::new(),
            selected_ids: Vec::new(),
            active_layer_id,
            clipboard: Vec::new(),
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            mapping_check_obj_id: None,
            dragging_db_column: None,
            dragging_named_source: None,
            printers,
            print_settings,
            is_loading_printers: false,
            loading_message: None,
            printer_rx: None,
            preview_page: 0,
            preview_zoom: 1.0,
            db_wizard: DbWizardState::default(),
            new_doc_wizard: NewDocWizardState::default(),
            code_format: ExportCodeFormat::Zpl2,
            status_message: "Ready — Connected to sample dataset (8 records). Drag any field onto the label or open Database Wizard!".to_string(),
            status_is_error: false,
            recent_files: Vec::new(),
            texture_cache: HashMap::new(),
        }
    }

    pub fn set_status(&mut self, msg: impl Into<String>, is_error: bool) {
        self.status_message = msg.into();
        self.status_is_error = is_error;
    }

    pub fn push_undo(&mut self) {
        self.undo_stack.push(self.doc.clone());
        if self.undo_stack.len() > 60 {
            self.undo_stack.remove(0);
        }
        self.redo_stack.clear();
        self.dirty = true;
    }

    pub fn undo(&mut self) {
        if let Some(prev) = self.undo_stack.pop() {
            self.redo_stack.push(self.doc.clone());
            self.doc = prev;
            self.selected_ids.retain(|id| self.doc.objects.iter().any(|o| &o.id == id));
            self.set_status("Undid last action.", false);
        }
    }

    pub fn redo(&mut self) {
        if let Some(next) = self.redo_stack.pop() {
            self.undo_stack.push(self.doc.clone());
            self.doc = next;
            self.selected_ids.retain(|id| self.doc.objects.iter().any(|o| &o.id == id));
            self.set_status("Redid action.", false);
        }
    }

    pub fn selected_object_mut(&mut self) -> Option<&mut LabelObject> {
        let id = self.selected_ids.first()?.clone();
        self.doc.objects.iter_mut().find(|o| o.id == id)
    }

    pub fn selected_object(&self) -> Option<&LabelObject> {
        let id = self.selected_ids.first()?;
        self.doc.objects.iter().find(|o| &o.id == id)
    }

    pub fn target_layer_id(&self) -> String {
        if self.doc.layers.iter().any(|l| l.id == self.active_layer_id) {
            self.active_layer_id.clone()
        } else {
            self.doc.primary_layer_id()
        }
    }

    pub fn add_object(&mut self, obj: LabelObject) {
        self.push_undo();
        let id = obj.id.clone();
        self.doc.objects.push(obj);
        self.selected_ids = vec![id];
        self.draw_tool = DrawTool::Select;
    }

    pub fn delete_selected(&mut self) {
        if self.selected_ids.is_empty() {
            return;
        }
        self.push_undo();
        let ids = self.selected_ids.clone();
        let locked_layers: Vec<String> = self
            .doc
            .layers
            .iter()
            .filter(|l| l.locked)
            .map(|l| l.id.clone())
            .collect();
        self.doc
            .objects
            .retain(|o| !ids.contains(&o.id) || o.locked || locked_layers.contains(&o.layer_id));
        self.selected_ids.clear();
        self.set_status("Deleted selected object(s).", false);
    }

    pub fn copy_selected(&mut self) {
        let objs: Vec<LabelObject> = self
            .doc
            .objects
            .iter()
            .filter(|o| self.selected_ids.contains(&o.id))
            .cloned()
            .collect();
        if !objs.is_empty() {
            let n = objs.len();
            self.clipboard = objs;
            self.set_status(format!("Copied {n} object(s)."), false);
        }
    }

    pub fn cut_selected(&mut self) {
        if self.selected_ids.is_empty() {
            return;
        }
        self.copy_selected();
        self.delete_selected();
        self.set_status("Cut selected object(s).", false);
    }

    /// Refresh Windows printers asynchronously on a background thread with faded loading overlay!
    pub fn refresh_printers_async(&mut self) {
        if self.is_loading_printers {
            return;
        }
        self.is_loading_printers = true;
        self.loading_message = Some("Detecting installed printers (Brady, Zebra, Windows)...".to_string());
        let (tx, rx) = std::sync::mpsc::channel();
        self.printer_rx = Some(rx);
        std::thread::spawn(move || {
            let list = list_system_printers();
            let _ = tx.send(list);
        });
    }

    pub fn poll_background_tasks(&mut self, ctx: &egui::Context) {
        if let Some(rx) = &self.printer_rx {
            if let Ok(list) = rx.try_recv() {
                if !list.is_empty() {
                    self.printers = list;
                    if !self.printers.contains(&self.print_settings.printer_name) {
                        if let Some(first) = self.printers.first() {
                            self.print_settings.printer_name = first.clone();
                        }
                    }
                    // Auto-select Brady / Zebra / TSC / Sato language when a matching printer is picked!
                    let pl = self.print_settings.printer_name.to_lowercase();
                    if pl.contains("brady") {
                        self.print_settings.language = PrinterLanguage::BradyIndustrial;
                    } else if pl.contains("zebra") || pl.contains("zt") || pl.contains("zd") || pl.contains("gk") {
                        self.print_settings.language = PrinterLanguage::Zpl2;
                    } else if pl.contains("tsc") || pl.contains("godex") || pl.contains("xprinter") {
                        self.print_settings.language = PrinterLanguage::Tspl2;
                    } else if pl.contains("sato") {
                        self.print_settings.language = PrinterLanguage::SatoSbpl;
                    } else if pl.contains("honeywell") || pl.contains("intermec") || pl.contains("datamax") {
                        self.print_settings.language = PrinterLanguage::HoneywellDpl;
                    }
                }
                self.is_loading_printers = false;
                self.loading_message = None;
                self.printer_rx = None;
                self.set_status(format!("Found {} printer(s).", self.printers.len()), false);
            } else {
                ctx.request_repaint();
            }
        }
    }

    pub fn paste_clipboard(&mut self) {
        if self.clipboard.is_empty() {
            return;
        }
        self.push_undo();
        let mut new_ids = Vec::new();
        let offset = 3.0;
        for item in &self.clipboard {
            let mut copy = item.clone();
            copy.id = Uuid::new_v4().to_string();
            copy.x_mm = (copy.x_mm + offset).min((self.doc.page.label_w_mm - copy.w_mm).max(0.0));
            copy.y_mm = (copy.y_mm + offset).min((self.doc.page.label_h_mm - copy.h_mm).max(0.0));
            new_ids.push(copy.id.clone());
            self.doc.objects.push(copy);
        }
        self.selected_ids = new_ids;
        self.set_status("Pasted object(s).", false);
    }

    pub fn duplicate_selected(&mut self) {
        self.copy_selected();
        self.paste_clipboard();
    }

    pub fn z_order_selected(&mut self, forward: bool, to_extreme: bool) {
        if self.selected_ids.len() != 1 {
            return;
        }
        let id = self.selected_ids[0].clone();
        if let Some(idx) = self.doc.objects.iter().position(|o| o.id == id) {
            self.push_undo();
            let obj = self.doc.objects.remove(idx);
            let target = if to_extreme {
                if forward { self.doc.objects.len() } else { 0 }
            } else if forward {
                (idx + 1).min(self.doc.objects.len())
            } else {
                idx.saturating_sub(1)
            };
            self.doc.objects.insert(target, obj);
        }
    }

    pub fn align_selected(&mut self, op: AlignOp) {
        if self.selected_ids.is_empty() {
            return;
        }
        let lw = self.doc.page.label_w_mm;
        let lh = self.doc.page.label_h_mm;
        let ids = self.selected_ids.clone();

        if matches!(op, AlignOp::LabelCenterH | AlignOp::LabelCenterV) {
            self.push_undo();
            for obj in &mut self.doc.objects {
                if ids.contains(&obj.id) {
                    if op == AlignOp::LabelCenterH { obj.x_mm = (lw - obj.w_mm) * 0.5; }
                    if op == AlignOp::LabelCenterV { obj.y_mm = (lh - obj.h_mm) * 0.5; }
                }
            }
            return;
        }

        if ids.len() < 2 {
            // Single object aligns relative to label bounds
            self.push_undo();
            if let Some(obj) = self.doc.objects.iter_mut().find(|o| o.id == ids[0]) {
                match op {
                    AlignOp::Left => obj.x_mm = 2.0,
                    AlignOp::CenterH => obj.x_mm = (lw - obj.w_mm) * 0.5,
                    AlignOp::Right => obj.x_mm = (lw - obj.w_mm - 2.0).max(0.0),
                    AlignOp::Top => obj.y_mm = 2.0,
                    AlignOp::CenterV => obj.y_mm = (lh - obj.h_mm) * 0.5,
                    AlignOp::Bottom => obj.y_mm = (lh - obj.h_mm - 2.0).max(0.0),
                    _ => {}
                }
            }
            return;
        }

        let sel: Vec<&LabelObject> = self.doc.objects.iter().filter(|o| ids.contains(&o.id)).collect();
        let min_x = sel.iter().map(|o| o.x_mm).fold(f32::MAX, f32::min);
        let max_x = sel.iter().map(|o| o.x_mm + o.w_mm).fold(f32::MIN, f32::max);
        let min_y = sel.iter().map(|o| o.y_mm).fold(f32::MAX, f32::min);
        let max_y = sel.iter().map(|o| o.y_mm + o.h_mm).fold(f32::MIN, f32::max);
        let mid_x = (min_x + max_x) * 0.5;
        let mid_y = (min_y + max_y) * 0.5;

        self.push_undo();
        match op {
            AlignOp::MatchWidth => {
                if let Some(ref_w) = self.doc.objects.iter().find(|o| o.id == ids[0]).map(|o| o.w_mm) {
                    for obj in &mut self.doc.objects {
                        if ids.contains(&obj.id) { obj.w_mm = ref_w; }
                    }
                    self.set_status(format!("Matched width to {ref_w:.1} mm across {} objects.", ids.len()), false);
                }
            }
            AlignOp::MatchHeight => {
                if let Some(ref_h) = self.doc.objects.iter().find(|o| o.id == ids[0]).map(|o| o.h_mm) {
                    for obj in &mut self.doc.objects {
                        if ids.contains(&obj.id) { obj.h_mm = ref_h; }
                    }
                    self.set_status(format!("Matched height to {ref_h:.1} mm across {} objects.", ids.len()), false);
                }
            }
            AlignOp::MatchSize => {
                if let Some((ref_w, ref_h)) = self.doc.objects.iter().find(|o| o.id == ids[0]).map(|o| (o.w_mm, o.h_mm)) {
                    for obj in &mut self.doc.objects {
                        if ids.contains(&obj.id) {
                            obj.w_mm = ref_w;
                            obj.h_mm = ref_h;
                        }
                    }
                    self.set_status(format!("Matched size ({ref_w:.1} x {ref_h:.1} mm) across {} objects.", ids.len()), false);
                }
            }
            AlignOp::DistributeH if ids.len() >= 2 => {
                let mut ordered: Vec<(String, f32, f32)> = self.doc.objects.iter().filter(|o| ids.contains(&o.id)).map(|o| (o.id.clone(), o.x_mm, o.w_mm)).collect();
                ordered.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal));
                if ordered.len() >= 3 {
                    let total_w: f32 = ordered.iter().map(|x| x.2).sum();
                    let start = ordered.first().unwrap().1;
                    let end = ordered.last().unwrap().1 + ordered.last().unwrap().2;
                    let gap = (end - start - total_w) / (ordered.len() - 1) as f32;
                    let mut cur = start;
                    for (id, _, w) in ordered {
                        if let Some(o) = self.doc.objects.iter_mut().find(|o| o.id == id) {
                            o.x_mm = cur;
                        }
                        cur += w + gap;
                    }
                    self.set_status(format!("Evenly spaced horizontally (gap: {gap:.1} mm)."), false);
                }
            }
            AlignOp::DistributeV if ids.len() >= 2 => {
                let mut ordered: Vec<(String, f32, f32)> = self.doc.objects.iter().filter(|o| ids.contains(&o.id)).map(|o| (o.id.clone(), o.y_mm, o.h_mm)).collect();
                ordered.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal));
                if ordered.len() >= 3 {
                    let total_h: f32 = ordered.iter().map(|x| x.2).sum();
                    let start = ordered.first().unwrap().1;
                    let end = ordered.last().unwrap().1 + ordered.last().unwrap().2;
                    let gap = (end - start - total_h) / (ordered.len() - 1) as f32;
                    let mut cur = start;
                    for (id, _, h) in ordered {
                        if let Some(o) = self.doc.objects.iter_mut().find(|o| o.id == id) {
                            o.y_mm = cur;
                        }
                        cur += h + gap;
                    }
                    self.set_status(format!("Evenly spaced vertically (gap: {gap:.1} mm)."), false);
                }
            }
            _ => {
                for obj in &mut self.doc.objects {
                    if !ids.contains(&obj.id) { continue; }
                    match op {
                        AlignOp::Left => obj.x_mm = min_x,
                        AlignOp::CenterH => obj.x_mm = mid_x - obj.w_mm * 0.5,
                        AlignOp::Right => obj.x_mm = max_x - obj.w_mm,
                        AlignOp::Top => obj.y_mm = min_y,
                        AlignOp::CenterV => obj.y_mm = mid_y - obj.h_mm * 0.5,
                        AlignOp::Bottom => obj.y_mm = max_y - obj.h_mm,
                        _ => {}
                    }
                }
            }
        }
    }

    pub fn group_selected(&mut self) {
        if self.selected_ids.len() < 2 { return; }
        self.push_undo();
        let gid = Uuid::new_v4().to_string();
        let ids = self.selected_ids.clone();
        for o in &mut self.doc.objects {
            if ids.contains(&o.id) { o.group_id = Some(gid.clone()); }
        }
        self.set_status("Grouped selected objects.", false);
    }

    pub fn ungroup_selected(&mut self) {
        if self.selected_ids.is_empty() { return; }
        self.push_undo();
        let ids = self.selected_ids.clone();
        for o in &mut self.doc.objects {
            if ids.contains(&o.id) { o.group_id = None; }
        }
        self.set_status("Ungrouped selected objects.", false);
    }

    pub fn rotate_selected(&mut self, delta_deg: f32) {
        if self.selected_ids.is_empty() { return; }
        self.push_undo();
        let ids = self.selected_ids.clone();
        for o in &mut self.doc.objects {
            if ids.contains(&o.id) {
                o.rotation_deg = (o.rotation_deg + delta_deg).rem_euclid(360.0);
            }
        }
    }

    pub fn fit_label_to_view(&mut self, viewport_size: egui::Vec2) {
        let avail_w = (viewport_size.x - 100.0).max(120.0);
        let avail_h = (viewport_size.y - 110.0).max(120.0);
        let zx = avail_w / self.doc.page.label_w_mm.max(10.0);
        let zy = avail_h / self.doc.page.label_h_mm.max(10.0);
        self.zoom_px_per_mm = zx.min(zy).clamp(1.5, 24.0);
        self.pan_offset = egui::Vec2::ZERO;
    }

    pub fn open_database_wizard(&mut self) {
        self.db_wizard = DbWizardState {
            step: if self.db.is_connected() { 2 } else { 0 },
            source_kind: self.db.source_kind,
            file_path: self.db.file_path.clone(),
            sheet_names: self.db.sheet_names.clone(),
            selected_sheet: self.db.selected_sheet.clone(),
            delimiter: if self.db.delimiter == '\0' { ',' } else { self.db.delimiter },
            has_header: self.db.has_header,
            staging_db: if self.db.is_connected() { Some(self.db.clone()) } else { None },
            mappings: Vec::new(),
            error: None,
        };
        if let Some(st) = self.db_wizard.staging_db.clone() {
            self.rebuild_wizard_mappings(&st);
        }
        self.active_dialog = ActiveDialog::DatabaseWizard;
    }

    pub fn rebuild_wizard_mappings(&mut self, db: &DatabaseConnection) {
        let mut mappings = Vec::new();
        for col in &db.columns {
            // Prefer already-bound object, else best fuzzy match >= 60.
            let existing = self
                .doc
                .objects
                .iter()
                .find(|o| o.data_source.linked_column().map(|c| c.eq_ignore_ascii_case(col)).unwrap_or(false))
                .map(|o| o.id.clone());
            let action = if let Some(id) = existing {
                MappingAction::BindExisting(id)
            } else {
                let best = self
                    .doc
                    .objects
                    .iter()
                    .filter(|o| o.kind.supports_data_source())
                    .map(|o| (o.id.clone(), fuzzy_match_score(col, &o.name)))
                    .max_by_key(|x| x.1);
                if let Some((id, score)) = best {
                    if score >= 60 {
                        MappingAction::BindExisting(id)
                    } else {
                        MappingAction::Skip
                    }
                } else {
                    MappingAction::Skip
                }
            };
            mappings.push((col.clone(), action));
        }
        self.db_wizard.mappings = mappings;
    }

    pub fn apply_wizard_mappings(&mut self) {
        let Some(new_db) = self.db_wizard.staging_db.clone() else {
            return;
        };
        self.push_undo();
        self.doc.linked_database_path = Some(new_db.file_path.clone());
        self.doc.linked_sheet_name = Some(new_db.selected_sheet.clone());
        let layer_id = self.target_layer_id();

        let mut next_y = 4.0f32;
        let max_w = (self.doc.page.label_w_mm - 8.0).max(20.0);
        let mut bound_count = 0usize;

        for (col, action) in self.db_wizard.mappings.clone() {
            let sample = new_db.sample_value(&col);
            match action {
                MappingAction::Skip => {}
                MappingAction::BindExisting(oid) => {
                    if let Some(obj) = self.doc.objects.iter_mut().find(|o| o.id == oid) {
                        obj.data_source = DataSource::DatabaseField { column: col, fallback: sample };
                        bound_count += 1;
                    }
                }
                MappingAction::CreateText => {
                    let obj = LabelObject::new(
                        col.clone(),
                        &layer_id,
                        4.0,
                        next_y.min(self.doc.page.label_h_mm - 8.0),
                        max_w * 0.72,
                        6.0,
                        ObjectKind::Text(TextProps { font_size_pt: 9.0, ..Default::default() }),
                        DataSource::DatabaseField { column: col, fallback: sample },
                    );
                    self.doc.objects.push(obj);
                    next_y += 7.5;
                    bound_count += 1;
                }
                MappingAction::CreateCode128 => {
                    let obj = LabelObject::new(
                        format!("{col} Barcode"),
                        &layer_id,
                        4.0,
                        next_y.min(self.doc.page.label_h_mm - 16.0),
                        max_w * 0.7,
                        14.0,
                        ObjectKind::Barcode(BarcodeProps { symbology: BarcodeSymbology::Code128, ..Default::default() }),
                        DataSource::DatabaseField { column: col, fallback: sample },
                    );
                    self.doc.objects.push(obj);
                    next_y += 16.0;
                    bound_count += 1;
                }
                MappingAction::CreateEan13 => {
                    let obj = LabelObject::new(
                        format!("{col} EAN-13"),
                        &layer_id,
                        4.0,
                        next_y.min(self.doc.page.label_h_mm - 16.0),
                        max_w * 0.65,
                        14.0,
                        ObjectKind::Barcode(BarcodeProps { symbology: BarcodeSymbology::Ean13, ..Default::default() }),
                        DataSource::DatabaseField { column: col, fallback: sample },
                    );
                    self.doc.objects.push(obj);
                    next_y += 16.0;
                    bound_count += 1;
                }
                MappingAction::CreateQrCode => {
                    let side = (self.doc.page.label_h_mm * 0.42).clamp(14.0, 26.0);
                    let obj = LabelObject::new(
                        format!("{col} QR"),
                        &layer_id,
                        (self.doc.page.label_w_mm - side - 4.0).max(4.0),
                        4.0,
                        side,
                        side,
                        ObjectKind::Barcode(BarcodeProps { symbology: BarcodeSymbology::QrCode, show_human_readable: false, quiet_zone_modules: 1, ..Default::default() }),
                        DataSource::DatabaseField { column: col, fallback: sample },
                    );
                    self.doc.objects.push(obj);
                    bound_count += 1;
                }
                MappingAction::CreateDataMatrix => {
                    let side = (self.doc.page.label_h_mm * 0.4).clamp(12.0, 24.0);
                    let obj = LabelObject::new(
                        format!("{col} DataMatrix"),
                        &layer_id,
                        (self.doc.page.label_w_mm - side - 4.0).max(4.0),
                        4.0,
                        side,
                        side,
                        ObjectKind::Barcode(BarcodeProps { symbology: BarcodeSymbology::DataMatrix, show_human_readable: false, quiet_zone_modules: 1, ..Default::default() }),
                        DataSource::DatabaseField { column: col, fallback: sample },
                    );
                    self.doc.objects.push(obj);
                    bound_count += 1;
                }
            }
        }

        let count = new_db.rows.len();
        self.db = new_db;
        self.active_dialog = ActiveDialog::None;
        self.set_status(format!("Connected {} record(s) and mapped {bound_count} field(s)!", count), false);
    }

    pub fn build_print_items(&self) -> Vec<PrintJobItem> {
        let mut items = Vec::new();
        if !self.db.is_connected() {
            let qty = self.print_settings.copies_per_record.max(1).max(self.print_settings.serialized_qty);
            for s in 0..qty {
                items.push(PrintJobItem {
                    row_idx: None,
                    serial_index: self.print_settings.start_serial_offset + s as i64,
                });
            }
            return items;
        }

        let filtered = self.db.filtered_indices();
        let row_list: Vec<usize> = match self.print_settings.scope {
            RecordScope::CurrentRecord => vec![self.db.current_record_idx.min(self.db.rows.len().saturating_sub(1))],
            RecordScope::AllFiltered => filtered,
            RecordScope::CheckedOnly => filtered
                .into_iter()
                .filter(|&ri| self.db.selected_rows.get(ri).copied().unwrap_or(false))
                .collect(),
            RecordScope::Range => {
                let s = self.print_settings.range_start.saturating_sub(1);
                let e = self.print_settings.range_end.min(filtered.len());
                if s < e { filtered[s..e].to_vec() } else { Vec::new() }
            }
        };

        let mut serial_idx = self.print_settings.start_serial_offset;
        for ri in row_list {
            let copies = if self.print_settings.use_copies_column {
                self.db.record_copies(ri)
            } else {
                self.print_settings.copies_per_record.max(1)
            };
            let total = copies * self.print_settings.serialized_qty.max(1);
            for _ in 0..total {
                items.push(PrintJobItem { row_idx: Some(ri), serial_index: serial_idx });
                serial_idx += 1;
            }
        }
        items
    }

    pub fn get_or_load_texture(&mut self, ctx: &egui::Context, obj_id: &str, props: &ImageProps) -> Option<TextureHandle> {
        let sig = format!(
            "{}:{}:{}:{}:{}",
            props.path,
            props.embedded_base64.as_ref().map(|s| s.len()).unwrap_or(0),
            props.grayscale,
            props.threshold_thermal,
            props.threshold_level
        );
        if let Some((old_sig, handle)) = self.texture_cache.get(obj_id) {
            if old_sig == &sig {
                return Some(handle.clone());
            }
        }
        let img = load_object_image(props)?.to_rgba8();
        let size = [img.width() as usize, img.height() as usize];
        let color_img = ColorImage::from_rgba_unmultiplied(size, img.as_raw());
        let handle = ctx.load_texture(format!("img_{obj_id}"), color_img, TextureOptions::LINEAR);
        self.texture_cache.insert(obj_id.to_string(), (sig, handle.clone()));
        Some(handle)
    }

    pub fn save_document_to(&mut self, path: &PathBuf) {
        match serde_json::to_string_pretty(&self.doc) {
            Ok(json) => match std::fs::write(path, json) {
                Ok(()) => {
                    self.current_file_path = Some(path.clone());
                    self.dirty = false;
                    let p = path.to_string_lossy().to_string();
                    if !self.recent_files.contains(&p) {
                        self.recent_files.insert(0, p.clone());
                        self.recent_files.truncate(8);
                    }
                    self.set_status(format!("Saved label document to {}", path.display()), false);
                }
                Err(e) => self.set_status(format!("Save failed: {e}"), true),
            },
            Err(e) => self.set_status(format!("Serialization error: {e}"), true),
        }
    }

    pub fn open_document_dialog(&mut self) {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("Label Studio Document (*.otd, *.json)", &["otd", "json"])
            .pick_file()
        {
            if let Ok(meta) = std::fs::metadata(&path) {
                if meta.len() > 16 * 1024 * 1024 {
                    self.set_status("Label document exceeds 16 MB safety limit.", true);
                    return;
                }
            }
            match std::fs::read_to_string(&path) {
                Ok(text) => match serde_json::from_str::<LabelDocument>(&text) {
                    Ok(doc) => {
                        self.active_layer_id = doc.primary_layer_id();
                        self.doc = doc;
                        self.selected_ids.clear();
                        self.undo_stack.clear();
                        self.redo_stack.clear();
                        self.current_file_path = Some(path.clone());
                        self.dirty = false;
                        self.texture_cache.clear();
                        self.set_status(format!("Opened {}", path.display()), false);
                    }
                    Err(e) => self.set_status(format!("Invalid label file: {e}"), true),
                },
                Err(e) => self.set_status(format!("Failed to read file: {e}"), true),
            }
        }
    }

    pub fn save_document_dialog(&mut self, force_save_as: bool) {
        if !force_save_as {
            if let Some(path) = self.current_file_path.clone() {
                self.save_document_to(&path);
                return;
            }
        }
        if let Some(path) = rfd::FileDialog::new()
            .set_file_name(&format!("{}.otd", self.doc.title.replace(' ', "_")))
            .add_filter("OpenTender Label (*.otd)", &["otd"])
            .save_file()
        {
            self.save_document_to(&path);
        }
    }

    pub fn insert_image_from_file_dialog(&mut self) {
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
            let aspect = nat_w.max(1) as f32 / nat_h.max(1) as f32;
            let max_w = (self.doc.page.label_w_mm * 0.42).clamp(16.0, 48.0);
            let max_h = (self.doc.page.label_h_mm * 0.62).clamp(14.0, 42.0);
            let (fit_w, fit_h) = if aspect >= max_w / max_h {
                (max_w, (max_w / aspect).max(4.0))
            } else {
                ((max_h * aspect).max(4.0), max_h)
            };
            let b64 = raw_bytes
                .filter(|b| b.len() < 12 * 1024 * 1024)
                .map(|b| base64::Engine::encode(&base64::engine::general_purpose::STANDARD, b));
            let name = path
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("Picture")
                .to_string();
            let obj = LabelObject::new(
                name,
                self.target_layer_id(),
                (self.doc.page.label_w_mm - fit_w) * 0.5,
                (self.doc.page.label_h_mm - fit_h) * 0.5,
                fit_w,
                fit_h,
                ObjectKind::Image(ImageProps {
                    path: path.to_string_lossy().to_string(),
                    embedded_base64: b64,
                    lock_aspect_ratio: true,
                    natural_w_px: nat_w,
                    natural_h_px: nat_h,
                    hd_quality: true,
                    ..Default::default()
                }),
                DataSource::Embedded { value: String::new() },
            );
            self.add_object(obj);
            self.set_status(format!("Inserted HD image ({nat_w} x {nat_h} px, aspect ratio locked)."), false);
        }
    }

    pub fn load_sample_template(&mut self, template_id: &str) {
        let doc = templates::build_template(template_id);
        self.active_layer_id = doc.primary_layer_id();
        self.doc = doc;
        self.selected_ids.clear();
        self.undo_stack.clear();
        self.redo_stack.clear();
        self.texture_cache.clear();
        if template_id == "shipping_4x6" {
            self.db = built_in_shipping_sample();
        } else if !self.db.is_connected() || self.db.source_kind == DbSourceKind::BuiltInSample {
            self.db = built_in_products_sample();
        }
        self.set_status(format!("Loaded template: {}", self.doc.title), false);
    }

    pub fn handle_shortcuts(&mut self, ctx: &egui::Context) {
        if ctx.wants_keyboard_input() {
            return;
        }
        let mut actions = Vec::new();
        ctx.input(|i| {
            let cmd = i.modifiers.ctrl || i.modifiers.command;
            let shift = i.modifiers.shift;
            if cmd && i.key_pressed(egui::Key::Z) && !shift { actions.push("undo"); }
            if (cmd && i.key_pressed(egui::Key::Y)) || (cmd && shift && i.key_pressed(egui::Key::Z)) { actions.push("redo"); }
            if cmd && i.key_pressed(egui::Key::C) { actions.push("copy"); }
            if cmd && i.key_pressed(egui::Key::X) { actions.push("cut"); }
            if cmd && i.key_pressed(egui::Key::V) { actions.push("paste"); }
            if cmd && i.key_pressed(egui::Key::D) { actions.push("dup"); }
            if cmd && i.key_pressed(egui::Key::Plus) || cmd && i.key_pressed(egui::Key::Equals) { actions.push("zoom_in"); }
            if cmd && i.key_pressed(egui::Key::Minus) { actions.push("zoom_out"); }
            if cmd && i.key_pressed(egui::Key::Num0) { actions.push("zoom_fit"); }
            if cmd && i.key_pressed(egui::Key::S) { actions.push(if shift { "save_as" } else { "save" }); }
            if cmd && i.key_pressed(egui::Key::O) { actions.push("open"); }
            if cmd && i.key_pressed(egui::Key::N) { actions.push("new"); }
            if cmd && i.key_pressed(egui::Key::P) { actions.push("print"); }
            if cmd && i.key_pressed(egui::Key::A) { actions.push("select_all"); }
            if cmd && i.key_pressed(egui::Key::G) { actions.push(if shift { "ungroup" } else { "group" }); }
            if i.key_pressed(egui::Key::Delete) || i.key_pressed(egui::Key::Backspace) { actions.push("delete"); }
            if i.key_pressed(egui::Key::Escape) { actions.push("esc"); }
            let step = if shift { 2.0 } else { 0.5 };
            if i.key_pressed(egui::Key::ArrowLeft) { actions.push(if step > 1.0 { "nudge_L10" } else { "nudge_L" }); }
            if i.key_pressed(egui::Key::ArrowRight) { actions.push(if step > 1.0 { "nudge_R10" } else { "nudge_R" }); }
            if i.key_pressed(egui::Key::ArrowUp) { actions.push(if step > 1.0 { "nudge_U10" } else { "nudge_U" }); }
            if i.key_pressed(egui::Key::ArrowDown) { actions.push(if step > 1.0 { "nudge_D10" } else { "nudge_D" }); }
        });
        for a in actions {
            match a {
                "undo" => self.undo(),
                "redo" => self.redo(),
                "copy" => self.copy_selected(),
                "cut" => self.cut_selected(),
                "paste" => self.paste_clipboard(),
                "dup" => self.duplicate_selected(),
                "zoom_in" => self.zoom_px_per_mm = (self.zoom_px_per_mm * 1.15).min(24.0),
                "zoom_out" => self.zoom_px_per_mm = (self.zoom_px_per_mm * 0.85).max(1.2),
                "zoom_fit" => { self.zoom_px_per_mm = 6.2; self.pan_offset = egui::Vec2::ZERO; }
                "save" => self.save_document_dialog(false),
                "save_as" => self.save_document_dialog(true),
                "open" => self.open_document_dialog(),
                "new" => self.active_dialog = ActiveDialog::NewDocumentWizard,
                "print" => {
                    self.active_dialog = ActiveDialog::Print;
                    self.refresh_printers_async();
                }
                "select_all" => {
                    self.selected_ids = self.doc.objects.iter().filter(|o| self.doc.is_object_visible(o) && !self.doc.is_object_locked(o)).map(|o| o.id.clone()).collect();
                }
                "group" => self.group_selected(),
                "ungroup" => self.ungroup_selected(),
                "delete" => self.delete_selected(),
                "esc" => {
                    self.draw_tool = DrawTool::Select;
                    if self.active_dialog != ActiveDialog::None {
                        self.active_dialog = ActiveDialog::None;
                    }
                }
                "nudge_L" | "nudge_L10" | "nudge_R" | "nudge_R10" | "nudge_U" | "nudge_U10" | "nudge_D" | "nudge_D10" => {
                    let (dx, dy) = match a {
                        "nudge_L" => (-0.5, 0.0), "nudge_L10" => (-2.0, 0.0),
                        "nudge_R" => (0.5, 0.0), "nudge_R10" => (2.0, 0.0),
                        "nudge_U" => (0.0, -0.5), "nudge_U10" => (0.0, -2.0),
                        "nudge_D" => (0.0, 0.5), _ => (0.0, 2.0),
                    };
                    let ids = self.selected_ids.clone();
                    if !ids.is_empty() {
                        for o in &mut self.doc.objects {
                            if ids.contains(&o.id) && !o.locked {
                                o.x_mm += dx;
                                o.y_mm += dy;
                            }
                        }
                        self.dirty = true;
                    }
                }
                _ => {}
            }
        }
    }
}
