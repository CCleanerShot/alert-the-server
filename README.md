# Overview
An application that alerts your phone whenever an application with this device is turned on.

## Usage
1. Start an `ntfy` server. You can use my other repository at https://github.com/CCleanerShot/alert-server, or follow official instruction at https://docs.ntfy.sh.
2. Download the `ntfy` app onto your phone.
3. Subscribe to your `ntfy` server on your phone.
4. Setup local ENVs in `.env` and `.env.development` in a chosen device to be watched.
5. Run `./scripts/docker-deploy.sh`.
6. Enjoy!

## Configurations
- `.env`: ENVs for the resultant Rust binary which will be executed (and alert the server)
- `.env.development`: ENVs for scripts in `scripts/local`

### TODO:
okay i just found out that these docker images do not restart automatically on boot (i was told this and apparently its not true)