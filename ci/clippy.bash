#!/usr/bin/bash

# fail fast
#
set -e

# print each command before it's executed
#
set -x

# Needs nightly, for the benchmarks.
#
cargo clippy --tests --benches -- -D warnings
