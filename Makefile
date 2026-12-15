# ARA 512 — Contabilidade Pessoal
.PHONY: build test demo serve grafico assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara512 demo

serve: build
	./bin/ara512 serve

grafico: build
	./bin/ara512 grafico assets/grafico.svg

assets:
	python3 tools/make_assets.py

check: test grafico
	./bin/ara512 grafico /tmp/grafico-512.svg
	diff assets/grafico.svg /tmp/grafico-512.svg

clean:
	cargo clean
