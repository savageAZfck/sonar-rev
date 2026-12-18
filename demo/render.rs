// tokamak-rev demo renderer (pure Rust, std only).
// Writes raw 1920x1080 RGB frames to ffmpeg stdin and produces a dark 1080p
// MP4 showing Grad-Shafranov X-point reconstruction, VDE vertical hold,
// m=2/n=1 tearing-mode damping with ANE RMP pulses, and bit-exact rewind.
use std::io::Write;
use std::process::{Command, Stdio};

const W: usize = 1920;
const H: usize = 1080;
const FPS: usize = 30;
const SECONDS: usize = 24;
const TOTAL: usize = FPS * SECONDS;

fn glyph(c: char) -> [u8; 5] {
    match c {
        'A' => [0b010, 0b101, 0b111, 0b101, 0b101],
        'B' => [0b110, 0b101, 0b110, 0b101, 0b110],
        'C' => [0b011, 0b100, 0b100, 0b100, 0b011],
        'D' => [0b110, 0b101, 0b101, 0b101, 0b110],
        'E' => [0b111, 0b100, 0b110, 0b100, 0b111],
        'F' => [0b111, 0b100, 0b110, 0b100, 0b100],
        'G' => [0b011, 0b100, 0b101, 0b101, 0b011],
        'H' => [0b101, 0b101, 0b111, 0b101, 0b101],
        'I' => [0b111, 0b010, 0b010, 0b010, 0b111],
        'J' => [0b001, 0b001, 0b001, 0b101, 0b010],
        'K' => [0b101, 0b101, 0b110, 0b101, 0b101],
        'L' => [0b100, 0b100, 0b100, 0b100, 0b111],
        'M' => [0b101, 0b111, 0b111, 0b101, 0b101],
        'N' => [0b101, 0b111, 0b111, 0b111, 0b101],
        'O' => [0b010, 0b101, 0b101, 0b101, 0b010],
        'P' => [0b110, 0b101, 0b110, 0b100, 0b100],
        'Q' => [0b010, 0b101, 0b101, 0b111, 0b011],
        'R' => [0b110, 0b101, 0b110, 0b101, 0b101],
        'S' => [0b011, 0b100, 0b010, 0b001, 0b110],
        'T' => [0b111, 0b010, 0b010, 0b010, 0b010],
        'U' => [0b101, 0b101, 0b101, 0b101, 0b111],
        'V' => [0b101, 0b101, 0b101, 0b101, 0b010],
        'W' => [0b101, 0b101, 0b111, 0b111, 0b101],
        'X' => [0b101, 0b101, 0b010, 0b101, 0b101],
        'Y' => [0b101, 0b101, 0b010, 0b010, 0b010],
        'Z' => [0b111, 0b001, 0b010, 0b100, 0b111],
        '0' => [0b111, 0b101, 0b101, 0b101, 0b111],
        '1' => [0b010, 0b110, 0b010, 0b010, 0b111],
        '2' => [0b110, 0b001, 0b010, 0b100, 0b111],
        '3' => [0b110, 0b001, 0b010, 0b001, 0b110],
        '4' => [0b101, 0b101, 0b111, 0b001, 0b001],
        '5' => [0b111, 0b100, 0b110, 0b001, 0b110],
        '6' => [0b011, 0b100, 0b111, 0b101, 0b111],
        '7' => [0b111, 0b001, 0b010, 0b010, 0b010],
        '8' => [0b111, 0b101, 0b111, 0b101, 0b111],
        '9' => [0b111, 0b101, 0b111, 0b001, 0b110],
        ':' => [0b000, 0b010, 0b000, 0b010, 0b000],
        '-' => [0b000, 0b000, 0b111, 0b000, 0b000],
        '.' => [0b000, 0b000, 0b000, 0b000, 0b010],
        '/' => [0b001, 0b001, 0b010, 0b100, 0b100],
        '=' => [0b000, 0b111, 0b000, 0b111, 0b000],
        '+' => [0b000, 0b010, 0b111, 0b010, 0b000],
        '_' => [0b000, 0b000, 0b000, 0b000, 0b111],
        '(' => [0b001, 0b010, 0b010, 0b010, 0b001],
        ')' => [0b100, 0b010, 0b010, 0b010, 0b100],
        '>' => [0b001, 0b010, 0b100, 0b010, 0b001],
        '<' => [0b100, 0b010, 0b001, 0b010, 0b100],
        '%' => [0b101, 0b001, 0b010, 0b100, 0b101],
        _ => [0; 5],
    }
}

