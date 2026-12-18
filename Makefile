SHELL := /bin/bash
ROOT := $(CURDIR)
COYOTE ?= $(HOME)/coyote-apple/target/release/coyote-apple
FFMPEG ?= $(shell command -v ffmpeg 2>/dev/null)
ifeq ($(strip $(FFMPEG)),)
FFMPEG := $(firstword $(wildcard $(HOME)/Library/*/*/lib/*/site-packages/imageio_ffmpeg/binaries/ffmpeg-*))
endif

.PHONY: all build gen demo prove prove_wave prove_rtm prove_fwi_revtrain \
        prove_enc_survey prove_wave_mesh prove_ane_latency prove_verilog \
        prove_demo demo_hq clean

all: prove

build:
	mkdir -p build artifacts/ane artifacts/verilog artifacts/logs artifacts/certs
	rustc -O tools/gen_sonar.rs -o build/gen_sonar
	rustc -O tools/sonar_udp.rs -o build/sonar_udp
	rustc -O tools/mesh_witness.rs -o build/mesh_witness
	rustc -O demo/render.rs -o build/render
	cd tools/ane_sonar && cargo build --release --offline
	cd tools/verilog_export && cargo build --release --offline
	chmod +x tests/*.sh

gen: build
	./build/gen_sonar "$(ROOT)" > /dev/null

demo: build
	mkdir -p demo
	FFMPEG="$(FFMPEG)" ./build/render demo/sonar_rtm_showcase.mp4
	@if [ -n "$(FFMPEG)" ]; then FFMPEG="$(FFMPEG)" bash tests/prove_demo.sh; else echo "ffmpeg not found; set FFMPEG"; exit 1; fi

demo_hq: build
	@if [ ! -f demo/fonts/display.bin ]; then swift demo/gen_font_atlas.swift demo/fonts; fi
	rustc -O --edition 2021 demo/render_hq.rs -o build/render_hq
	FFMPEG="$(FFMPEG)" ./build/render_hq demo/sonar_rtm_showcase_4k60.mp4

prove_wave: build
	COYOTE="$(COYOTE)" bash tests/prove_wave.sh

prove_rtm: build
	COYOTE="$(COYOTE)" bash tests/prove_rtm.sh

prove_fwi_revtrain: build
	COYOTE="$(COYOTE)" bash tests/prove_fwi_revtrain.sh

prove_enc_survey: build
	COYOTE="$(COYOTE)" bash tests/prove_enc_survey.sh

prove_wave_mesh: build
	COYOTE="$(COYOTE)" bash tests/prove_wave_mesh.sh

prove_ane_latency: build
	COYOTE="$(COYOTE)" bash tests/prove_ane_latency.sh

prove_verilog: build
	COYOTE="$(COYOTE)" bash tests/prove_verilog.sh

prove_demo: build
	COYOTE="$(COYOTE)" bash tests/prove_demo.sh

prove: prove_wave prove_rtm prove_fwi_revtrain prove_enc_survey prove_wave_mesh prove_ane_latency prove_verilog demo
	@echo "ALL SONAR-REV HARNESSES PASS"

clean:
	rm -rf build artifacts
