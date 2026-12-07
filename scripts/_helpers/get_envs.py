import os
from typing import TypedDict

class CurrentEnvironment(TypedDict):
    # Environment Variables
    DAEMON_NAME: str
    DEV_DOCKER_TAG: str
    DEV_DOCKER_PORT: str

def get_envs() -> CurrentEnvironment:
    envs: CurrentEnvironment = {
        "DAEMON_NAME": os.environ["DAEMON_NAME"],
        "DEV_DOCKER_TAG": os.environ["DEV_DOCKER_TAG"],
        "DEV_DOCKER_PORT": os.environ["DEV_DOCKER_PORT"],
    }

    return envs