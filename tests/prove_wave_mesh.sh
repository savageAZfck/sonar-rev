#!/usr/bin/env bash
source "$(dirname "$0")/lib.sh"
echo "== prove_wave_mesh =="
check_kernel src/wave_mesh_4096.cy "$ART/logs/mesh_check.log"
revcheck_kernel src/wave_mesh_4096.cy "$ART/logs/mesh_revcheck.log"
rev_emit_kernel src/wave_mesh_4096.cy wave_mesh_4096
run_kernel src/wave_mesh_4096.cy "$ART/logs/mesh_run.log"
mlog="$ART/logs/mesh_run.log"
assert_line "$mlog" "mesh_cells 4096"
assert_line "$mlog" "mesh_lattice 16x16x16"
assert_line "$mlog" "meshnode_shards 2"
assert_line "$mlog" "shard_a_cells 2048"
assert_line "$mlog" "shard_b_cells 2048"
assert_line "$mlog" "shard_a_packed_lanes 1024"
assert_line "$mlog" "shard_b_packed_lanes 1024"
assert_line "$mlog" "cells_per_lane 2"
assert_line "$mlog" "boundary_plane_cells 256"
assert_line "$mlog" "seam_pressure_max_delta 0"
assert_line "$mlog" "boundary_pressure_continuity true"
assert_line "$mlog" "witness_protocol mutual_sha256"
assert_line "$mlog" "stored_snapshots 0"
assert_line "$mlog" "rewind_max_delta 0"
assert_line "$mlog" "recovered 1"
assert_line "$mlog" "uncall_rewind 1"
[ "$(grep -c '^state_a ' "$mlog")" = "1024" ] || fail "shard_a packed state count != 1024"
[ "$(grep -c '^state_b ' "$mlog")" = "1024" ] || fail "shard_b packed state count != 1024"
echo "PASS wave mesh 16x16x16 cells=4096 shards=2 seam_cells=256 seam_delta=0 rewind max|Δ|=0"
[ -x "$ROOT/build/mesh_witness" ] || rustc -O "$ROOT/tools/mesh_witness.rs" -o "$ROOT/build/mesh_witness"
"$ROOT/build/mesh_witness" "$mlog" > "$ART/logs/mesh_witness.log" 2>&1 || fail "mesh_witness failed"
wlog="$ART/logs/mesh_witness.log"
assert_line "$wlog" "witness_cells 4096"
assert_line "$wlog" "seam_pairs 256"
assert_line "$wlog" "seam_continuity_max_delta 0"
assert_line "$wlog" "mutual_witness 1"
assert_line "$wlog" "mutual_witness_verified 1"
assert_line "$wlog" "single_bit_tamper_detected 1"
assert_line "$wlog" "result ok"
for key in witness_a_sha256 witness_b_sha256 mutual_transcript_sha256 mutual_attest_a_sha256 mutual_attest_b_sha256; do
  grep -Eq "^${key} [0-9a-f]{64}$" "$wlog" || fail "missing/bad $key in mesh witness log"
done
echo "PASS wave mesh mutual cryptographic witnessing: SHA-256 shard witnesses, seam pairs=256, single-bit tamper detected"

# ANE parity both shards
for shard in a b; do
  name="mesh_${shard}"
  data="examples/wave_mesh_4096_shard_${shard}_data.txt"
  vm="examples/wave_mesh_4096_shard_${shard}_step_vm.cy"
  clog="$ART/ane/${name}.log"
  ok=0
  for attempt in 1 2 3; do
    rm -rf "$ART/ane/${name}_dir"
    set +e
    "$AT" run "$data" "$ART/ane/${name}_dir" 1 0 > "$clog" 2>&1
    rc=$?
    set -e
    if [ "$rc" -eq 0 ]; then ok=1; break; fi
  done
  [ "$ok" -eq 1 ] || { tail -30 "$clog" >&2 || true; fail "ANE run failed for $name"; }
  assert_line "$clog" "ane_execution e5rt"
  assert_line "$clog" "external_model_runtime 0"
  assert_line "$clog" "result ok"
  assert_line "$clog" "latency_pass 1"
  lat="$(awk '/^latency_us /{print $2}' "$clog")"
  [ -n "$lat" ] || fail "missing latency_us for $name"
  "$COYOTE" run "$vm" --cpu > "$ART/logs/${name}_vm_full.log" 2>&1 || fail "VM wrapper failed for $name"
  grep '^out ' "$clog" > "$ART/logs/${name}_ane.out" || true
  grep '^out ' "$ART/logs/${name}_vm_full.log" > "$ART/logs/${name}_vm.out" || true
  [ -s "$ART/logs/${name}_ane.out" ] || fail "no ANE out lines for $name"
  diff -u "$ART/logs/${name}_vm.out" "$ART/logs/${name}_ane.out" > "$ART/logs/${name}_ane_parity.diff" || fail "ANE/VM parity mismatch for $name"
  echo "PASS ANE parity $name fields=$(wc -l < "$ART/logs/${name}_ane.out" | tr -d ' ') latency_us=$lat"
done
verilog_kernel src/wave_mesh_4096.cy shard_a_step examples/wave_mesh_4096_shard_a_step.vec examples/wave_mesh_4096_shard_a_step_vm.cy wave_mesh_4096_a
verilog_kernel src/wave_mesh_4096.cy shard_b_step examples/wave_mesh_4096_shard_b_step.vec examples/wave_mesh_4096_shard_b_step_vm.cy wave_mesh_4096_b
echo "== prove_wave_mesh PASS =="
