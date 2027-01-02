//! Custom virtual mouse cursor icon loader (PNG and basic SVG -> 32x32 RGBA).
//!
//! Reads icons from `config/cursor/` (either the filename configured in
//! `config/settings.yml` under `touch.virtual_mouse_icon`, or an auto-detected
//! `config/cursor/cursor.png` / `config/cursor/cursor.svg`). No Options UI is
//! required; drop a PNG or SVG in `config/cursor/` to customize the pointer.
use std::io::Read;
use std::path::{Path, PathBuf};

pub const SPRITE: &str = "gui/sprites/starexx/custom_cursor";
pub const SIZE: u32 = 32;
const MAX_BYTES: u64 = 512 * 1024;
const SS: usize = 2; // 2x2 supersampling (64x64 -> 32x32) for clean SVG edges.

/// Resolves an active cursor image path inside `config/cursor/`.
/// Rejects path traversal and non-PNG/SVG filenames.
pub fn resolve_cursor_path(game_home: &Path, configured: &str) -> Option<PathBuf> {
    let dir = horizon_client::logging::cursor_dir(game_home);
    let name = configured.trim();
    if !name.is_empty() {
        if !is_safe_cursor_name(name) {
            return None;
        }
        let path = dir.join(name);
        return path.is_file().then_some(path);
    }
    for default_name in ["cursor.png", "cursor.svg"] {
        let path = dir.join(default_name);
        if path.is_file() {
            return Some(path);
        }
    }
    None
}

pub fn is_safe_cursor_name(name: &str) -> bool {
    let trimmed = name.trim();
    if trimmed.is_empty()
        || trimmed == "."
        || trimmed == ".."
        || trimmed.contains(['/', '\\'])
    {
        return false;
    }
    let lower = trimmed.to_ascii_lowercase();
    lower.ends_with(".png") || lower.ends_with(".svg")
}

/// Loads and normalizes a PNG or basic SVG cursor image into `SIZE * SIZE * 4` RGBA bytes.
pub fn load_cursor_rgba(path: &Path) -> Result<Vec<u8>, String> {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_ascii_lowercase())
        .unwrap_or_default();
    let mut bytes = Vec::new();
    std::fs::File::open(path)
        .and_then(|f| f.take(MAX_BYTES + 1).read_to_end(&mut bytes))
        .map_err(|e| format!("could not read cursor icon: {e}"))?;
    if bytes.len() as u64 > MAX_BYTES {
        return Err("cursor icon exceeds 512 KiB".into());
    }
    match ext.as_str() {
        "png" => load_png_rgba(&bytes),
        "svg" => {
            let text =
                std::str::from_utf8(&bytes).map_err(|_| "SVG cursor icon must be valid UTF-8")?;
            rasterize_svg(text, SIZE as usize)
        }
        _ => Err(format!("unsupported cursor format: .{ext} (use .png or .svg)")),
    }
}

fn load_png_rgba(bytes: &[u8]) -> Result<Vec<u8>, String> {
    let (w, h, rgba) = horizon_client::hud::decode_bytes(bytes)
        .map_err(|e| format!("invalid PNG cursor icon: {e}"))?;
    if w == 0 || h == 0 || w > 1024 || h > 1024 {
        return Err(format!("cursor PNG dimensions {w}x{h} out of range"));
    }
    if w == SIZE && h == SIZE {
        return Ok(rgba);
    }
    Ok(resize_rgba(&rgba, w as usize, h as usize, SIZE as usize))
}