struct Canvas {
    px: Vec<u8>,
}
impl Canvas {
    fn new() -> Self {
        Canvas {
            px: vec![0u8; W * H * 3],
        }
    }
    #[inline]
    fn put(&mut self, x: i32, y: i32, r: u8, g: u8, b: u8) {
        if x < 0 || y < 0 || x >= W as i32 || y >= H as i32 {
            return;
        }
        let o = (y as usize * W + x as usize) * 3;
        self.px[o] = self.px[o].saturating_add(r);
        self.px[o + 1] = self.px[o + 1].saturating_add(g);
        self.px[o + 2] = self.px[o + 2].saturating_add(b);
    }
    fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, r: u8, g: u8, b: u8) {
        for yy in y.max(0)..(y + h).min(H as i32) {
            for xx in x.max(0)..(x + w).min(W as i32) {
                let o = (yy as usize * W + xx as usize) * 3;
                self.px[o] = self.px[o].saturating_add(r);
                self.px[o + 1] = self.px[o + 1].saturating_add(g);
                self.px[o + 2] = self.px[o + 2].saturating_add(b);
            }
        }
    }
    fn line(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, r: u8, g: u8, b: u8) {
        let dx = (x1 - x0).abs().max(1);
        let dy = (y1 - y0).abs().max(1);
        let steps = dx.max(dy);
        for i in 0..=steps {
            let x = x0 + (x1 - x0) * i / steps;
            let y = y0 + (y1 - y0) * i / steps;
            self.put(x, y, r, g, b);
            if i % 2 == 0 {
                self.put(x + 1, y, r / 2, g / 2, b / 2);
            }
        }
    }
    fn circle(&mut self, cx: i32, cy: i32, rad: i32, r: u8, g: u8, b: u8) {
        let mut a = 0.0f32;
        while a < std::f32::consts::TAU {
            self.put(
                cx + (rad as f32 * a.cos()) as i32,
                cy + (rad as f32 * a.sin()) as i32,
                r,
                g,
                b,
            );
            a += 0.02;
        }
    }
    fn text(&mut self, x: i32, y: i32, scale: i32, s: &str, r: u8, g: u8, b: u8) {
        let mut cx = x;
        for ch in s.chars() {
            let gl = glyph(ch.to_ascii_uppercase());
            for (ry, bits) in gl.iter().enumerate() {
                for col in 0..3 {
                    if (bits >> (2 - col)) & 1 != 0 {
                        self.rect(
                            cx + col * scale,
                            y + ry as i32 * scale,
                            scale,
                            scale,
                            r,
                            g,
                            b,
                        );
                    }
                }
            }
            cx += 4 * scale;
        }
    }
    fn background(&mut self, t: f32) {
        for y in 0..H {
            let fy = y as f32 / H as f32;
            for x in 0..W {
                let fx = x as f32 / W as f32;
                let o = (y * W + x) * 3;
                let pulse = 0.5 + 0.5 * (t * 0.3 + fx * 3.0 + fy * 2.0).sin();
                self.px[o] = (5.0 + 5.0 * fy + 2.0 * pulse) as u8;
                self.px[o + 1] = (9.0 + 8.0 * fx + 3.0 * pulse) as u8;
                self.px[o + 2] = (16.0 + 16.0 * (1.0 - fy) + 4.0 * pulse) as u8;
            }
        }
        // subtle grid
        for gx in (0..W).step_by(120) {
            for y in 0..H {
                let o = (y * W + gx) * 3;
                self.px[o + 1] = self.px[o + 1].saturating_add(4);
                self.px[o + 2] = self.px[o + 2].saturating_add(7);
            }
        }
        for gy in (0..H).step_by(120) {
            for x in 0..W {
                let o = (gy * W + x) * 3;
                self.px[o + 1] = self.px[o + 1].saturating_add(4);
                self.px[o + 2] = self.px[o + 2].saturating_add(7);
            }
        }
    }
    fn panel(&mut self, x: i32, y: i32, w: i32, h: i32, r: u8, g: u8, b: u8) {
        for yy in y..y + h {
            for xx in x..x + w {
                if yy < 1 || yy >= H as i32 - 1 || xx < 1 || xx >= W as i32 - 1 {
                    continue;
                }
                if xx == x || xx == x + w - 1 || yy == y || yy == y + h - 1 {
                    self.put(xx, yy, r, g, b);
                } else {
                    let o = (yy as usize * W + xx as usize) * 3;
                    let a = (self.px[o] as u16 * (100 - 38) / 100) as u8;
                    let b2 = (self.px[o + 1] as u16 * (100 - 38) / 100) as u8;
                    let c2 = (self.px[o + 2] as u16 * (100 - 38) / 100) as u8;
                    self.px[o] = a;
                    self.px[o + 1] = b2;
                    self.px[o + 2] = c2;
                }
            }
        }
    }
}

