#!/bin/bash
# The acceptance test of one task on one tree. Usage: try.sh <task> <tree> <built karb> <that side's untouched karb>
cd "$(dirname "$0")/tests" && KARB=$3 PRISTINE=$4 TREE=$2 exec python3 "$1.py"