fn resize_rgba(src: &[u8], sw: usize, sh: usize, dst: usize) -> Vec<u8> {
    let mut out = vec![0u8; dst * dst * 4];
    if sw < dst && sh < dst {
        // Nearest-neighbor keeps small pixel-art cursors razor sharp.
        for dy in 0..dst {
            let sy = (dy * sh / dst).min(sh - 1);
            for dx in 0..dst {
                let sx = (dx * sw / dst).min(sw - 1);
                let si = (sy * sw + sx) * 4;
                let di = (dy * dst + dx) * 4;
                out[di..di + 4].copy_from_slice(&src[si..si + 4]);
            }
        }
        return out;
    }
    // Premultiplied bilinear sampling for crisp downscaling without dark fringes.
    for dy in 0..dst {
        let fy = ((dy as f32 + 0.5) * sh as f32 / dst as f32 - 0.5).clamp(0.0, (sh - 1) as f32);
        let y0 = fy.floor() as usize;
        let y1 = (y0 + 1).min(sh - 1);
        let ty = fy - y0 as f32;
        for dx in 0..dst {
            let fx =
                ((dx as f32 + 0.5) * sw as f32 / dst as f32 - 0.5).clamp(0.0, (sw - 1) as f32);
            let x0 = fx.floor() as usize;
            let x1 = (x0 + 1).min(sw - 1);
            let tx = fx - x0 as f32;
            let mut acc = [0.0f32; 4];
            for (ix, wx) in [(x0, 1.0 - tx), (x1, tx)] {
                for (iy, wy) in [(y0, 1.0 - ty), (y1, ty)] {
                    let w = wx * wy;
                    let i = (iy * sw + ix) * 4;
                    let a = src[i + 3] as f32 / 255.0;
                    acc[0] += (src[i] as f32 / 255.0) * a * w;
                    acc[1] += (src[i + 1] as f32 / 255.0) * a * w;
                    acc[2] += (src[i + 2] as f32 / 255.0) * a * w;
                    acc[3] += a * w;
                }
            }
            let di = (dy * dst + dx) * 4;
            if acc[3] > 1e-4 {
                out[di] = ((acc[0] / acc[3]).clamp(0.0, 1.0) * 255.0).round() as u8;
                out[di + 1] = ((acc[1] / acc[3]).clamp(0.0, 1.0) * 255.0).round() as u8;
                out[di + 2] = ((acc[2] / acc[3]).clamp(0.0, 1.0) * 255.0).round() as u8;
                out[di + 3] = (acc[3].clamp(0.0, 1.0) * 255.0).round() as u8;
            }
        }
    }
    out
}

#[derive(Clone, Copy)]
struct Style {
    fill: Option<[u8; 4]>,
    stroke: Option<[u8; 4]>,
    stroke_width: f32,
    opacity: f32,
    fill_opacity: f32,
    stroke_opacity: f32,
}

impl Default for Style {
    fn default() -> Self {
        Self {
            fill: Some([0, 0, 0, 255]),
            stroke: None,
            stroke_width: 1.0,
            opacity: 1.0,
            fill_opacity: 1.0,
            stroke_opacity: 1.0,
        }
    }
}

