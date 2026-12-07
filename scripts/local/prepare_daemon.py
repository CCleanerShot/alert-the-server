from _helpers.execute_process import ProcessOptions, execute_process
from _helpers.get_envs import get_envs


def prepare_daemon():
    envs = get_envs()

    DAEMON_NAME = envs["DAEMON_NAME"]
    
    cmd = \
f"""
echo "> Creating initial items for the daemon: '{DAEMON_NAME}'..."
mkdir -p "/etc/{DAEMON_NAME}"

echo "> Moving '/etc' files for the daemon: '{DAEMON_NAME}'..."
cp -r "etc/." "/etc/{DAEMON_NAME}"
cp .env.development /etc/{DAEMON_NAME}/env

echo "> Syncing service for the daemon: '{DAEMON_NAME}'..."
sudo cp "daemon/daemon.service" "/etc/systemd/system/{DAEMON_NAME}.service"
sudo chmod 0644 "/etc/systemd/system/{DAEMON_NAME}.service"
sudo systemctl daemon-reload
sudo systemctl enable "{DAEMON_NAME}"
"""
    
    options = ProcessOptions(True, True, False)
    execute_process(cmd, True, options)