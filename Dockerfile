FROM rust:slim-bookworm

# INSTALL PYTHON3
RUN apt-get update && apt-get install -y --no-install-recommends \
    ca-certificates curl build-essential pkg-config libssl-dev \
    python3 python3-pip python3-venv make jq wget\
    && rm -rf /var/lib/apt/lists/*

# CREATE USER
RUN useradd -m -u 1000 user

# CREATE WORKDIR
WORKDIR /tinytodo
COPY . /tinytodo
RUN chown -R user:user /tinytodo
USER user

# RQ1 SETUP
RUN python3 -m venv venv
SHELL ["/bin/bash", "-c"]

# Make virtualenv the default Python
ENV VIRTUAL_ENV=/tinytodo/venv
ENV PATH="$VIRTUAL_ENV/bin:$PATH"

RUN pip install -r requirements.txt

# RQ2 SETUP
RUN wget https://github.com/mozilla/rust-code-analysis/releases/download/v0.0.25/rust-code-analysis-linux-cli-x86_64.tar.gz
RUN tar -xf rust-code-analysis-linux-cli-x86_64.tar.gz

CMD ["/bin/bash"]
