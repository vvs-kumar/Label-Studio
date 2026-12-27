<p align="center">
  <img src="assets/label_studio_256.png" alt="Label Studio Logo" width="96" />
</p>

<h1 align="center">Label Studio v0.3.1</h1>

<p align="center">
  <strong>Fast, Offline-First Windows Label Designer &amp; Industrial Barcode Printing Studio in Pure Rust</strong><br/>
  Developed by <strong>Santhosh Kumar V V</strong> (<strong>VVS Innovations</strong>)<br/>
  <a href="https://github.com/vvs-kumar/Label-Studio">GitHub</a> &bull;
  MIT License &bull;
  Windows x64 &amp; x86 &bull;
  100% Offline
</p>

---

## Screenshots

### Light Theme — Compact Toolbar & Ribbon
Single-line Quick Access icons (`New`, `Open`, `Save`, `Undo`, `Redo`, `Cut`, `Copy`, `Paste`, `Zoom`), live connected spreadsheet/database status badge, and crisp 1D/2D barcode rendering.

![Light Theme Designer](assets/screenshots/01-light-theme-designer.png)

### Dark Theme
High-contrast dark interface built for comfortable long production-floor and warehouse sessions.

![Dark Theme Designer](assets/screenshots/02-dark-theme-designer.png)

### 2-Label Thermal Ribbon Preview (Gap & Pitch)
Real-time thermal roll preview showing **2 consecutive labels on a single backing liner**, shaded **Gap**, **Pitch (`H + Gap`)** bracket, corner radius, and **`203 / 300 / 600 / 900 DPI`** selection.

![2-Label Ribbon Preview with Gap and Pitch](assets/screenshots/03-two-label-pitch-preview.png)

### Align & Order Tools & Industrial Print Dialog
| Icon-Only Align, Match Size & Order | Industrial Print Dialog |
| :---: | :---: |
| ![Modify Ribbon](assets/screenshots/04-modify-ribbon-icons.png) | ![Print Dialog](assets/screenshots/05-print-dialog-industrial.png) |

---

## Use Cases

- **Manufacturing & Electronics:** Design high-density Data Matrix (ECC 200), PCB, and wire labels up to **900 DPI** with exact thermal roll **Gap & Pitch** alignment, speed (`2–14 ips`), darkness (`0–30`), and cutter/peel-off modes.
- **Warehousing & Inventory:** Connect multi-sheet Excel (`.xlsx`/`.xls`/`.ods`), CSV, or JSON files directly — no Microsoft Excel installation required — drag fields onto the canvas, and batch-print 100+ bin, SKU, and pallet tags in seconds.
- **Shipping & Logistics:** Build 4×6 thermal shipping labels with Code 128 tracking barcodes, QR codes, and order tables, or **Avery 5160 30-up** multi-page vector PDFs with crop marks.
- **Retail & Shelf Tagging:** Generate price and **EAN-13 / UPC-A** tags with live record preview, right-click mapping verification, and high-resolution logos with locked aspect ratios.
- **Offline & Restricted Environments:** Runs completely locally with no internet dependency, no telemetry, and no external runtime requirements.

---

## Key Features

- **Modern Light & Dark UI:** Compact icon-only Quick Access bar (`Ctrl+N/O/S/Z/Y/X/C/V/D/P`, `Ctrl++/-/0`), merged `File / Home / Insert / Modify / View / Tools` ribbon, and background printer detection with a loading indicator.
- **Precision WYSIWYG Canvas:** Rulers (`mm` / `in` / `pt`) with crosshairs, gridlines, safe margins, snap guides, rubber-band multi-select, **Match Width / Match Height / Same Size / Space Evenly H & V**, layers, grouping, lock, and undo/redo.
- **14 Pure-Rust 1D & 2D Barcodes:** Code 128, GS1-128, Code 39, Code 93, EAN-13, EAN-8, UPC-A, UPC-E, ITF / Interleaved 2 of 5, Codabar, **QR Code (L/M/Q/H)**, **Data Matrix ECC 200**, **PDF417**, and **Aztec Code**.
- **Spreadsheet & Data Mapping Wizard:** Multi-sheet `.xlsx`/`.xls`/`.ods`, CSV/TSV/Text, and JSON loader with filtering, sorting, record checkboxes, **Visual Field Mapping Studio**, auto-map, **drag-and-drop field mapping**, and a right-click **Edit & Verify Mapping** popup showing the connected file, sheet, row, and live value.
- **HD Images with Locked Aspect Ratio:** PNG/JPEG/BMP/GIF/WebP/TIFF (up to 12 MB) with automatic aspect-ratio locking, smooth scaling, grayscale, and thermal monochrome threshold dithering.
- **Industrial Thermal Support:** **Windows Driver / Vector PDF 1.4**, **PNG**, **SVG**, **Zebra ZPL II**, **Brady Industrial (BPL/ZPL)**, **TSC/Godex TSPL2**, **SATO SBPL**, **Honeywell/Intermec DPL**, and **Eltron EPL2** — plus **Custom Thermal Roll** creation with exact gap & pitch controls.
- **Built-In Safety & Integrity:** Safe input handling, strict file/image size limits, sanitized printer/SVG outputs, and zero outbound network code.

---

## Project Structure

```text
src/
  main.rs         # Native eframe shell, icon, loading overlay & tests
  model.rs        # Document, PageSetup, StockPresets, Pitch/Gap, Objects, Printer profiles
  barcode.rs      # Unified 1D & 2D barcode encoder (rxing + qrcode)
  database.rs     # Excel/ODS/CSV/JSON loader, filter/sort & field mapping engine
  templates.rs    # Built-in label templates
  renderer.rs     # Vector PDF 1.4, SVG, PNG, ZPL II, Brady, TSPL2, SBPL, DPL, EPL2
  app.rs          # State, undo/redo, clipboard, align/match/space, async printer loader
  ui/
    theme.rs      # Light & Dark themes + vector icons
    ribbon.rs     # Compact Quick Access bar & merged ribbon tabs
    toolbox.rs    # Data Sources (drag-drop), Quick Objects & Layers panes
    canvas.rs     # WYSIWYG canvas, rulers, snap guides, right-click mapping menu
    inspector.rs  # Position, DB status card, HD image controls, style & serialization
    wizards.rs    # New Doc (2-label pitch preview), DB Mapping, Page Setup, Print & Preview
assets/           # App logo, icon, installer banners & screenshots
installer/        # Dual-arch (x86 + x64) no-admin Inno Setup 6 script
docs/             # Setup guide & documentation
sample_data/      # demo_inventory.xlsx (3 sheets), products.csv, shipping_labels.csv
scripts/          # Logo & banner generator
```

---

## Building from Source

```powershell
# 64-bit Windows
cargo build --release --target x86_64-pc-windows-msvc

# 32-bit Windows
rustup target add i686-pc-windows-msvc
cargo build --release --target i686-pc-windows-msvc

# Run automated tests
cargo test
```

## Author

**Santhosh Kumar V V** — **VVS Innovations**

## License

MIT — see [LICENSE](LICENSE).
