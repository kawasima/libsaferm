#!/bin/bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
PROJECT_DIR="$(cd "$SCRIPT_DIR/.." && pwd)"
DEMO_DIR="/tmp/guarded"
CONF="$SCRIPT_DIR/demo.toml"

echo "============================================"
echo " libsaferm demo"
echo "============================================"
echo ""
echo "Config ($CONF):"
echo "  - DENY  /tmp/guarded/**       (priority 100)"
echo "  - ALLOW /tmp/guarded/temp.log  (priority 200)"
echo ""

# Detect OS and set library injection method
case "$(uname -s)" in
    Linux)
        LIB_EXT="so"
        INJECT_VAR="LD_PRELOAD"
        ;;
    Darwin)
        LIB_EXT="dylib"
        INJECT_VAR="DYLD_INSERT_LIBRARIES"
        ;;
    *)
        echo "Unsupported OS: $(uname -s)"
        exit 1
        ;;
esac

# Build the shared library
echo "--- Building libsaferm.$LIB_EXT ---"
cargo build --release --manifest-path="$PROJECT_DIR/Cargo.toml" 2>&1 | tail -1
LIB="$PROJECT_DIR/target/release/libsaferm.$LIB_EXT"
echo "  Built: $LIB"
echo ""

# Build Go demo
echo "--- Building Go demo ---"
cd "$SCRIPT_DIR/go-demo"
go build -o /tmp/go-demo-bin . 2>&1
echo "  Built: /tmp/go-demo-bin"
echo ""

# Clean up from previous runs
rm -rf "$DEMO_DIR"

# =========================================
# 1. Without guard (baseline)
# =========================================
echo "============================================"
echo " 1. WITHOUT guard (baseline)"
echo "============================================"
echo ""

# --- Go ---
echo "--- Go demo (no guard) ---"
/tmp/go-demo-bin "$DEMO_DIR"
rm -rf "$DEMO_DIR"
echo ""

# --- Node.js ---
echo "--- Node.js demo (no guard) ---"
node "$SCRIPT_DIR/node-demo/main.mjs" "$DEMO_DIR"
rm -rf "$DEMO_DIR"
echo ""

# =========================================
# 2. With guard
# =========================================
echo "============================================"
echo " 2. WITH guard ($INJECT_VAR)"
echo "============================================"
echo ""

# --- Go ---
echo "--- Go demo (with guard) ---"
env "$INJECT_VAR=$LIB" SAFERM_CONF="$CONF" /tmp/go-demo-bin "$DEMO_DIR"
rm -rf "$DEMO_DIR"
echo ""

# --- Node.js ---
echo "--- Node.js demo (with guard) ---"
env "$INJECT_VAR=$LIB" SAFERM_CONF="$CONF" node "$SCRIPT_DIR/node-demo/main.mjs" "$DEMO_DIR"
rm -rf "$DEMO_DIR"
echo ""

echo "============================================"
echo " Demo complete."
echo "============================================"
echo ""
echo "Notice how with the guard:"
echo "  - secret.txt and data.csv were BLOCKED from deletion"
echo "  - temp.log was DELETED (allowed by higher-priority rule)"
echo "  - rename overwrite of secret.txt was BLOCKED"
