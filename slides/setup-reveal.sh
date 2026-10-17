#!/usr/bin/env bash
# https://revealjs.com/installation/#basic-setup
# Usage: slides/setup-reveal.sh slides/pokemon-background
set -euo pipefail

TARGET_DIR=$1
REVEAL_ZIP_URL=https://github.com/hakimel/reveal.js/archive/master.zip

WORK_DIR=$(mktemp -d)
trap 'rm -rf "${WORK_DIR}"' EXIT

curl -fsSL -o "${WORK_DIR}/reveal.zip" "${REVEAL_ZIP_URL}"
unzip -q "${WORK_DIR}/reveal.zip" -d "${WORK_DIR}"

mkdir -p "${TARGET_DIR}"
rm -rf "${TARGET_DIR}/dist"
cp -R "${WORK_DIR}/reveal.js-master/dist" "${TARGET_DIR}/dist"
