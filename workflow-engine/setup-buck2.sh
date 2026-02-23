#!/usr/bin/env bash
set -euo pipefail

echo "=== workflow-engine: Buck2 setup ==="

if ! command -v buck2 &> /dev/null; then
    echo "Installing buck2..."
    cargo install --git https://github.com/facebook/buck2 buck2
fi
echo "buck2: $(buck2 --version 2>/dev/null || echo 'installed')"

if ! command -v reindeer &> /dev/null; then
    echo "Installing reindeer..."
    cargo install --locked --git https://github.com/facebookincubator/reindeer reindeer
fi
echo "reindeer: $(reindeer --version 2>/dev/null || echo 'installed')"

echo "Vendoring third-party dependencies..."
reindeer --third-party-dir=third-party vendor

echo "Generating BUCK files for third-party..."
reindeer --third-party-dir=third-party buckify

echo ""
echo "=== Validating build ==="
buck2 build //:workflow-engine
buck2 test //:unit-tests
buck2 test //:integration-tests

echo ""
echo "=== Setup complete ==="
