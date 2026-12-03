#!/bin/bash

if [ ! -d ".git" ]; then
    echo "! expected to be called from the root directory"
    exit 1
fi

set -a
source .env.development
set +a

./scripts/local/docker-deploy.sh
./scripts/local/daemon-deploy.sh