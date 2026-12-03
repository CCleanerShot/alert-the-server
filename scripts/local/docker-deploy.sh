#!/bin/bash

if [ ! -d ".git" ]; then
    echo "! expected to be called from the root directory"
    exit 1
fi

./scripts/local/docker-build.sh