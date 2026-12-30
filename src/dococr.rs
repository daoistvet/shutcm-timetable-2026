//! General document OCR (Chinese+English) via RapidOCR PP-OCRv4 ONNX models.
//! Pipeline: det (DB post-process) → cls (180° rotation) → rec (CTC decode).
//! Models loaded from `models/rapidocr/`; charset from `models/ppocr_v4_keys.txt`.

use std::path::Path;

use anyhow::{bail, Context, Result};
use image::imageops::FilterType;
use image::{DynamicImage, RgbImage};
use ort::session::Session;
use ort::value::Tensor;

/// Returned when models/rapidocr is missing — callers fall back to `pending-ocr`.
#[derive(Debug)]
pub struct OcrUnavailable(pub String);

impl std::fmt::Display for OcrUnavailable {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "OCR unavailable: {}", self.0)
    }
}

/// One recognized text line.
#[derive(Debug, Clone)]
pub struct OcrLine {
    /// Axis-aligned bounding box (x_min, y_min, x_max, y_max) in original image coords.
    pub box_coords: (u32, u32, u32, u32),
    pub text: String,
    pub score: f32,
}

// Config constants from config.yaml
const DET_LIMIT_SIDE_LEN: f64 = 736.0;
const DET_LIMIT_TYPE_MIN: bool = true; // "min"
const DET_MEAN: [f32; 3] = [0.485, 0.456, 0.406];
const DET_STD: [f32; 3] = [0.229, 0.224, 0.225];
const DET_THRESH: f32 = 0.3;
const DET_BOX_THRESH: f32 = 0.5;
const DET_MAX_CANDIDATES: usize = 1000;
const DET_UNCLIP_RATIO: f64 = 1.6;
const DET_USE_DILATION: bool = true;
const DET_MIN_SIZE: f64 = 3.0;

const CLS_IMG_H: u32 = 48;
const CLS_IMG_W: u32 = 192;
const CLS_THRESH: f32 = 0.9;

const REC_IMG_H: u32 = 48;

pub struct DocOcr {
    det_session: Session,
    det_input_name: String,
    cls_session: Option<Session>,
    cls_input_name: Option<String>,
    rec_session: Session,
    rec_input_name: String,
    /// charset: index 0 = blank (unused), 1..=6623 → keys[i-1], 6624 = space
    charset: Vec<String>,
}

impl DocOcr {
    pub fn new(root: &Path) -> std::result::Result<Self, OcrUnavailable> {
        let model_dir = root.join("models/rapidocr");
        if !model_dir.is_dir() {
            return Err(OcrUnavailable(format!(
                "models/rapidocr not found at {}",
                model_dir.display()
            )));
        }
        let det_path = model_dir.join("ch_PP-OCRv4_det_infer.onnx");
        let rec_path = model_dir.join("ch_PP-OCRv4_rec_infer.onnx");
        let cls_path = model_dir.join("ch_ppocr_mobile_v2.0_cls_infer.onnx");
        if !det_path.exists() || !rec_path.exists() {
            return Err(OcrUnavailable("det or rec model missing".into()));
        }

        let dll = root.join("vendor/onnxruntime/onnxruntime.dll");
        if !dll.exists() {
            return Err(OcrUnavailable(format!(
                "onnxruntime.dll missing at {}",
                dll.display()
            )));
        }
        std::env::set_var("ORT_DYLIB_PATH", &dll);

        let det_session = Session::builder()
            .map_err(|e| OcrUnavailable(format!("ort builder: {e}")))?
            .commit_from_file(&det_path)
            .map_err(|e| OcrUnavailable(format!("loading det model: {e}")))?;
        let det_input_name = det_session.inputs[0].name.clone();

        let (cls_session, cls_input_name) = if cls_path.exists() {
            match Session::builder()
                .and_then(|b| b.commit_from_file(&cls_path))
            {
                Ok(s) => {
                    let name = s.inputs[0].name.clone();
                    (Some(s), Some(name))
                }
                Err(_) => (None, None),
            }
        } else {
            (None, None)
        };

        let rec_session = Session::builder()
            .map_err(|e| OcrUnavailable(format!("ort builder rec: {e}")))?
            .commit_from_file(&rec_path)
            .map_err(|e| OcrUnavailable(format!("loading rec model: {e}")))?;
        let rec_input_name = rec_session.inputs[0].name.clone();

        // Load charset: 6623 keys + blank at 0 + space at end
        let keys_path = root.join("models/ppocr_v4_keys.txt");
        let keys_content = std::fs::read_to_string(&keys_path)
            .map_err(|e| OcrUnavailable(format!("reading keys: {e}")))?;
        let keys: Vec<&str> = keys_content.lines().collect();
        let mut charset = Vec::with_capacity(keys.len() + 2);
        charset.push("blank".to_string()); // index 0
        for k in &keys {
            charset.push(k.to_string());
        }
        charset.push(" ".to_string()); // index 6624 = space

        Ok(Self {
            det_session,
            det_input_name,
            cls_session,
            cls_input_name,
            rec_session,
            rec_input_name,
            charset,
        })
    }

