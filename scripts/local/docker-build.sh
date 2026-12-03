#!/bin/bash

if [ ! -d ".git" ]; then
    echo "! expected to be called from the root directory"
    exit 1
fi


IMAGE_TAG="$DEV_DOCKER_TAG:latest"
docker rm -f "$DEV_DOCKER_TAG"
docker build -t "$IMAGE_TAG" .