#!/bin/bash

if [ ! -d ".git" ]; then
    echo "! expected to be called from the root directory"
    exit 1
fi

# envs
DOCKER_TAG="${DOCKER_TAG:-alert-the-server}"
DOCKER_PORT="${DOCKER_PORT:-80}"
SERVER_MESSAGE="${SERVER_MESSAGE:''}"

tag="$DOCKER_TAG:latest"

docker rm -f "$DOCKER_TAG" 2>/dev/null
docker build -t "$tag" .