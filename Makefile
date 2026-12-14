# ARA 480 — Teclado
.PHONY: build test demo textos serve grafico assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara480 demo

textos: build
	./bin/ara480 textos

serve: build
	./bin/ara480 serve

grafico: build
	./bin/ara480 grafico assets/grafico.svg

assets:
	python3 tools/make_assets.py

check: test grafico
	./bin/ara480 grafico /tmp/grafico-480.svg
	diff assets/grafico.svg /tmp/grafico-480.svg

clean:
	cargo clean
