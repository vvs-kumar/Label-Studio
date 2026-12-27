# Label Studio — Setup & User Guide

**Publisher:** VVS Innovations  
**Version:** 0.2.0  
**Supported OS:** Windows 10 / 11 (64-bit & 32-bit auto-detected)  
**Internet Access Required:** **No** (100% offline — no data leaves your computer)

---

## 1. Standard Installation (No Admin Required — Recommended)

1. Open the **`Setup Files`** folder.
2. Double-click **`LabelStudio_Setup_v0.2.0_x86_x64.exe`**.
3. When asked who to install for:
   - Choose **"Install for me only (recommended)"** — **NO Administrator password is needed**.
   - Only choose **"Install for all users"** if you want a system-wide installation in `C:\Program Files` (requires Admin).
4. The wizard automatically detects whether your PC is **64-bit (x64)** or **32-bit (x86)** and installs the matching native binary.
5. Leave **"Create a Desktop shortcut"** and **"Associate .otd label documents"** checked, then click **Install > Finish**.

Default per-user install location:
```text
%LOCALAPPDATA%\Programs\VVS Innovations\Label Studio\
```

---

## 2. Portable Mode (Zero Installation)

You can run **`LabelStudio.exe`** directly from a USB drive or any folder without running the installer:
- `LabelStudio_Portable_x64.exe` (for 64-bit Windows)
- `LabelStudio_Portable_x86.exe` (for 32-bit Windows, if included)

Keep the `sample_data\` folder next to the `.exe` if you want the sample Excel workbook and CSV files handy.

---

## 3. Quick Start Walkthrough

1. **Connect Excel / CSV Data:** Click the green/amber **`DB:`** pill in the top bar (or **Home → Excel/DB**), choose **Microsoft Excel / ODS**, select `sample_data\demo_inventory.xlsx`, pick a worksheet (`Products`, `Shipping`, or `AssetTags`), preview/filter rows, and use the **Visual Field Mapping Studio** to bind or auto-create objects.
2. **Design & Align Objects:** Draw Text, Barcodes (Code 128, EAN-13, QR, Data Matrix, PDF417, Aztec), Shapes, Lines, Tables, or **HD Images** (aspect ratio automatically locked). Select 2+ objects and right-click (or use **Home / Modify**) for **Match Width**, **Match Height**, **Match Same Size**, and **Space Evenly H/V**.
3. **Verify Barcode / QR Mapping:** Right-click any Barcode or QR Code → **Edit Data / Check Mapping...** to verify the exact connected Excel file, sheet, row number, mapped column, and live resolved value.
4. **Light / Antigravity Dark Theme:** Toggle anytime using the **Light Theme / Dark Theme** button in the top-right corner.
5. **Print & Preview:** Click **Print Preview** to inspect multi-up sheets (e.g., Avery 5160 30-up), then click **Print** to choose your Windows printer (`Microsoft Print to PDF`, thermal/laser/inkjet) or export **Vector PDF**, **PNG (300 DPI)**, **SVG**, **ZPL II**, **EPL2**, or **TSPL2**.

---

## 4. Uninstall

Open **Windows Settings → Apps → Installed Apps → Label Studio (VVS Innovations) → Uninstall**.
No Admin password is needed if installed in per-user mode.
