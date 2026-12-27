use crate::model::{BarcodeSymbology, QrEcLevel};
use qrcode::{EcLevel, QrCode};
use rxing::{BarcodeFormat, EncodeHintType, EncodeHints, MultiFormatWriter, Writer};

/// Encoded black/white module grid ready for Canvas, PDF, SVG, PNG, or Thermal output.
#[derive(Debug, Clone)]
pub struct BarcodeMatrix {
    pub width: usize,
    pub height: usize,
    /// Row-major booleans: true = dark module/bar.
    pub modules: Vec<bool>,
    pub is_2d: bool,
    pub encoded_text: String,
    pub warning: Option<String>,
}

impl BarcodeMatrix {
    #[inline]
    pub fn get(&self, x: usize, y: usize) -> bool {
        if x < self.width && y < self.height {
            self.modules[y * self.width + x]
        } else {
            false
        }
    }

    /// Return horizontal run-lengths `(x_start, run_width)` for a row — fast for Canvas & PDF rendering.
    pub fn row_runs(&self, y: usize) -> Vec<(usize, usize)> {
        let mut runs = Vec::new();
        if y >= self.height {
            return runs;
        }
        let row_start = y * self.width;
        let mut x = 0;
        while x < self.width {
            if self.modules[row_start + x] {
                let start = x;
                while x < self.width && self.modules[row_start + x] {
                    x += 1;
                }
                runs.push((start, x - start));
            } else {
                x += 1;
            }
        }
        runs
    }
}

/// Encode any supported 1D/2D barcode symbology cleanly into a `BarcodeMatrix`.
/// Never panics: returns `Err(human_readable_reason)` for invalid lengths/characters.
pub fn encode_barcode(
    symbology: BarcodeSymbology,
    raw_data: &str,
    qr_ec: QrEcLevel,
    quiet_zone: u32,
) -> Result<BarcodeMatrix, String> {
    let data = if raw_data.trim().is_empty() {
        symbology.default_sample()
    } else {
        raw_data.trim()
    };

    if symbology == BarcodeSymbology::QrCode {
        let ec = match qr_ec {
            QrEcLevel::L => EcLevel::L,
            QrEcLevel::M => EcLevel::M,
            QrEcLevel::Q => EcLevel::Q,
            QrEcLevel::H => EcLevel::H,
        };
        let code = QrCode::with_error_correction_level(data.as_bytes(), ec)
            .map_err(|e| format!("QR encode error: {e}"))?;
        let colors = code.to_colors();
        let w = code.width();
        let q = quiet_zone as usize;
        let out_w = w + q * 2;
        let mut modules = vec![false; out_w * out_w];
        for y in 0..w {
            for x in 0..w {
                if colors[y * w + x] == qrcode::Color::Dark {
                    modules[(y + q) * out_w + (x + q)] = true;
                }
            }
        }
        return Ok(BarcodeMatrix {
            width: out_w,
            height: out_w,
            modules,
            is_2d: true,
            encoded_text: data.to_string(),
            warning: None,
        });
    }

    // Normalize numeric EAN/UPC inputs nicely with helpful warnings when auto-padded/fixed.
    let (normalized, warning) = normalize_for_symbology(symbology, data);

    let format = match symbology {
        BarcodeSymbology::Code128 | BarcodeSymbology::Gs1_128 => BarcodeFormat::CODE_128,
        BarcodeSymbology::Code39 => BarcodeFormat::CODE_39,
        BarcodeSymbology::Code93 => BarcodeFormat::CODE_93,
        BarcodeSymbology::Ean13 => BarcodeFormat::EAN_13,
        BarcodeSymbology::Ean8 => BarcodeFormat::EAN_8,
        BarcodeSymbology::UpcA => BarcodeFormat::UPC_A,
        BarcodeSymbology::UpcE => BarcodeFormat::UPC_E,
        BarcodeSymbology::Itf => BarcodeFormat::ITF,
        BarcodeSymbology::Codabar => BarcodeFormat::CODABAR,
        BarcodeSymbology::DataMatrix => BarcodeFormat::DATA_MATRIX,
        BarcodeSymbology::Pdf417 => BarcodeFormat::PDF_417,
        BarcodeSymbology::Aztec => BarcodeFormat::AZTEC,
        BarcodeSymbology::QrCode => unreachable!(),
    };

    let mut hints = EncodeHints::default();
    hints.Margin = Some(quiet_zone.to_string());
    if symbology == BarcodeSymbology::Pdf417 {
        hints.ErrorCorrection = Some("2".to_string());
    }
    let _ = EncodeHintType::MARGIN;

    let writer = MultiFormatWriter;
    let bm = writer
        .encode_with_hints(&normalized, &format, 1, 1, &hints)
        .map_err(|e| format!("{} encode error for '{normalized}': {e}", symbology.label()))?;

    let w = bm.getWidth() as usize;
    let h = if symbology.is_2d() {
        bm.getHeight() as usize
    } else {
        1
    };

    // For 1D barcodes rxing produces multiple identical rows; sample the middle row for crisp vector scaling.
    let sample_y = if symbology.is_2d() { 0 } else { (bm.getHeight() / 2) as u32 };
    let mut modules = vec![false; w * h];
    for y in 0..h {
        let src_y = if symbology.is_2d() { y as u32 } else { sample_y };
        for x in 0..w {
            modules[y * w + x] = bm.get(x as u32, src_y);
        }
    }

    // Trim excess horizontal whitespace around 1D barcodes, keep exact requested quiet_zone.
    if !symbology.is_2d() && w > 0 {
        let first = modules.iter().position(|&b| b).unwrap_or(0);
        let last = modules.iter().rposition(|&b| b).unwrap_or(w.saturating_sub(1));
        if first <= last {
            let core = &modules[first..=last];
            let q = quiet_zone as usize;
            let mut trimmed = vec![false; core.len() + q * 2];
            trimmed[q..q + core.len()].copy_from_slice(core);
            return Ok(BarcodeMatrix {
                width: trimmed.len(),
                height: 1,
                modules: trimmed,
                is_2d: false,
                encoded_text: normalized,
                warning,
            });
        }
    }

    Ok(BarcodeMatrix {
        width: w,
        height: h,
        modules,
        is_2d: symbology.is_2d(),
        encoded_text: normalized,
        warning,
    })
}

