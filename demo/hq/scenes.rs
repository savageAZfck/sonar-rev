// SONAR-REV HQ demo: cinematic scene drawing (pure Rust, std only).
use crate::gfx::*;

const TEXW: usize = 520;
const TEXH: usize = 300;

#[derive(Clone)]
struct Sim {
    nx: usize,
    ny: usize,
    up: Vec<f32>,
    u: Vec<f32>,
    un: Vec<f32>,
    damp: Vec<f32>,
    voidm: Vec<f32>,
}

impl Sim {
    fn new() -> Sim {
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
    fn step(&mut self, src: f32, c2: f32) {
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

#[inline]
fn ricker(x: f32) -> f32 {
    let a = std::f32::consts::PI * x;
    (1.0 - 2.0 * a * a) * (-a * a).exp()
}

fn wave_color(v: f32) -> Col {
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

fn fwi_color(m: f32) -> Col {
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

fn fwi_model(fx: f32, fy: f32) -> f32 {
    let side = smoothstep(-0.004, 0.004, fx - 0.52 + (fy - 0.5) * 0.28);
    let s = fy * 1.05 + 0.10 * fx + 0.035 * (fx * 9.0 + fy * 4.0).sin()
        + 0.015 * (fx * 23.0).sin()
        + 0.085 * side
        - 0.04;
    let bounds = [0.10f32, 0.20, 0.34, 0.44, 0.62, 0.72, 0.86];
    let vals = [0.28f32, 0.52, 0.38, 0.82, 0.58, 0.95, 0.45, 0.70];
    let mut m = vals[0];
    for k in 0..bounds.len() {
        m += (vals[k + 1] - vals[k]) * smoothstep(bounds[k] - 0.004, bounds[k] + 0.006, s);
    }
    m.clamp(0.0, 1.0)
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

fn wf(px: usize, py: usize) -> Col {
    let fx = (px as f32 + 0.5) / TEXW as f32;
    let fy = (py as f32 + 0.5) / TEXH as f32;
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
    [col[0] * 0.88, col[1] * 0.88, col[2] * 0.88]
}

pub struct SonarPre {
    pub frames: Vec<Vec<f32>>,
    pub lut: Vec<Col>,
    pub tex: Vec<Col>,
    pub fwi_blur: Vec<Col>,
    pub fwi_sharp: Vec<Col>,
}

impl SonarPre {
    pub fn build() -> SonarPre {
        let mut lut = Vec::with_capacity(1025);
        for i in 0..=1024 {
            lut.push(wave_color(i as f32 / 1024.0 * 2.0 - 1.0));
        }
        let mut sim = Sim::new();
        let mut frames = Vec::with_capacity(512);
        for k in 0..512 {
            let ph = (k % 22) as f32;
            let src = 0.24 * ricker((ph - 9.0) / 4.0);
            for _ in 0..2 {
                sim.step(src, 0.17);
            }
            frames.push(sim.u.clone());
        }
        let mut tex = vec![[0.0f32; 3]; TEXW * TEXH];
        for py in 0..TEXH {
            for px in 0..TEXW {
                tex[py * TEXW + px] = wf(px, py);
            }
        }
        let mut m_true = vec![0.0f32; TEXW * TEXH];
        for py in 0..TEXH {
            for px in 0..TEXW {
                let fx = (px as f32 + 0.5) / TEXW as f32;
                let fy = (py as f32 + 0.5) / TEXH as f32;
                m_true[py * TEXW + px] = fwi_model(fx, fy);
            }
        }
        let mut a = m_true.clone();
        let mut b = vec![0.0f32; TEXW * TEXH];
        for _ in 0..2 {
            blur_h(&a, &mut b, TEXW, TEXH, 14);
            blur_v(&b, &mut a, TEXW, TEXH, 14);
        }
        let mut fwi_blur = vec![[0.0f32; 3]; TEXW * TEXH];
        let mut fwi_sharp = vec![[0.0f32; 3]; TEXW * TEXH];
        for i in 0..TEXW * TEXH {
            fwi_sharp[i] = fwi_color(m_true[i]);
            fwi_blur[i] = fwi_color(a[i]);
        }
        SonarPre {
            frames,
            lut,
            tex,
            fwi_blur,
            fwi_sharp,
        }
    }
}

fn panel_header(c: &mut Canvas, pre: &Pre, x: f32, y: f32, w: f32, title: &str, sub: &str, accent: Col) {
    c.add_rect(x + 30.0, y + 32.0, 4.0, 30.0, accent, 1.0);
    c.text(x + 48.0, y + 50.0, 26.0, &pre.f_display, title, 0.9, WHITE, 0.98, Align::Left);
    c.text(x + 48.0, y + 78.0, 10.5, &pre.f_medium, sub, 1.2, MUTED, 0.92, Align::Left);
    c.add_rect(x + 30.0, y + 98.0, w - 60.0, 0.8, accent, 0.30);
}

struct RowSpec<'a> {
    label: &'a str,
    value: &'a str,
    vcol: Col,
    vk: f32,
}

fn receipt_row(
    c: &mut Canvas,
    pre: &Pre,
    x: f32,
    right: f32,
    y: f32,
    tl: f32,
    reveal: f32,
    row: &RowSpec,
    accent: Col,
) {
    let p = ease_out_cubic(((tl - reveal) / 0.40).max(0.0));
    if p <= 0.001 {
        return;
    }
    let alpha = p.min(1.0);
    let slide = (1.0 - p) * -12.0;
    c.rrect(x + slide, y + 11.0, 7.0, 7.0, 2.0, accent, 0.95 * alpha);
    c.text(x + 24.0 + slide, y + 20.0, 11.5, &pre.f_medium, row.label, 1.1, [0.62, 0.74, 0.87], 0.95 * alpha, Align::Left);
    c.text(right + slide, y + 20.5, 15.0, &pre.f_mono, row.value, 0.6, row.vcol, row.vk * alpha, Align::Right);
    c.add_rect(x, y + 42.0, right - x, 0.7, accent, 0.14 * alpha);
}

fn bar(c: &mut Canvas, x: f32, y: f32, w: f32, h: f32, frac: f32, accent: Col) {
    c.rrect(x, y, w, h, h * 0.5, [0.07, 0.11, 0.16], 0.92);
    c.rrect_stroke(x, y, w, h, h * 0.5, 0.8, [0.35, 0.48, 0.60], 0.30);
    let fw = (w * clamp01(frac)).max(0.0);
    if fw > 0.5 {
        c.rrect(x, y, fw.max(h), h, h * 0.5, accent, 0.82);
        c.rrect(x, y, fw.max(h), h * 0.45, h * 0.25, lerp3(accent, [1.0, 1.0, 1.0], 0.35), 0.35);
    }
}

fn draw_stars(c: &mut Canvas, pre: &Pre, t: f32) {
    for s in &pre.stars {
        let tw = 0.62 + 0.38 * (t * 0.6 * s.speed + s.phase).sin();
        let col = match s.tint {
            0 => [0.72, 0.86, 1.0],
            1 => [1.0, 0.90, 0.78],
            _ => [0.86, 0.80, 1.0],
        };
        c.glow(s.x, s.y, s.rad * 3.8, col, s.bright * tw * 0.45);
    }
}

fn legend(c: &mut Canvas, pre: &Pre, x: f32, y: f32, col: Col, label: &str, alpha: f32) {
    let w = pre.f_mono.width(9.5, label, 0.8);
    c.text(x - w, y, 9.5, &pre.f_mono, label, 0.8, MUTED, 0.85 * alpha, Align::Left);
    c.glow(x - w - 14.0, y - 4.0, 7.0, col, 0.55 * alpha);
    c.rrect(x - w - 17.0, y - 7.0, 5.0, 5.0, 1.2, col, 0.95 * alpha);
}

fn draw_field(
    c: &mut Canvas,
    field: &[f32],
    nx: usize,
    ny: usize,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    lut: &[Col],
    vscale: f32,
    alpha: f32,
) {
    let dx0 = ((x * S).floor() as i32).max(c.clip[0]);
    let dy0 = ((y * S).floor() as i32).max(c.clip[1]);
    let dx1 = (((x + w) * S).ceil() as i32).min(c.clip[2]);
    let dy1 = (((y + h) * S).ceil() as i32).min(c.clip[3]);
    let lmax = (lut.len() - 1) as f32;
    for yy in dy0..dy1 {
        let fy = (((yy as f32 + 0.5) / S - y) / h).max(0.0).min(0.99999);
        let gy = fy * (ny - 1) as f32;
        let y0i = gy as usize;
        let y1i = (y0i + 1).min(ny - 1);
        let fyf = gy - y0i as f32;
        let row = yy as usize * W;
        for xx in dx0..dx1 {
            let fx = (((xx as f32 + 0.5) / S - x) / w).max(0.0).min(0.99999);
            let gx = fx * (nx - 1) as f32;
            let x0i = gx as usize;
            let x1i = (x0i + 1).min(nx - 1);
            let fxf = gx - x0i as f32;
            let a = field[y0i * nx + x0i] + (field[y0i * nx + x1i] - field[y0i * nx + x0i]) * fxf;
            let b = field[y1i * nx + x0i] + (field[y1i * nx + x1i] - field[y1i * nx + x0i]) * fxf;
            let v = (a + (b - a) * fyf) * vscale;
            let ti = ((v.max(-1.0).min(1.0) * 0.5 + 0.5) * lmax) as usize;
            let col = lut[ti.min(lut.len() - 1)];
            let o = (row + xx as usize) * 3;
            let ia = 1.0 - alpha;
            c.px[o] = c.px[o] * ia + col[0] * alpha;
            c.px[o + 1] = c.px[o + 1] * ia + col[1] * alpha;
            c.px[o + 2] = c.px[o + 2] * ia + col[2] * alpha;
        }
    }
}

fn draw_tex_mix(
    c: &mut Canvas,
    ta: &[Col],
    tb: &[Col],
    mix: f32,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    alpha: f32,
    drift: f32,
) {
    let dx0 = ((x * S).floor() as i32).max(c.clip[0]);
    let dy0 = ((y * S).floor() as i32).max(c.clip[1]);
    let dx1 = (((x + w) * S).ceil() as i32).min(c.clip[2]);
    let dy1 = (((y + h) * S).ceil() as i32).min(c.clip[3]);
    for yy in dy0..dy1 {
        let fy = (((yy as f32 + 0.5) / S - y) / h).max(0.0).min(0.99999);
        let gy = fy * (TEXH - 1) as f32;
        let y0i = gy as usize;
        let y1i = (y0i + 1).min(TEXH - 1);
        let fyf = gy - y0i as f32;
        let row = yy as usize * W;
        for xx in dx0..dx1 {
            let fx = ((((xx as f32 + 0.5) / S - x) / w) + drift).max(0.0).min(0.99999);
            let gx = fx * (TEXW - 1) as f32;
            let x0i = gx as usize;
            let x1i = (x0i + 1).min(TEXW - 1);
            let fxf = gx - x0i as f32;
            let i00 = y0i * TEXW + x0i;
            let i10 = y0i * TEXW + x1i;
            let i01 = y1i * TEXW + x0i;
            let i11 = y1i * TEXW + x1i;
            let o = (row + xx as usize) * 3;
            let ia = 1.0 - alpha;
            for ch in 0..3 {
                let a = (ta[i00][ch] * (1.0 - fxf) + ta[i10][ch] * fxf) * (1.0 - fyf)
                    + (ta[i01][ch] * (1.0 - fxf) + ta[i11][ch] * fxf) * fyf;
                let b = (tb[i00][ch] * (1.0 - fxf) + tb[i10][ch] * fxf) * (1.0 - fyf)
                    + (tb[i01][ch] * (1.0 - fxf) + tb[i11][ch] * fxf) * fyf;
                let v = a + (b - a) * mix;
                c.px[o + ch] = c.px[o + ch] * ia + v * alpha;
            }
        }
    }
}

// ------------------------------------------------------------ scene 1

fn draw_scene1(c: &mut Canvas, pre: &Pre, sp: &SonarPre, tl: f32) {
    let accent = A1;
    let fx0 = PX + 16.0;
    let fy0 = PY + 66.0;
    let fw = PW - 32.0;
    let fh = PH - 112.0;
    c.panel(PX, PY, PW, PH, accent);
    c.set_clip(PX + 2.0, PY + 2.0, PW - 4.0, PH - 4.0);
    c.glow(PX + PW * 0.5, PY + PH * 0.55, 520.0, [0.06, 0.18, 0.32], 0.14);
    let fi = ((tl * 60.0) as usize).min(sp.frames.len() - 1);
    draw_field(c, &sp.frames[fi], 150, 92, fx0, fy0, fw, fh, &sp.lut, 1.0 / 0.34, 0.96);
    // Hidden void marker.
    let vx = fx0 + 106.0 / 149.0 * fw;
    let vy = fy0 + 44.0 / 91.0 * fh;
    let pr = 0.75 + 0.25 * pulse(tl, 0.8);
    c.brackets(vx, vy, 36.0, A4, 0.88 * pr, 12.0, 1.6);
    c.tag(vx - 86.0, vy + 66.0, 9.5, &pre.f_mono, "HIDDEN VOID / IMMERSED BOUNDARY GAMMA", A4, 0.92);
    // Source glow.
    let sx = fx0 + 22.0 / 149.0 * fw;
    let sy = fy0 + 46.0 / 91.0 * fh;
    let g = 0.45 + 0.25 * pulse(tl, 2.5);
    c.glow(sx, sy, 34.0, [0.72, 0.94, 1.0], g);
    c.dot(sx, sy, 2.4, [0.92, 0.98, 1.0], 0.9);
    c.tag(sx - 14.0, sy - 34.0, 9.0, &pre.f_mono, "SOURCE", [0.72, 0.94, 1.0], 0.85);
    c.tag(PX + 26.0, PY + 34.0, 10.0, &pre.f_mono, "PRESSURE FIELD / STAGGERED GRID 150 X 92", [0.72, 0.90, 1.0], 0.90);
    legend(c, pre, PX + PW - 26.0, PY + 34.0, [1.0, 0.62, 0.22], "POSITIVE", 1.0);
    legend(c, pre, PX + PW - 26.0, PY + 54.0, [0.30, 0.76, 1.0], "NEGATIVE", 1.0);
    c.tag(PX + 26.0, PY + PH - 24.0, 10.0, &pre.f_mono, "LIVE WAVEFIELD / REVERSIBLE TICK / ZERO SNAPSHOTS", [0.84, 0.92, 0.98], 0.88);
    c.reset_clip();
    c.rrect_stroke(PX, PY, PW, PH, 16.0, 1.0, accent, 0.45);

    // Right panel.
    c.panel(RX, PY, RW, PH, accent);
    panel_header(c, pre, RX, PY, RW, "WAVE_3D RECEIPTS", "STRANG-ORDER-2 STAGGERED SYMPLECTIC PROPAGATOR / 259 LANES", accent);
    let rows = [
        RowSpec { label: "GRID 4X4X4", value: "259 LANES", vcol: [0.76, 0.95, 1.0], vk: 0.95 },
        RowSpec { label: "STENCIL 4", value: "9/8  -1/24", vcol: [0.76, 0.95, 1.0], vk: 0.95 },
        RowSpec { label: "ENERGY STEP DELTA", value: "0", vcol: [0.76, 0.95, 1.0], vk: 0.95 },
        RowSpec { label: "RECIPROCITY", value: "1", vcol: [0.76, 0.95, 1.0], vk: 0.95 },
        RowSpec { label: "STORED SNAPSHOTS", value: "0", vcol: A4, vk: 0.98 },
        RowSpec { label: "REVCHECK MAX DELTA", value: "0", vcol: A4, vk: 0.98 },
        RowSpec { label: "GARBAGE BITS", value: "0", vcol: A4, vk: 0.98 },
        RowSpec { label: "LANDAUER", value: "0.000E0 J", vcol: A4, vk: 0.98 },
    ];
    let x = RX + 36.0;
    let right = RX + RW - 36.0;
    for (i, row) in rows.iter().enumerate() {
        receipt_row(c, pre, x, right, PY + 110.0 + i as f32 * 47.0, tl, 0.40 + i as f32 * 0.26, row, accent);
    }
    let yy = PY + 520.0;
    let step = 2100u32 + (tl * 60.0 * 3.0) as u32;
    c.text(x, yy + 16.0, 10.5, &pre.f_medium, "WAVE STEP", 1.2, MUTED, 0.9, Align::Left);
    c.text(right, yy + 20.0, 22.0, &pre.f_mono, &format!("{:06}", step), 1.0, [0.82, 0.96, 1.0], 0.95, Align::Right);
    let gy = yy + 38.0;
    c.rrect(x, gy, right - x, 44.0, 6.0, [0.03, 0.06, 0.09], 0.78);
    c.add_rect(x + 4.0, gy + 22.0, right - x - 8.0, 0.8, [0.30, 0.45, 0.58], 0.35);
    c.add_rect(x + 6.0, gy + 20.5, right - x - 12.0, 2.0, accent, 0.80);
    let hx = x + 8.0 + (right - x - 16.0) * clamp01(tl / 7.6);
    c.dot(hx, gy + 22.0, 2.6, accent, 0.95);
    c.text(x, gy + 62.0, 9.5, &pre.f_mono, "ENERGY 197 -> 197 / STEP DELTA 0 / RECIPROCITY 1", 0.6, [0.55, 0.72, 0.84], 0.88, Align::Left);
    let chip_y = gy + 74.0;
    c.rrect(x, chip_y, right - x, 26.0, 7.0, [0.030, 0.082, 0.100], 0.85);
    c.rrect_stroke(x, chip_y, right - x, 26.0, 7.0, 0.8, accent, 0.35);
    c.text(x + 12.0, chip_y + 17.5, 10.0, &pre.f_mono, "ANE TICK p50 90.3 US / LIMIT 150 US / PASS", 0.5, [0.80, 0.93, 1.0], 0.92, Align::Left);

    c.text(64.0, 900.0, 11.0, &pre.f_mono, "ENERGY STEP DELTA 0 / RECIPROCITY 1 / STORED SNAPSHOTS 0 / REVCHECK MAX DELTA 0", 0.7, [0.58, 0.80, 0.92], 0.88, Align::Left);
    c.text(64.0, 926.0, 10.0, &pre.f_medium, "PURE COYOTE-APPLE KERNEL / ZERO SNAPSHOTS / EXACT INVERSE TICK", 1.4, DIM, 0.9, Align::Left);
}

// ------------------------------------------------------------ scene 2

fn draw_scene2(c: &mut Canvas, pre: &Pre, sp: &SonarPre, tl: f32) {
    let accent = A2;
    let u = smoothstep(0.6, 6.4, tl);
    let fx0 = PX + 16.0;
    let fy0 = PY + 66.0;
    let fw = PW - 32.0;
    let fh = PH - 112.0;
    c.panel(PX, PY, PW, PH, accent);
    c.set_clip(PX + 2.0, PY + 2.0, PW - 4.0, PH - 4.0);
    c.glow(PX + PW * 0.5, PY + PH * 0.55, 520.0, [0.22, 0.10, 0.34], 0.14);
    draw_tex_mix(c, &sp.tex, &sp.tex, 0.0, fx0, fy0, fw, fh, 0.95, tl * 0.0035);
    // Wavefront rings from the source.
    let sx = fx0 + 0.206 * fw;
    let sy = fy0 + 0.804 * fh;
    let ringcol = lerp3([0.80, 0.66, 1.0], [0.32, 0.88, 1.0], u);
    for k in 0..6 {
        let ph = (tl * 0.42 + k as f32 / 6.0) % 1.0;
        let rad = 20.0 + ph * 560.0;
        let width = 13.0 - 8.5 * u;
        let inten = (0.50 + 0.45 * u) * (1.0 - 0.45 * ph);
        let wob = 16.0 * (1.0 - u) * smoothstep(80.0, 320.0, rad);
        c.ring(sx, sy, rad, width, ringcol, inten * 0.55);
        let _ = wob;
    }
    c.glow(sx, sy, 34.0, [0.85, 0.92, 1.0], 0.55);
    c.dot(sx, sy, 2.6, [0.92, 0.96, 1.0], 0.95);
    // Focal spot: shrinking spot -> sharp lock.
    let tx = fx0 + 0.70 * fw;
    let ty = fy0 + 0.54 * fh;
    let sigma = 62.0 - 52.0 * u;
    let peak = 0.30 + 0.62 * u;
    c.glow(tx, ty, sigma * 3.4, lerp3([1.0, 0.50, 0.20], [1.0, 0.88, 0.58], u), peak);
    c.glow(tx, ty, sigma * 1.5, [1.0, 0.96, 0.82], peak * 0.85);
    if u > 0.55 {
        let pr = 0.75 + 0.25 * pulse(tl, 1.0);
        c.brackets(tx, ty, 42.0, A4, 0.85 * smoothstep(0.55, 0.9, u) * pr, 12.0, 1.6);
        c.tag(tx + 58.0, ty - 42.0, 9.5, &pre.f_mono, "FOCAL SPOT LOCK", A4, 0.90 * smoothstep(0.55, 0.9, u));
    }
    c.tag(PX + 26.0, PY + 34.0, 10.0, &pre.f_mono, "VELOCITY MODEL / SKULL + SALT ABERRATOR / RAY WAVEFRONT", [0.88, 0.80, 1.0], 0.90);
    legend(c, pre, PX + PW - 26.0, PY + 34.0, [0.72, 0.64, 0.50], "SKULL BONE", 1.0);
    legend(c, pre, PX + PW - 26.0, PY + 54.0, [0.22, 0.44, 0.88], "SALT DOME", 1.0);
    c.tag(PX + 26.0, PY + PH - 24.0, 10.0, &pre.f_mono, "12 RECEIVER TAPS / CLOSED-LOOP ANGULAR COHERENCE / LIFO BACKPROP", [0.86, 0.78, 1.0], 0.88);
    c.reset_clip();
    c.rrect_stroke(PX, PY, PW, PH, 16.0, 1.0, accent, 0.45);

    // Right panel.
    c.panel(RX, PY, RW, PH, accent);
    panel_header(c, pre, RX, PY, RW, "RTM ABERRATION", "CLOSED-LOOP PHASE-CORRECTION MIRROR / ZERO SNAPSHOTS", accent);
    let phase = 96.0 * (1.0 - u);
    let coh = 232.0 + (1000.0 - 232.0) * u;
    let peakv = 260.0 + (620.0 - 260.0) * u;
    let s_phase = format!("{:3.0} -> 0", phase);
    let s_coh = format!("{:4.0} -> 1000", coh);
    let s_peak = format!("{:3.0} -> 620", peakv);
    let rows = [
        RowSpec { label: "ABERRATOR", value: "SKULL + SALT", vcol: [0.86, 0.95, 1.0], vk: 0.95 },
        RowSpec { label: "RECEIVER TABS", value: "12", vcol: [0.86, 0.95, 1.0], vk: 0.95 },
        RowSpec { label: "PHASE ERROR", value: &s_phase, vcol: A4, vk: 0.98 },
        RowSpec { label: "ANGULAR COHERENCE", value: &s_coh, vcol: A4, vk: 0.98 },
        RowSpec { label: "FOCAL PEAK", value: &s_peak, vcol: A4, vk: 0.98 },
        RowSpec { label: "PRIOR SCAN", value: "NONE", vcol: [0.86, 0.95, 1.0], vk: 0.95 },
        RowSpec { label: "BACKPROP", value: "LIFO REVERSED", vcol: [0.86, 0.95, 1.0], vk: 0.95 },
    ];
    let x = RX + 36.0;
    let right = RX + RW - 36.0;
    for (i, row) in rows.iter().enumerate() {
        receipt_row(c, pre, x, right, PY + 110.0 + i as f32 * 47.0, tl, 0.40 + i as f32 * 0.26, row, accent);
    }
    let yy = PY + 540.0;
    c.text(x, yy + 16.0, 10.5, &pre.f_medium, "ANGULAR COHERENCE", 1.2, MUTED, 0.9, Align::Left);
    c.text(right, yy + 18.0, 17.0, &pre.f_mono, &format!("{:.0} / 1000", coh), 0.8, if u > 0.93 { A3 } else { A2 }, 0.98, Align::Right);
    bar(c, x, yy + 30.0, right - x, 12.0, (coh - 232.0) / (1000.0 - 232.0), A2);
    let (st, stc) = if u > 0.93 {
        ("FOCAL SPOT LOCKED", A3)
    } else {
        ("ABERRATION ACTIVE", A4)
    };
    let blink = if u > 0.93 { 0.80 + 0.20 * pulse(tl, 2.0) } else { 0.78 + 0.22 * pulse(tl, 3.0) };
    c.text(x, yy + 78.0, 21.0, &pre.f_display, st, 1.2, stc, 0.96 * blink, Align::Left);
    let chip_y = yy + 92.0;
    c.rrect(x, chip_y, right - x, 26.0, 7.0, [0.070, 0.030, 0.095], 0.85);
    c.rrect_stroke(x, chip_y, right - x, 26.0, 7.0, 0.8, accent, 0.35);
    c.text(x + 12.0, chip_y + 17.5, 10.0, &pre.f_mono, "VOID CENTROID 2 5 6 / VOID EXACT MATCH 1", 0.5, [0.86, 0.80, 1.0], 0.92, Align::Left);

    c.text(64.0, 900.0, 11.0, &pre.f_mono, "PHASE ERROR 96 -> 0 / COHERENCE 232 -> 1000 / FOCAL PEAK 260 -> 620 / STORED SNAPSHOTS 0", 0.6, [0.76, 0.64, 0.96], 0.88, Align::Left);
    c.text(64.0, 926.0, 10.0, &pre.f_medium, "SCHELL-FINK TIME-REVERSAL MIRROR / NO PRIOR CT OR VELOCITY SCAN", 1.4, DIM, 0.9, Align::Left);
}

// ------------------------------------------------------------ scene 3

fn draw_scene3(c: &mut Canvas, pre: &Pre, sp: &SonarPre, tl: f32) {
    let accent = A3;
    let u = smoothstep(0.25, 6.6, tl);
    let fx0 = PX + 16.0;
    let fy0 = PY + 66.0;
    let fw = PW - 32.0;
    let fh = PH - 112.0;
    c.panel(PX, PY, PW, PH, accent);
    c.set_clip(PX + 2.0, PY + 2.0, PW - 4.0, PH - 4.0);
    c.glow(PX + PW * 0.5, PY + PH * 0.55, 520.0, [0.08, 0.26, 0.18], 0.14);
    draw_tex_mix(c, &sp.fwi_blur, &sp.fwi_sharp, u, fx0, fy0, fw, fh, 0.95, tl * 0.003);
    // Highlight the sharp fault edge growing.
    if u > 0.35 {
        let a = smoothstep(0.35, 0.9, u);
        c.tag(PX + 26.0, PY + PH - 24.0, 10.0, &pre.f_mono, "BLOCKY TV / SHARP FAULT RECOVERED", [0.95, 0.96, 0.70], 0.92 * a);
    } else {
        c.tag(PX + 26.0, PY + PH - 24.0, 10.0, &pre.f_mono, "BLIND START / NO PRIOR IMPEDANCE MODEL", [0.86, 0.92, 0.90], 0.85);
    }
    c.tag(PX + 26.0, PY + 34.0, 10.0, &pre.f_mono, "VELOCITY MODEL / ITERATION ADJOINT UPDATE", [0.82, 0.94, 0.88], 0.90);
    legend(c, pre, PX + PW - 26.0, PY + 34.0, [0.88, 0.26, 0.12], "HIGH IMPEDANCE", 1.0);
    legend(c, pre, PX + PW - 26.0, PY + 54.0, [0.08, 0.42, 0.72], "LOW IMPEDANCE", 1.0);
    c.reset_clip();
    c.rrect_stroke(PX, PY, PW, PH, 16.0, 1.0, accent, 0.45);

    // Right panel.
    c.panel(RX, PY, RW, PH, accent);
    panel_header(c, pre, RX, PY, RW, "FWI REVTRAIN", "SOFTDTW + SALC + TIKHONOV-TV / 4 MiB CONSTANT STATE", accent);
    let cost = 12.0 + 168.0 * (-6.0 * tl / 8.5).exp();
    let cost = cost.max(12.0);
    let skip = (4.0 * (1.0 - u)).round();
    let sharp = 2.0 + 24.0 * u;
    let s_cost = format!("{:3.0} -> 12", cost);
    let s_skip = format!("{:.0} -> 0", skip);
    let s_sharp = format!("{:2.0} -> 26", sharp);
    let rows = [
        RowSpec { label: "METHOD", value: "SOFTDTW + SALC", vcol: [0.86, 1.0, 0.92], vk: 0.95 },
        RowSpec { label: "SOURCES", value: "4 SIMULTANEOUS", vcol: [0.86, 1.0, 0.92], vk: 0.95 },
        RowSpec { label: "COST", value: &s_cost, vcol: A4, vk: 0.98 },
        RowSpec { label: "CYCLE SKIPS", value: &s_skip, vcol: A4, vk: 0.98 },
        RowSpec { label: "CROSSTALK", value: "-42 DB", vcol: A4, vk: 0.98 },
        RowSpec { label: "SHARPNESS", value: &s_sharp, vcol: A4, vk: 0.98 },
    ];
    let x = RX + 36.0;
    let right = RX + RW - 36.0;
    for (i, row) in rows.iter().enumerate() {
        receipt_row(c, pre, x, right, PY + 110.0 + i as f32 * 47.0, tl, 0.40 + i as f32 * 0.26, row, accent);
    }
    // Cost curve plot.
    let cy0 = PY + 408.0;
    let ch = 176.0;
    c.rrect(x, cy0, right - x, ch, 8.0, [0.03, 0.07, 0.07], 0.78);
    for g in 1..4 {
        let gy = cy0 + ch - ch * g as f32 / 4.0;
        c.add_rect(x + 8.0, gy, right - x - 16.0, 0.7, [0.20, 0.34, 0.30], 0.55);
    }
    let costf = |xx: f32| (12.0 + 168.0 * (-6.0 * xx).exp()).max(12.0);
    let mapc = |cc: f32| cy0 + ch - 6.0 - (ch - 14.0) * ((cc - 12.0) / 168.0).clamp(0.0, 1.0);
    let n = 160;
    let mut prev = (x + 8.0, mapc(costf(0.0)));
    for i in 1..=n {
        let xx = i as f32 / n as f32;
        let px = x + 8.0 + xx * (right - x - 18.0);
        let py = mapc(costf(xx));
        c.line(prev.0, prev.1, px, py, [0.55, 1.0, 0.74], 0.85, 1.8);
        prev = (px, py);
    }
    let cur = clamp01(tl / 7.6);
    let mx = x + 8.0 + cur * (right - x - 18.0);
    let my = mapc(costf(cur));
    c.line(mx, cy0 + 4.0, mx, cy0 + ch - 4.0, [0.55, 0.75, 0.85], 0.40, 0.9);
    c.dot(mx, my, 3.4, [1.0, 0.95, 0.72], 0.95);
    c.text(x + 14.0, cy0 + 20.0, 9.5, &pre.f_mono, "COST 180 START", 0.6, [0.55, 0.74, 0.80], 0.90, Align::Left);
    c.text(right - 12.0, cy0 + ch - 12.0, 9.5, &pre.f_mono, "FINAL 12", 0.6, [0.55, 0.74, 0.80], 0.90, Align::Right);
    let chip_y = PY + 610.0;
    c.rrect(x, chip_y, right - x, 26.0, 7.0, [0.030, 0.085, 0.055], 0.85);
    c.rrect_stroke(x, chip_y, right - x, 26.0, 7.0, 0.8, accent, 0.35);
    c.text(x + 12.0, chip_y + 17.5, 9.5, &pre.f_mono, "REVTRAIN 24 / UNLEARN MAX DELTA 0 / BIRTH RESTORED 1", 0.4, [0.82, 0.96, 0.88], 0.92, Align::Left);

    c.text(64.0, 900.0, 11.0, &pre.f_mono, "COST 180 -> 12 / CYCLE SKIPS 4 -> 0 / CROSSTALK -42 DB / SHARPNESS 2 -> 26 / UNLEARN DELTA 0", 0.6, [0.72, 0.98, 0.78], 0.88, Align::Left);
    c.text(64.0, 926.0, 10.0, &pre.f_medium, "CONSTANT-MEMORY FWI / ZERO-PRIOR BLIND START / BIT-EXACT UNCALL UNLEARNING", 1.4, DIM, 0.9, Align::Left);
}

// ------------------------------------------------------------ scene 4

fn draw_scene4(c: &mut Canvas, pre: &Pre, sp: &SonarPre, tl: f32) {
    let going_back = tl >= 3.6 && tl < 7.2;
    let recovered = tl >= 7.2;
    let accent = if recovered {
        A3
    } else if going_back {
        A2
    } else {
        A4
    };
    let tick_a = if tl < 3.6 {
        tl / 3.6 * 104.0
    } else if tl < 7.2 {
        104.0 - (tl - 3.6) / 3.6 * 104.0
    } else {
        0.0
    };
    let tick = tick_a.max(0.0).min(104.0);
    let fi = (140.0 + (tick / 104.0) * 280.0).min((sp.frames.len() - 1) as f32) as usize;

    c.panel(PX, PY, PW, PH, accent);
    c.set_clip(PX + 2.0, PY + 2.0, PW - 4.0, PH - 4.0);
    c.glow(PX + PW * 0.5, PY + PH * 0.55, 520.0, [0.14, 0.16, 0.32], 0.14);
    let fx0 = PX + 16.0;
    let fy0 = PY + 66.0;
    let fw = PW - 32.0;
    let fh = PH - 112.0;
    draw_field(c, &sp.frames[fi], 150, 92, fx0, fy0, fw, fh, &sp.lut, 1.0 / 0.40, 0.96);
    let vx = fx0 + 106.0 / 149.0 * fw;
    let vy = fy0 + 44.0 / 91.0 * fh;
    let pr = 0.75 + 0.25 * pulse(tl, 0.9);
    c.brackets(vx, vy, 36.0, accent, 0.88 * pr, 12.0, 1.6);
    c.tag(vx - 86.0, vy + 66.0, 9.5, &pre.f_mono, "HIDDEN VOID / CENTROID 2 5 6", accent, 0.92);
    let sx = fx0 + 22.0 / 149.0 * fw;
    let sy = fy0 + 46.0 / 91.0 * fh;
    c.glow(sx, sy, 34.0, [0.72, 0.94, 1.0], if recovered { 0.85 } else { 0.45 });
    let top_tag = if going_back {
        "REVERSE-TIME REWIND / LIFO TRACE / ZERO SNAPSHOTS"
    } else {
        "FORWARD TRACE / REVERSIBLE TICK / ZERO SNAPSHOTS"
    };
    c.tag(PX + 26.0, PY + 34.0, 10.0, &pre.f_mono, top_tag, [0.95, 0.90, 0.78], 0.90);
    let bottom_tag = if tl < 3.6 {
        ("FORWARD WAVEFIELD / FULL STATE IN FLIGHT", [0.88, 0.92, 0.97])
    } else if going_back {
        ("REVERSE REPLAY / UNCAT TICK-BY-TICK TO EPOCH 0", [1.0, 0.72, 0.96])
    } else {
        ("INITIAL WAVEFIELD RECOVERED / MAX DELTA 0.000000", [0.72, 0.98, 0.78])
    };
    c.tag(PX + 26.0, PY + PH - 24.0, 10.0, &pre.f_mono, bottom_tag.0, bottom_tag.1, 0.92);
    c.reset_clip();
    c.rrect_stroke(PX, PY, PW, PH, 16.0, 1.0, accent, 0.45);

    // Right panel.
    c.panel(RX, PY, RW, PH, accent);
    panel_header(c, pre, RX, PY, RW, "BIT-EXACT REWIND", "ZERO STORED SNAPSHOTS / LIFO REVERSIBLE TICKS", accent);
    let rows = [
        RowSpec { label: "VERILOG SIM", value: "COYOTE VM", vcol: [0.90, 0.92, 1.0], vk: 0.95 },
        RowSpec { label: "COYOTE VM", value: "HWX ANE", vcol: [0.90, 0.92, 1.0], vk: 0.95 },
        RowSpec { label: "GARBAGE BITS", value: "0", vcol: A4, vk: 0.98 },
        RowSpec { label: "LANDAUER", value: "0.000E0 J", vcol: A4, vk: 0.98 },
        RowSpec { label: "VOID CENTROID", value: "2 5 6", vcol: [0.90, 0.92, 1.0], vk: 0.95 },
        RowSpec { label: "STATE RECOVERED", value: "1", vcol: if recovered { A3 } else { [0.48, 0.60, 0.70] }, vk: if recovered { 1.0 } else { 0.7 } },
    ];
    let x = RX + 36.0;
    let right = RX + RW - 36.0;
    for (i, row) in rows.iter().enumerate() {
        receipt_row(c, pre, x, right, PY + 110.0 + i as f32 * 47.0, tl, 0.30 + i as f32 * 0.22, row, accent);
    }
    c.text(RX + RW * 0.5, PY + 440.0, 23.0, &pre.f_mono, "MAX|DELTA| = 0.000000", 0.9, [1.0, 0.86, 0.50], 0.97, Align::Center);
    c.add_rect(x, PY + 456.0, right - x, 0.8, accent, 0.22);
    let (st, stc) = if recovered {
        ("STATE RECOVERED", A3)
    } else if going_back {
        ("<<< REWIND", A2)
    } else {
        ("FORWARD >>>", A4)
    };
    c.text(x, PY + 510.0, 23.0, &pre.f_display, st, 1.3, stc, 0.97, Align::Left);
    c.text(right, PY + 510.0, 15.0, &pre.f_mono, &format!("TICK {:03} / 104", tick.round() as i32), 0.6, [0.74, 0.84, 0.96], 0.92, Align::Right);
    bar(c, x, PY + 530.0, right - x, 10.0, tick / 104.0, stc);
    if recovered {
        let a = 0.75 + 0.25 * pulse(tl, 1.6);
        c.text(x, PY + 578.0, 9.5, &pre.f_mono, "ZERO STORED SNAPSHOTS / UNCALL REVERSAL / RTM TICKS 32", 0.6, A3, a, Align::Left);
    } else {
        c.text(x, PY + 578.0, 9.5, &pre.f_mono, "REVCHECK MAX DELTA 0 / NO STATE LOSS", 0.7, [0.60, 0.72, 0.86], 0.88, Align::Left);
    }
    let chip_y = PY + 602.0;
    c.rrect(x, chip_y, right - x, 26.0, 7.0, mulc(accent, 0.10), 0.85);
    c.rrect_stroke(x, chip_y, right - x, 26.0, 7.0, 0.8, accent, 0.35);
    c.text(x + 12.0, chip_y + 17.5, 9.5, &pre.f_mono, "VOID CELLS 19 / GAMMA PEAK 960 / VOID LOCALIZED 1", 0.4, [0.90, 0.88, 1.0], 0.92, Align::Left);

    c.text(64.0, 900.0, 11.0, &pre.f_mono, "VERILOG == COYOTE VM == HWX ANE / GARBAGE 0 / LANDAUER 0.000E0 J / MAX DELTA 0.000000", 0.6, [0.90, 0.82, 0.66], 0.88, Align::Left);
    c.text(64.0, 926.0, 10.0, &pre.f_medium, "BIT-EXACT REVERSE-TIME REWIND / HIDDEN VOID LOCALIZED AT (2,5,6)", 1.4, DIM, 0.9, Align::Left);
}

// ------------------------------------------------------------ intro / outro

fn draw_intro(c: &mut Canvas, pre: &Pre, t: f32) {
    let tl = t;
    let p = ease_out_cubic(((tl - 0.15) / 1.0).max(0.0));
    let out = 1.0 - smoothstep(2.35, 2.95, tl);
    // Concentric acoustic wavefronts behind the title.
    let cx = 960.0;
    let cy = 540.0;
    for k in 0..5 {
        let ph = ((tl * 0.22 + k as f32 / 5.0) % 1.0).max(0.0);
        let rad = 120.0 + ph * 560.0;
        let kk = (1.0 - ph) * 0.22 * p * out;
        c.ring(cx, cy, rad, 16.0 - 8.0 * ph, lerp3(A1, A2, ph), kk);
    }
    // Small travelling wave card behind the title.
    for k in 0..70 {
        let xx = 380.0 + k as f32 * 17.0;
        let env = smoothstep(380.0, 560.0, xx) * (1.0 - smoothstep(1320.0, 1500.0, xx));
        let y1 = cy + 6.0 * (xx * 0.06 + tl * 5.0).sin() * env;
        let y2 = cy + 6.0 * ((xx + 17.0) * 0.06 + tl * 5.0).sin() * env;
        c.line(xx, y1, xx + 17.0, y2, [0.42, 0.78, 1.0], 0.10 * p * out, 1.0);
    }
    c.glow(cx, cy - 10.0, 520.0, A1, 0.14 * p * out);
    let spacing = 26.0 - 15.0 * p;
    c.text_sh(cx, 548.0, 108.0, &pre.f_display, "SONAR-REV", spacing, WHITE, p * out, Align::Center);
    let lw = 620.0 * ease_out_cubic(((tl - 0.45) / 0.9).max(0.0));
    if lw > 1.0 {
        c.glow(cx, 586.0, lw * 0.35, A1, 0.12 * out);
        c.add_rect(cx - lw * 0.5, 584.5, lw, 1.6, A1, 0.85 * out);
        c.add_rect(cx - lw * 0.5, 584.0, lw, 0.7, lerp3(A1, [1.0, 1.0, 1.0], 0.5), 0.40 * out);
    }
    let a_sub = smoothstep(0.75, 1.45, tl) * out;
    c.text(cx, 636.0, 18.0, &pre.f_medium, "REVERSIBLE 3D ACOUSTIC + ELASTIC FRONTIER", 4.0, [0.80, 0.90, 1.0], 0.92 * a_sub, Align::Center);
    let a_small = smoothstep(1.15, 1.85, tl) * out;
    c.text(cx, 676.0, 11.0, &pre.f_mono, "PURE COYOTE-APPLE / RUST / BARE APPLE NEURAL ENGINE", 2.0, MUTED, 0.88 * a_small, Align::Center);
    c.text(cx, 424.0, 10.5, &pre.f_mono, "PROOF FILM", 5.0, A1, 0.80 * p * out, Align::Center);
    let bw = 520.0;
    let by0 = 470.0;
    let by1 = 704.0;
    let a_tick = smoothstep(0.4, 1.0, tl) * out;
    for &(bx, by, sx, sy) in &[
        (cx - bw, by0, 1.0f32, 1.0f32),
        (cx + bw, by0, -1.0, 1.0),
        (cx - bw, by1, 1.0, -1.0),
        (cx + bw, by1, -1.0, -1.0),
    ] {
        let xs = if sx > 0.0 { bx } else { bx - 18.0 };
        let ys = if sy > 0.0 { by } else { by - 18.0 };
        c.add_rect(xs, by, 18.0, 1.0, A1, 0.55 * a_tick);
        c.add_rect(bx, ys, 1.0, 18.0, A1, 0.55 * a_tick);
    }
}

fn draw_outro(c: &mut Canvas, pre: &Pre, tl: f32) {
    let p = ease_out_cubic((tl / 0.85).max(0.0));
    let cx = 960.0;
    c.glow(cx, 300.0, 460.0, A1, 0.10 * p);
    c.text(cx, 312.0, 42.0, &pre.f_display, "PROVEN ON BARE METAL", 3.0, WHITE, 0.97 * p, Align::Center);
    c.text(cx, 350.0, 11.5, &pre.f_medium, "SONAR-REV / REVERSIBLE 3D ACOUSTIC + ELASTIC WAVEFIELD / FWI + RTM", 2.2, MUTED, 0.90 * smoothstep(0.2, 0.9, tl), Align::Center);
    let cards: [(&str, &str, Col); 6] = [
        ("MAX|DELTA|", "0.000000", A4),
        ("LANDAUER COST", "0.000E0 J", A3),
        ("REVCHECK DELTA", "0", A1),
        ("WAVE LANES", "259 PACKED", A1),
        ("BASE ANE TICK", "p50 90.3 US", A3),
        ("VERILOG == VM == ANE", "BIT-EXACT", A2),
    ];
    let cw = 566.0f32;
    let ch = 126.0f32;
    let gx = 28.0f32;
    let gy = 24.0f32;
    let total_w = cw * 2.0 + gx;
    let x0 = (LW - total_w) * 0.5;
    let y0 = 404.0f32;
    for (i, &(label, value, accent)) in cards.iter().enumerate() {
        let col_i = i % 2;
        let row_i = i / 2;
        let rp = ease_out_cubic(((tl - 0.15 - i as f32 * 0.11) / 0.45).max(0.0));
        if rp <= 0.001 {
            continue;
        }
        let slide = (1.0 - rp) * 16.0;
        let x = x0 + col_i as f32 * (cw + gx);
        let y = y0 + row_i as f32 * (ch + gy) + slide;
        c.rrect(x, y, cw, ch, 14.0, [0.016, 0.030, 0.052], 0.78 * rp);
        c.rrect_topglow(x, y, cw, ch, 14.0, accent, 0.14 * rp);
        c.rrect_stroke(x, y, cw, ch, 14.0, 1.0, accent, 0.50 * rp);
        c.add_rect(x + 26.0, y + 26.0, 3.0, 16.0, accent, 0.95 * rp);
        c.text(x + 40.0, y + 39.0, 10.5, &pre.f_mono, label, 1.6, MUTED, 0.92 * rp, Align::Left);
        c.text(x + 28.0, y + 98.0, 34.0, &pre.f_display, value, 1.0, lerp3(accent, WHITE, 0.25), 0.97 * rp, Align::Left);
    }
    let pa = smoothstep(1.1, 1.7, tl);
    if pa > 0.01 {
        c.glow(cx, 878.0, 300.0, A1, 0.10 * pa);
        c.text(cx, 882.0, 14.0, &pre.f_mono, "github.com/savageAZfck/sonar-rev", 1.2, A1, 0.94 * pa, Align::Center);
    }
}

// ------------------------------------------------------------ chrome

fn draw_chrome(c: &mut Canvas, pre: &Pre, t: f32, accent: Col) {
    c.glow(70.0, 40.0, 12.0, accent, 0.55);
    c.rrect(64.0, 34.0, 10.0, 10.0, 2.5, accent, 0.95);
    c.text(86.0, 47.0, 17.0, &pre.f_display, "SONAR-REV", 1.6, WHITE, 0.95, Align::Left);
    let xw = 86.0 + pre.f_display.width(17.0, "SONAR-REV", 1.6) + 18.0;
    c.add_rect(xw, 31.0, 1.0, 18.0, [0.30, 0.42, 0.54], 0.65);
    c.text(xw + 18.0, 46.0, 10.5, &pre.f_medium, "REVERSIBLE 3D ACOUSTIC + ELASTIC WAVEFIELD / FWI + RTM", 1.3, MUTED, 0.90, Align::Left);
    let secs = t.max(0.0) as u32;
    let cs = ((t.max(0.0) - secs as f32) * 100.0) as u32;
    let tc = format!("00:{:02}.{:02}", secs, cs.min(99));
    c.text(1856.0, 46.0, 11.0, &pre.f_mono, &tc, 1.0, [0.72, 0.86, 0.96], 0.90, Align::Right);
    let tw = pre.f_mono.width(11.0, &tc, 1.0);
    c.text(1856.0 - tw - 22.0, 46.0, 10.0, &pre.f_mono, "4K / 60 FPS", 1.0, DIM, 0.9, Align::Right);
    c.add_rect(64.0, 66.0, 1792.0, 0.8, [0.24, 0.36, 0.48], 0.55);

    let bounds = [(T_S1, T_S2), (T_S2, T_S3), (T_S3, T_S4), (T_S4, T_OUTRO)];
    let labels = [
        "01  REVERSIBLE WAVE",
        "02  RTM ABERRATION",
        "03  FWI REVTRAIN",
        "04  EXACT REWIND",
    ];
    let seg_w = 436.0f32;
    let gap = 16.0f32;
    let y = 1024.0f32;
    for i in 0..4 {
        let sx = 64.0 + i as f32 * (seg_w + gap);
        let (t0, t1) = bounds[i];
        let active = t >= t0 && t < t1;
        let done = t >= t1;
        let col = if active { accent } else if done { lerp3(accent, MUTED, 0.55) } else { [0.20, 0.30, 0.40] };
        c.rrect(sx, y, seg_w, 3.0, 1.5, col, if active { 0.95 } else { 0.55 });
        if active {
            let f = clamp01((t - t0) / (t1 - t0));
            let w = (seg_w * f).max(3.0);
            c.glow(sx + w, y + 1.5, 14.0, accent, 0.65);
            c.rrect(sx, y, w, 3.0, 1.5, accent, 1.0);
            c.rrect(sx + w - 2.0, y - 4.5, 4.0, 3.0, 1.0, [1.0, 1.0, 1.0], 0.90);
        }
        let lc = if active { accent } else if done { [0.56, 0.68, 0.80] } else { [0.34, 0.44, 0.55] };
        c.text(sx + 1.0, 1052.0, 9.5, &pre.f_medium, labels[i], 1.4, lc, if active { 0.96 } else { 0.85 }, Align::Left);
    }
    let rt = "PROOF FILM / 40 SEC";
    c.text(1856.0, 1052.0, 9.0, &pre.f_mono, rt, 1.2, DIM, 0.85, Align::Right);
}

// ------------------------------------------------------------ dispatch

pub fn render_frame(c: &mut Canvas, pre: &Pre, sp: &SonarPre, t: f32) {
    draw_stars(c, pre, t);
    if t < T_S1 {
        draw_intro(c, pre, t);
        return;
    }
    if t < T_OUTRO {
        let (scene, tl) = if t < T_S2 {
            (1usize, t - T_S1)
        } else if t < T_S3 {
            (2usize, t - T_S2)
        } else if t < T_S4 {
            (3usize, t - T_S3)
        } else {
            (4usize, t - T_S4)
        };
        let accent = match scene {
            1 => A1,
            2 => A2,
            3 => A3,
            _ => {
                if tl >= 7.2 {
                    A3
                } else if tl >= 3.6 {
                    A2
                } else {
                    A4
                }
            }
        };
        match scene {
            1 => draw_scene1(c, pre, sp, tl),
            2 => draw_scene2(c, pre, sp, tl),
            3 => draw_scene3(c, pre, sp, tl),
            _ => draw_scene4(c, pre, sp, tl),
        }
        draw_chrome(c, pre, t, accent);
    } else {
        draw_outro(c, pre, t - T_OUTRO);
    }
}
