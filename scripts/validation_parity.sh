#!/bin/sh
set -eu

workspace=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
ruby_bin=${RUBY_BIN:-ruby}
tmpdir=$(mktemp -d)
trap 'rm -rf "$tmpdir"' EXIT

cd "$workspace"
cargo run --quiet --offline --example validation_parity > "$tmpdir/rust.json"
"$ruby_bin" tools/validation_parity.rb > "$tmpdir/ruby.json"
if ! cmp -s "$tmpdir/rust.json" "$tmpdir/ruby.json"; then
  echo "Validation parity mismatch" >&2
  diff -u "$tmpdir/ruby.json" "$tmpdir/rust.json" >&2 || true
  exit 1
fi
printf 'Validation parity matched (ActiveModel %s, Ruby %s)\n' \
  "$("$ruby_bin" -e 'lib = ENV["ACTIVE_MODEL_REFERENCE_LIB"]; $LOAD_PATH.unshift(lib) if lib && !lib.empty?; require "logger"; require "active_model"; print ActiveModel::VERSION::STRING')" \
  "$("$ruby_bin" --version | awk '{print $2}')"
