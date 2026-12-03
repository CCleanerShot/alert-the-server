#!/bin/bash

if [ ! -d ".git" ]; then
    echo "! expected to be called from the root directory"
    exit 1
fi

set -a
source .env.development
set +a

./scripts/local/docker-build.sh

IMAGE_TAG="$DEV_DOCKER_TAG:latest"
docker run -d --restart on-failure:5 --name "$DEV_DOCKER_TAG" -p "$DEV_DOCKER_PORT:$DEV_DOCKER_PORT" "$IMAGE_TAG"