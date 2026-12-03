use std::error::Error;

use reqwest::blocking;
use reqwest::blocking::Response;
use serde::Deserialize;

use crate::config::Config;

#[allow(dead_code)]
#[derive(Deserialize)]
pub struct AlertResponse {
    pub id: String,
    pub time: u64,
    pub expires: u64,
    pub event: String,
    pub topic: String,
    pub message: String,
}

pub fn alert_server(config: &Config) -> Result<Response, Box<dyn Error>> {
    let client = blocking::Client::new();
    let Config { host, msg, port } = config;
    let url = format!("{}:{}/{}", host, port, "alerts");
    let msg = msg.clone();
    let response = client.post(url.clone()).body(msg.clone()).send();

    match response {
        Err(err) => {
            // TODO: implement retries for various
            // if err.is_connect() {
            //
            // }

            // let err_msg = format!("Unhandled error related to sending '{}' to '{}'", msg, url);
            return Err(err.to_string().into());
        }

        Ok(res) => Ok(res),
    }
}