    /// Run full OCR pipeline on an image file. Returns recognized lines and plain text.
    pub fn ocr_file(&mut self, path: &Path) -> Result<(Vec<OcrLine>, String)> {
        let img = image::open(path).with_context(|| format!("decoding image {}", path.display()))?;
        self.ocr_image(&img)
    }

    /// Run full OCR pipeline on a decoded image.
    pub fn ocr_image(&mut self, img: &DynamicImage) -> Result<(Vec<OcrLine>, String)> {
        let rgb = img.to_rgb8();
        let (orig_w, orig_h) = rgb.dimensions();
        if orig_w == 0 || orig_h == 0 {
            return Ok((vec![], String::new()));
        }

        // --- Detection ---
        let boxes = self.detect(&rgb, orig_w, orig_h)?;
        if boxes.is_empty() {
            return Ok((vec![], String::new()));
        }

        // --- Crop, classify, recognize ---
        let mut lines: Vec<OcrLine> = Vec::new();
        for &(x0, y0, x1, y1) in &boxes {
            let crop = crop_rgb(&rgb, x0, y0, x1, y1);
            if crop.width() < 3 || crop.height() < 3 {
                continue;
            }
            // Classification (rotate 180° if needed)
            let crop = if let (Some(ref mut cls_sess), Some(ref cls_name)) =
                (&mut self.cls_session, &self.cls_input_name)
            {
                classify_crop_impl(&crop, cls_sess, cls_name)?
            } else {
                crop
            };
            // Recognition
            let (text, score) = self.recognize(&crop)?;
            if !text.is_empty() && score >= 0.5 {
                lines.push(OcrLine {
                    box_coords: (x0, y0, x1, y1),
                    text,
                    score,
                });
            }
        }

        let plain: String = lines
            .iter()
            .map(|l| l.text.as_str())
            .collect::<Vec<_>>()
            .join("\n");
        Ok((lines, plain))
    }

    // ======================== DETECTION ========================

    fn detect(&mut self, rgb: &RgbImage, orig_w: u32, orig_h: u32) -> Result<Vec<(u32, u32, u32, u32)>> {
        let (rw, rh) = self.det_resize_dims(orig_w, orig_h);
        if rw == 0 || rh == 0 {
            return Ok(vec![]);
        }
        let resized = image::imageops::resize(rgb, rw, rh, FilterType::Triangle);

        // Normalize to NCHW float tensor
        let mut data = vec![0f32; 3 * rh as usize * rw as usize];
        for y in 0..rh {
            for x in 0..rw {
                let p = resized.get_pixel(x, y);
                let idx = (y * rw + x) as usize;
                for c in 0..3usize {
                    let val = p[c] as f32 / 255.0;
                    data[c * (rh as usize * rw as usize) + idx] = (val - DET_MEAN[c]) / DET_STD[c];
                }
            }
        }

        let shape = vec![1i64, 3, rh as i64, rw as i64];
        let input = Tensor::from_array((shape, data))?;
        let det_input = self.det_input_name.clone();
        let (prob, map_h, map_w) = {
            let outputs = self
                .det_session
                .run(ort::inputs![det_input.as_str() => input])?;
            let arr = outputs[0].try_extract_array::<f32>()?;

            // Output shape: [1, 1, H, W] probability map
            let sh = arr.shape().to_vec();
            let (mh, mw) = if sh.len() == 4 {
                (sh[2] as usize, sh[3] as usize)
            } else {
                (rh as usize, rw as usize)
            };

            // Extract prob map into owned vec
            let mut p = vec![0f32; mh * mw];
            for y in 0..mh {
                for x in 0..mw {
                    p[y * mw + x] = arr[[0usize, 0, y, x]];
                }
            }
            (p, mh, mw)
        };

        let boxes = self.det_postprocess(&prob, map_h, map_w, orig_w, orig_h);
        Ok(boxes)
    }

