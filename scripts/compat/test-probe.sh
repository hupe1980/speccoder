#!/usr/bin/env bash
# Deterministic controls need Python 3.11+ and use no upstream executables.
set -euo pipefail
cd "$(dirname "$0")/../.."
PYTHONDONTWRITEBYTECODE=1 python3 scripts/compat/test_probe.py
python3 scripts/compat/coverage.py --check
