#!/usr/bin/env bash
### Script for create the artifact evaluation of TinyTodo

ITEMS=(
    "assets/"
    "crates/"
    "graphs/"
    "results/"
    "benchmarks.py"
    "graphs.py"
    "requirements.txt"
    "Cargo.toml"
    "Cargo.lock"
    "Dockerfile"
    "docker.sh"
    "Makefile"
    "README.md"
    ".dockerignore"
)

TARGET_DIR="./artifact"

mkdir -p "$TARGET_DIR"

for item in "${ITEMS[@]}"; do
    cp -r "$item" "$TARGET_DIR/"
done