/// Minimal pure-Rust SVG rasterizer supporting `viewBox`, `<g>` style inheritance,
/// `<path>` (`M/L/H/V/C/S/Q/Z`), `<polygon>`, `<polyline>`, `<rect>`, `<circle>`,
/// and `<ellipse>` with solid hex/rgb/named colors (no gradients or filters).
fn rasterize_svg(svg: &str, out_size: usize) -> Result<Vec<u8>, String> {
    if !svg.to_ascii_lowercase().contains("<svg") {
        return Err("file does not contain an <svg> element".into());
    }
    let hi = out_size * SS;
    // Premultiplied float RGBA canvas.
    let mut canvas = vec![[0.0f32; 4]; hi * hi];
    let mut vb = [0.0f32, 0.0, out_size as f32, out_size as f32];
    let mut style_stack = vec![Style::default()];
    let mut shapes = 0usize;

    let mut pos = 0;
    while let Some(rel_lt) = svg[pos..].find('<') {
        let start = pos + rel_lt;
        if svg[start..].starts_with("<!--") {
            match svg[start + 4..].find("-->") {
                Some(end) => {
                    pos = start + 4 + end + 3;
                    continue;
                }
                None => break,
            }
        }
        if svg[start..].starts_with("<?") || svg[start..].starts_with("<!") {
            match svg[start..].find('>') {
                Some(end) => {
                    pos = start + end + 1;
                    continue;
                }
                None => break,
            }
        }
        let Some(rel_gt) = svg[start..].find('>') else {
            break;
        };
        let raw_tag = svg[start + 1..start + rel_gt].trim();
        pos = start + rel_gt + 1;
        if raw_tag.is_empty() {
            continue;
        }
        if let Some(closing) = raw_tag.strip_prefix('/') {
            let name = closing.trim().to_ascii_lowercase();
            if name == "g" && style_stack.len() > 1 {
                style_stack.pop();
            }
            continue;
        }
        let self_closing = raw_tag.ends_with('/');
        let tag_body = raw_tag.trim_end_matches('/').trim();
        let split_at = tag_body
            .find(|c: char| c.is_ascii_whitespace())
            .unwrap_or(tag_body.len());
        let name = tag_body[..split_at].to_ascii_lowercase();
        let attrs = parse_attrs(&tag_body[split_at..]);

        if name == "svg" {
            if let Some(v) = attrs.get("viewbox") {
                let nums = parse_numbers(v);
                if nums.len() == 4 && nums[2] > 0.0 && nums[3] > 0.0 {
                    vb = [nums[0], nums[1], nums[2], nums[3]];
                }
            } else if let (Some(w), Some(h)) = (
                attrs.get("width").and_then(|s| parse_len(s)),
                attrs.get("height").and_then(|s| parse_len(s)),
            ) && w > 0.0
                && h > 0.0
            {
                vb = [0.0, 0.0, w, h];
            }
            if let Some(root_style) = style_stack.first_mut() {
                apply_style(root_style, &attrs);
            }
            continue;
        }

        if name == "g" {
            if !self_closing {
                let mut next = *style_stack.last().unwrap_or(&Style::default());
                apply_style(&mut next, &attrs);
                style_stack.push(next);
            }
            continue;
        }

        let mut style = *style_stack.last().unwrap_or(&Style::default());
        apply_style(&mut style, &attrs);

        let scale_x = hi as f32 / vb[2].max(1e-4);
        let scale_y = hi as f32 / vb[3].max(1e-4);
        let uniform = scale_x.min(scale_y);
        let offset_x = (hi as f32 - vb[2] * uniform) * 0.5 - vb[0] * uniform;
        let offset_y = (hi as f32 - vb[3] * uniform) * 0.5 - vb[1] * uniform;
        let map = |x: f32, y: f32| [x * uniform + offset_x, y * uniform + offset_y];

        let subpaths: Vec<(Vec<[f32; 2]>, bool)> = match name.as_str() {
            "path" => attrs
                .get("d")
                .map(|d| parse_path(d, map))
                .unwrap_or_default(),
            "polygon" | "polyline" => attrs
                .get("points")
                .map(|pts| {
                    let nums = parse_numbers(pts);
                    let mut poly = Vec::new();
                    for chunk in nums.chunks_exact(2) {
                        poly.push(map(chunk[0], chunk[1]));
                    }
                    if poly.is_empty() {
                        Vec::new()
                    } else {
                        vec![(poly, name == "polygon")]
                    }
                })
                .unwrap_or_default(),
            "rect" => {
                let x = attrs.get("x").and_then(|s| parse_len(s)).unwrap_or(0.0);
                let y = attrs.get("y").and_then(|s| parse_len(s)).unwrap_or(0.0);
                let w = attrs.get("width").and_then(|s| parse_len(s)).unwrap_or(0.0);
                let h = attrs.get("height").and_then(|s| parse_len(s)).unwrap_or(0.0);
                if w > 0.0 && h > 0.0 {
                    vec![(
                        vec![map(x, y), map(x + w, y), map(x + w, y + h), map(x, y + h)],
                        true,
                    )]
                } else {
                    Vec::new()
                }
            }
            "circle" => {
                let cx = attrs.get("cx").and_then(|s| parse_len(s)).unwrap_or(0.0);
                let cy = attrs.get("cy").and_then(|s| parse_len(s)).unwrap_or(0.0);
                let r = attrs.get("r").and_then(|s| parse_len(s)).unwrap_or(0.0);
                if r > 0.0 {
                    vec![(ellipse_poly(cx, cy, r, r, 32, map), true)]
                } else {
                    Vec::new()
                }
            }
            "ellipse" => {
                let cx = attrs.get("cx").and_then(|s| parse_len(s)).unwrap_or(0.0);
                let cy = attrs.get("cy").and_then(|s| parse_len(s)).unwrap_or(0.0);
                let rx = attrs.get("rx").and_then(|s| parse_len(s)).unwrap_or(0.0);
                let ry = attrs.get("ry").and_then(|s| parse_len(s)).unwrap_or(0.0);
                if rx > 0.0 && ry > 0.0 {
                    vec![(ellipse_poly(cx, cy, rx, ry, 32, map), true)]
                } else {
                    Vec::new()
                }
            }
            _ => Vec::new(),
        };

        if subpaths.is_empty() {
            continue;
        }
        shapes += 1;

        if let Some(fill) = style.fill {
            let alpha = (fill[3] as f32 / 255.0) * style.opacity * style.fill_opacity;
            if alpha > 0.001 {
                let col = [
                    fill[0] as f32 / 255.0,
                    fill[1] as f32 / 255.0,
                    fill[2] as f32 / 255.0,
                    alpha.clamp(0.0, 1.0),
                ];
                rasterize_fill(&mut canvas, hi, &subpaths, col);
            }
        }
        if let Some(stroke) = style.stroke {
            let alpha = (stroke[3] as f32 / 255.0) * style.opacity * style.stroke_opacity;
            let width = (style.stroke_width * uniform).max(0.75);
            if alpha > 0.001 {
                let col = [
                    stroke[0] as f32 / 255.0,
                    stroke[1] as f32 / 255.0,
                    stroke[2] as f32 / 255.0,
                    alpha.clamp(0.0, 1.0),
                ];
                rasterize_stroke(&mut canvas, hi, &subpaths, width * 0.5, col);
            }
        }
    }

    if shapes == 0 {
        return Err("SVG contains no supported shapes".into());
    }

    // Downsample SSxSS premultiplied canvas to out_size x out_size straight RGBA.
    let mut out = vec![0u8; out_size * out_size * 4];
    let inv = 1.0 / (SS * SS) as f32;
    for y in 0..out_size {
        for x in 0..out_size {
            let mut acc = [0.0f32; 4];
            for sy in 0..SS {
                for sx in 0..SS {
                    let p = canvas[(y * SS + sy) * hi + (x * SS + sx)];
                    for c in 0..4 {
                        acc[c] += p[c];
                    }
                }
            }
            for c in 0..4 {
                acc[c] *= inv;
            }
            let di = (y * out_size + x) * 4;
            if acc[3] > 1e-4 {
                out[di] = ((acc[0] / acc[3]).clamp(0.0, 1.0) * 255.0).round() as u8;
                out[di + 1] = ((acc[1] / acc[3]).clamp(0.0, 1.0) * 255.0).round() as u8;
                out[di + 2] = ((acc[2] / acc[3]).clamp(0.0, 1.0) * 255.0).round() as u8;
                out[di + 3] = (acc[3].clamp(0.0, 1.0) * 255.0).round() as u8;
            }
        }
    }
    Ok(out)
}

