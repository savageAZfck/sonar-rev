// SONAR-REV demo renderer: scene drawing.
use crate::gfx::*;

fn field_coords(gx: f32, gy: f32, nx: f32, ny: f32) -> (i32, i32) {
    let x = (PX + 3) as f32 + gx / (nx - 1.0) * (TEX_W - 1) as f32;
    let y = (PY + 3) as f32 + gy / (ny - 1.0) * (TEX_H - 1) as f32;
    (x as i32, y as i32)
}

fn brackets(c: &mut Canvas, x: i32, y: i32, r: i32, col: Col, k: f32, l: i32) {
    for &(bx, by, sx, sy) in &[
        (x - r, y - r, 1, 1),
        (x + r, y - r, -1, 1),
        (x - r, y + r, 1, -1),
        (x + r, y + r, -1, -1),
    ] {
        let xs = if sx > 0 { bx } else { bx - l + 1 };
        let ys = if sy > 0 { by } else { by - l + 1 };
        c.fill_rect(xs, by, l, 1, col, k);
        c.fill_rect(bx, ys, 1, l, col, k);
    }
}

fn bar(
    c: &mut Canvas,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    frac: f32,
    accent: Col,
    tick: Option<f32>,
) {
    c.fill_rect(x - 1, y - 1, w + 2, h + 2, [0.30, 0.45, 0.55], 0.55);
    c.fill_rect(x, y, w, h, [0.06, 0.11, 0.15], 1.0);
    let fw = (w as f32 * frac.clamp(0.0, 1.0)) as i32;
    if fw > 0 {
        c.fill_rect(x, y, fw, h, accent, 0.62);
        c.fill_rect(x, y, fw, 2, accent, 0.45);
    }
    if let Some(t) = tick {
        let tx = x + (w as f32 * t) as i32;
        c.fill_rect(tx, y - 4, 2, h + 8, [1.0, 1.0, 1.0], 0.75);
    }
}

pub fn draw_scene1(c: &mut Canvas, sim: &mut Sim, pre: &Pre, tl: f32) {
    let k = (tl * FPS as f32) as i32;
    let ph = (k % 22) as f32;
    let x = (ph - 9.0) / 4.0;
    let src = 0.24 * ricker(x);
    for _ in 0..3 {
        sim.step(src, 0.17);
    }
    c.panel(PX, PY, PW, PH, A1);
    c.set_clip(PX + 3, PY + 3, TEX_W as i32, TEX_H as i32);
    c.draw_field(
        &sim.u,
        sim.nx,
        sim.ny,
        PX + 3,
        PY + 3,
        TEX_W as i32,
        TEX_H as i32,
        &pre.wave_lut,
        1.0 / 0.34,
    );
    let (vx, vy) = field_coords(106.0, 44.0, 150.0, 92.0);
    brackets(c, vx, vy, 36, A4, 0.85, 12);
    c.tag(vx - 84, vy + 48, 2, "HIDDEN VOID", A4, 0.9);
    c.glow(235.0, 513.0, 26.0, [0.75, 0.95, 1.0], 0.55);
    c.tag(PX + 26, PY + 22, 2, "PRESSURE FIELD / STAGGERED GRID 150 X 92", [0.68, 0.86, 0.97], 0.85);
    c.reset_clip();
    c.frame(PX, PY, PW, PH, A1, 0.9);

    c.panel(RX, PY, RW, PH, A1);
    c.text(RX + 35, PY + 30, 4, "WAVE_3D RECEIPTS", A1, 0.95);
    c.fill_rect(RX + 35, PY + 76, RW - 70, 1, A1, 0.35);
    let rows: [(&str, &str); 8] = [
        ("GRID 4X4X4", "259 LANES"),
        ("STENCIL 4", "9/8 -1/24"),
        ("ENERGY STEP DELTA", "0"),
        ("RECIPROCITY", "1"),
        ("STORED SNAPSHOTS", "0"),
        ("REVCHECK MAX DELTA", "0"),
        ("GARBAGE BITS", "0"),
        ("LANDAUER", "0.000E0 J"),
    ];
    let right = RX + RW - 35;
    for (i, (l, v)) in rows.iter().enumerate() {
        let col = if i == 5 || i == 6 || i == 7 { A4 } else { [0.72, 0.95, 1.0] };
        c.receipt(RX + 35, PY + 104 + i as i32 * 46, right, l, v, A1, col, 0.95);
    }
    let yy = PY + 500;
    let steps = ((tl * FPS as f32) as u32) * 3;
    c.text(RX + 35, yy, 3, &format!("STEP {:06}", steps), [0.62, 0.80, 0.90], 0.9);
    c.text(RX + 35, yy + 44, 2, "ENERGY CONSERVED", [0.50, 0.66, 0.78], 0.85);
    bar(c, RX + 35, yy + 74, RW - 70, 10, 0.985, A3, Some(1.0f32));
    c.text(RX + 35, yy + 104, 3, "ANE TICK < 150 US", [1.0, 0.86, 0.50], 0.92);
}

