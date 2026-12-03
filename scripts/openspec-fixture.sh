#!/usr/bin/env bash
# Capture a release into a new destination. Existing fixtures are never replaced.
set -euo pipefail
exec python3 "$(dirname "$0")/compat/probe.py" capture openspec "$@"