fn ellipse_poly(
    cx: f32,
    cy: f32,
    rx: f32,
    ry: f32,
    steps: usize,
    map: impl Fn(f32, f32) -> [f32; 2],
) -> Vec<[f32; 2]> {
    (0..steps)
        .map(|i| {
            let a = (i as f32 / steps as f32) * std::f32::consts::TAU;
            map(cx + rx * a.cos(), cy + ry * a.sin())
        })
        .collect()
}

fn blend(dst: &mut [f32; 4], col: [f32; 4], cov: f32) {
    let sa = (col[3] * cov).clamp(0.0, 1.0);
    if sa <= 1e-4 {
        return;
    }
    let inv = 1.0 - sa;
    dst[0] = col[0] * sa + dst[0] * inv;
    dst[1] = col[1] * sa + dst[1] * inv;
    dst[2] = col[2] * sa + dst[2] * inv;
    dst[3] = sa + dst[3] * inv;
}

fn rasterize_fill(
    canvas: &mut [[f32; 4]],
    size: usize,
    subpaths: &[(Vec<[f32; 2]>, bool)],
    col: [f32; 4],
) {
    let mut xs = Vec::new();
    for y in 0..size {
        let py = y as f32 + 0.5;
        xs.clear();
        for (pts, _) in subpaths {
            let n = pts.len();
            if n < 3 {
                continue;
            }
            for i in 0..n {
                let a = pts[i];
                let b = pts[(i + 1) % n];
                if (a[1] <= py && b[1] > py) || (b[1] <= py && a[1] > py) {
                    let t = (py - a[1]) / (b[1] - a[1]);
                    xs.push(a[0] + t * (b[0] - a[0]));
                }
            }
        }
        xs.sort_by(|a, b| a.total_cmp(b));
        for pair in xs.chunks_exact(2) {
            let x0 = pair[0].floor().max(0.0) as usize;
            let x1 = pair[1].ceil().min(size as f32) as usize;
            for x in x0..x1 {
                let px = x as f32 + 0.5;
                if px >= pair[0] && px < pair[1] {
                    blend(&mut canvas[y * size + x], col, 1.0);
                }
            }
        }
    }
}

