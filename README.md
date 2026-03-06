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
- `rust` (respectively `rustc` and `cargo`)
- `python3` (respectively `python3` and `pip`)
- `make`
- `jq`
- `wget`

Create the Python virtual environment:
```
python3 -m venv venv
source venv/bin/activate
pip install -r requirements.txt
```

Install `rust-code-analysis`:
```
wget https://github.com/mozilla/rust-code-analysis/releases/download/v0.0.25/rust-code-analysis-linux-cli-x86_64.tar.gz
tar -xf rust-code-analysis-linux-cli-x86_64.tar.gz
```

#### Docker
A ready-to-use Docker environment is provided.
To build and start the container: `./docker.sh`.
The container includes all required dependencies and runs the benchmarks in a controlled environment.

### Research Questions

#### RQ1
To execute the RQ1 question, run `make rq1` command.

The following outputs will be generated:
- Raw benchmark data inside `./results/`
- Performance graphs inside `./graphs/`

Each results file contains n × m rows, where:
- n = number of requests per experiment
- m = number of repeated runs (used for statistical analysis)

#### RQ2
To execute the RQ2 question, run `make rq2` command.
The outputs will be printed in the terminal with the respective funtioncs and related metrics.

## License
