use std::error::Error;
use std::process;

use alert_laptop_turned_on::alert::AlertResponse;
use alert_laptop_turned_on::alert::alert_server;
use alert_laptop_turned_on::args::load_args;
use alert_laptop_turned_on::config::Config;
use alert_laptop_turned_on::env::load_env;
use alert_laptop_turned_on::log::enums::LogLevel;
use alert_laptop_turned_on::log::log;

// TODO:
// [ ]: attempt to load the configs from args
// [ ]: for any remaining configs, attempt to load from ENV
// [ ]: for any remaining configs, load defaults
// [ ]: using configs, alert server and according perform actions

fn error_exit_with_msg(err: Box<dyn Error>) -> () {
    log(LogLevel::ERR, &err.to_string());
    process::exit(1);
}

fn main() {
    let mut config = Config::new();

    match load_env(&mut config) {
        Ok(_) => (),
        Err(err) => error_exit_with_msg(err),
    }

    match load_args(&mut config) {
        Ok(_) => (),
        Err(err) => error_exit_with_msg(err),
    }

    match alert_server(&config) {
        Err(err) => {
            error_exit_with_msg(err);
        }

        Ok(response) => match response.json::<AlertResponse>() {
            Err(err) => error_exit_with_msg(Box::from(err)),
            Ok(json) => {
                let log_msg = format!("Message sent to server: {}", json.message);
                log(LogLevel::NONE, &log_msg);
            }
        },
    }
}
