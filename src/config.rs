use secrecy::{ExposeSecret, SecretString};
use serde::Deserialize;
use std::{env, fs, io};
use thiserror::Error;

#[derive(Deserialize)]
pub struct Config {
    pub server: Server,
    pub logging: Logging,
    pub postgres: Postgres,
    pub redis: Redis,
}

#[derive(Deserialize)]
pub struct Server {
    pub addr: Box<str>,
}

#[derive(Deserialize, Clone)]
pub struct Postgres {
    pub host: Box<str>,
    pub port: i16,
    pub user: Box<str>,
    pub password: SecretString,
    #[allow(clippy::struct_field_names)]
    pub database: Box<str>,
}

impl Postgres {
    pub fn get_postgres_url(&self) -> String {
        format!(
            "postgres://{user}:{password}@{host}:{port}/{database}",
            user = self.user,
            password = self.password.expose_secret(),
            host = self.host,
            port = self.port,
            database = self.database,
        )
    }
}

#[derive(Deserialize, Clone)]
pub struct Redis {
    pub host: Box<str>,
    pub port: i16,
}

#[derive(Deserialize)]
pub struct Logging {
    pub dirs: Box<str>,
}

#[derive(Error, Debug)]
pub enum ParseError {
    #[error(transparent)]
    IO(#[from] io::Error),
    #[error(transparent)]
    Toml(#[from] toml::de::Error),
}

pub fn get_path() -> String {
    let Ok(path) = env::var("CONFIG_PATH") else {
        panic!("`CONFIG_PATH` env variable not specified!");
    };
    path
}

pub fn parse_from_fs() -> Result<Config, ParseError> {
    let raw = fs::read_to_string(get_path())?;
    toml::from_str(&raw).map_err(Into::into)
}