fn rasterize_stroke(
    canvas: &mut [[f32; 4]],
    size: usize,
    subpaths: &[(Vec<[f32; 2]>, bool)],
    half_w: f32,
    col: [f32; 4],
) {
    let pad = (half_w + 1.5).ceil() as isize;
    for y in 0..size {
        let py = y as f32 + 0.5;
        for x in 0..size {
            let px = x as f32 + 0.5;
            let mut min_d = f32::MAX;
            for (pts, closed) in subpaths {
                let n = pts.len();
                if n < 2 {
                    continue;
                }
                let segs = if *closed { n } else { n - 1 };
                for i in 0..segs {
                    let a = pts[i];
                    let b = pts[(i + 1) % n];
                    // Quick bbox reject.
                    let lo_x = a[0].min(b[0]) - pad as f32;
                    let hi_x = a[0].max(b[0]) + pad as f32;
                    let lo_y = a[1].min(b[1]) - pad as f32;
                    let hi_y = a[1].max(b[1]) + pad as f32;
                    if px < lo_x || px > hi_x || py < lo_y || py > hi_y {
                        continue;
                    }
                    min_d = min_d.min(dist_to_seg([px, py], a, b));
                }
            }
            if min_d <= half_w + 0.5 {
                let cov = (half_w + 0.5 - min_d).clamp(0.0, 1.0);
                blend(&mut canvas[y * size + x], col, cov);
            }
        }
    }
}

fn dist_to_seg(p: [f32; 2], a: [f32; 2], b: [f32; 2]) -> f32 {
    let vx = b[0] - a[0];
    let vy = b[1] - a[1];
    let len2 = vx * vx + vy * vy;
    if len2 <= 1e-6 {
        return (p[0] - a[0]).hypot(p[1] - a[1]);
    }
    let t = (((p[0] - a[0]) * vx + (p[1] - a[1]) * vy) / len2).clamp(0.0, 1.0);
    (p[0] - (a[0] + t * vx)).hypot(p[1] - (a[1] + t * vy))
}

fn parse_attrs(raw: &str) -> std::collections::HashMap<String, String> {
    let mut map = std::collections::HashMap::new();
    let bytes = raw.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        while i < bytes.len() && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        let k_start = i;
        while i < bytes.len() && !bytes[i].is_ascii_whitespace() && bytes[i] != b'=' {
            i += 1;
        }
        let key = raw[k_start..i].trim().to_ascii_lowercase();
        while i < bytes.len() && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        if i >= bytes.len() || bytes[i] != b'=' {
            continue;
        }
        i += 1;
        while i < bytes.len() && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        if i >= bytes.len() {
            break;
        }
        let quote = bytes[i];
        let val = if quote == b'"' || quote == b'\'' {
            i += 1;
            let v_start = i;
            while i < bytes.len() && bytes[i] != quote {
                i += 1;
            }
            let s = raw[v_start..i].trim().to_owned();
            if i < bytes.len() {
                i += 1;
            }
            s
        } else {
            let v_start = i;
            while i < bytes.len() && !bytes[i].is_ascii_whitespace() {
                i += 1;
            }
            raw[v_start..i].trim().to_owned()
        };
        if !key.is_empty() {
            if key == "style" {
                for decl in val.split(';') {
                    if let Some((sk, sv)) = decl.split_once(':') {
                        map.entry(sk.trim().to_ascii_lowercase())
                            .or_insert_with(|| sv.trim().to_owned());
                    }
                }
            } else {
                map.insert(key, val);
            }
        }
    }
    map
}

fn apply_style(style: &mut Style, attrs: &std::collections::HashMap<String, String>) {
    if let Some(v) = attrs.get("fill") {
        style.fill = parse_color(v);
    }
    if let Some(v) = attrs.get("stroke") {
        style.stroke = parse_color(v);
    }
    if let Some(v) = attrs.get("stroke-width").and_then(|s| parse_len(s)) {
        style.stroke_width = v.max(0.0);
    }
    if let Some(v) = attrs.get("opacity").and_then(|s| s.parse::<f32>().ok()) {
        style.opacity = v.clamp(0.0, 1.0);
    }
    if let Some(v) = attrs.get("fill-opacity").and_then(|s| s.parse::<f32>().ok()) {
        style.fill_opacity = v.clamp(0.0, 1.0);
    }
    if let Some(v) = attrs
        .get("stroke-opacity")
        .and_then(|s| s.parse::<f32>().ok())
    {
        style.stroke_opacity = v.clamp(0.0, 1.0);
    }
}