    fn det_resize_dims(&self, w: u32, h: u32) -> (u32, u32) {
        let (hf, wf) = (h as f64, w as f64);
        let ratio = if DET_LIMIT_TYPE_MIN {
            if hf.min(wf) < DET_LIMIT_SIDE_LEN {
                DET_LIMIT_SIDE_LEN / hf.min(wf)
            } else {
                1.0
            }
        } else {
            if hf.max(wf) > DET_LIMIT_SIDE_LEN {
                DET_LIMIT_SIDE_LEN / hf.max(wf)
            } else {
                1.0
            }
        };
        let mut rh = ((hf * ratio) / 32.0).round() as u32 * 32;
        let mut rw = ((wf * ratio) / 32.0).round() as u32 * 32;
        if rh == 0 { rh = 32; }
        if rw == 0 { rw = 32; }
        (rw, rh)
    }

    fn det_postprocess(
        &self,
        prob: &[f32],
        map_h: usize,
        map_w: usize,
        orig_w: u32,
        orig_h: u32,
    ) -> Vec<(u32, u32, u32, u32)> {
        // Threshold
        let mut mask = vec![false; map_h * map_w];
        for i in 0..map_h * map_w {
            mask[i] = prob[i] > DET_THRESH;
        }

        // Dilation (2x2 kernel)
        if DET_USE_DILATION {
            let orig_mask = mask.clone();
            for y in 0..map_h {
                for x in 0..map_w {
                    if orig_mask[y * map_w + x] {
                        // Dilate: set right, bottom, bottom-right
                        if x + 1 < map_w { mask[y * map_w + x + 1] = true; }
                        if y + 1 < map_h { mask[(y + 1) * map_w + x] = true; }
                        if x + 1 < map_w && y + 1 < map_h {
                            mask[(y + 1) * map_w + x + 1] = true;
                        }
                    }
                }
            }
        }

        // Connected components (BFS)
        let mut visited = vec![false; map_h * map_w];
        let mut components: Vec<(usize, usize, usize, usize)> = Vec::new(); // xmin, ymin, xmax, ymax

        for y in 0..map_h {
            for x in 0..map_w {
                let idx = y * map_w + x;
                if mask[idx] && !visited[idx] {
                    // BFS
                    let mut queue = std::collections::VecDeque::new();
                    queue.push_back((x, y));
                    visited[idx] = true;
                    let (mut xmin, mut ymin, mut xmax, mut ymax) = (x, y, x, y);
                    let mut pixel_count = 0usize;
                    while let Some((cx, cy)) = queue.pop_front() {
                        pixel_count += 1;
                        xmin = xmin.min(cx);
                        xmax = xmax.max(cx);
                        ymin = ymin.min(cy);
                        ymax = ymax.max(cy);
                        for (dx, dy) in [(-1i32, 0), (1, 0), (0, -1i32), (0, 1)] {
                            let nx = cx as i32 + dx;
                            let ny = cy as i32 + dy;
                            if nx < 0 || ny < 0 || nx >= map_w as i32 || ny >= map_h as i32 {
                                continue;
                            }
                            let (nx, ny) = (nx as usize, ny as usize);
                            let ni = ny * map_w + nx;
                            if mask[ni] && !visited[ni] {
                                visited[ni] = true;
                                queue.push_back((nx, ny));
                            }
                        }
                    }
                    if pixel_count > 0 {
                        components.push((xmin, ymin, xmax, ymax));
                    }
                }
            }
        }

        // Process components into boxes
        let mut boxes: Vec<(u32, u32, u32, u32)> = Vec::new();
        let num_candidates = components.len().min(DET_MAX_CANDIDATES);

        for &(xmin, ymin, xmax, ymax) in components.iter().take(num_candidates) {
            let bw = (xmax - xmin + 1) as f64;
            let bh = (ymax - ymin + 1) as f64;
            let sside = bw.min(bh);
            if sside < DET_MIN_SIZE {
                continue;
            }

            // Box score (fast): mean probability within bbox
            let mut sum = 0f64;
            let mut count = 0u64;
            for y in ymin..=ymax {
                for x in xmin..=xmax {
                    sum += prob[y * map_w + x] as f64;
                    count += 1;
                }
            }
            let score = if count > 0 { sum / count as f64 } else { 0.0 };
            if (score as f32) < DET_BOX_THRESH {
                continue;
            }

            // Unclip: expand box by distance = unclip_ratio * area / perimeter
            let area = bw * bh;
            let perimeter = 2.0 * (bw + bh);
            let distance = DET_UNCLIP_RATIO * area / perimeter;
            let ex0 = ((xmin as f64) - distance).max(0.0);
            let ey0 = ((ymin as f64) - distance).max(0.0);
            let ex1 = ((xmax as f64) + distance).min((map_w - 1) as f64);
            let ey1 = ((ymax as f64) + distance).min((map_h - 1) as f64);

            let new_w = ex1 - ex0;
            let new_h = ey1 - ey0;
            if new_w.min(new_h) < DET_MIN_SIZE + 2.0 {
                continue;
            }

            // Scale back to original image coordinates
            let sx = orig_w as f64 / map_w as f64;
            let sy = orig_h as f64 / map_h as f64;
            let ox0 = ((ex0 * sx).round() as u32).min(orig_w.saturating_sub(1));
            let oy0 = ((ey0 * sy).round() as u32).min(orig_h.saturating_sub(1));
            let ox1 = ((ex1 * sx).round() as u32).min(orig_w);
            let oy1 = ((ey1 * sy).round() as u32).min(orig_h);

            if ox1 <= ox0 + 3 || oy1 <= oy0 + 3 {
                continue;
            }
            boxes.push((ox0, oy0, ox1, oy1));
        }

        // Sort: top-to-bottom, then left-to-right
        boxes.sort_by(|a, b| {
            let ya = a.1;
            let yb = b.1;
            if (ya as i32 - yb as i32).unsigned_abs() < 10 {
                a.0.cmp(&b.0)
            } else {
                ya.cmp(&yb)
            }
        });

        boxes
    }

