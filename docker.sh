#!/usr/bin/env sh
docker build -t tinytodo:sacmat2026 . && \
docker run -it \
    --user $(id -u):$(id -g) \
    -w /tinytodo \
    -v ./results:/results \
    -v ./graphs:/graphs \
    tinytodo:sacmat2026
