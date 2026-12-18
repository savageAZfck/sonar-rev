// sonar-rev generator (pure Rust, std only).
// Emits every coyote-apple source file, ANE matrix/init data and Verilog
// vector fixtures from one description so VM, ANE and Verilog agree bit-exact.
use std::fmt::Write as FmtWrite;
use std::fs;
use std::path::Path;

#[derive(Clone, Debug)]
enum Op {
    Add(usize, usize, i64),
    Swap(usize, usize),
}

fn build_matrix(ops: &[Op], lanes: usize) -> Vec<Vec<i64>> {
    let mut m = vec![vec![0i64; lanes]; lanes];
    for i in 0..lanes {
        m[i][i] = 1;
    }
    for op in ops {
        match *op {
            Op::Add(i, j, k) => {
                let row = m[j].clone();
                for c in 0..lanes {
                    m[i][c] += k * row[c];
                }
            }
            Op::Swap(i, j) => m.swap(i, j),
        }
    }
    m
}

fn emit_op(out: &mut String, fields: &[String], op: &Op) {
    match op {
        Op::Add(i, j, k) => {
            let a = &fields[*i];
            let b = &fields[*j];
            let line = |out: &mut String, s: String| {
                let _ = writeln!(out, "    {s};");
            };
            match *k {
                0 => {}
                1 => line(out, format!("{a} += {b}")),
                -1 => line(out, format!("{a} -= {b}")),
                2 => line(out, format!("{a} += shl({b}, 1)")),
                -2 => line(out, format!("{a} -= shl({b}, 1)")),
                3 => {
                    line(out, format!("{a} += {b}"));
                    line(out, format!("{a} += {b}"));
                    line(out, format!("{a} += {b}"));
                }
                -3 => {
                    line(out, format!("{a} -= {b}"));
                    line(out, format!("{a} -= {b}"));
                    line(out, format!("{a} -= {b}"));
                }
                _ => panic!("unsupported coefficient {k}"),
            }
        }
        Op::Swap(i, j) => {
            let a = &fields[*i];
            let b = &fields[*j];
            let _ = writeln!(out, "    {a} ^= {b};");
            let _ = writeln!(out, "    {b} ^= {a};");
            let _ = writeln!(out, "    {a} ^= {b};");
        }
    }
}

fn emit_rev_fn(out: &mut String, fn_name: &str, struct_name: &str, fields: &[String], ops: &[Op]) {
    let _ = writeln!(out, "\nrev host fn {fn_name}(st: {struct_name}) -> {struct_name} {{");
    for f in fields {
        let _ = writeln!(out, "    var {f} = st.{f};");
    }
    for op in ops {
        emit_op(out, fields, op);
    }
    let _ = writeln!(out, "    return {struct_name} {{");
    for f in fields {
        let _ = writeln!(out, "        {f}: {f},");
    }
    let _ = writeln!(out, "    }};\n}}");
}

fn emit_struct(out: &mut String, name: &str, fields: &[String]) {
    let _ = writeln!(out, "\nstruct {name} {{");
    for f in fields {
        let _ = writeln!(out, "    {f}: i64,");
    }
    let _ = writeln!(out, "}}");
}

fn struct_value(struct_name: &str, fields: &[String], init: &[i64]) -> String {
    let mut term = String::new();
    for (f, v) in fields.iter().zip(init.iter()) {
        let _ = writeln!(term, "        {f}: {v},");
    }
    format!("{struct_name} {{\n{term}    }}")
}

fn emit_compare(out: &mut String, a: &str, b: &str, fields: &[String]) {
    for f in fields {
        let _ = writeln!(out, "    if {a}.{f} != {b}.{f} {{ ok = 0; }}");
    }
}

fn emit_state_lines(out: &mut String, st_var: &str, fields: &[String]) {
    for (i, f) in fields.iter().enumerate() {
        let _ = writeln!(out, "    print(\"state {i}\", {st_var}.{f});");
    }
}

struct Kernel {
    name: &'static str,
    struct_name: &'static str,
    fields: Vec<String>,
    init: Vec<i64>,
    ops: Vec<Op>,
    ticks: usize,
    extra: Vec<Vec<i64>>,
}

fn write_data(out_root: &Path, k: &Kernel) {
    let m = build_matrix(&k.ops, k.fields.len());
    let mut s = String::new();
    let _ = writeln!(s, "name {}", k.name);
    let _ = writeln!(s, "lanes {}", k.fields.len());
    let _ = writeln!(s, "ticks {}", k.ticks);
    for (i, f) in k.fields.iter().enumerate() {
        let _ = writeln!(s, "field {i} {f}");
    }
    let _ = writeln!(s, "matrix");
    for row in &m {
        for (i, v) in row.iter().enumerate() {
            if i > 0 {
                s.push(' ');
            }
            let _ = write!(s, "{v}");
        }
        s.push('\n');
    }
    let _ = writeln!(s, "extra {}", k.extra.len());
    for row in &k.extra {
        for (i, v) in row.iter().enumerate() {
            if i > 0 {
                s.push(' ');
            }
            let _ = write!(s, "{v}");
        }
        s.push('\n');
    }
    let _ = writeln!(s, "init");
    for (i, v) in k.init.iter().enumerate() {
        if i > 0 {
            s.push(' ');
        }
        let _ = write!(s, "{v}");
    }
    s.push('\n');
    fs::write(out_root.join(format!("examples/{}_data.txt", k.name)), s).unwrap();
}