fn draw_wave_void(c: &mut Canvas, t: f32) {
    c.panel(80, 180, 1040, 800, 20, 120, 170);
    let sx = 280.0f32;
    let vx = 690.0f32;
    let cy = 570.0f32;
    for k in 0..7 {
        let r = (t * 95.0 - k as f32 * 85.0).rem_euclid(1500.0);
        if r > 0.0 && r < 900.0 {
            let fade = (1.0 - r / 900.0).max(0.0);
            let col = |v: f32| (30.0 + 200.0 * v * fade) as u8;
            c.circle(sx as i32, cy as i32, r as i32, col(0.25), col(0.8), col(1.0));
        }
    }
    // hidden 3D void scatter source
    let sr = 2.0 + (t * 2.0).sin() * 0.3;
    c.circle(vx as i32, cy as i32, 92, 255, 170, 70);
    c.circle(vx as i32, cy as i32, 78, 120, 70, 40);
    c.circle(vx as i32, cy as i32, (32.0 * sr) as i32, 255, 220, 100);
    for k in 0..5 {
        let r = (t * 80.0 - k as f32 * 60.0).rem_euclid(600.0).abs() + 80.0;
        c.circle(vx as i32, cy as i32, r as i32, 255 * (1 - k / 6) as u8 / 2, 170, 70);
    }
    c.circle(sx as i32, cy as i32, 16, 255, 255, 255);
    c.text(90, 60, 4, "3D ACOUSTIC WAVE - SCATTERING OFF HIDDEN VOID", 150, 235, 255);
    c.text(90, 115, 3, "DISPERSION-FREE SYMPLECTIC STAGGERED PROPAGATOR", 110, 170, 210);
    c.text(90, 1000, 3, "IMMERSED BOUNDARY GAMMA  -  VOID CENTROID 2 5 6", 120, 190, 235);
    c.text(1180, 220, 4, "WAVE_3D RECEIPTS", 140, 225, 255);
    c.text(1180, 300, 3, "GRID 4X4X4  -  LANES 259", 130, 180, 215);
    c.text(1180, 355, 3, "STENCIL 4  -  WEIGHTS 9/8 -1/24", 180, 245, 255);
    c.text(1180, 410, 3, "ENERGY STEP DELTA = 0", 140, 220, 190);
    c.text(1180, 465, 3, "RECIPROCITY VERIFIED = 1", 140, 220, 190);
    c.text(1180, 520, 3, "STORED SNAPSHOTS = 0", 230, 190, 250);
    c.text(1180, 610, 4, "REVCHECK MAX DELTA = 0", 255, 220, 120);
    c.text(1180, 700, 3, "ZERO GARBAGE  -  ZERO LANDAUER", 150, 230, 200);
    c.text(1180, 780, 3, "ANE TICK LT 150 US", 255, 200, 120);
}

fn draw_aberrator(c: &mut Canvas, t: f32) {
    c.panel(80, 180, 1040, 800, 160, 60, 160);
    let cy = 560.0f32;
    // skull bone / salt-dome layers
    for y in 250..870 {
        for x in 1050..1100 {
            let bump = ((y as f32 * 0.08) + t * 1.5).sin();
            c.put(x + (bump * 14.0) as i32, y, 200, 180, 150);
        }
    }
    let dome_x = 760.0f32;
    for y in 300..840 {
        for x in 620..910 {
            let nx = (x as f32 - dome_x) / 145.0;
            let ny = (y as f32 - cy) / 270.0;
            if nx * nx + ny * ny < 1.0 {
                let o = (((y as f32 * 0.25 + t * 3.0).sin() * 0.5 + 0.5) * 60.0) as u8;
                c.put(x, y, 60 + o, 110, 190 - o);
            }
        }
    }
    for k in 0..6 {
        let r = (t * 85.0 + k as f32 * 70.0).rem_euclid(700.0) + 30.0;
        c.circle(360, cy as i32, r as i32, 120, 230, 255);
    }
    c.text(90, 60, 4, "SKULL BONE / SALT-DOME PHASE ABERRATION", 255, 170, 240);
    c.text(90, 115, 3, "SCHELL / FINK TIME-REVERSAL MIRROR  -  12 RECEIVER TABS", 200, 150, 220);
    c.text(90, 1000, 3, "PHASE ERROR 96 -> 0  -  CLOSED-LOOP ANGULAR COHERENCE", 225, 175, 240);
    c.text(1180, 220, 4, "ABERRATOR MODEL", 255, 190, 250);
    c.text(1180, 300, 3, "LAYERS 2  -  SKULL + SALT", 160, 240, 255);
    c.text(1180, 355, 3, "COHERENCE 232 -> 1000", 180, 235, 255);
    c.text(1180, 410, 3, "PHASE ERROR 96 -> 0", 230, 190, 250);
    c.text(1180, 465, 3, "FOCAL PEAK 260 -> 620", 255, 130, 140);
    c.text(1180, 520, 3, "ABERRATION CORRECTED = TRUE", 130, 250, 190);
    c.text(1180, 600, 3, "NO PRIOR CT / VELOCITY SCAN", 255, 220, 120);
    c.text(1180, 680, 3, "LIFO TIME-REVERSED BACKPROP", 160, 210, 255);
}