fn parse_color(raw: &str) -> Option<[u8; 4]> {
    let s = raw.trim().to_ascii_lowercase();
    if s.is_empty() || s == "none" || s == "transparent" {
        return None;
    }
    if let Some(hex) = s.strip_prefix('#') {
        return match hex.len() {
            3 => Some([
                u8::from_str_radix(&hex[0..1], 16).ok()? * 17,
                u8::from_str_radix(&hex[1..2], 16).ok()? * 17,
                u8::from_str_radix(&hex[2..3], 16).ok()? * 17,
                255,
            ]),
            4 => Some([
                u8::from_str_radix(&hex[0..1], 16).ok()? * 17,
                u8::from_str_radix(&hex[1..2], 16).ok()? * 17,
                u8::from_str_radix(&hex[2..3], 16).ok()? * 17,
                u8::from_str_radix(&hex[3..4], 16).ok()? * 17,
            ]),
            6 => Some([
                u8::from_str_radix(&hex[0..2], 16).ok()?,
                u8::from_str_radix(&hex[2..4], 16).ok()?,
                u8::from_str_radix(&hex[4..6], 16).ok()?,
                255,
            ]),
            8 => Some([
                u8::from_str_radix(&hex[0..2], 16).ok()?,
                u8::from_str_radix(&hex[2..4], 16).ok()?,
                u8::from_str_radix(&hex[4..6], 16).ok()?,
                u8::from_str_radix(&hex[6..8], 16).ok()?,
            ]),
            _ => None,
        };
    }
    if let Some(inner) = s
        .strip_prefix("rgb(")
        .or_else(|| s.strip_prefix("rgba("))
        .and_then(|r| r.strip_suffix(')'))
    {
        let nums: Vec<f32> = inner
            .split(',')
            .filter_map(|p| p.trim().parse::<f32>().ok())
            .collect();
        if nums.len() >= 3 {
            let a = if nums.len() >= 4 {
                (nums[3].clamp(0.0, 1.0) * 255.0).round() as u8
            } else {
                255
            };
            return Some([
                nums[0].clamp(0.0, 255.0).round() as u8,
                nums[1].clamp(0.0, 255.0).round() as u8,
                nums[2].clamp(0.0, 255.0).round() as u8,
                a,
            ]);
        }
        return None;
    }
    match s.as_str() {
        "white" => Some([255, 255, 255, 255]),
        "black" | "currentcolor" => Some([0, 0, 0, 255]),
        "red" => Some([255, 0, 0, 255]),
        "green" => Some([0, 128, 0, 255]),
        "lime" => Some([0, 255, 0, 255]),
        "blue" => Some([0, 0, 255, 255]),
        "yellow" => Some([255, 255, 0, 255]),
        "cyan" | "aqua" => Some([0, 255, 255, 255]),
        "magenta" | "fuchsia" => Some([255, 0, 255, 255]),
        "gray" | "grey" => Some([128, 128, 128, 255]),
        "orange" => Some([255, 165, 0, 255]),
        "purple" => Some([128, 0, 128, 255]),
        _ => None,
    }
}

fn parse_len(s: &str) -> Option<f32> {
    let trimmed = s
        .trim()
        .trim_end_matches("px")
        .trim_end_matches("pt")
        .trim();
    trimmed.parse::<f32>().ok().filter(|v| v.is_finite())
}

fn parse_numbers(s: &str) -> Vec<f32> {
    let mut out = Vec::new();
    let bytes = s.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        while i < bytes.len() && (bytes[i].is_ascii_whitespace() || bytes[i] == b',') {
            i += 1;
        }
        if let Some((v, next)) = read_number(s, i) {
            out.push(v);
            i = next;
        } else {
            i += 1;
        }
    }
    out
}

