#!/bin/bash

if [ ! -e .git ]; then
    echo "this script should be called in the root directory"
    exit 1
fi

if [ $EUID -ne 0 ]; then
    echo "this script must run as root"
    exit 1
fi

set -a
source .env.development
python3 scripts/main.py
set +a