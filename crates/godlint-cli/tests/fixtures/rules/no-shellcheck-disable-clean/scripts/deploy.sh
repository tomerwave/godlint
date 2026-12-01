#!/usr/bin/env bash
# shellcheck source=lib.sh
source lib.sh
# shellcheck shell=bash
echo "# shellcheck disable=SC2086 is printed, not obeyed"
read -ra targets <<< "$TARGETS"
deploy "${targets[@]}"
