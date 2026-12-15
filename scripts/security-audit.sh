#!/usr/bin/env sh
set -eu
cargo audit
cargo deny check
