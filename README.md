<p align="center">
  <img src="assets/label_studio_256.png" alt="Label Studio Logo" width="96" />
</p>

<h1 align="center">Label Studio v0.3.1</h1>

<p align="center">
  <strong>Fast, Offline-First Windows Label Designer &amp; Industrial Barcode Printing Studio in Pure Rust</strong><br/>
  Author: <strong>Santhosh Kumar V V</strong> (<strong>VVS Innovations</strong>) — <em>Modified by Santhosh</em><br/>
  <a href="https://github.com/vvs-kumar/Label-Studio">GitHub</a> &bull;
  MIT License &bull;
  Windows x64 &amp; x86 &bull;
  <strong>100% Offline</strong> (zero telemetry, zero outbound network)
</p>

---

## Screenshots

### Light Theme — Compact Icon-Only Excel Bar & Merged Ribbon
Clean single-line Quick Access icons (`New`, `Open`, `Save`, `Undo`, `Redo`, `Cut`, `Copy`, `Paste`, `Zoom`), live connected Excel/DB badge, and crisp 1D/2D barcode rendering.

![Light Theme Designer](assets/screenshots/01-light-theme-designer.png)

### Antigravity Dark Theme
High-contrast dark mode engineered for long production-floor and warehouse sessions.

![Dark Theme Designer](assets/screenshots/02-dark-theme-designer.png)

### 2-Label Thermal Ribbon Preview (Gap & Pitch)
Real-time thermal roll preview showing **2 consecutive labels on a single backing liner**, shaded amber **Gap**, blue **Pitch (`H + Gap`)** bracket, corner radius, and **`203 / 300 / 600 / 900 DPI`** selection.

![2-Label Ribbon Preview with Gap and Pitch](assets/screenshots/03-two-label-pitch-preview.png)

### Clean Icon-Only Modify Ribbon & Print Dialog (Brady / Zebra / Industrial)
| Icon-Only Align, Match Size & Order | Industrial Print Dialog & Async Loading |
| :---: | :---: |
| ![Modify Ribbon](assets/screenshots/04-modify-ribbon-icons.png) | ![Print Dialog](assets/screenshots/05-print-dialog-industrial.png) |

---

## Real-World Use Cases

- **Manufacturing & Electronics (Brady / DataMatrix):** Print high-density ECC 200 Data Matrix and PCB/wire labels up to **900 DPI** with exact thermal roll **Gap & Pitch** alignment, speed (`2–14 ips`), darkness (`0–30`), and cutter/peel-off modes.
- **Warehousing & Inventory:** Connect Excel workbooks (`.xlsx`/`.xls`/`.ods`) or CSVs directly — **no Microsoft Excel installation needed** — drag columns onto labels, and batch-print 100+ bin, SKU, and pallet tags in seconds.
- **Shipping & Logistics (4×6 Thermal & Multi-Up Sheets):** Print carrier shipping labels with Code 128 tracking barcodes, QR codes, order tables, or **Avery 5160 30-up** multi-page vector PDFs with crop marks.
- **Retail & Shelf Tagging:** Generate price & **EAN-13 / UPC-A** tags with live Excel record preview, right-click **Edit & Verify Mapping**, and HD product/brand logos with locked aspect ratios.
- **Air-Gapped & Security-Sensitive Facilities:** Runs completely offline with zero outbound HTTP/TLS/socket crates, zero `unsafe` blocks, and OWASP-hardened printer/SVG/file handling — safe for pharma, defense, and factory LANs.

---

## Key Features