fn normalize_for_symbology(symbology: BarcodeSymbology, data: &str) -> (String, Option<String>) {
    match symbology {
        BarcodeSymbology::Ean13 => {
            let digits: String = data.chars().filter(|c| c.is_ascii_digit()).collect();
            if digits.len() == 12 {
                let cd = gs1_check_digit(&digits);
                (format!("{digits}{cd}"), Some("Auto-appended EAN-13 check digit".to_string()))
            } else if digits.len() == 13 {
                (digits, None)
            } else if digits.len() < 12 && !digits.is_empty() {
                let padded = format!("{digits:0>12}");
                let cd = gs1_check_digit(&padded);
                (format!("{padded}{cd}"), Some("Zero-padded to 12 digits + check digit".to_string()))
            } else {
                (data.to_string(), None)
            }
        }
        BarcodeSymbology::Ean8 => {
            let digits: String = data.chars().filter(|c| c.is_ascii_digit()).collect();
            if digits.len() == 7 {
                let cd = gs1_check_digit(&digits);
                (format!("{digits}{cd}"), Some("Auto-appended EAN-8 check digit".to_string()))
            } else {
                (digits, None)
            }
        }
        BarcodeSymbology::UpcA => {
            let digits: String = data.chars().filter(|c| c.is_ascii_digit()).collect();
            if digits.len() == 11 {
                let cd = gs1_check_digit(&digits);
                (format!("{digits}{cd}"), Some("Auto-appended UPC-A check digit".to_string()))
            } else if digits.len() == 12 {
                (digits, None)
            } else if digits.len() < 11 && !digits.is_empty() {
                let padded = format!("{digits:0>11}");
                let cd = gs1_check_digit(&padded);
                (format!("{padded}{cd}"), Some("Zero-padded to 11 digits + check digit".to_string()))
            } else {
                (data.to_string(), None)
            }
        }
        BarcodeSymbology::Itf => {
            let mut digits: String = data.chars().filter(|c| c.is_ascii_digit()).collect();
            if digits.len() % 2 == 1 {
                digits.insert(0, '0');
                return (digits, Some("Prepended '0' for even ITF digit count".to_string()));
            }
            (digits, None)
        }
        BarcodeSymbology::Code39 => {
            let upper = data.to_uppercase();
            if upper != data {
                (upper, Some("Code 39 converted to uppercase".to_string()))
            } else {
                (upper, None)
            }
        }
        BarcodeSymbology::Codabar => {
            let upper = data.to_uppercase();
            let valid_start = matches!(upper.chars().next(), Some('A' | 'B' | 'C' | 'D'));
            let valid_end = matches!(upper.chars().last(), Some('A' | 'B' | 'C' | 'D'));
            if !valid_start || !valid_end {
                (format!("A{upper}B"), Some("Wrapped with A/B start-stop chars".to_string()))
            } else {
                (upper, None)
            }
        }
        _ => (data.to_string(), None),
    }
}

fn gs1_check_digit(digits: &str) -> u32 {
    let sum: u32 = digits
        .chars()
        .rev()
        .enumerate()
        .filter_map(|(i, c)| c.to_digit(10).map(|d| if i % 2 == 0 { d * 3 } else { d }))
        .sum();
    (10 - (sum % 10)) % 10
}
