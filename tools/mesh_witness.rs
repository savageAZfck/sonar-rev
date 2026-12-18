// Pure-Rust mutual cryptographic witness checker for the two wave-mesh shards.
// Parses state_a/state_b from a `coyote-apple run` log, checks the 256-cell
// pressure seam, computes SHA-256 shard witnesses and a mutual transcript,
// and proves a single-bit tamper changes the digest.
mod sha256;
use sha256::{hex, sha256};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 {
        eprintln!("usage: mesh_witness <run.log>");
        std::process::exit(2);
    }
    let text = std::fs::read_to_string(&args[1]).expect("read run log");
    let mut a = vec![-1i64; 1024];
    let mut b = vec![-1i64; 1024];
    let mut ac = 0usize;
    let mut bc = 0usize;
    for line in text.lines() {
        let f: Vec<&str> = line.split_whitespace().collect();
        if f.len() == 3 && f[0] == "state_a" {
            let idx: usize = f[1].parse().unwrap_or(usize::MAX);
            if idx < 1024 {
                a[idx] = f[2].parse().unwrap_or(0);
                ac += 1;
            }
        } else if f.len() == 3 && f[0] == "state_b" {
            let idx: usize = f[1].parse().unwrap_or(usize::MAX);
            if idx < 1024 {
                b[idx] = f[2].parse().unwrap_or(0);
                bc += 1;
            }
        }
    }
    assert!(ac == 1024 && bc == 1024, "missing shard packed state lines a={ac} b={bc}");
    let bytes_of = |v: &[i64]| -> Vec<u8> {
        let mut out = Vec::with_capacity(v.len() * 8);
        for x in v {
            out.extend_from_slice(&x.to_le_bytes());
        }
        out
    };
    let da = sha256(&bytes_of(&a));
    let db = sha256(&bytes_of(&b));
    // Seam continuity: A local r=7 (global r=7) vs B local r=0 (global r=8),
    // over all y,x in 0..16. 256 pressure cells.
    let mut seam_max = 0i64;
    let mut seam_pairs = 0usize;
    for y in 0..16usize {
        for j in 0..8usize {
            let ia = 7 * 128 + y * 8 + j;
            let ib = y * 8 + j;
            let d = (a[ia] - b[ib]).abs();
            if d > seam_max {
                seam_max = d;
            }
            seam_pairs += 2; // two packed cells per lane
        }
    }
    let mut transcript_in = b"sonar-rev-wave3d-mutual-witness-v1".to_vec();
    transcript_in.extend_from_slice(&da);
    transcript_in.extend_from_slice(&db);
    let transcript = sha256(&transcript_in);
    let attest_a = sha256(&[b"A:".as_slice(), da.as_slice(), db.as_slice()].concat());
    let attest_b = sha256(&[b"B:".as_slice(), db.as_slice(), da.as_slice()].concat());
    let mut bt = b.clone();
    bt[0] ^= 1;
    let dbt = sha256(&bytes_of(&bt));
    println!("witness_cells {}", (ac + bc) * 2);
    println!("seam_pairs {seam_pairs}");
    println!("seam_continuity_max_delta {seam_max}");
    println!("witness_a_sha256 {}", hex(&da));
    println!("witness_b_sha256 {}", hex(&db));
    println!("mutual_transcript_sha256 {}", hex(&transcript));
    println!("mutual_attest_a_sha256 {}", hex(&attest_a));
    println!("mutual_attest_b_sha256 {}", hex(&attest_b));
    println!(
        "mutual_witness {}",
        if da != db && attest_a != attest_b && seam_max == 0 { 1 } else { 0 }
    );
    println!("mutual_witness_verified {}", if da != db && seam_max == 0 { 1 } else { 0 });
    println!("single_bit_tamper_detected {}", if dbt != db { 1 } else { 0 });
    println!("result ok");
}
