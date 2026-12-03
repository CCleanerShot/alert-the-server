#!/bin/bash

if [ ! -d ".git" ]; then
    echo "! expected to be called from the root directory"
    exit 1
fi

source .env.development

# envs
DOCKER_TAG="${DOCKER_TAG:-alert-the-server}"
DOCKER_PORT="${DOCKER_PORT:-80}"

tag="$DOCKER_TAG:latest"
docker build -t "$tag" .
docker run -d --restart unless-stopped --name "$DOCKER_TAG" -p "$DOCKER_PORT:$DOCKER_PORT" "$tag"