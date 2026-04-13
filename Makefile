.PHONY: performance clean
performance:
	python benchmarks.py
	python graphs.py

clean:
	cargo clean
	rm -rf results/ graphs/
