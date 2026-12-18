.PHONY: build test demo grafico serve assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1467 demo
grafico: build
	./bin/ara1467 grafico assets/grafico.svg
serve: build
	./bin/ara1467 serve
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1467 grafico /tmp/ara1467-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1467-grafico-check.svg
	./bin/ara1467 demo > /dev/null
	./bin/ara1467 plan exemplo/family.json > /dev/null
clean:
	cargo clean
