#!/bin/bash

test=$(cat << EOF
docker restart "$DEV_DOCKER_TAG" 2>/dev/null || docker run -d --restart on-failure:3 --name "$DEV_DOCKER_TAG" -p "$DEV_DOCKER_PORT:$DEV_DOCKER_PORT" "$DEV_DOCKER_TAG:latest"
EOF
)

echo $test
docker restart "$DEV_DOCKER_TAG" 2>/dev/null || docker run -d --restart on-failure:3 --name "$DEV_DOCKER_TAG" -p "$DEV_DOCKER_PORT:$DEV_DOCKER_PORT" "$DEV_DOCKER_TAG:latest"