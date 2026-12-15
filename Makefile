# ARA 607 — Backup Automático
.PHONY: build test demo serve grafico assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara607 demo

serve: build
	./bin/ara607 serve

grafico: build
	./bin/ara607 grafico assets/grafico.svg

assets:
	python3 tools/make_assets.py

check: test grafico
	./bin/ara607 grafico /tmp/grafico-607.svg
	diff assets/grafico.svg /tmp/grafico-607.svg

clean:
	cargo clean
