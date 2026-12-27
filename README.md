# Label Studio v0.3.1

**Author:** Santhosh Kumar V V (**VVS Innovations**) — *Modified by Santhosh*  
**Platform:** Windows (64-bit `x64` & 32-bit `x86` native Rust binaries)  
**License:** MIT  
**Network / Privacy:** **100% offline** — zero outbound internet calls, zero telemetry, zero external runtime dependencies.

A fast, native Rust desktop label designer and barcode printing studio with a modern curved Excel/Antigravity Light & Dark UI, live 2-label thermal roll Gap & Pitch preview, Excel/CSV mapping wizard, and industrial printer support (**Brady, Zebra, TSC/Godex, SATO, Honeywell/Intermec, Eltron**).

---

## Features

- **Modern Curved UI (Light & Antigravity Dark Themes):** Compact icon-only Excel Quick Access bar (`New`, `Open`, `Save`, `Undo`, `Redo`, `Cut`, `Copy`, `Paste`, `Zoom`), seamlessly merged `File / Home / Insert / Modify / View / Tools` ribbon, clean icon-only `Modify` controls, and non-blocking faded loading spinner while detecting printers.
- **High-Precision WYSIWYG Canvas:** Rulers (`mm` / `in` / `pt`) with cursor crosshairs, gridlines, safe margin guides, smart alignment snap guides, zoom (`Ctrl+Wheel` / `Ctrl++` / `Ctrl+-` / `Ctrl+0`), pan (middle-drag), rubber-band multi-select, **Match Width / Match Height / Same Size / Space Evenly H & V**, rotate, layers, group/ungroup, lock, and undo/redo.
- **14 Pure-Rust 1D & 2D Barcodes:** Code 128, GS1-128, Code 39, Code 93, EAN-13, EAN-8, UPC-A, UPC-E, ITF / Interleaved 2 of 5, Codabar, **QR Code (L/M/Q/H)**, **Data Matrix ECC 200**, **PDF417**, and **Aztec Code**.
- **HD Images with Locked Aspect Ratio:** Insert PNG/JPEG/BMP/GIF/WebP/TIFF up to 12 MB with automatic aspect-ratio locking, smooth HD scaling, grayscale, and thermal B&W threshold dithering.
- **Excel / CSV / JSON Database & Mapping Wizard:** Native pure-Rust `.xlsx`, `.xls`, `.xlsb`, `.ods` (`calamine` — no Excel installation required), CSV/TSV/Text, and JSON loader with multi-sheet selector, filtering, sorting, record checkboxes, **Visual Field Mapping Studio**, auto-map, **drag-and-drop field mapping**, and a **right-click Edit & Verify Mapping popup** showing the connected Excel file, sheet, row, and live resolved value.
- **Thermal Rolls, Gap & Pitch Preview & 900 DPI:** Built-in Thermal Roll, **Brady Industrial**, Avery Sheet, and CR80 Badge presets, plus **`+ Add Custom Roll`**. Live **2-Label Ribbon Preview** shows exact `W × H`, shaded **Gap**, and **Pitch (`H + Gap`)** bracket across `203 / 300 / 600 / 900 DPI`.
- **Printing & Industrial Command Engines:** Real Windows printer detection (`Microsoft Print to PDF`, laser/inkjet, USB/thermal), **pure-Rust Vector PDF 1.4 multi-page generator** (exact mm dimensions + crop marks), **PNG**, **SVG**, **ZPL II**, **Brady Industrial (BPL/ZPL)**, **TSPL2**, **SATO SBPL**, **Honeywell/Intermec DPL**, and **EPL2** with configurable **Print Speed (`2–14 ips`)**, **Darkness (`0–30`)**, **Print Mode** (`Tear Off`, `Peel Off`, `Auto Cutter`, `Rewind`, `Batch`), and **Media Type**.
- **Security Hardened (OWASP / VAPT):** Zero `unsafe` blocks, zero HTTP/TLS/socket crates, env-var parameterized PowerShell printer dispatch, `explorer.exe` direct file launch, ZPL/EPL/TSPL and SVG/XML sanitization, and bounded file/image decompression limits. See [docs/VAPT_Report_and_Guidelines.md](docs/VAPT_Report_and_Guidelines.md).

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
assets/           # Custom logo (.ico, .png, embedded 64x64 RGBA, Inno Setup banners)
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

## Installer Wizard (No-Admin Default, Auto x86/x64)

Compile `installer/LabelStudio.iss` using **Inno Setup 6** (`ISCC.exe`) after placing binaries in `dist/bin/x64/LabelStudio.exe` and `dist/bin/x86/LabelStudio.exe`.

---

## Credits

- **Author:** Santhosh Kumar V V (**VVS Innovations**)
- **Modified by:** Santhosh

## License

MIT — see [LICENSE](LICENSE).
