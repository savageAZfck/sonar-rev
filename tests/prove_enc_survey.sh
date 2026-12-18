#!/usr/bin/env bash
source "$(dirname "$0")/lib.sh"
echo "== prove_enc_survey =="
check_kernel src/enc_survey.cy "$ART/logs/enc_survey_check.log"
revcheck_kernel src/enc_survey.cy "$ART/logs/enc_survey_revcheck.log"
rev_emit_kernel src/enc_survey.cy enc_survey
run_kernel src/enc_survey.cy "$ART/logs/enc_survey_run.log"
log="$ART/logs/enc_survey_run.log"
assert_line "$log" "enc_survey_fields 16"
assert_line "$log" "enc_rev_functions 2"
assert_line "$log" "enc_survey_domains geology,ultrasound"
assert_line "$log" "enc_proprietary_label 60"
assert_line "$log" "enc_clinical_label 14"
assert_line "$log" "enc_void_contrast 16"
assert_line "$log" "enc_impedance 56"
assert_line "$log" "blind_operator_stability 1"
assert_line "$log" "dp_release_epsilon 0.5"
assert_line "$log" "dp_budget_epsilon 2.0"
assert_line "$log" "dp_releases 3"
assert_line "$log" "rewind_max_delta 0"
assert_line "$log" "recovered 1"
assert_line "$log" "uncall_rewind 1"
echo "PASS blind survey screening: 16 encrypted fields blind_operator_stability=1 DP releases=3 budget ε=2 rewind max|Δ|=0"

"$COYOTE" enc_rev src/enc_survey.cy > "$ART/logs/enc_survey_enc_rev.log" 2>&1 || fail "enc_rev failed"
elog="$ART/logs/enc_survey_enc_rev.log"
assert_has "$elog" "✓ survey_eval"
assert_has "$elog" "✓ inversion_release"
assert_line "$elog" "✓ pass — encrypted forward and backward evaluation hold"
[ "$(grep -c 'faithful=true inverse_labels=true' "$elog")" = "2" ] || fail "enc_rev faithful/inverse_labels count != 2"
[ "$(grep -c 'wrong-key probes=[0-9]* collisions=0' "$elog")" = "2" ] || fail "enc_rev zero-collision wrong-key probe count != 2"
if grep -Eq 'collisions=[1-9]' "$elog"; then fail "enc_rev label collision detected"; fi
gates_line="$(grep -oE '[0-9]+ gates' "$elog" | tr '\n' ' ' | sed 's/ $//')"
echo "PASS enc_rev garbled circuits: survey_eval + inversion_release faithful=true inverse_labels=true wrong-key collisions=0 gates=[$gates_line]"

"$COYOTE" dp src/enc_survey.cy > "$ART/logs/enc_survey_dp.log" 2>&1 || fail "dp failed for enc_survey.cy"
dlog="$ART/logs/enc_survey_dp.log"
assert_has "$dlog" "screening_release randomized_response ε=0.5"
assert_has "$dlog" "composed ε=1.500000 δ=0.000e0 via sequential · budget ε=2"
assert_line "$dlog" "✓ pass — the serving schedule is within the declared privacy budget"
if grep -Fq "privacy budget violated" "$dlog"; then fail "in-budget dp reported violation"; fi
sed 's/budget epsilon=2.0/budget epsilon=1.0/' src/enc_survey.cy > "$ART/logs/enc_survey_over_budget.cy"
set +e
"$COYOTE" dp "$ART/logs/enc_survey_over_budget.cy" > "$ART/logs/enc_survey_over_budget_dp.log" 2>&1
over_rc=$?
set -e
[ "$over_rc" -ne 0 ] || fail "over-budget dp did not fail closed"
assert_has "$ART/logs/enc_survey_over_budget_dp.log" "privacy budget violated"
echo "PASS differential privacy: composed ε=1.5 δ=0 ≤ budget ε=2/δ=1e-9; over-budget ε=1 fails closed (rc=$over_rc)"
ane_parity enc_survey examples/enc_survey_data.txt examples/enc_survey_survey_eval_vm.cy 0
verilog_kernel src/enc_survey.cy survey_eval examples/enc_survey_survey_eval.vec examples/enc_survey_survey_eval_vm.cy enc_survey
echo "== prove_enc_survey PASS =="
