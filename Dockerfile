#  Copyright 2026 Cybersecurity Lab, University of Udine or its affiliates. All Rights Reserved.
#
#  Licensed under the Apache License, Version 2.0 (the "License");
#  you may not use this file except in compliance with the License.
#  You may obtain a copy of the License at
#
#       https://www.apache.org/licenses/LICENSE-2.0
#
#  Unless required by applicable law or agreed to in writing, software
#  distributed under the License is distributed on an "AS IS" BASIS,
#  WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
#  See the License for the specific language governing permissions and
#  limitations under the License.

FROM rust:slim-bookworm

# INSTALL PYTHON3
RUN apt-get update && apt-get install -y --no-install-recommends \
    ca-certificates curl build-essential pkg-config libssl-dev \
    python3 python3-pip python3-venv make \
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

RUN cargo build --release

CMD ["/bin/bash"]
