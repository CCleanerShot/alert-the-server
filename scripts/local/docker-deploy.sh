#!/bin/bash

if [ ! -d ".git" ]; then
    echo "! expected to be called from the root directory"
    exit 1
fi

./scripts/local/load-envs.sh
./scripts/local/docker-build.sh

# envs
DOCKER_TAG="${DOCKER_TAG:-alert-the-server}"
DOCKER_PORT="${DOCKER_PORT:-80}"
SERVER_MESSAGE="${SERVER_MESSAGE:''}"

tag="$DOCKER_TAG:latest"

docker run -d --restart on-failure:5 --name "$DOCKER_TAG" -p "$DOCKER_PORT:$DOCKER_PORT" "$tag"