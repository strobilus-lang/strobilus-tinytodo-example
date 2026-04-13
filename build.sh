#!/usr/bin/env bash
set -euo pipefail

if [ -z "${TOKEN:-}" ]; then
	read -s -p "Enter your GitHub PAT: " TOKEN
	echo ""
fi

# Create temporary git config
TMP_GIT_CONFIG=$(mktemp)
export GIT_CONFIG_GLOBAL="$TMP_GIT_CONFIG"

cleanup() {
	echo ""
	echo "Cleaning up..."

	rm -f "$TMP_GIT_CONFIG"
	rm -rf ~/.cargo/git

	echo "Done."
}

trap cleanup EXIT

# Configure temporary auth rewrite
git config --global url."https://${TOKEN}@github.com/".insteadOf "https://github.com/"

cargo build --release
