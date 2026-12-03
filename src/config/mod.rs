use std::error::Error;
use std::net::TcpListener;

use url::Host;
use url::Url;

pub struct Config {
    pub host: String,
    pub msg: String,
    pub port: u16,
}

impl Config {
    pub fn new() -> Config {
        Config {
            host: String::from("http://127.0.0.1"),
            msg: String::from("Hello!"),
            port: 80,
        }
    }

    pub fn merge_host(&mut self, host: &Option<String>) -> Result<bool, Box<dyn Error>> {
        match host {
            None => Ok(false),
            Some(val) => {
                let _ = Config::validate_host(&val)?;
                self.host = val.clone();
                Ok(true)
            }
        }
    }

    pub fn merge_msg(&mut self, msg: &Option<String>) -> Result<bool, Box<dyn Error>> {
        match msg {
            None => Ok(false),
            Some(val) => {
                let _ = Config::validate_msg(&val)?;
                self.msg = val.clone();
                Ok(true)
            }
        }
    }

    pub fn merge_port(&mut self, port: &Option<u16>) -> Result<bool, Box<dyn Error>> {
        match port {
            None => Ok(false),
            Some(val) => {
                let _ = Config::validate_port(&val)?;
                self.port = val.clone();
                Ok(true)
            }
        }
    }

    // TODO: extend validation to be more specific
    fn validate_host(host: &String) -> Result<&String, Box<dyn Error>> {
        let url = Url::parse(host)?;
        let Some(Host::Ipv4(_)) = url.host() else {
            let msg = format!("Only IPv4 is currently supported!");
            return Err(msg.into());
        };

        return Ok(host);
    }

    // TODO: extend validation to be more specific
    fn validate_msg(msg: &String) -> Result<&String, Box<dyn Error>> {
        const MAX: usize = 10000;

        if msg.chars().count() > MAX {
            let msg = format!("The message '{}' exceeds the character limit of {}", msg, MAX);
            return Err(msg.into());
        }

        Ok(msg)
    }

    fn validate_port(port: &u16) -> Result<&u16, Box<dyn Error>> {
        let addr_attempt = format!("0.0.0.0:{}", port);
        let _ = TcpListener::bind(addr_attempt)?;
        return Ok(port);
    }
}
