#!/usr/bin/env sh
docker build -t tinytodo:pldi2026 . && \
docker run -it \
    --user $(id -u):$(id -g) \
    -w /tinytodo \
    -v ./results:/results \
    -v ./graphs:/graphs \
    tinytodo:pldi2026