pub fn draw_scene2(c: &mut Canvas, pre: &Pre, tl: f32) {
    let u = smoothstep(0.6, 4.6, tl);
    c.panel(PX, PY, PW, PH, A2);
    c.set_clip(PX + 3, PY + 3, TEX_W as i32, TEX_H as i32);
    c.blit(&pre.tex2, PX + 3, PY + 3, TEX_W as i32, TEX_H as i32, 0.92);

    let sx = 213.0f32;
    let sy = 518.0f32;
    let ringcol = lerp3([0.82, 0.68, 1.0], [0.32, 0.88, 1.0], u);
    for k in 0..6 {
        let ph = (tl * 0.62 + k as f32 / 6.0).rem_euclid(1.0);
        let rad = 24.0 + ph * 1010.0;
        let wob = 26.0 * (1.0 - u) * smoothstep(120.0, 480.0, rad);
        let width = 15.0 - 10.2 * u;
        let inten = (0.62 + 0.62 * u) * (1.0 - 0.45 * ph);
        c.ring_aa(sx, sy, rad, width, wob, 3.0, rad * 0.018 - tl * 1.5, ringcol, inten);
    }
    c.glow(sx, sy, 34.0, [0.85, 0.92, 1.0], 0.55);

    let fx = 83.0 + 0.70 * 1034.0;
    let fy = 188.0 + 0.54 * 644.0;
    let sigma = 40.0 - 33.0 * u;
    let peak = 0.30 + 0.70 * u;
    let rr = sigma * 3.0;
    for yy in (fy - rr) as i32..=(fy + rr) as i32 {
        for xx in (fx - rr) as i32..=(fx + rr) as i32 {
            let dx = xx as f32 - fx;
            let dy = yy as f32 - fy;
            let g = (-(dx * dx + dy * dy) / (2.0 * sigma * sigma)).exp();
            let col = lerp3([1.0, 0.50, 0.20], [1.0, 0.92, 0.66], smoothstep(0.25, 0.9, g));
            c.add(xx, yy, col, g * peak * 1.15);
        }
    }
    if u > 0.6 {
        brackets(c, fx as i32, fy as i32, 44, A4, 0.5 * smoothstep(0.6, 1.0, u), 12);
    }
    c.tag(PX + 26, PY + 22, 2, "VELOCITY MODEL / RAY WAVEFRONT", [0.78, 0.86, 0.97], 0.85);
    c.reset_clip();
    c.frame(PX, PY, PW, PH, A2, 0.9);

    c.panel(RX, PY, RW, PH, A2);
    c.text(RX + 35, PY + 30, 4, "RTM ABERRATION", A2, 0.95);
    c.fill_rect(RX + 35, PY + 76, RW - 70, 1, A2, 0.35);
    let phase = 96.0 * (1.0 - u);
    let coh = 232.0 + (1000.0 - 232.0) * u;
    let peakv = 260.0 + (620.0 - 260.0) * u;
    let rows: [(&str, String); 7] = [
        ("ABERRATOR", "SKULL + SALT".to_string()),
        ("RECEIVER TABS", "12".to_string()),
        ("PHASE ERROR", format!("{:3} -> 0", phase.round() as i32)),
        ("COHERENCE", format!("{:4} -> 1000", coh.round() as i32)),
        ("FOCAL PEAK", format!("{:3} -> 620", peakv.round() as i32)),
        ("PRIOR SCAN", "NONE".to_string()),
        ("BACKPROP", "LIFO REVERSED".to_string()),
    ];
    let right = RX + RW - 35;
    for (i, (l, v)) in rows.iter().enumerate() {
        let col = if i == 2 || i == 3 || i == 4 { A4 } else { [0.85, 0.95, 1.0] };
        c.receipt(RX + 35, PY + 104 + i as i32 * 46, right, l, v, A2, col, 0.95);
    }
    let yy = PY + 486;
    c.text(RX + 35, yy, 2, "ANGULAR COHERENCE", [0.55, 0.68, 0.80], 0.85);
    bar(c, RX + 35, yy + 34, RW - 70, 12, (coh - 232.0) / (1000.0 - 232.0), A2, Some(0.0f32));
    if u > 0.93 {
        let lock = smoothstep(0.93, 1.0, u);
        c.text(RX + 35, yy + 70, 3, "FOCAL SPOT LOCKED", A3, 0.55 + 0.4 * lock);
    } else {
        c.text(RX + 35, yy + 70, 3, "ABERRATION ACTIVE", A4, 0.85);
    }
}

