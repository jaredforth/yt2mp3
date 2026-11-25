#!/bin/sh
# Run all tests under llvm-cov and update the coverage badge in README.md.
# Needs rustup's toolchain first on PATH (Homebrew cargo's profile data is unreadable by rustup's llvm tools).
set -e
cd "$(dirname "$0")/.."
T=$(rustc +stable --print sysroot 2>/dev/null || echo "$HOME/.rustup/toolchains/stable-aarch64-apple-darwin")
B=$T/lib/rustlib/aarch64-apple-darwin/bin
export PATH=$T/bin:$PATH LLVM_COV=$B/llvm-cov LLVM_PROFDATA=$B/llvm-profdata
pct=$(cargo llvm-cov --summary-only 2>&1 | awk '/^TOTAL/ {print $10}' | tr -d '%')
pct=${pct%.00}
[ -n "$pct" ] || { echo "could not read coverage" >&2; exit 1; }
color=brightgreen; [ "${pct%.*}" -lt 90 ] && color=yellow; [ "${pct%.*}" -lt 70 ] && color=red
sed -i '' -E "s#badge/coverage-[0-9.]+%25-[a-z]+#badge/coverage-${pct}%25-${color}#" README.md
echo "coverage: ${pct}%"
