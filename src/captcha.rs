//! Captcha OCR: ddddocr common.onnx via ONNX Runtime (fully local, CPU).
//! Preprocessing + CTC decode ported from ddddocr (Python) ocr_engine.py:
//! grayscale -> resize to height 64 (aspect kept, Lanczos) -> /255 -> [1,1,64,W]
//! -> argmax per timestep -> drop consecutive dups and blank (index 0).

use std::path::Path;

use anyhow::{bail, Context, Result};
use image::imageops::FilterType;
use ort::session::Session;
use ort::value::Tensor;

pub struct CaptchaOcr {
    session: Session,
    input_name: String,
    charset: Vec<String>,
}

impl CaptchaOcr {
    /// `root` = repo root; expects models/ddddocr_common_old.onnx (ddddocr's
    /// DEFAULT model — common.onnx is the beta model and needs a different
    /// charset), models/ddddocr_charset.json, vendor/onnxruntime/onnxruntime.dll
    /// (see scripts/setup_ocr_vendor.py).
    pub fn new(root: &Path) -> Result<Self> {
        let dll = root.join("vendor/onnxruntime/onnxruntime.dll");
        if !dll.exists() {
            bail!("missing {}: run `python scripts/setup_ocr_vendor.py` first", dll.display());
        }
        std::env::set_var("ORT_DYLIB_PATH", &dll);

        let model = root.join("models/ddddocr_common_old.onnx");
        let session = Session::builder()
            .context("ort session builder (is onnxruntime.dll loadable?)")?
            .commit_from_file(&model)
            .with_context(|| format!("loading model {}", model.display()))?;
        let input_name = session.inputs[0].name.clone();

        let charset: Vec<String> = serde_json::from_str(
            &std::fs::read_to_string(root.join("models/ddddocr_charset.json"))
                .context("reading models/ddddocr_charset.json")?,
        )?;
        Ok(Self { session, input_name, charset })
    }

    pub fn classify(&mut self, image_bytes: &[u8]) -> Result<String> {
        let img = image::load_from_memory(image_bytes).context("decoding captcha image")?;
        let gray = img.to_luma8();
        let (w0, h0) = gray.dimensions();
        let target_h = 64u32;
        let target_w = ((w0 as f64) * (target_h as f64 / h0 as f64)).round().max(1.0) as u32;
        let resized = image::imageops::resize(&gray, target_w, target_h, FilterType::Lanczos3);

        let pixels: Vec<f32> = resized.pixels().map(|p| p[0] as f32 / 255.0).collect();
        let shape = vec![1i64, 1, target_h as i64, target_w as i64];
        let input = Tensor::from_array((shape, pixels))?;
        let outputs = self.session.run(ort::inputs![self.input_name.as_str() => input])?;
        let arr = outputs[0].try_extract_array::<f32>()?;

        // output layout: [T,1,C] or [1,T,C] (or [T,C]); argmax over classes per step
        let sh = arr.shape().to_vec();
        let (t, c, fixed_first): (usize, usize, bool) = match sh.as_slice() {
            [a, b, c] if *b == 1 => (*a, *c, true),
            [a, b, c] if *a == 1 => (*b, *c, false),
            [_a, b, c] => (*b, *c, false),
            [a, b] => (*a, *b, false),
            _ => bail!("unexpected model output shape {sh:?}"),
        };
        let mut out = String::new();
        let mut prev: i64 = -1;
        for i in 0..t {
            let mut best = 0usize;
            let mut best_v = f32::NEG_INFINITY;
            for k in 0..c {
                let v = if sh.len() == 3 {
                    if fixed_first { arr[[i, 0, k]] } else { arr[[0, i, k]] }
                } else {
                    arr[[i, k]]
                };
                if v > best_v { best_v = v; best = k; }
            }
            let idx = best as i64;
            if idx != prev && idx != 0 {
                if let Some(ch) = self.charset.get(best) {
                    out.push_str(ch);
                }
            }
            prev = idx;
        }
        Ok(out)
    }
}