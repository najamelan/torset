#!/usr/bin/bash

# fail fast
#
set -e

# print each command before it's executed
#
set -x

export RUSTDOCFLAGS="-D warnings"

cargo doc --no-deps
