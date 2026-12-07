from _helpers.execute_process import ProcessOptions, execute_process
from _helpers.get_envs import get_envs


def prepare_docker():
    envs = get_envs()

    DEV_DOCKER_TAG = envs["DEV_DOCKER_TAG"]
    IMAGE_TAG = f"{DEV_DOCKER_TAG}:latest"

    cmd = \
f"""
echo "> Building docker image for '{DEV_DOCKER_TAG}'..."
docker rm -f "{DEV_DOCKER_TAG}"
docker build -t "{IMAGE_TAG}" .
"""

    options = ProcessOptions(True, True, False)
    execute_process(cmd, True, options)