- **Modern Curved UI (Light & Antigravity Dark):** Icon-only Excel Quick Access bar (`Ctrl+N/O/S/Z/Y/X/C/V/D/P`, `Ctrl++/-/0`), seamlessly merged `File / Home / Insert / Modify / View / Tools` ribbon, and non-blocking faded loading spinner while detecting printers.
- **Precision WYSIWYG Canvas:** Rulers (`mm` / `in` / `pt`) with crosshairs, gridlines, safe margins, magenta snap guides, rubber-band multi-select, **Match Width / Match Height / Same Size / Space Evenly H & V**, layers, grouping, lock, and undo/redo.
- **14 Pure-Rust 1D & 2D Barcodes:** Code 128, GS1-128, Code 39, Code 93, EAN-13, EAN-8, UPC-A, UPC-E, ITF / Interleaved 2 of 5, Codabar, **QR Code (L/M/Q/H)**, **Data Matrix ECC 200**, **PDF417**, and **Aztec Code**.
- **Excel / CSV / JSON Mapping Wizard:** Multi-sheet Excel reader (`calamine`), filtering, sorting, record checkboxes, **Visual Field Mapping Studio**, fuzzy auto-map, **drag-and-drop mapping**, and right-click **Edit & Verify Mapping** popup showing the exact connected file, sheet, row, and live value.
- **HD Images with Locked Aspect Ratio:** PNG/JPEG/BMP/GIF/WebP/TIFF (up to 12 MB) with automatic aspect-ratio locking, smooth scaling, grayscale, and thermal B&W threshold dithering.
- **Industrial Thermal Support:** **Windows Driver / Vector PDF 1.4**, **PNG**, **SVG**, **Zebra ZPL II**, **Brady Industrial (BPL/ZPL)**, **TSC/Godex TSPL2**, **SATO SBPL**, **Honeywell/Intermec DPL**, and **Eltron EPL2** — plus **Custom Thermal Roll** creation with exact `gap_v_mm` & **Pitch**.
- **Security Hardened (OWASP / VAPT):** Zero `unsafe` blocks, zero network crates, env-var parameterized PowerShell printer dispatch, `explorer.exe` direct file launch, ZPL/EPL/TSPL & SVG/XML sanitization, and bounded decompression limits. See [docs/VAPT_Report_and_Guidelines.md](docs/VAPT_Report_and_Guidelines.md).

---

## Project Structure

```text
src/
  main.rs         # Native eframe shell, icon, loading spinner & automated tests
  model.rs        # Document, PageSetup, StockPresets, Pitch/Gap, Objects, Printer profiles
  barcode.rs      # Unified 1D & 2D barcode encoder (rxing + qrcode)
  database.rs     # Excel/ODS/CSV/JSON loader, filter/sort & fuzzy mapping engine
  templates.rs    # Built-in professional label templates
  renderer.rs     # Vector PDF 1.4, SVG, PNG, ZPL II, Brady, TSPL2, SBPL, DPL, EPL2
  app.rs          # State, undo/redo, clipboard, align/match/space, async printer loader
  ui/
    theme.rs      # Curved Light & Antigravity Dark themes + vector icons
    ribbon.rs     # Icon-only Excel Quick Access bar & merged ribbon tabs
    toolbox.rs    # Data Sources (drag-drop), Quick Objects & Layers panes
    canvas.rs     # WYSIWYG canvas, rulers, snap guides, right-click mapping menu
    inspector.rs  # Position, DB Verification Card, HD Image controls, Style & Serial/Xf
    wizards.rs    # New Doc (2-label pitch preview), DB Mapping, Page Setup, Print & Preview
assets/           # Custom logo, embedded 64x64 RGBA, Inno Setup banners & screenshots
installer/        # Dual-arch (x86 + x64) no-admin Inno Setup 6 script (LabelStudio.iss)
docs/             # Setup Guide & OWASP/VAPT Report
sample_data/      # demo_inventory.xlsx (3 sheets), products.csv, shipping_labels.csv
scripts/          # Pure-Python logo & installer banner generator
```

---

## Building from Source

```powershell
# 64-bit Windows
cargo build --release --target x86_64-pc-windows-msvc

# 32-bit Windows
rustup target add i686-pc-windows-msvc
cargo build --release --target i686-pc-windows-msvc

# Run automated & security sanitization tests
cargo test
```

## Credits

- **Author:** Santhosh Kumar V V (**VVS Innovations**)
- **Modified by:** Santhosh

## License

MIT — see [LICENSE](LICENSE).