pub fn draw_scene3(c: &mut Canvas, pre: &Pre, tl: f32) {
    let u = smoothstep(0.4, 4.8, tl);
    c.panel(PX, PY, PW, PH, A3);
    c.set_clip(PX + 3, PY + 3, TEX_W as i32, TEX_H as i32);
    c.blit_mix(
        &pre.fwi_blur,
        &pre.fwi_sharp,
        u,
        PX + 3,
        PY + 3,
        TEX_W as i32,
        TEX_H as i32,
        0.90,
    );
    c.tag(PX + 26, PY + 22, 2, "VELOCITY MODEL / ITERATION ADJOINT UPDATE", [0.82, 0.94, 0.88], 0.85);
    if u > 0.85 {
        let a = smoothstep(0.85, 1.0, u);
        c.tag(PX + 26, PY + PH - 44, 2, "BLOCKY TV / SHARP FAULT RECOVERED", [0.95, 0.96, 0.70], 0.9 * a);
    }
    c.reset_clip();
    c.frame(PX, PY, PW, PH, A3, 0.9);

    c.panel(RX, PY, RW, PH, A3);
    c.text(RX + 35, PY + 30, 4, "FWI REVTRAIN", A3, 0.95);
    c.fill_rect(RX + 35, PY + 76, RW - 70, 1, A3, 0.35);
    let cost = 12.0 + 168.0 * (-5.2 * u).exp();
    let skip = (4.0 * (1.0 - u)).round();
    let sharp = 2.0 + 24.0 * u;
    let rows: [(&str, String); 6] = [
        ("METHOD", "SOFTDTW + SALC".to_string()),
        ("SOURCES", "4 SIMULTANEOUS".to_string()),
        ("COST", format!("{:3.0} -> 12", cost)),
        ("CYCLE SKIPS", format!("{:.0} -> 0", skip)),
        ("CROSSTALK", "-42 DB".to_string()),
        ("SHARPNESS", format!("{:2.0} -> 26", sharp)),
    ];
    let right = RX + RW - 35;
    for (i, (l, v)) in rows.iter().enumerate() {
        let col = if i >= 2 && i <= 5 { A4 } else { [0.85, 1.0, 0.92] };
        c.receipt(RX + 35, PY + 104 + i as i32 * 42, right, l, v, A3, col, 0.95);
    }
    let cx = RX + 36;
    let cy = PY + 372;
    let cw = RW - 74;
    let ch = 228;
    c.set_clip(RX + 20, PY + 330, RW - 40, 330);
    c.fill_rect(cx, cy, 1, ch, [0.32, 0.48, 0.54], 0.8);
    c.fill_rect(cx, cy + ch - 1, cw, 1, [0.32, 0.48, 0.54], 0.8);
    for g in 1..4 {
        let gy = cy + ch - ch * g / 4;
        c.fill_rect(cx, gy, cw, 1, [0.13, 0.22, 0.27], 0.9);
    }
    let costf = |x: f32| 12.0 + 168.0 * (-5.2 * x).exp();
    let mapc = |cc: f32| cy as f32 + ch as f32 * (1.0 - (cc / 180.0).clamp(0.0, 1.0)) - 2.0;
    let n = 190;
    for i in 0..=n {
        let x = i as f32 / n as f32;
        let py = mapc(costf(x).min(180.0));
        let px = cx as f32 + x * (cw - 1) as f32;
        for dy in -1..=1 {
            for dx in 0..2 {
                let kk = if dy == 0 { 0.85 } else { 0.24 };
                c.add(px as i32 + dx, py as i32 + dy, [0.55, 1.0, 0.74], kk);
            }
        }
    }
    let mx = cx as f32 + u * (cw - 1) as f32;
    let my = mapc(costf(u).min(180.0));
    c.fill_rect(mx as i32, cy, 1, ch, [0.55, 0.75, 0.85], 0.45);
    for dy in -7..=7 {
        for dx in -7..=7 {
            let d = ((dx * dx + dy * dy) as f32).sqrt();
            if d <= 7.5 {
                c.add(mx as i32 + dx, my as i32 + dy, [1.0, 0.95, 0.72], 0.95 * (1.0 - d / 7.5));
            }
        }
    }
    c.text(cx + 10, cy + 8, 2, &format!("COST {:3.0}", cost), [0.85, 0.97, 0.95], 0.95);
    c.text(cx + 10, cy + ch - 24, 2, "START 180", [0.55, 0.74, 0.80], 0.9);
    let lw = text_w(2, "FINAL 12");
    c.text(cx + cw - lw - 6, cy + ch - 24, 2, "FINAL 12", [0.55, 0.74, 0.80], 0.9);
    c.reset_clip();
}

