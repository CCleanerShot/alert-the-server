# Overview
An application that alerts your phone whenever an application with this device is turned on. For the daemon setup, it intentionally does not create a symlink to the local service to allow for different methods for testing.

## Usage
1. Start an `ntfy` server. You can use my other repository at https://github.com/CCleanerShot/alert-server, or follow official instruction at https://docs.ntfy.sh.
2. Download the `ntfy` app onto your phone.
3. Subscribe to your `ntfy` server on your phone.
4. Setup local ENVs in `.env` and `.env.development` in a chosen device to be watched.
5. Run `./scripts/deploy.sh`.
6. Enjoy!

## Configurations
- `.env`: ENVs for the resultant Rust binary which will be executed (and alert the server)
- `.env.development`: ENVs for scripts in `scripts/local`, and for the daemon