fn read_number(s: &str, mut i: usize) -> Option<(f32, usize)> {
    let bytes = s.as_bytes();
    while i < bytes.len() && (bytes[i].is_ascii_whitespace() || bytes[i] == b',') {
        i += 1;
    }
    let start = i;
    if i < bytes.len() && (bytes[i] == b'-' || bytes[i] == b'+') {
        i += 1;
    }
    let mut seen_digit = false;
    while i < bytes.len() && bytes[i].is_ascii_digit() {
        seen_digit = true;
        i += 1;
    }
    if i < bytes.len() && bytes[i] == b'.' {
        i += 1;
        while i < bytes.len() && bytes[i].is_ascii_digit() {
            seen_digit = true;
            i += 1;
        }
    }
    if !seen_digit {
        return None;
    }
    if i < bytes.len() && (bytes[i] == b'e' || bytes[i] == b'E') {
        let e = i;
        i += 1;
        if i < bytes.len() && (bytes[i] == b'-' || bytes[i] == b'+') {
            i += 1;
        }
        let mut exp_digits = false;
        while i < bytes.len() && bytes[i].is_ascii_digit() {
            exp_digits = true;
            i += 1;
        }
        if !exp_digits {
            i = e;
        }
    }
    let v = s[start..i].parse::<f32>().ok().filter(|n| n.is_finite())?;
    Some((v, i))
}

