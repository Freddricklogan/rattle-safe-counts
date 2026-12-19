#!/usr/bin/env bash
# One-time proof build. Run on a fresh x86-64 Ubuntu machine with about
# 16 cores and 32 GB of memory (Rattle's docs: 4-6 hours on 12 cores / 32 GB).
# Usage:  bash scripts/build-on-cloud.sh 2>&1 | tee build.log
set -euo pipefail

WORK="$(cd "$(dirname "$0")/../.." && pwd)"
cd "$WORK"

sudo apt-get update -y
sudo apt-get install -y build-essential git curl coreutils
command -v rustup >/dev/null || curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
source "$HOME/.cargo/env"
if ! command -v bazel >/dev/null; then
  sudo curl -L -o /usr/local/bin/bazel \
    https://github.com/bazelbuild/bazelisk/releases/latest/download/bazelisk-linux-amd64
  sudo chmod +x /usr/local/bin/bazel
fi

# 1. Rattle toolchain (the long step)
[ -d rattle ] || git clone --depth 1 https://github.com/anthropics/rattle.git
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)

# 2. Our crate: building it checks every proof
cd "$WORK/safe-counts/rattle"
bazel run //:safe_counts.dev 2>&1 | tee ../proof-goals.txt || true   # lists any open goals
bazel build //:safe_counts                                            # exit 0 = all proofs check
echo "Verified build complete. Binary under bazel-bin/."