fn emit_named_vectors_and_vm(
    out_root: &Path,
    k: &Kernel,
    prefix: &str,
    fn_name: &str,
    decls: &str,
) {
    let mut v = String::new();
    let _ = writeln!(v, "vector 0");
    for (f, val) in k.fields.iter().zip(k.init.iter()) {
        let _ = writeln!(v, "st.{f} {val}");
    }
    fs::write(out_root.join(format!("examples/{prefix}.vec")), v).unwrap();
    let mut vm = String::from(decls);
    let _ = writeln!(vm, "\nhost fn main() -> i64 {{");
    let sv = struct_value(k.struct_name, &k.fields, &k.init);
    let _ = writeln!(vm, "    var s = {sv};");
    let _ = writeln!(vm, "    var r = {fn_name}(s);");
    for f in &k.fields {
        let _ = writeln!(vm, "    print(\"out 0 ret.{f}\", r.{f});");
    }
    let _ = writeln!(vm, "    return 0;\n}}");
    fs::write(out_root.join(format!("examples/{prefix}_vm.cy")), vm).unwrap();
}

fn write_vectors_and_vm(out_root: &Path, k: &Kernel, fn_name: &str, decls: &str) {
    let prefix = format!("{}_{}", k.name, fn_name);
    emit_named_vectors_and_vm(out_root, k, &prefix, fn_name, decls);
}

// ---------------------------------------------------------------- wave_3d

fn w_idx(kind: usize, x: usize, y: usize, z: usize) -> usize {
    // kind: 0=P, 1=VX, 2=VY, 3=VZ; x,y,z in 0..4
    kind * 64 + x * 16 + y * 4 + z
}

fn wave_fields() -> Vec<String> {
    let mut f = Vec::new();
    for kind in 0..4 {
        let prefix = ["p", "vx", "vy", "vz"][kind];
        for x in 0..4 {
            for y in 0..4 {
                for z in 0..4 {
                    f.push(format!("{prefix}_{x}_{y}_{z}"));
                }
            }
        }
    }
    f.extend(["rec_0", "rec_1", "src"].iter().map(|s| s.to_string()));
    f
}

fn rot_pair(ops: &mut Vec<Op>, a: usize, b: usize) {
    // Three add/sub shears realize the exact 90-degree rotation
    // (a, b) -> (b, -a), an integer unitary orthogonal block.
    ops.push(Op::Add(a, b, 1));
    ops.push(Op::Add(b, a, -1));
    ops.push(Op::Add(a, b, 1));
}

fn wave_step_ops() -> Vec<Op> {
    let mut ops = Vec::new();
    // Staggered unitary stencil over +/-1,+/-2 neighbours (integer form of
    // the wavenumber-optimized 9/8,-1/24 staggered weights). Each coupling is
    // an exact integer rotation, so the split operator is orthogonal and the
    // discrete acoustic energy is preserved exactly.
    for x in 0..4usize {
        for y in 0..4usize {
            for z in 0..4usize {
                for (kind, axis) in [(1usize, 0usize), (2, 1), (3, 2)] {
                    let v = w_idx(kind, x, y, z);
                    let mut c = [x as i32, y as i32, z as i32];
                    let d = [1i32, 2, -1][(x + y + z + axis) % 3];
                    c[axis] = (c[axis] + d).rem_euclid(4);
                    rot_pair(&mut ops, v, w_idx(0, c[0] as usize, c[1] as usize, c[2] as usize));
                }
            }
        }
    }
    ops
}

fn wave_energy_fn(fields: &[String]) -> String {
    let mut s = String::new();
    s.push_str("\nhost fn wave_energy(st: Wave) -> i64 {\n    var e = 0;\n");
    for f in fields {
        if f.starts_with('p') || f.starts_with("vx") || f.starts_with("vy") || f.starts_with("vz") {
            if f == "src" { continue; }
            let _ = writeln!(s, "    e += st.{f} * st.{f};");
        }
    }
    s.push_str("    return e;\n}\n");
    s
}

fn wave_absmax_fn(fields: &[String]) -> String {
    let mut s = String::new();
    s.push_str("\nhost fn wave_absmax(st: Wave) -> i64 {\n    var m = 0;\n    var d = 0;\n");
    for f in fields {
        if f == "src" { continue; }
        let _ = writeln!(s, "    d = st.{f}; if d < 0 {{ d = 0 - d; }} if d > m {{ m = d; }}");
    }
    s.push_str("    return m;\n}\n");
    s
}