    // ======================== CLASSIFICATION ========================

    // (classify_crop_impl is a free function below to avoid borrow conflicts)

    // ======================== RECOGNITION ========================

    fn recognize(&mut self, crop: &RgbImage) -> Result<(String, f32)> {
        let (h, w) = (crop.height(), crop.width());
        if h == 0 || w == 0 {
            return Ok((String::new(), 0.0));
        }

        // Resize to height 48, keep aspect ratio
        let ratio = w as f64 / h as f64;
        let resized_w = ((REC_IMG_H as f64) * ratio).ceil().max(1.0) as u32;
        let resized = image::imageops::resize(crop, resized_w, REC_IMG_H, FilterType::Triangle);

        // Normalize: (x/255 - 0.5) / 0.5, NCHW
        let rw = resized.width() as usize;
        let rh = REC_IMG_H as usize;
        let mut data = vec![0f32; 3 * rh * rw];
        for y in 0..REC_IMG_H {
            for x in 0..resized.width() {
                let p = resized.get_pixel(x, y);
                for c in 0..3usize {
                    let val = p[c] as f32 / 255.0;
                    data[c * rh * rw + y as usize * rw + x as usize] = (val - 0.5) / 0.5;
                }
            }
        }

        let shape = vec![1i64, 3, REC_IMG_H as i64, rw as i64];
        let input = Tensor::from_array((shape, data))?;
        let rec_input = self.rec_input_name.clone();

        // Run inference and extract argmax indices + scores (scoped to drop outputs)
        let (indices, probs, t) = {
            let outputs = self
                .rec_session
                .run(ort::inputs![rec_input.as_str() => input])?;
            let arr = outputs[0].try_extract_array::<f32>()?;

            // Output: [1, T, num_classes]
            let sh = arr.shape().to_vec();
            if sh.len() != 3 {
                bail!("unexpected rec output shape {sh:?}");
            }
            let t = sh[1];
            let num_classes = sh[2];

            let mut idxs = Vec::with_capacity(t);
            let mut ps = Vec::with_capacity(t);
            for step in 0..t {
                let mut best_idx = 0usize;
                let mut best_val = f32::NEG_INFINITY;
                for c in 0..num_classes {
                    let v = arr[[0usize, step, c]];
                    if v > best_val {
                        best_val = v;
                        best_idx = c;
                    }
                }
                idxs.push(best_idx);
                ps.push(best_val);
            }
            (idxs, ps, t)
        };

        // CTC greedy decode
        let mut text = String::new();
        let mut prev_idx: usize = usize::MAX;
        let mut score_sum = 0f64;
        let mut score_count = 0u32;

        for step in 0..t {
            let idx = indices[step];
            // CTC: collapse repeats, skip blank (index 0)
            if idx != prev_idx && idx != 0 {
                if let Some(ch) = self.charset.get(idx) {
                    text.push_str(ch);
                }
                score_sum += probs[step] as f64;
                score_count += 1;
            }
            prev_idx = idx;
        }

        let score = if score_count > 0 {
            (score_sum / score_count as f64) as f32
        } else {
            0.0
        };
        Ok((text, score))
    }
}

