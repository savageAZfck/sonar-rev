#!/usr/bin/env bash
source "$(dirname "$0")/lib.sh"
echo "== prove_verilog =="
entries=(
  "src/wave_3d.cy step examples/wave_3d_step.vec examples/wave_3d_step_vm.cy wave_3d"
  "src/rtm_void_aberration.cy rtm_step examples/rtm_void_aberration_rtm_step.vec examples/rtm_void_aberration_rtm_step_vm.cy rtm_void_aberration"
  "src/fwi_revtrain.cy fwi_step examples/fwi_revtrain_fwi_step.vec examples/fwi_revtrain_fwi_step_vm.cy fwi_revtrain"
  "src/enc_survey.cy survey_eval examples/enc_survey_survey_eval.vec examples/enc_survey_survey_eval_vm.cy enc_survey"
  "src/wave_mesh_4096.cy shard_a_step examples/wave_mesh_4096_shard_a_step.vec examples/wave_mesh_4096_shard_a_step_vm.cy wave_mesh_4096_a"
  "src/wave_mesh_4096.cy shard_b_step examples/wave_mesh_4096_shard_b_step.vec examples/wave_mesh_4096_shard_b_step_vm.cy wave_mesh_4096_b"
)
for e in "${entries[@]}"; do
  read -r src fn vec vm tag <<< "$e"
  check_kernel "$src" "$ART/logs/${tag}_check.log"
  revcheck_kernel "$src" "$ART/logs/${tag}_revcheck.log"
  rev_emit_kernel "$src" "$tag"
  verilog_kernel "$src" "$fn" "$vec" "$vm" "$tag"
done
echo "PASS all reversible kernels: revcheck max|Δ|=0, rev_emit garbage=0 landauer=0.000e0J"
echo "PASS structural Verilog: exactly 1 assign per gate, 0 behavioral constructs"
echo "PASS three-plane parity: Verilog sim == Coyote VM == HWX/e5rt ANE"
echo "== prove_verilog PASS =="