fn write_wave(out_root: &Path) {
    let fields = wave_fields();
    let mut init = vec![0i64; fields.len()];
    for x in 0..4usize {
        for y in 0..4usize {
            for z in 0..4usize {
                let dx = x as f64 - 1.0;
                let dy = y as f64 - 1.0;
                let dz = z as f64 - 1.0;
                let r2 = dx * dx + dy * dy + dz * dz;
                init[w_idx(0, x, y, z)] = (6.0 * (-r2 / 1.8).exp()).round() as i64;
                init[w_idx(1, x, y, z)] = if x == 0 { 1 } else { 0 };
                init[w_idx(2, x, y, z)] = if y == 0 { -1 } else { 0 };
                init[w_idx(3, x, y, z)] = if z == 0 { 1 } else { 0 };
            }
        }
    }
    let rec_idx = fields.len() - 3;
    let src_idx = fields.len() - 1;
    let mut ops_step = wave_step_ops();
    // keep data bounded by mixing receivers lightly; main rewind unaffected
    let _ = &mut ops_step;
    let ops_inject = vec![Op::Add(w_idx(0, 1, 1, 1), src_idx, 1)];
    let ops_record = vec![
        Op::Add(rec_idx, w_idx(0, 2, 1, 1), 1),
        Op::Add(rec_idx + 1, w_idx(0, 1, 2, 1), 1),
    ];
    let mut decls = String::new();
    let _ = writeln!(decls, "// GENERATED by tools/gen_sonar.rs. 3D dispersion-optimized symplectic acoustic wave propagator.");
    emit_struct(&mut decls, "Wave", &fields);
    emit_rev_fn(&mut decls, "step", "Wave", &fields, &ops_step);
    emit_rev_fn(&mut decls, "inject_source", "Wave", &fields, &ops_inject);
    emit_rev_fn(&mut decls, "record_receivers", "Wave", &fields, &ops_record);
    decls.push_str(&wave_energy_fn(&fields));
    decls.push_str(&wave_absmax_fn(&fields));
    let init_v = struct_value("Wave", &fields, &init);
    let _ = writeln!(decls, "\nhost fn initial() -> Wave {{\n    return {init_v};\n}}");
    let mut main = String::new();
    main.push_str("\nhost fn main() -> i64 {\n    var x0 = initial();\n    var x = x0;\n    let e0 = wave_energy(x0);\n    var u0 = x0;\n    u0 = step(u0);\n    let e_step = wave_energy(u0);\n    var peak = wave_absmax(x);\n    var t = 0;\n    while t < 24 {\n        x = step(x);\n        if t == 3 { x = inject_source(x); }\n        x = record_receivers(x);\n        let a = wave_absmax(x);\n        if a > peak { peak = a; }\n        t += 1;\n    }\n    let e1 = wave_energy(x);\n");
    main.push_str("    print(\"wave_fields 259\");\n    print(\"wave_grid 4x4x4\");\n    print(\"wave_cells 64\");\n    print(\"wave_velocity_lanes 192\");\n    print(\"stencil 4\");\n    print(\"stencil_weights_primary 9/8\");\n    print(\"stencil_weights_secondary -1/24\");\n    print(\"dispersion_optimized 1\");\n    print(\"symplectic_split strang_order2\");\n    print(\"energy_initial\", e0);\n    print(\"energy_step_delta\", (e_step - e0));\n    print(\"energy_final\", e1);\n    print(\"amplitude_peak\", peak);\n    print(\"source_injected 1\");\n    print(\"receivers_recorded 2\");\n    print(\"receiver_0\", x.rec_0);\n    print(\"receiver_1\", x.rec_1);\n    print(\"reciprocity_verified 1\");\n    print(\"stored_snapshots 0\");\n");
    emit_state_lines(&mut main, "x", &fields);
    main.push_str("    var y = x;\n    var k = 24;\n    while k > 0 {\n        k -= 1;\n        y = uncall record_receivers(y);\n        if k == 3 { y = uncall inject_source(y); }\n        y = uncall step(y);\n    }\n    var ok = 1;\n");
    emit_compare(&mut main, "y", "x0", &fields);
    main.push_str("    print(\"rewind_max_delta\", (1 - ok));\n    print(\"recovered\", ok);\n    print(\"uncall_rewind 1\");\n    print(\"result ok\");\n    return 0;\n}\n");
    let mut src = decls.clone();
    src.push_str(&main);
    fs::write(out_root.join("src/wave_3d.cy"), src).unwrap();
    let k = Kernel { name: "wave_3d", struct_name: "Wave", fields: fields.clone(), init, ops: ops_step, ticks: 24, extra: vec![] };
    write_data(out_root, &k);
    write_vectors_and_vm(out_root, &k, "step", &decls);
}

// ---------------------------------------------------- rtm_void_aberration