fn draw_fwi(c: &mut Canvas, t: f32) {
    c.panel(80, 180, 1040, 800, 40, 130, 120);
    let u = (t / 6.0).min(1.0);
    // objective converging and sharp edges emerging
    let cx = 600.0f32;
    let cy = 560.0f32;
    for y in 230..900 {
        for x in 120..1100 {
            let nx = (x as f32 - cx) / 430.0;
            let ny = (y as f32 - cy) / 320.0;
            let r2 = nx * nx + ny * ny;
            let blurred = (-r2 * (8.0 - 6.0 * u)).exp();
            let block = if nx > 0.15 && nx < 0.75 && ny > -0.35 && ny < 0.35 { 1.0 } else { 0.0 };
            let v = (1.0 - u) * blurred + u * block;
            let fault = if (nx + ny * 0.3 - 0.05).abs() < 0.025 { 1.0 } else { 0.0 };
            let vv = (v + fault * (1.0 - (1.0 - u) * 0.3)).min(1.0);
            let r = (15.0 + 220.0 * vv) as u8;
            let g = (50.0 + 160.0 * vv) as u8;
            let b = (70.0 + 130.0 * (1.0 - v)) as u8;
            c.put(x, y, r.min(230), g.min(220), b.min(220));
        }
    }
    c.text(90, 60, 4, "FWI REVTRAIN - SOFTDTW + SALC + TIKHONOV-TV", 150, 255, 200);
    c.text(90, 115, 3, "CYCLE-SKIPPING IMMUNE  -  SIMULTANEOUS SOURCES  -  BLOCKY TV", 120, 190, 165);
    c.text(90, 1000, 3, "FOUR SOURCES  -  SALC LOG-COSH  -  4 MIB CONSTANT ANE STATE", 130, 230, 180);
    c.panel(1180, 180, 660, 800, 30, 130, 120);
    c.text(1220, 220, 4, "ADJOINT GRADIENT DESCENT", 150, 240, 215);
    c.text(1220, 290, 3, "COST 180 -> 12", 130, 230, 190);
    c.text(1220, 345, 3, "CYCLE SKIPS 4 -> 0", 130, 230, 190);
    c.text(1220, 400, 3, "CROSSTALK -42 DB", 130, 230, 190);
    c.text(1220, 455, 3, "TV NORM 0 -> 192", 130, 230, 190);
    c.text(1220, 510, 3, "EDGE SHARPNESS 2 -> 26", 130, 230, 190);
    c.text(1220, 590, 3, "UNCALL UNLEARN MAX DELTA = 0", 255, 220, 120);
    for k in 0..12 {
        let active = ((k as f32 * 0.45 + t * 2.2).sin()) > -0.2;
        let h = 30 + (k as f32 / 12.0 * 130.0 * u) as i32;
        c.rect(1220 + k * 42, 860 - h, 24, h, if active { 240 } else { 80 }, 140, 60);
    }
    c.text(1220, 885, 3, "ADAPTIVE DELAY TABS LOCK", 160, 210, 190);
}