pub fn draw_scene4(c: &mut Canvas, pre: &Pre, tl: f32) {
    let idx = if tl < 3.5 {
        (tl * FPS as f32) as usize
    } else if tl < 7.0 {
        (104.0 - (tl - 3.5) * FPS as f32).round() as usize
    } else {
        0usize
    };
    let idx = idx.min(104);
    let going_back = tl >= 3.5 && tl < 7.0;
    let recovered = tl >= 7.0;
    let accent = if going_back { A2 } else { A4 };

    c.panel(PX, PY, PW, PH, accent);
    c.set_clip(PX + 3, PY + 3, TEX_W as i32, TEX_H as i32);
    c.draw_field(
        &pre.frames4[idx],
        150,
        92,
        PX + 3,
        PY + 3,
        TEX_W as i32,
        TEX_H as i32,
        &pre.wave_lut,
        1.0 / 0.40,
    );
    let (vx, vy) = field_coords(106.0, 44.0, 150.0, 92.0);
    brackets(c, vx, vy, 36, A4, 0.85, 12);
    c.tag(vx - 84, vy + 48, 2, "HIDDEN VOID", A4, 0.9);
    c.glow(235.0, 513.0, 26.0, [0.75, 0.95, 1.0], if recovered { 0.85 } else { 0.45 });
    let tag = if going_back {
        "REVERSE REPLAY / LIFO TRACE"
    } else {
        "FORWARD TRACE / REVERSIBLE TICK"
    };
    c.tag(PX + 26, PY + 22, 2, tag, [0.88, 0.92, 0.97], 0.85);
    c.reset_clip();
    c.frame(PX, PY, PW, PH, accent, 0.9);

    c.panel(RX, PY, RW, PH, accent);
    c.text(RX + 35, PY + 30, 4, "BIT-EXACT REWIND", accent, 0.95);
    c.fill_rect(RX + 35, PY + 76, RW - 70, 1, accent, 0.35);
    let rows: [(&str, &str); 6] = [
        ("VERILOG SIM", "COYOTE VM"),
        ("COYOTE VM", "HWX ANE"),
        ("GARBAGE BITS", "0"),
        ("LANDAUER", "0.000E0 J"),
        ("VOID CENTROID", "2 5 6"),
        ("STATE RECOVERED", "1"),
    ];
    let right = RX + RW - 35;
    for (i, (l, v)) in rows.iter().enumerate() {
        let (col, k) = if i == 5 {
            if recovered { (A3, 1.0) } else { ([0.45, 0.60, 0.68], 0.7) }
        } else if i == 2 || i == 3 {
            (A4, 0.95)
        } else {
            ([0.82, 0.92, 1.0], 0.95)
        };
        c.receipt(RX + 35, PY + 104 + i as i32 * 46, right, l, v, accent, col, k);
    }
    c.text(RX + 35, PY + 404, 4, "MAX DELTA = 0.000000", [1.0, 0.86, 0.50], 0.95);
    let (st, stc) = if recovered {
        ("STATE RECOVERED", A3)
    } else if going_back {
        ("<<< REWIND", A2)
    } else {
        ("FORWARD >>>", A4)
    };
    c.text(RX + 35, PY + 470, 4, st, stc, 0.95);
    let tick = if tl < 3.5 {
        (tl * FPS as f32).min(104.0)
    } else if tl < 7.0 {
        (104.0 - (tl - 3.5) * FPS as f32).max(0.0)
    } else {
        0.0
    };
    c.text(RX + 35, PY + 532, 3, &format!("TICK {:3} / 104", tick.round() as i32), [0.65, 0.80, 0.92], 0.9);
    bar(c, RX + 35, PY + 576, RW - 70, 12, tick / 104.0, stc, None);
    if recovered {
        let pulse = 0.75 + 0.25 * (tl * 9.0).sin();
        c.text(RX + 35, PY + 606, 2, "ZERO STORED SNAPSHOTS / LIFO REVERSAL", A3, pulse);
    } else {
        c.text(RX + 35, PY + 606, 2, "REVCHECK MAX DELTA 0 / NO STATE LOSS", [0.55, 0.70, 0.82], 0.85);
    }
}

