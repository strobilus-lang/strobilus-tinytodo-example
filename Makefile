.PHONY: rq1 rq2 clean
rq1:
	python benchmarks.py
	python graphs.py

rq2:
	echo "TinyTodo Cedar"
	./rust-code-analysis-cli -m -p crates/tinytodo-cedar/src/context.rs -O json | jq ' .spaces[] | select(.name == "AppContext") | .spaces[] | select(.name | IN("create_list","update_list","get_list","delete_list")) | {case: .name, cyclo: .metrics.cyclomatic.sum}'
	echo "TinyTodo Strobilus"
	./rust-code-analysis-cli -m -p crates/tinytodo-strobilus/src/context.rs -O json | jq ' .spaces[] | select(.name == "AppContext") | .spaces[] | select(.name | IN("create_list","update_list","get_list","delete_list")) | {case: .name, cyclo: .metrics.cyclomatic.sum}'

clean:
	cargo clean
	rm -rf results/ graphs/