/// Crop an axis-aligned region from an RGB image.
fn crop_rgb(img: &RgbImage, x0: u32, y0: u32, x1: u32, y1: u32) -> RgbImage {
    let x0 = x0.min(img.width().saturating_sub(1));
    let y0 = y0.min(img.height().saturating_sub(1));
    let x1 = x1.min(img.width()).max(x0 + 1);
    let y1 = y1.min(img.height()).max(y0 + 1);
    let w = x1 - x0;
    let h = y1 - y0;
    let mut out = RgbImage::new(w, h);
    for dy in 0..h {
        for dx in 0..w {
            out.put_pixel(dx, dy, *img.get_pixel(x0 + dx, y0 + dy));
        }
    }
    out
}

/// Classify a cropped text region; rotate 180° if the model says so with high confidence.
fn classify_crop_impl(crop: &RgbImage, session: &mut Session, input_name: &str) -> Result<RgbImage> {
    let (h, w) = (crop.height(), crop.width());
    if h == 0 || w == 0 {
        return Ok(crop.clone());
    }
    let ratio = w as f64 / h as f64;
    let resized_w = if ((CLS_IMG_H as f64) * ratio).ceil() as u32 > CLS_IMG_W {
        CLS_IMG_W
    } else {
        ((CLS_IMG_H as f64) * ratio).ceil() as u32
    };
    let resized_w = resized_w.max(1);

    let resized = image::imageops::resize(crop, resized_w, CLS_IMG_H, FilterType::Triangle);

    // Normalize: (x/255 - 0.5) / 0.5, pad to [3, 48, 192]
    let mut data = vec![0f32; 3 * CLS_IMG_H as usize * CLS_IMG_W as usize];
    for y in 0..CLS_IMG_H {
        for x in 0..resized_w {
            let p = resized.get_pixel(x, y);
            for c in 0..3usize {
                let val = p[c] as f32 / 255.0;
                let norm = (val - 0.5) / 0.5;
                data[c * (CLS_IMG_H as usize * CLS_IMG_W as usize)
                    + y as usize * CLS_IMG_W as usize
                    + x as usize] = norm;
            }
        }
    }

    let shape = vec![1i64, 3, CLS_IMG_H as i64, CLS_IMG_W as i64];
    let input = Tensor::from_array((shape, data))?;
    let outputs = session.run(ort::inputs![input_name => input])?;
    let arr = outputs[0].try_extract_array::<f32>()?;

    // Output [1, 2]: argmax → label_list = ['0', '180']
    let sh = arr.shape().to_vec();
    let (v0, v1) = if sh.len() == 2 && sh[1] == 2 {
        (arr[[0usize, 0]], arr[[0, 1]])
    } else {
        return Ok(crop.clone());
    };

    // If label is "180" (index 1) and score > cls_thresh, rotate
    if v1 > v0 && v1 > CLS_THRESH {
        Ok(image::imageops::rotate180(crop))
    } else {
        Ok(crop.clone())
    }
}
