// SONAR-REV demo renderer: graphics core (pure Rust, std only).
#![allow(dead_code)]

pub const W: usize = 1920;
pub const H: usize = 1080;
pub const FPS: usize = 30;
pub const SECONDS: usize = 30;
pub const TOTAL: usize = FPS * SECONDS;
pub const SCENES: usize = 4;
pub const SCENE_LEN: f32 = SECONDS as f32 / SCENES as f32;

pub const PX: i32 = 80;
pub const PY: i32 = 185;
pub const PW: i32 = 1040;
pub const PH: i32 = 650;
pub const RX: i32 = 1160;
pub const RW: i32 = 680;
pub const TEX_W: usize = 1034;
pub const TEX_H: usize = 644;

pub type Col = [f32; 3];

pub const A1: Col = [0.30, 0.82, 1.00];
pub const A2: Col = [0.94, 0.50, 0.94];
pub const A3: Col = [0.35, 0.95, 0.62];
pub const A4: Col = [1.00, 0.78, 0.32];

#[inline]
pub fn lerp3(a: Col, b: Col, t: f32) -> Col {
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}

#[inline]
pub fn smoothstep(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[inline]
pub fn ricker(x: f32) -> f32 {
    let a = std::f32::consts::PI * x;
    (1.0 - 2.0 * a * a) * (-a * a).exp()
}

pub fn glyph(ch: char) -> [u8; 7] {
    match ch {
        'A' => [0b01110, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001],
        'B' => [0b11110, 0b10001, 0b10001, 0b11110, 0b10001, 0b10001, 0b11110],
        'C' => [0b01110, 0b10001, 0b10000, 0b10000, 0b10000, 0b10001, 0b01110],
        'D' => [0b11110, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b11110],
        'E' => [0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b11111],
        'F' => [0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b10000],
        'G' => [0b01110, 0b10001, 0b10000, 0b10111, 0b10001, 0b10001, 0b01110],
        'H' => [0b10001, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001],
        'I' => [0b11111, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b11111],
        'J' => [0b00111, 0b00010, 0b00010, 0b00010, 0b00010, 0b10010, 0b01100],
        'K' => [0b10001, 0b10010, 0b10100, 0b11000, 0b10100, 0b10010, 0b10001],
        'L' => [0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b11111],
        'M' => [0b10001, 0b11011, 0b10101, 0b10101, 0b10001, 0b10001, 0b10001],
        'N' => [0b10001, 0b11001, 0b10101, 0b10011, 0b10001, 0b10001, 0b10001],
        'O' => [0b01110, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110],
        'P' => [0b11110, 0b10001, 0b10001, 0b11110, 0b10000, 0b10000, 0b10000],
        'Q' => [0b01110, 0b10001, 0b10001, 0b10001, 0b10101, 0b10010, 0b01101],
        'R' => [0b11110, 0b10001, 0b10001, 0b11110, 0b10100, 0b10010, 0b10001],
        'S' => [0b01111, 0b10000, 0b10000, 0b01110, 0b00001, 0b00001, 0b11110],
        'T' => [0b11111, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100],
        'U' => [0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110],
        'V' => [0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01010, 0b00100],
        'W' => [0b10001, 0b10001, 0b10001, 0b10101, 0b10101, 0b10101, 0b01010],
        'X' => [0b10001, 0b10001, 0b01010, 0b00100, 0b01010, 0b10001, 0b10001],
        'Y' => [0b10001, 0b10001, 0b01010, 0b00100, 0b00100, 0b00100, 0b00100],
        'Z' => [0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b10000, 0b11111],
        '0' => [0b01110, 0b10001, 0b10011, 0b10101, 0b11001, 0b10001, 0b01110],
        '1' => [0b00100, 0b01100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110],
        '2' => [0b01110, 0b10001, 0b00001, 0b00010, 0b00100, 0b01000, 0b11111],
        '3' => [0b11110, 0b00001, 0b00001, 0b01110, 0b00001, 0b00001, 0b11110],
        '4' => [0b00010, 0b00110, 0b01010, 0b10010, 0b11111, 0b00010, 0b00010],
        '5' => [0b11111, 0b10000, 0b11110, 0b00001, 0b00001, 0b10001, 0b01110],
        '6' => [0b00110, 0b01000, 0b10000, 0b11110, 0b10001, 0b10001, 0b01110],
        '7' => [0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b01000, 0b01000],
        '8' => [0b01110, 0b10001, 0b10001, 0b01110, 0b10001, 0b10001, 0b01110],
        '9' => [0b01110, 0b10001, 0b10001, 0b01111, 0b00001, 0b00010, 0b01100],
        ':' => [0b00000, 0b00100, 0b00100, 0b00000, 0b00100, 0b00100, 0b00000],
        '-' => [0b00000, 0b00000, 0b00000, 0b11111, 0b00000, 0b00000, 0b00000],
        '.' => [0b00000, 0b00000, 0b00000, 0b00000, 0b00000, 0b00110, 0b00110],
        '/' => [0b00001, 0b00010, 0b00010, 0b00100, 0b01000, 0b01000, 0b10000],
        '=' => [0b00000, 0b00000, 0b11111, 0b00000, 0b11111, 0b00000, 0b00000],
        '+' => [0b00000, 0b00100, 0b00100, 0b11111, 0b00100, 0b00100, 0b00000],
        '%' => [0b11001, 0b11010, 0b00010, 0b00100, 0b01000, 0b01011, 0b10011],
        '>' => [0b10000, 0b01000, 0b00100, 0b00010, 0b00100, 0b01000, 0b10000],
        '<' => [0b00001, 0b00010, 0b00100, 0b01000, 0b00100, 0b00010, 0b00001],
        '(' => [0b00010, 0b00100, 0b01000, 0b01000, 0b01000, 0b00100, 0b00010],
        ')' => [0b01000, 0b00100, 0b00010, 0b00010, 0b00010, 0b00100, 0b01000],
        '[' => [0b01110, 0b01000, 0b01000, 0b01000, 0b01000, 0b01000, 0b01110],
        ']' => [0b01110, 0b00010, 0b00010, 0b00010, 0b00010, 0b00010, 0b01110],
        ',' => [0b00000, 0b00000, 0b00000, 0b00000, 0b00110, 0b00100, 0b01000],
        '|' => [0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100],
        '*' => [0b00000, 0b10101, 0b01110, 0b11111, 0b01110, 0b10101, 0b00000],
        '!' => [0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00000, 0b00100],
        '?' => [0b01110, 0b10001, 0b00001, 0b00010, 0b00100, 0b00000, 0b00100],
        '#' => [0b01010, 0b11111, 0b01010, 0b01010, 0b11111, 0b01010, 0b00000],
        '~' => [0b00000, 0b00000, 0b01000, 0b10101, 0b00010, 0b00000, 0b00000],
        _ => [0; 7],
    }
}

pub fn text_w(scale: i32, s: &str) -> i32 {
    let mut w = 0;
    for ch in s.chars() {
        w += if ch == ' ' { 4 * scale } else { 6 * scale };
    }
    w - 2 * scale
}

pub struct Canvas {
    pub px: Vec<f32>,
    pub clip: [i32; 4],
}

impl Canvas {
    pub fn new(backdrop: &[f32]) -> Self {
        Canvas {
            px: backdrop.to_vec(),
            clip: [0, 0, W as i32, H as i32],
        }
    }
    pub fn set_clip(&mut self, x: i32, y: i32, w: i32, h: i32) {
        self.clip = [x.max(0), y.max(0), (x + w).min(W as i32), (y + h).min(H as i32)];
    }
    pub fn reset_clip(&mut self) {
        self.clip = [0, 0, W as i32, H as i32];
    }
    #[inline]
    pub fn add(&mut self, x: i32, y: i32, col: Col, k: f32) {
        if x < self.clip[0] || y < self.clip[1] || x >= self.clip[2] || y >= self.clip[3] {
            return;
        }
        let o = (y as usize * W + x as usize) * 3;
        self.px[o] += col[0] * k;
        self.px[o + 1] += col[1] * k;
        self.px[o + 2] += col[2] * k;
    }
    pub fn fill_rect(&mut self, x: i32, y: i32, w: i32, h: i32, col: Col, k: f32) {
        let x0 = x.max(self.clip[0]);
        let y0 = y.max(self.clip[1]);
        let x1 = (x + w).min(self.clip[2]);
        let y1 = (y + h).min(self.clip[3]);
        if x1 <= x0 || y1 <= y0 {
            return;
        }
        let (r, g, b) = (col[0] * k, col[1] * k, col[2] * k);
        for yy in y0..y1 {
            let row = yy as usize * W;
            for xx in x0..x1 {
                let o = (row + xx as usize) * 3;
                self.px[o] += r;
                self.px[o + 1] += g;
                self.px[o + 2] += b;
            }
        }
    }
    pub fn text(&mut self, x: i32, y: i32, scale: i32, s: &str, col: Col, k: f32) {
        let mut cx = x;
        for ch in s.chars() {
            if ch == ' ' {
                cx += 4 * scale;
                continue;
            }
            let gl = glyph(ch.to_ascii_uppercase());
            for (ry, bits) in gl.iter().enumerate() {
                for ci in 0..5 {
                    if (bits >> (4 - ci)) & 1 != 0 {
                        self.fill_rect(
                            cx + ci * scale,
                            y + ry as i32 * scale,
                            scale,
                            scale,
                            col,
                            k,
                        );
                    }
                }
            }
            cx += 6 * scale;
        }
    }
    pub fn tag(&mut self, x: i32, y: i32, scale: i32, s: &str, col: Col, k: f32) {
        let w = text_w(scale, s);
        let h = 7 * scale;
        let x0 = (x - 10).max(self.clip[0]);
        let y0 = (y - 8).max(self.clip[1]);
        let x1 = (x + w + 10).min(self.clip[2]);
        let y1 = (y + h + 8).min(self.clip[3]);
        for yy in y0..y1 {
            let row = yy as usize * W;
            for xx in x0..x1 {
                let o = (row + xx as usize) * 3;
                self.px[o] *= 0.30;
                self.px[o + 1] *= 0.32;
                self.px[o + 2] *= 0.36;
            }
        }
        self.text(x, y, scale, s, col, k);
    }
    pub fn glow(&mut self, cx: f32, cy: f32, rad: f32, col: Col, k: f32) {
        let x0 = (cx - rad) as i32;
        let x1 = (cx + rad) as i32;
        let y0 = (cy - rad) as i32;
        let y1 = (cy + rad) as i32;
        for yy in y0..=y1 {
            for xx in x0..=x1 {
                let dx = xx as f32 - cx;
                let dy = yy as f32 - cy;
                let d = (dx * dx + dy * dy).sqrt();
                if d < rad {
                    let t = 1.0 - d / rad;
                    self.add(xx, yy, col, k * t * t);
                }
            }
        }
    }
    pub fn ring_aa(
        &mut self,
        cx: f32,
        cy: f32,
        rad: f32,
        width: f32,
        wob: f32,
        wf: f32,
        ph0: f32,
        col: Col,
        k: f32,
    ) {
        if rad < 6.0 {
            return;
        }
        let steps = (rad * 2.2) as usize + 64;
        let half = width * 0.5;
        let nrad = (width * 1.4).ceil() as i32 + 3;
        let gain = 3.0 / nrad as f32;
        for i in 0..steps {
            let th = i as f32 / steps as f32 * std::f32::consts::TAU;
            let rr = rad + wob * (th * wf + ph0).sin();
            let ct = th.cos();
            let st = th.sin();
            for j in 0..nrad {
                let q = (j as f32 / (nrad - 1) as f32) * 2.0 - 1.0;
                let r2 = rr + q * half;
                let fall = 1.0 - q * q;
                self.add((cx + r2 * ct) as i32, (cy + r2 * st) as i32, col, k * fall * gain);
            }
        }
    }
    pub fn panel(&mut self, x: i32, y: i32, w: i32, h: i32, accent: Col) {
        for yy in (y + 1).max(0)..(y + h - 1).min(H as i32) {
            let row = yy as usize * W;
            for xx in (x + 1).max(0)..(x + w - 1).min(W as i32) {
                let o = (row + xx as usize) * 3;
                self.px[o] = self.px[o] * 0.22 + accent[0] * 0.012;
                self.px[o + 1] = self.px[o + 1] * 0.24 + accent[1] * 0.016;
                self.px[o + 2] = self.px[o + 2] * 0.28 + accent[2] * 0.022;
            }
        }
    }
    pub fn frame(&mut self, x: i32, y: i32, w: i32, h: i32, accent: Col, k: f32) {
        self.fill_rect(x, y, w, 1, accent, 0.30 * k);
        self.fill_rect(x, y + h - 1, w, 1, accent, 0.30 * k);
        self.fill_rect(x, y, 1, h, accent, 0.30 * k);
        self.fill_rect(x + w - 1, y, 1, h, accent, 0.30 * k);
        let l = 30;
        for &(cx, cy, sx, sy) in
            &[(x, y, 1, 1), (x + w - 1, y, -1, 1), (x, y + h - 1, 1, -1), (x + w - 1, y + h - 1, -1, -1)]
        {
            for t in 0..2 {
                let yrow = cy + sy * t;
                let xstart = if sx > 0 { cx } else { cx - l + 1 };
                self.fill_rect(xstart, yrow, l, 1, accent, 0.9 * k);
                let xcol = cx + sx * t;
                let ystart = if sy > 0 { cy } else { cy - l + 1 };
                self.fill_rect(xcol, ystart, 1, l, accent, 0.9 * k);
            }
        }
    }
    pub fn blit(&mut self, tex: &[Col], x0: i32, y0: i32, w: i32, h: i32, gain: f32) {
        for py in 0..h {
            let row = ((y0 + py) as usize * W + x0 as usize) * 3;
            for px in 0..w {
                let c = tex[py as usize * TEX_W + px as usize];
                let o = row + px as usize * 3;
                self.px[o] = c[0] * gain;
                self.px[o + 1] = c[1] * gain;
                self.px[o + 2] = c[2] * gain;
            }
        }
    }
    pub fn blit_mix(
        &mut self,
        a: &[Col],
        b: &[Col],
        mix: f32,
        x0: i32,
        y0: i32,
        w: i32,
        h: i32,
        gain: f32,
    ) {
        for py in 0..h {
            let row = ((y0 + py) as usize * W + x0 as usize) * 3;
            for px in 0..w {
                let i = py as usize * TEX_W + px as usize;
                let o = row + px as usize * 3;
                self.px[o] = (a[i][0] + (b[i][0] - a[i][0]) * mix) * gain;
                self.px[o + 1] = (a[i][1] + (b[i][1] - a[i][1]) * mix) * gain;
                self.px[o + 2] = (a[i][2] + (b[i][2] - a[i][2]) * mix) * gain;
            }
        }
    }
    pub fn draw_field(
        &mut self,
        field: &[f32],
        nx: usize,
        ny: usize,
        x0: i32,
        y0: i32,
        w: i32,
        h: i32,
        lut: &[Col],
        vscale: f32,
    ) {
        let lmax = (lut.len() - 1) as f32;
        for py in 0..h {
            let gy = py as f32 / (h - 1) as f32 * (ny - 1) as f32;
            let y0i = gy as usize;
            let fy = gy - y0i as f32;
            let y1i = if y0i + 1 < ny { y0i + 1 } else { ny - 1 };
            let row = ((y0 + py) as usize * W + x0 as usize) * 3;
            for px in 0..w {
                let gx = px as f32 / (w - 1) as f32 * (nx - 1) as f32;
                let x0i = gx as usize;
                let fx = gx - x0i as f32;
                let x1i = if x0i + 1 < nx { x0i + 1 } else { nx - 1 };
                let a = field[y0i * nx + x0i] + (field[y0i * nx + x1i] - field[y0i * nx + x0i]) * fx;
                let b = field[y1i * nx + x0i] + (field[y1i * nx + x1i] - field[y1i * nx + x0i]) * fx;
                let v = (a + (b - a) * fy) * vscale;
                let ti = ((v.clamp(-1.0, 1.0) * 0.5 + 0.5) * lmax) as usize;
                let c = lut[ti.min(lut.len() - 1)];
                let o = row + px as usize * 3;
                self.px[o] = c[0];
                self.px[o + 1] = c[1];
                self.px[o + 2] = c[2];
            }
        }
    }
    pub fn receipt(
        &mut self,
        x: i32,
        y: i32,
        right: i32,
        label: &str,
        value: &str,
        accent: Col,
        valcol: Col,
        valk: f32,
    ) {
        self.fill_rect(x, y + 6, 8, 8, accent, 0.85);
        self.text(x + 24, y, 3, label, [0.58, 0.74, 0.86], 0.92);
        if !value.is_empty() {
            let wv = text_w(3, value);
            self.text(right - wv, y, 3, value, valcol, valk);
        }
    }
}

pub fn wave_color(v: f32) -> Col {
    let a = v.abs().min(1.0);
    let t = a.powf(0.65);
    if v >= 0.0 {
        if t < 0.4 {
            lerp3([0.012, 0.016, 0.030], [0.45, 0.11, 0.03], t / 0.4)
        } else if t < 0.78 {
            lerp3([0.45, 0.11, 0.03], [1.0, 0.62, 0.16], (t - 0.4) / 0.38)
        } else {
            lerp3([1.0, 0.62, 0.16], [1.0, 0.96, 0.82], (t - 0.78) / 0.22)
        }
    } else if t < 0.4 {
        lerp3([0.010, 0.016, 0.032], [0.03, 0.20, 0.52], t / 0.4)
    } else if t < 0.78 {
        lerp3([0.03, 0.20, 0.52], [0.16, 0.72, 0.98], (t - 0.4) / 0.38)
    } else {
        lerp3([0.16, 0.72, 0.98], [0.86, 0.97, 1.0], (t - 0.78) / 0.22)
    }
}

pub fn fwi_color(m: f32) -> Col {
    let stops: [Col; 5] = [
        [0.05, 0.08, 0.30],
        [0.08, 0.42, 0.72],
        [0.16, 0.74, 0.52],
        [0.92, 0.80, 0.24],
        [0.88, 0.26, 0.12],
    ];
    let x = m.clamp(0.0, 1.0) * 4.0;
    let i = (x as usize).min(3);
    lerp3(stops[i], stops[i + 1], x - i as f32)
}

pub fn build_backdrop() -> Vec<f32> {
    let mut b = vec![0.0f32; W * H * 3];
    let mut seed: u32 = 0x9E37_79B9;
    for y in 0..H {
        let fy = y as f32 / (H - 1) as f32;
        for x in 0..W {
            let fx = x as f32 / (W - 1) as f32;
            let dx = fx - 0.5;
            let dy = fy - 0.46;
            let rr = (dx * dx + dy * dy).sqrt();
            let glow = (1.0 - (rr / 0.80).min(1.0)).powi(2);
            let vig = 1.0 - 0.62 * smoothstep(0.34, 0.95, rr);
            let mut r = 0.010 + 0.018 * fy + 0.010 * glow;
            let mut g = 0.016 + 0.030 * fy + 0.016 * glow;
            let mut bl = 0.034 + 0.065 * fy + 0.032 * glow;
            if x % 96 == 0 || y % 96 == 0 {
                g += 0.006;
                bl += 0.008;
            }
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            let s = (seed & 0xFFFFFF) as f32 / 0xFFFFFF as f32;
            if s > 0.9986 {
                let k = (s - 0.9986) * 420.0;
                r += 0.30 * k;
                g += 0.36 * k;
                bl += 0.50 * k;
            }
            let o = (y * W + x) * 3;
            b[o] = r * vig;
            b[o + 1] = g * vig;
            b[o + 2] = bl * vig;
        }
    }
    b
}

pub struct Sim {
    pub nx: usize,
    pub ny: usize,
    pub up: Vec<f32>,
    pub u: Vec<f32>,
    pub un: Vec<f32>,
    pub damp: Vec<f32>,
    pub voidm: Vec<f32>,
}

impl Sim {
    pub fn new() -> Self {
        let nx = 150usize;
        let ny = 92usize;
        let mut damp = vec![1.0f32; nx * ny];
        let mut voidm = vec![1.0f32; nx * ny];
        for y in 0..ny {
            for x in 0..nx {
                let ex = x.min(nx - 1 - x) as f32;
                let ey = y.min(ny - 1 - y) as f32;
                let ed = ex.min(ey);
                if ed < 10.0 {
                    let t = 1.0 - ed / 10.0;
                    damp[y * nx + x] = 1.0 - 0.055 * t * t;
                }
                let dx = x as f32 - 106.0;
                let dy = y as f32 - 44.0;
                if dx * dx + dy * dy < 64.0 {
                    voidm[y * nx + x] = 0.0;
                }
            }
        }
        Sim {
            nx,
            ny,
            up: vec![0.0; nx * ny],
            u: vec![0.0; nx * ny],
            un: vec![0.0; nx * ny],
            damp,
            voidm,
        }
    }
    pub fn step(&mut self, src: f32, c2: f32) {
        let nx = self.nx;
        let ny = self.ny;
        for y in 1..ny - 1 {
            for x in 1..nx - 1 {
                let i = y * nx + x;
                let lap = self.u[i - 1] + self.u[i + 1] + self.u[i - nx] + self.u[i + nx]
                    - 4.0 * self.u[i];
                self.un[i] = (2.0 * self.u[i] - self.up[i] + c2 * lap)
                    * self.damp[i]
                    * 0.9992
                    * self.voidm[i];
            }
        }
        self.un[46 * nx + 22] += src;
        std::mem::swap(&mut self.up, &mut self.un);
        std::mem::swap(&mut self.up, &mut self.u);
    }
}

fn blur_h(src: &[f32], dst: &mut [f32], w: usize, h: usize, r: usize) {
    for y in 0..h {
        let mut acc = 0.0f32;
        for x in 0..w {
            let add_x = x + r;
            if add_x < w {
                acc += src[y * w + add_x];
            }
            if x > r {
                acc -= src[y * w + x - r - 1];
            }
            let cnt = (add_x.min(w - 1) + 1 - x.saturating_sub(r)) as f32;
            dst[y * w + x] = acc / cnt.max(1.0);
        }
    }
}

fn blur_v(src: &[f32], dst: &mut [f32], w: usize, h: usize, r: usize) {
    for x in 0..w {
        let mut acc = 0.0f32;
        for y in 0..h {
            let add_y = y + r;
            if add_y < h {
                acc += src[add_y * w + x];
            }
            if y > r {
                acc -= src[(y - r - 1) * w + x];
            }
            let cnt = (add_y.min(h - 1) + 1 - y.saturating_sub(r)) as f32;
            dst[y * w + x] = acc / cnt.max(1.0);
        }
    }
}

pub fn fwi_model(fx: f32, fy: f32) -> f32 {
    let side = smoothstep(-0.004, 0.004, fx - 0.52 + (fy - 0.5) * 0.28);
    let s = fy * 1.05 + 0.10 * fx + 0.035 * (fx * 9.0 + fy * 4.0).sin()
        + 0.015 * (fx * 23.0).sin()
        + 0.085 * side
        - 0.04;
    let bounds = [0.10f32, 0.20, 0.34, 0.44, 0.62, 0.72, 0.86];
    let vals = [0.28f32, 0.52, 0.38, 0.82, 0.58, 0.95, 0.45, 0.70];
    let mut m = vals[0];
    for k in 0..bounds.len() {
        m += (vals[k + 1] - vals[k]) * smoothstep(bounds[k] - 0.004, bounds[k] + 0.004, s);
    }
    m.clamp(0.0, 1.0)
}

pub struct Pre {
    pub backdrop: Vec<f32>,
    pub wave_lut: Vec<Col>,
    pub fwi_lut: Vec<Col>,
    pub tex2: Vec<Col>,
    pub fwi_blur: Vec<Col>,
    pub fwi_sharp: Vec<Col>,
    pub frames4: Vec<Vec<f32>>,
}

impl Pre {
    pub fn build() -> Self {
        let backdrop = build_backdrop();
        let mut wave_lut = Vec::with_capacity(1025);
        for i in 0..=1024 {
            wave_lut.push(wave_color(i as f32 / 1024.0 * 2.0 - 1.0));
        }
        let mut fwi_lut = Vec::with_capacity(513);
        for i in 0..=512 {
            fwi_lut.push(fwi_color(i as f32 / 512.0));
        }
        let mut tex2 = vec![[0.0f32; 3]; TEX_W * TEX_H];
        for py in 0..TEX_H {
            let fy = (py as f32 + 0.5) / TEX_H as f32;
            for px in 0..TEX_W {
                let fx = (px as f32 + 0.5) / TEX_W as f32;
                let mut col = lerp3([0.03, 0.06, 0.13], [0.05, 0.12, 0.20], fy);
                let band_c = 0.36 + 0.03 * (fy * 10.0 + 0.7).sin();
                let d = (fx - band_c).abs();
                let band = 1.0 - smoothstep(0.020, 0.032, d);
                col = lerp3(col, [0.72, 0.64, 0.50], band * 0.85);
                let dx = (fx - 0.70) / 0.14;
                let dy = (fy - 0.56) / 0.26;
                let r = (dx * dx + dy * dy).sqrt();
                let dome = 1.0 - smoothstep(0.94, 1.04, r);
                let dcol = lerp3(
                    [0.10, 0.22, 0.55],
                    [0.18, 0.38, 0.82],
                    0.5 + 0.5 * (fy * 16.0 + fx * 10.0).sin(),
                );
                col = lerp3(col, dcol, dome * 0.9);
                tex2[py * TEX_W + px] = [col[0] * 0.78, col[1] * 0.78, col[2] * 0.78];
            }
        }
        let mut m_true = vec![0.0f32; TEX_W * TEX_H];
        for py in 0..TEX_H {
            let fy = (py as f32 + 0.5) / TEX_H as f32;
            for px in 0..TEX_W {
                let fx = (px as f32 + 0.5) / TEX_W as f32;
                m_true[py * TEX_W + px] = fwi_model(fx, fy);
            }
        }
        let mut a = m_true.clone();
        let mut b = vec![0.0f32; TEX_W * TEX_H];
        for _ in 0..2 {
            blur_h(&a, &mut b, TEX_W, TEX_H, 24);
            blur_v(&b, &mut a, TEX_W, TEX_H, 24);
        }
        let m_blur = a;
        let mut fwi_sharp = vec![[0.0f32; 3]; TEX_W * TEX_H];
        let mut fwi_blur = vec![[0.0f32; 3]; TEX_W * TEX_H];
        for i in 0..TEX_W * TEX_H {
            fwi_sharp[i] = fwi_color(m_true[i]);
            fwi_blur[i] = fwi_color(m_blur[i]);
        }
        let mut sim = Sim::new();
        let mut frames4 = Vec::with_capacity(105);
        for k in 0..105 {
            let ph = (k % 22) as f32;
            let x = (ph - 9.0) / 4.0;
            let src = if k < 64 { 0.24 * ricker(x) } else { 0.0 };
            for _ in 0..3 {
                sim.step(src, 0.17);
            }
            frames4.push(sim.u.clone());
        }
        Pre {
            backdrop,
            wave_lut,
            fwi_lut,
            tex2,
            fwi_blur,
            fwi_sharp,
            frames4,
        }
    }
}
