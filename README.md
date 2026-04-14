# Artifact Evaluation Guide
This document explains the structure of the artifact and provides detailed instructions for reproducing the experiments, benchmarks, and graphs.

## Project Structure
```
./
|-- assets/               # Entities, policies, and obligations for the experiments
|-- crates/               # Rust source code for all benchmarked components
|   |-- strobilus-spec        # Reference implementation of the Strobilus language
|   |-- strobilus             # Wrapper around strobilus-spec
|   |-- tinytodo-cedar        # TinyTodo implementation using Cedar (from the authors)
|   |-- tinytodo-strobilus    # TinyTodo implementation using Strobilus
|-- results/              # Raw benchmark outputs
|   |-- tinytodo-cedar
|   |-- tinytodo-strobilus
|-- graphs/               # Generated plots and visualizations
|-- Cargo.toml
|-- Cargo.lock
|-- README.md
|-- requirements.txt      # Python dependencies
|-- Dockerfile            # Container environment
|-- benchmarks.py         # Benchmark execution script
|-- graphs.py             # Graph generation script
```

## Experiments

### Setup

#### Bare metal
Install the following system packages:
- `git`
- `rust` (respectively `rustc` and `cargo` [follow instruction from [here](https://rust-lang.org/tools/install/)])
- `python3` (respectively `python3` and `pip`)
- `make`
- `jq`
- `curl`
- `wget`
- `gcc`
- `. "$HOME/.cargo/env"`

Create the Python virtual environment:
```
python3 -m venv venv
source venv/bin/activate
pip install -r requirements.txt
```

#### Docker
A ready-to-use Docker environment is provided.
To build and start the container: `./docker.sh`.
The container includes all required dependencies and runs the benchmarks in a controlled environment.

### Performance Evaluation
To execute the Performance Evaluation of Section 6, run `make rq1` command.

The following outputs will be generated:
- Raw benchmark data inside `./results/`
- Performance graphs inside `./graphs/`

Each results file contains n × m rows, where:
- n = number of requests per experiment
- m = number of repeated runs (used for statistical analysis)

## License
This project is licensed under the Apache-2.0 License.
