.PHONY: experiments clean
experiments:
	python benchmarks.py
	python graphs.py

clean:
	cargo clean
	rm -rf results/ graphs/