fn parse_path(d: &str, map: impl Fn(f32, f32) -> [f32; 2]) -> Vec<(Vec<[f32; 2]>, bool)> {
    let mut out = Vec::new();
    let mut cur_pts: Vec<[f32; 2]> = Vec::new();
    let bytes = d.as_bytes();
    let mut i = 0;
    let mut cmd = 0u8;
    let mut cx = 0.0f32;
    let mut cy = 0.0f32;
    let mut sx = 0.0f32;
    let mut sy = 0.0f32;
    let mut last_ctrl: Option<[f32; 2]> = None;

    while i < bytes.len() {
        while i < bytes.len() && (bytes[i].is_ascii_whitespace() || bytes[i] == b',') {
            i += 1;
        }
        if i >= bytes.len() {
            break;
        }
        if bytes[i].is_ascii_alphabetic() {
            cmd = bytes[i];
            i += 1;
            if cmd == b'Z' || cmd == b'z' {
                if !cur_pts.is_empty() {
                    out.push((std::mem::take(&mut cur_pts), true));
                }
                cx = sx;
                cy = sy;
                last_ctrl = None;
                continue;
            }
        }
        let rel = cmd.is_ascii_lowercase();
        let up = cmd.to_ascii_uppercase();
        match up {
            b'M' => {
                let (Some((x, n1)), true) = (read_number(d, i), true) else {
                    break;
                };
                let Some((y, n2)) = read_number(d, n1) else {
                    break;
                };
                i = n2;
                if !cur_pts.is_empty() {
                    out.push((std::mem::take(&mut cur_pts), false));
                }
                cx = if rel { cx + x } else { x };
                cy = if rel { cy + y } else { y };
                sx = cx;
                sy = cy;
                cur_pts.push(map(cx, cy));
                last_ctrl = None;
                cmd = if rel { b'l' } else { b'L' };
            }
            b'L' => {
                let Some((x, n1)) = read_number(d, i) else {
                    break;
                };
                let Some((y, n2)) = read_number(d, n1) else {
                    break;
                };
                i = n2;
                cx = if rel { cx + x } else { x };
                cy = if rel { cy + y } else { y };
                cur_pts.push(map(cx, cy));
                last_ctrl = None;
            }
            b'H' => {
                let Some((x, n1)) = read_number(d, i) else {
                    break;
                };
                i = n1;
                cx = if rel { cx + x } else { x };
                cur_pts.push(map(cx, cy));
                last_ctrl = None;
            }
            b'V' => {
                let Some((y, n1)) = read_number(d, i) else {
                    break;
                };
                i = n1;
                cy = if rel { cy + y } else { y };
                cur_pts.push(map(cx, cy));
                last_ctrl = None;
            }
            b'C' => {
                let Some((x1, n1)) = read_number(d, i) else { break };
                let Some((y1, n2)) = read_number(d, n1) else { break };
                let Some((x2, n3)) = read_number(d, n2) else { break };
                let Some((y2, n4)) = read_number(d, n3) else { break };
                let Some((x, n5)) = read_number(d, n4) else { break };
                let Some((y, n6)) = read_number(d, n5) else { break };
                i = n6;
                let (p1x, p1y) = if rel { (cx + x1, cy + y1) } else { (x1, y1) };
                let (p2x, p2y) = if rel { (cx + x2, cy + y2) } else { (x2, y2) };
                let (ex, ey) = if rel { (cx + x, cy + y) } else { (x, y) };
                for step in 1..=8 {
                    let t = step as f32 / 8.0;
                    let mt = 1.0 - t;
                    let px = mt * mt * mt * cx
                        + 3.0 * mt * mt * t * p1x
                        + 3.0 * mt * t * t * p2x
                        + t * t * t * ex;
                    let py = mt * mt * mt * cy
                        + 3.0 * mt * mt * t * p1y
                        + 3.0 * mt * t * t * p2y
                        + t * t * t * ey;
                    cur_pts.push(map(px, py));
                }
                cx = ex;
                cy = ey;
                last_ctrl = Some([p2x, p2y]);
            }
            b'S' => {
                let Some((x2, n1)) = read_number(d, i) else { break };
                let Some((y2, n2)) = read_number(d, n1) else { break };
                let Some((x, n3)) = read_number(d, n2) else { break };
                let Some((y, n4)) = read_number(d, n3) else { break };
                i = n4;
                let [p1x, p1y] = last_ctrl
                    .map(|c| [2.0 * cx - c[0], 2.0 * cy - c[1]])
                    .unwrap_or([cx, cy]);
                let (p2x, p2y) = if rel { (cx + x2, cy + y2) } else { (x2, y2) };
                let (ex, ey) = if rel { (cx + x, cy + y) } else { (x, y) };
                for step in 1..=8 {
                    let t = step as f32 / 8.0;
                    let mt = 1.0 - t;
                    let px = mt * mt * mt * cx
                        + 3.0 * mt * mt * t * p1x
                        + 3.0 * mt * t * t * p2x
                        + t * t * t * ex;
                    let py = mt * mt * mt * cy
                        + 3.0 * mt * mt * t * p1y
                        + 3.0 * mt * t * t * p2y
                        + t * t * t * ey;
                    cur_pts.push(map(px, py));
                }
                cx = ex;
                cy = ey;
                last_ctrl = Some([p2x, p2y]);
            }
            b'Q' => {
                let Some((x1, n1)) = read_number(d, i) else { break };
                let Some((y1, n2)) = read_number(d, n1) else { break };
                let Some((x, n3)) = read_number(d, n2) else { break };
                let Some((y, n4)) = read_number(d, n3) else { break };
                i = n4;
                let (p1x, p1y) = if rel { (cx + x1, cy + y1) } else { (x1, y1) };
                let (ex, ey) = if rel { (cx + x, cy + y) } else { (x, y) };
                for step in 1..=6 {
                    let t = step as f32 / 6.0;
                    let mt = 1.0 - t;
                    let px = mt * mt * cx + 2.0 * mt * t * p1x + t * t * ex;
                    let py = mt * mt * cy + 2.0 * mt * t * p1y + t * t * ey;
                    cur_pts.push(map(px, py));
                }
                cx = ex;
                cy = ey;
                last_ctrl = Some([p1x, p1y]);
            }
            _ => {
                i += 1;
            }
        }
    }
    if !cur_pts.is_empty() {
        out.push((cur_pts, false));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_traversal_and_bad_extensions() {
        assert!(is_safe_cursor_name("cursor.png"));
        assert!(is_safe_cursor_name("Arrow.SVG"));
        assert!(!is_safe_cursor_name("../cursor.png"));
        assert!(!is_safe_cursor_name("sub/cursor.svg"));
        assert!(!is_safe_cursor_name("cursor.jpg"));
    }

    #[test]
    fn rasterizes_basic_svg_arrow_and_group_style() {
        let svg = r##"
            <svg viewBox="0 0 24 24" xmlns="http://www.w3.org/2000/svg">
              <g fill="#ffffff" stroke="#000000" stroke-width="1.5">
                <path d="M2 2 L2 20 L7 15 L12 22 L15 20 L10 13 L17 13 Z"/>
              </g>
            </svg>
        "##;
        let rgba = rasterize_svg(svg, 32).unwrap();
        assert_eq!(rgba.len(), 32 * 32 * 4);
        assert!(rgba[(5 * 32 + 5) * 4 + 3] > 200);
        assert_eq!(rgba[(2 * 32 + 28) * 4 + 3], 0);
    }

    #[test]
    fn parses_colors() {
        assert_eq!(parse_color("#fff"), Some([255, 255, 255, 255]));
        assert_eq!(parse_color("#123456"), Some([0x12, 0x34, 0x56, 255]));
        assert_eq!(parse_color("none"), None);
        assert_eq!(parse_color("red"), Some([255, 0, 0, 255]));
    }
}
