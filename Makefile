.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1431 demo
serve: build
	./bin/ara1431 serve
grafico: build
	./bin/ara1431 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1431 grafico /tmp/ara1431-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1431-grafico-check.svg
	./bin/ara1431 demo > /dev/null
	./bin/ara1431 simulate exemplo/cenario.json > /dev/null
clean:
	cargo clean
