.PHONY: build test demo grafico serve assets check clean
build:
	cargo build --release
test:
	cargo test
demo:
	./bin/ara1763 demo
grafico:
	./bin/ara1763 grafico assets/grafico.svg
serve:
	./bin/ara1763 serve
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1763 grafico /tmp/ara1763-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1763-grafico-check.svg
	./bin/ara1763 demo > /dev/null
	./bin/ara1763 analyze exemplo/bout.json > /dev/null
clean:
	cargo clean
