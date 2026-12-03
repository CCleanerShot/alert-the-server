#!/bin/bash

if [ ! -d ".git" ]; then
    echo "! expected to be called from the root directory"
    exit 1
fi

sudo cp "daemon/daemon.service" "/etc/systemd/system/$DAEMON_NAME.service"
sudo chmod 0644 "/etc/systemd/system/$DAEMON_NAME.service"
sudo systemctl daemon-reload
sudo systemctl enable "$DAEMON_NAME"