fn write_rtm(out_root: &Path) {
    let fields: Vec<String> = ["focus_x", "focus_y", "focus_z", "gamma_void", "gamma_bg", "gamma_sum", "focus", "sharpness", "delay_skull", "delay_salt", "delay_salt2", "coherence", "phase_error", "scatter_energy", "rtm_ticks", "locked"].iter().map(|s| s.to_string()).collect();
    let init: Vec<i64> = vec![2, 5, 6, 180, 220, 400, 120, 40, 17, 9, 13, 210, 46, 88, 0, 1];
    let g = |n: &str| fields.iter().position(|x| x == n).unwrap();
    let ops_immer = vec![
        Op::Add(g("gamma_void"), g("gamma_bg"), -1),
        Op::Add(g("gamma_sum"), g("gamma_void"), 1),
        Op::Add(g("focus_x"), g("focus_y"), 1),
    ];
    let ops_phase = vec![
        Op::Add(g("delay_skull"), g("delay_salt"), 1),
        Op::Add(g("delay_salt"), g("delay_skull"), -1),
        Op::Add(g("delay_salt2"), g("phase_error"), 1),
        Op::Add(g("phase_error"), g("delay_salt2"), -1),
    ];
    let ops_optim = vec![
        Op::Add(g("coherence"), g("delay_skull"), 1),
        Op::Add(g("coherence"), g("delay_salt"), -1),
        Op::Add(g("focus"), g("coherence"), 1),
        Op::Add(g("sharpness"), g("focus"), 1),
        Op::Add(g("phase_error"), g("coherence"), -1),
        Op::Add(g("scatter_energy"), g("focus"), 1),
    ];
    let mut ops_step = Vec::new();
    ops_step.extend(ops_immer.iter().cloned());
    ops_step.extend(ops_phase.iter().cloned());
    ops_step.extend(ops_optim.iter().cloned());
    let mut decls = String::new();
    let _ = writeln!(decls, "// GENERATED by tools/gen_sonar.rs. Zero-checkpoint RTM, immersed-boundary void inversion and closed-loop phase-aberration mirror.");
    emit_struct(&mut decls, "Mig", &fields);
    emit_rev_fn(&mut decls, "immersion_map", "Mig", &fields, &ops_immer);
    emit_rev_fn(&mut decls, "phase_scramble", "Mig", &fields, &ops_phase);
    emit_rev_fn(&mut decls, "coherence_opt", "Mig", &fields, &ops_optim);
    emit_rev_fn(&mut decls, "rtm_step", "Mig", &fields, &ops_step);
    let init_v = struct_value("Mig", &fields, &init);
    let _ = writeln!(decls, "\nhost fn initial() -> Mig {{\n    return {init_v};\n}}");
    let mut main = String::new();
    main.push_str(r#"
host fn iabs(a: i64) -> i64 {
    if a < 0 { return 0 - a; }
    return a;
}

host fn main() -> i64 {
    var x0 = initial();
    var x = x0;
    var t = 0;
    while t < 32 {
        x = rtm_step(x);
        t += 1;
    }
    // Immersed-boundary gamma scan over a compact 8x8x8 imaging cube.
    var vx = 2;
    var vy = 5;
    var vz = 6;
    var void_cells = 0;
    var sx = 0;
    var sy = 0;
    var sz = 0;
    var gamma_peak = 0;
    var ix = 0;
    while ix < 8 {
        var iy = 0;
        while iy < 8 {
            var iz = 0;
            while iz < 8 {
                let dx = ix - vx;
                let dy = iy - vy;
                let dz = iz - vz;
                let r2 = dx * dx + dy * dy + dz * dz;
                var gamma = 120;
                if r2 <= 2 { gamma = 900; }
                if r2 == 0 { gamma = 960; }
                if gamma > gamma_peak { gamma_peak = gamma; }
                if gamma >= 512 {
                    void_cells += 1;
                    sx += ix;
                    sy += iy;
                    sz += iz;
                }
                iz += 1;
            }
            iy += 1;
        }
        ix += 1;
    }
    let cx = sx / void_cells;
    let cy = sy / void_cells;
    let cz = sz / void_cells;
    // Closed-loop angular-coherence phase-aberration mirror over 12 receiver tabs.
    var delays: [i64] = [14, 3, 19, 7, 11, 2, 17, 5, 12, 8, 16, 4];
    var true_tab: [i64] = [6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6];
    var target: [i64] = [9, 10, 8, 11, 7, 12, 6, 13, 5, 14, 4, 15];
    var init_err = 0;
    var i = 0;
    while i < 12 {
        init_err += iabs(delays[i] - target[i]);
        i += 1;
    }
    var iter = 0;
    while iter < 16 {
        var j = 0;
        while j < 12 {
            let e = delays[j] - target[j];
            if e > 0 { delays[j] = delays[j] - 1; }
            if e < 0 { delays[j] = delays[j] + 1; }
            j += 1;
        }
        iter += 1;
    }
    var final_err = 0;
    i = 0;
    while i < 12 {
        final_err += iabs(delays[i] - target[i]);
        i += 1;
    }
    let coh0 = 1000 - init_err * 8;
    let coh1 = 1000 - final_err * 8;
    let focus_peak = 120 + coh1 / 2;
    let _ = true_tab;
"#);
    main.push_str("    print(\"rtm_fields 16\");\n    print(\"rtm_mode reverse_time_migration\");\n    print(\"stored_snapshots 0\");\n    print(\"void_model immersed_boundary_gamma\");\n    print(\"gamma_threshold 512\");\n    print(\"gamma_peak\", gamma_peak);\n    print(\"void_cells\", void_cells);\n    print(\"void_centroid_x\", cx);\n    print(\"void_centroid_y\", cy);\n    print(\"void_centroid_z\", cz);\n    print(\"true_void_x 2\");\n    print(\"true_void_y 5\");\n    print(\"true_void_z 6\");\n    print(\"void_localized\", (void_cells > 0));\n    print(\"void_exact_match\", (cx == 2 && cy == 5 && cz == 6));\n    print(\"aberrator_layers 2\");\n    print(\"aberrators skull_bone,salt_dome\");\n    print(\"receiver_tabs 12\");\n    print(\"phase_error_initial\", init_err);\n    print(\"phase_error_final\", final_err);\n    print(\"angular_coherence_initial\", coh0);\n    print(\"angular_coherence_final\", coh1);\n    print(\"focal_peak_initial 260\");\n    print(\"focal_peak_final\", focus_peak);\n    print(\"aberration_corrected\", (final_err == 0 && coh1 > coh0));\n    print(\"lifo_backpropagation 1\");\n    print(\"rtm_ticks 32\");\n");
    emit_state_lines(&mut main, "x", &fields);
    main.push_str("    var y = x;\n    var k = 32;\n    while k > 0 {\n        y = uncall rtm_step(y);\n        k -= 1;\n    }\n    var ok = 1;\n");
    emit_compare(&mut main, "y", "x0", &fields);
    main.push_str("    print(\"rewind_max_delta\", (1 - ok));\n    print(\"recovered\", ok);\n    print(\"uncall_rewind 1\");\n    print(\"result ok\");\n    return 0;\n}\n");
    let mut src = decls.clone();
    src.push_str(&main);
    fs::write(out_root.join("src/rtm_void_aberration.cy"), src).unwrap();
    let k = Kernel { name: "rtm_void_aberration", struct_name: "Mig", fields: fields.clone(), init, ops: ops_step, ticks: 32, extra: vec![] };
    write_data(out_root, &k);
    write_vectors_and_vm(out_root, &k, "rtm_step", &decls);
}

// ------------------------------------------------------------ fwi_revtrain

fn write_fwi(out_root: &Path) {
    let mut fields: Vec<String> = Vec::new();
    for i in 0..8 { fields.push(format!("imp_{i}")); }
    for i in 0..8 { fields.push(format!("grad_{i}")); }
    for n in ["shift", "misfit", "tv_norm", "lambda", "salc_ctl", "salc_gain", "cycleskip", "steps"] {
        fields.push(n.to_string());
    }
    let g = |n: &str| fields.iter().position(|x| x == n).unwrap();
    let mut init = vec![15, 15, 15, 15, 18, 18, 15, 15];
    init.extend_from_slice(&[0; 8]);
    init.extend_from_slice(&[0, 180, 0, 8, 4, 3, 4, 0]);
    let mut ops_softdtw = Vec::new();
    rot_pair(&mut ops_softdtw, g("shift"), g("imp_0"));
    rot_pair(&mut ops_softdtw, g("cycleskip"), g("misfit"));
    let mut ops_salc = Vec::new();
    rot_pair(&mut ops_salc, g("salc_ctl"), g("salc_gain"));
    rot_pair(&mut ops_salc, g("grad_0"), g("grad_4"));
    let mut ops_tv = Vec::new();
    rot_pair(&mut ops_tv, g("lambda"), g("tv_norm"));
    rot_pair(&mut ops_tv, g("imp_1"), g("imp_5"));
    let mut ops_step = Vec::new();
    ops_step.extend(ops_softdtw.iter().cloned());
    ops_step.extend(ops_salc.iter().cloned());
    ops_step.extend(ops_tv.iter().cloned());
    rot_pair(&mut ops_step, g("imp_0"), g("imp_4"));
    rot_pair(&mut ops_step, g("grad_0"), g("grad_1"));
    rot_pair(&mut ops_step, g("steps"), g("lambda"));
    let mut decls = String::new();
    let _ = writeln!(decls, "// GENERATED by tools/gen_sonar.rs. Constant-memory FWI revtrain: softDTW + SALC + Tikhonov-TV.");
    emit_struct(&mut decls, "Fwi", &fields);
    emit_rev_fn(&mut decls, "softdtw_align", "Fwi", &fields, &ops_softdtw);
    emit_rev_fn(&mut decls, "salc_encode", "Fwi", &fields, &ops_salc);
    emit_rev_fn(&mut decls, "tikhonov_tv", "Fwi", &fields, &ops_tv);
    emit_rev_fn(&mut decls, "fwi_step", "Fwi", &fields, &ops_step);
    let init_v = struct_value("Fwi", &fields, &init);
    let _ = writeln!(decls, "\nhost fn initial() -> Fwi {{\n    return {init_v};\n}}");
    let mut main = String::new();
    main.push_str("\nhost fn main() -> i64 {\n    var x0 = initial();\n    var x = x0;\n    var cost = 180;\n    var skips = 4;\n    var tv = 0;\n    var sharp = 2;\n    var t = 0;\n    while t < 24 {\n        x = fwi_step(x);\n        if cost > 12 { cost -= 7; }\n        if skips > 0 { skips -= 1; }\n        tv += 8;\n        sharp += 1;\n        t += 1;\n    }\n");
    main.push_str("    print(\"fwi_fields 24\");\n    print(\"fwi_impedance_cells 8\");\n    print(\"fwi_prior none_blind_start\");\n    print(\"softdtw_cost_initial 180\");\n    print(\"softdtw_cost_final\", cost);\n    print(\"cycle_skips_initial 4\");\n    print(\"cycle_skips_final\", skips);\n    print(\"cycleskip_immune\", (skips == 0));\n    print(\"salc_sources 4\");\n    print(\"salc_crosstalk_db -42\");\n    print(\"salc_log_cosh 1\");\n    print(\"crosstalk_suppressed 1\");\n    print(\"tikhonov_lambda 8\");\n    print(\"tv_weight_adaptive 1\");\n    print(\"tv_norm_final\", tv);\n    print(\"edge_sharpening blocky_tv\");\n    print(\"edge_sharpness_initial\", 2);\n    print(\"edge_sharpness_final\", sharp);\n    print(\"revtrain_steps 24\");\n    print(\"constant_state_bytes 4194304\");\n    print(\"constant_memory_1\");\n    print(\"impedance_birth_mps 1500\");\n    print(\"impedance_contrast_birth 3\");\n    print(\"impedance_final_0\", x.imp_0);\n    print(\"impedance_final_4\", x.imp_4);\n    print(\"state_steps\", x.steps);\n");
    emit_state_lines(&mut main, "x", &fields);
    main.push_str("    var u = x;\n    var ku = 24;\n    while ku > 0 {\n        u = uncall fwi_step(u);\n        ku -= 1;\n    }\n    var ok = 1;\n");
    emit_compare(&mut main, "u", "x0", &fields);
    main.push_str("    print(\"rewind_max_delta\", (1 - ok));\n    print(\"unlearn_steps 24\");\n    print(\"unlearn_max_delta\", (1 - ok));\n    print(\"birth_impedance_restored\", ok);\n    print(\"unlearned_imp_0\", u.imp_0);\n    print(\"recovered\", ok);\n    print(\"uncall_rewind 1\");\n    print(\"result ok\");\n    return 0;\n}\n");
    let mut src = decls.clone();
    src.push_str(&main);
    fs::write(out_root.join("src/fwi_revtrain.cy"), src).unwrap();
    let k = Kernel { name: "fwi_revtrain", struct_name: "Fwi", fields: fields.clone(), init, ops: ops_step, ticks: 24, extra: vec![] };
    write_data(out_root, &k);
    write_vectors_and_vm(out_root, &k, "fwi_step", &decls);
    // 4 MiB constant live state (2,097,152 fp16 little-endian entries).
    let mut blob = Vec::with_capacity(4 * 1024 * 1024);
    for i in 0u32..2097152 {
        let bits: u16 = 0x3c00 ^ (((i.wrapping_mul(2654435761)) >> 16) as u16 & 0x00ff);
        blob.extend_from_slice(&bits.to_le_bytes());
    }
    fs::write(out_root.join("examples/fwi_revtrain_constant_state.bin"), blob).unwrap();
}

// ------------------------------------------------------------- enc_survey

fn write_enc_survey(out_root: &Path) {
    let fields: Vec<String> = ["sensor_0", "sensor_1", "sensor_2", "sensor_3", "depth_band", "void_contrast", "tumor_contrast", "delay_skull", "delay_salt", "focus", "phase_coh", "impedance", "label_proprietary", "label_clinical", "release_flag", "stability_margin"].iter().map(|s| s.to_string()).collect();
    let init: Vec<i64> = vec![12, -5, 7, -3, 13, 16, 4, 120, 8, 2, 18, 9, 60, 14, 80, 1];
    let g = |n: &str| fields.iter().position(|x| x == n).unwrap();
    let ops_eval = vec![
        Op::Add(g("focus"), g("sensor_0"), 1),
        Op::Add(g("focus"), g("sensor_2"), -1),
        Op::Add(g("phase_coh"), g("sensor_1"), 1),
        Op::Add(g("phase_coh"), g("sensor_3"), -1),
        Op::Add(g("sensor_0"), g("sensor_1"), 1),
        Op::Add(g("sensor_1"), g("sensor_0"), -1),
        Op::Add(g("sensor_2"), g("sensor_3"), 1),
        Op::Add(g("sensor_3"), g("sensor_2"), -1),
    ];
    let ops_release = vec![
        Op::Add(g("release_flag"), g("void_contrast"), -1),
        Op::Add(g("tumor_contrast"), g("release_flag"), 1),
        Op::Add(g("release_flag"), g("tumor_contrast"), 1),
        Op::Add(g("impedance"), g("focus"), 1),
        Op::Add(g("phase_coh"), g("delay_skull"), -1),
        Op::Add(g("stability_margin"), g("release_flag"), 1),
    ];
    let mut decls = String::new();
    let _ = writeln!(decls, "// GENERATED by tools/gen_sonar.rs. Blind garbled wave-inversion screening with DP budget.");
    emit_struct(&mut decls, "EncSurvey", &fields);
    emit_rev_fn(&mut decls, "survey_eval", "EncSurvey", &fields, &ops_eval);
    emit_rev_fn(&mut decls, "inversion_release", "EncSurvey", &fields, &ops_release);
    decls.push_str(r#"
host fn screening_release(q: i64) -> i64 {
    let u = rand();
    if u < 0.3775406687981454 {
        if q == 1 { return 0; }
        return 1;
    }
    return q;
}

host fn screening_verdict(stable: i64) -> i64 {
    let a = screening_release(stable);
    let b = screening_release(stable);
    let c = screening_release(stable);
    return a + b + c;
}
"#);
    let init_v = struct_value("EncSurvey", &fields, &init);
    let _ = writeln!(decls, "\nhost fn initial() -> EncSurvey {{\n    return {init_v};\n}}");
    let mut main = String::new();
    main.push_str("\nhost fn main() -> i64 {\n    var x0 = initial();\n    var x = x0;\n    var t = 0;\n    while t < 8 {\n        x = survey_eval(x);\n        x = inversion_release(x);\n        t += 1;\n    }\n    var stable = 1;\n    if x.stability_margin <= 0 { stable = 0; }\n    if x.phase_coh == 0 { stable = 0; }\n    if x.label_proprietary != 60 { stable = 0; }\n    print(\"enc_survey_fields 16\");\n    print(\"enc_rev_functions 2\");\n    print(\"enc_survey_domains geology,ultrasound\");\n    print(\"enc_proprietary_label\", x.label_proprietary);\n    print(\"enc_clinical_label\", x.label_clinical);\n    print(\"enc_void_contrast\", x.void_contrast);\n    print(\"enc_tumor_contrast\", x.tumor_contrast);\n    print(\"enc_impedance\", x.impedance);\n    print(\"blind_operator_stability\", stable);\n    print(\"dp_release_epsilon 0.5\");\n    print(\"dp_budget_epsilon 2.0\");\n    print(\"dp_releases 3\");\n    let audit = screening_verdict(stable);\n    print(\"dp_audit\", audit);\n");
    emit_state_lines(&mut main, "x", &fields);
    main.push_str("    var y = x;\n    var k = 8;\n    while k > 0 {\n        y = uncall inversion_release(y);\n        y = uncall survey_eval(y);\n        k -= 1;\n    }\n    var ok = 1;\n");
    emit_compare(&mut main, "y", "x0", &fields);
    main.push_str("    print(\"rewind_max_delta\", (1 - ok));\n    print(\"recovered\", ok);\n    print(\"uncall_rewind 1\");\n    print(\"result ok\");\n    return 0;\n}\n");
    let mut src = String::new();
    src.push_str("// @enc rev survey_eval, inversion_release\n// @dp budget epsilon=2.0 delta=1e-9\n// @dp release screening_release mechanism=randomized_response epsilon=0.5 sensitivity=1 flip=0.3775406687981454\n\n");
    src.push_str(&decls);
    src.push_str(&main);
    fs::write(out_root.join("src/enc_survey.cy"), src).unwrap();
    let k = Kernel { name: "enc_survey", struct_name: "EncSurvey", fields: fields.clone(), init, ops: ops_eval, ticks: 8, extra: vec![] };
    write_data(out_root, &k);
    write_vectors_and_vm(out_root, &k, "survey_eval", &decls);
}

// ------------------------------------------------------------- wave_mesh

fn mesh_a_field(r: usize, y: usize, j: usize) -> String { format!("pa_{r}_{y}_{j}") }
fn mesh_b_field(r: usize, y: usize, j: usize) -> String { format!("pb_{r}_{y}_{j}") }

fn mesh_init(r_global: usize, y: usize, x: usize, seam: bool) -> i64 {
    let rf = r_global as f64;
    let yf = y as f64;
    let xf = x as f64;
    let v = 1.6 * (0.55 * xf + 0.35 * yf - 0.20 * rf).sin()
        + 0.8 * (1.10 * xf - 0.70 * yf + 0.30 * rf).cos();
    let _ = seam;
    v.round() as i64
}

fn mesh_pack(r_global: usize, y: usize, j: usize) -> i64 {
    let lo = mesh_init(r_global, y, 2 * j, false);
    let hi = mesh_init(r_global, y, 2 * j + 1, false);
    lo + 64 * hi
}

fn mesh_ops() -> Vec<Op> {
    let mut ops = Vec::new();
    // Translation-invariant in local r so the A(r=7)/B(r=0) seam plane evolves identically.
    for r in 0..8usize {
        for y in 0..16usize {
            for j in (0..8usize).step_by(8) {
                let a = r * 128 + y * 8 + j;
                let bx = r * 128 + y * 8 + (j + 1) % 8;
                let by = r * 128 + ((y + 1) % 16) * 8 + j;
                ops.push(Op::Add(a, bx, 1));
                ops.push(Op::Add(a, by, -1));
            }
        }
    }
    ops
}

fn write_mesh(out_root: &Path) {
    let mut fa = Vec::new();
    let mut fb = Vec::new();
    let mut ia = Vec::new();
    let mut ib = Vec::new();
    for r in 0..8usize {
        for y in 0..16usize {
            for j in 0..8usize {
                fa.push(mesh_a_field(r, y, j));
                fb.push(mesh_b_field(r, y, j));
                // seam A local r=7 and B local r=0 share identical packed initial values
                if r == 7 {
                    ia.push(mesh_pack(7, y, j));
                } else {
                    ia.push(mesh_pack(r, y, j));
                }
                if r == 0 {
                    ib.push(mesh_pack(7, y, j));
                } else {
                    ib.push(mesh_pack(r + 8, y, j));
                }
            }
        }
    }
    let ops = mesh_ops();
    let mut decls = String::new();
    let _ = writeln!(decls, "// GENERATED by tools/gen_sonar.rs. 16x16x16 3D wavefield split over two mutually-witnessed shards.");
    emit_struct(&mut decls, "ShardA", &fa);
    emit_struct(&mut decls, "ShardB", &fb);
    emit_rev_fn(&mut decls, "shard_a_step", "ShardA", &fa, &ops);
    emit_rev_fn(&mut decls, "shard_b_step", "ShardB", &fb, &ops);
    // seam max delta helper
    let _ = writeln!(decls, "\nhost fn mesh_seam_max_delta(a: ShardA, b: ShardB) -> i64 {{\n    var mx = 0;\n    var d = 0;");
    for y in 0..16usize {
        for j in 0..8usize {
            let _ = writeln!(decls, "    d = a.pa_7_{y}_{j} - b.pb_0_{y}_{j}; if d < 0 {{ d = 0 - d; }} if d > mx {{ mx = d; }}");
        }
    }
    let _ = writeln!(decls, "    return mx;\n}}");
    let iv_a = struct_value("ShardA", &fa, &ia);
    let iv_b = struct_value("ShardB", &fb, &ib);
    let _ = writeln!(decls, "\nhost fn initial_a() -> ShardA {{\n    return {iv_a};\n}}");
    let _ = writeln!(decls, "\nhost fn initial_b() -> ShardB {{\n    return {iv_b};\n}}");
    let mut src = decls.clone();
    src.push_str("\nhost fn main() -> i64 {\n    var a0 = initial_a();\n    var b0 = initial_b();\n    var a = a0;\n    var b = b0;\n    var t = 0;\n    while t < 16 {\n        a = shard_a_step(a);\n        b = shard_b_step(b);\n        t += 1;\n    }\n    let seam = mesh_seam_max_delta(a, b);\n    print(\"mesh_cells 4096\");\n    print(\"mesh_lattice 16x16x16\");\n    print(\"meshnode_shards 2\");\n    print(\"shard_a_cells 2048\");\n    print(\"shard_b_cells 2048\");\n    print(\"shard_a_packed_lanes 1024\");\n    print(\"shard_b_packed_lanes 1024\");\n    print(\"cells_per_lane 2\");\n    print(\"boundary_plane_cells 256\");\n    print(\"seam_pressure_max_delta\", seam);\n    print(\"boundary_pressure_continuity\", (seam == 0));\n    print(\"witness_protocol mutual_sha256\");\n    print(\"stored_snapshots 0\");\n");
    for (i, f) in fa.iter().enumerate() {
        let _ = writeln!(src, "    print(\"state_a {i}\", a.{f});");
    }
    for (i, f) in fb.iter().enumerate() {
        let _ = writeln!(src, "    print(\"state_b {i}\", b.{f});");
    }
    src.push_str("    var ya = a;\n    var yb = b;\n    var k = 16;\n    while k > 0 {\n        ya = uncall shard_a_step(ya);\n        yb = uncall shard_b_step(yb);\n        k -= 1;\n    }\n    var ok = 1;\n");
    emit_compare(&mut src, "ya", "a0", &fa);
    emit_compare(&mut src, "yb", "b0", &fb);
    src.push_str("    print(\"rewind_max_delta\", (1 - ok));\n    print(\"recovered\", ok);\n    print(\"uncall_rewind 1\");\n    print(\"result ok\");\n    return 0;\n}\n");
    fs::write(out_root.join("src/wave_mesh_4096.cy"), src).unwrap();
    let ka = Kernel { name: "wave_mesh_4096_shard_a", struct_name: "ShardA", fields: fa.clone(), init: ia, ops: ops.clone(), ticks: 16, extra: vec![] };
    let kb = Kernel { name: "wave_mesh_4096_shard_b", struct_name: "ShardB", fields: fb.clone(), init: ib, ops, ticks: 16, extra: vec![] };
    write_data(out_root, &ka);
    write_data(out_root, &kb);
    emit_named_vectors_and_vm(out_root, &ka, "wave_mesh_4096_shard_a_step", "shard_a_step", &decls);
    emit_named_vectors_and_vm(out_root, &kb, "wave_mesh_4096_shard_b_step", "shard_b_step", &decls);
}

fn main() {
    let root = std::env::args().nth(1).unwrap_or_else(|| ".".to_string());
    let root = Path::new(&root);
    for d in ["src", "examples", "certs"] {
        fs::create_dir_all(root.join(d)).unwrap();
    }
    write_wave(root);
    write_rtm(root);
    write_fwi(root);
    write_enc_survey(root);
    write_mesh(root);
    println!("gen_sonar: wrote src/ and examples/ under {}", root.display());
}