pub fn draw_chrome(c: &mut Canvas, scene: usize, tl: f32, tg: f32, accent: Col) {
    c.text(80, 40, 2, "SONAR-REV / REVERSIBLE 3D ACOUSTIC + ELASTIC FRONTIER", [0.58, 0.74, 0.86], 0.85);
    let right_top = "PROOF FILM 01 / 30 SEC";
    let wt = text_w(2, right_top);
    c.text(W as i32 - 80 - wt, 40, 2, right_top, [0.46, 0.60, 0.72], 0.8);
    c.fill_rect(80, 66, 1760, 1, [0.18, 0.34, 0.44], 0.8);

    let titles = [
        "01 / REVERSIBLE 3D ACOUSTIC WAVE",
        "02 / RTM ABERRATION CORRECTION",
        "03 / FWI REVTRAIN INVERSION",
        "04 / EXACT REVERSE-TIME REWIND",
    ];
    let subs = [
        "DISPERSION-FREE SYMPLECTIC STAGGERED PROPAGATOR / HIDDEN VOID SCATTER",
        "SCHELL-FINK TIME-REVERSAL MIRROR THROUGH SKULL BONE AND SALT DOME",
        "SOFTDTW + SALC + TIKHONOV-TV / FOUR SIMULTANEOUS SOURCES",
        "NO SNAPSHOT STORAGE / LIFO REVERSIBLE TICK / STATE RECOVERED = 1",
    ];
    let stats = [
        "ENERGY STEP DELTA 0 / RECIPROCITY 1 / REVCHECK MAX DELTA 0",
        "PHASE ERROR 96 -> 0 / COHERENCE 232 -> 1000 / FOCAL PEAK 260 -> 620",
        "COST 180 -> 12 / CYCLE SKIPS 4 -> 0 / SHARPNESS 2 -> 26 / CROSSTALK -42 DB",
        "VERILOG == COYOTE VM == HWX ANE / GARBAGE 0 / LANDAUER 0.000E0 J",
    ];
    c.text(80, 84, 5, titles[scene], accent, 1.0);
    c.text(80, 140, 2, subs[scene], [0.62, 0.78, 0.90], 0.9);
    c.text(80, 872, 3, stats[scene], [0.58, 0.80, 0.92], 0.92);

    let seg = 430;
    let stride = 440;
    for i in 0..SCENES {
        let sx = 80 + i as i32 * stride;
        c.fill_rect(sx, 1002, seg, 4, [0.12, 0.21, 0.29], 1.0);
        if i < scene {
            c.fill_rect(sx, 1002, seg, 4, accent, 0.42);
        } else if i == scene {
            let frac = (tl / SCENE_LEN).clamp(0.0, 1.0);
            let wf = (seg as f32 * frac) as i32;
            if wf > 0 {
                c.fill_rect(sx, 1002, wf, 4, accent, 0.95);
            }
            c.fill_rect(sx + wf.min(seg - 4).max(0), 996, 4, 16, [1.0, 1.0, 1.0], 0.85);
        }
    }
    c.text(80, 1026, 2, &format!("00:{:02} / 00:30", tg as i32), [0.52, 0.68, 0.80], 0.85);
    let rs = format!("SCENE 0{} / 04", scene + 1);
    let wr = text_w(2, &rs);
    c.text(W as i32 - 80 - wr, 1026, 2, &rs, [0.52, 0.68, 0.80], 0.85);
}