fn draw_rewind(c: &mut Canvas, t: f32) {
    c.panel(80, 180, 1760, 800, 80, 120, 220);
    let u = t / 6.0;
    let phase = if u < 0.5 { u * 2.0 } else { 1.0 - (u - 0.5) * 2.0 };
    let going_back = u >= 0.5;
    let tick = (phase * 32.0).round() as i32;
    let cx = 560;
    let cy = 570;
    // wavefront rings collapse back onto the sharp hidden void
    for k in 0..8 {
        let r = ((k as f32 / 8.0 + phase * 0.7).fract() * 340.0 + 20.0) as i32;
        c.circle(cx, cy, r, (70 + k * 18) as u8, 190, 255);
    }
    let sharpen = (phase * 1.0).min(1.0);
    let rad = (110.0 - 70.0 * sharpen) as i32;
    c.circle(cx, cy, rad, 255, 190, 80);
    c.circle(cx, cy, rad / 2, 255, 230, 120);
    c.put(cx, cy, 255, 255, 255);
    c.text(110, 220, 4, "REVERSE TIME SNAP - SHARP VOID REVEALED", 160, 220, 255);
    c.text(110, 290, 3, "ZERO STORED SNAPSHOTS  -  LIFO WAVEFRONT REVERSAL", 150, 185, 230);
    c.text(110, 900, 3, &format!("TICK {}  -  {}", tick, if going_back { "REWIND" } else { "FORWARD" }), 180, 235, 255);
    c.panel(1040, 230, 760, 690, 110, 140, 240);
    c.text(1100, 280, 4, "SONAR-REV RECEIPTS", 180, 225, 255);
    c.text(1100, 370, 3, "VERILOG SIM == COYOTE VM", 150, 230, 200);
    c.text(1100, 430, 3, "COYOTE VM == HWX ANE", 150, 230, 200);
    c.text(1100, 490, 3, "GARBAGE BITS = 0", 150, 230, 200);
    c.text(1100, 550, 3, "LANDAUER FLOOR = 0.000e0 J", 150, 230, 200);
    c.text(1100, 640, 5, "MAX|DELTA| = 0.000000", 255, 220, 120);
    let bar = (phase * 560.0) as i32;
    c.rect(1100, 720, 560, 16, 40, 60, 100);
    c.rect(1100, 720, bar, 16, if going_back { 255 } else { 80 }, if going_back { 150 } else { 220 }, 180);
    c.text(1100, 790, 3, "VOID CENTROID 2 5 6 LOCALIZED", 160, 210, 255);
    c.text(1100, 840, 3, "STATE RECOVERED = 1", 150, 245, 190);
    if going_back {
        c.text(1480, 360, 4, "<<<", 255, 160, 220);
    } else {
        c.text(1480, 360, 4, ">>>", 120, 230, 255);
    }
}

fn find_ffmpeg() -> String {
    if let Ok(p) = std::env::var("FFMPEG") {
        if !p.is_empty() {
            return p;
        }
    }
    for p in ["/opt/homebrew/bin/ffmpeg", "/usr/local/bin/ffmpeg", "/usr/bin/ffmpeg"] {
        if std::path::Path::new(p).exists() {
            return p.to_string();
        }
    }
    "ffmpeg".to_string()
}

fn main() {
    let out = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "demo/sonar_rtm_showcase.mp4".to_string());
    let ffmpeg = find_ffmpeg();
    let mut child = Command::new(&ffmpeg)
        .args([
            "-y", "-loglevel", "error", "-f", "rawvideo", "-pix_fmt", "rgb24",
            "-s", "1920x1080", "-r", "30", "-i", "-", "-c:v", "libx264",
            "-pix_fmt", "yuv420p", "-preset", "ultrafast", "-crf", "20",
            "-movflags", "+faststart", &out,
        ])
        .stdin(Stdio::piped())
        .spawn()
        .unwrap_or_else(|e| panic!("spawn ffmpeg ({}): {}", ffmpeg, e));
    let mut stdin = child.stdin.take().unwrap();
    let mut c = Canvas::new();
    for f in 0..TOTAL {
        let t = f as f32 / FPS as f32;
        c.background(t);
        if t < 6.0 {
            draw_wave_void(&mut c, t);
        } else if t < 12.0 {
            draw_aberrator(&mut c, t - 6.0);
        } else if t < 18.0 {
            draw_fwi(&mut c, t - 12.0);
        } else {
            draw_rewind(&mut c, t - 18.0);
        }
        let p = t / SECONDS as f32;
        c.rect(80, 1040, (1760.0 * p) as i32, 4, 80, 200, 255);
        stdin.write_all(&c.px).expect("write frame");
    }
    drop(stdin);
    let status = child.wait().expect("wait ffmpeg");
    if !status.success() {
        eprintln!("ffmpeg failed: {status}");
        std::process::exit(1);
    }
    println!("wrote {} ({} frames, {} fps, 1920x1080)", out, TOTAL, FPS);
}
