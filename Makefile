.PHONY: build test demo grafico serve assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1327 demo
grafico: build
	./bin/ara1327 grafico assets/grafico.svg
serve: build
	./bin/ara1327 serve
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1327 grafico /tmp/ara1327-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1327-grafico-check.svg
	./bin/ara1327 demo > /dev/null
	./bin/ara1327 audit exemplo/records.json > /dev/null
clean:
	cargo clean
