#![cfg_attr(not(doctest), doc = include_str!("../README.md"))]

#[cfg(feature = "service-clients")]
pub mod adapters;
pub mod checks;
pub mod config;
pub mod engine;
pub mod events;
pub mod integration;
pub mod notifications;
pub mod stores;
pub mod web;

pub use engine::{
    Check, CheckResult, Context, Health, RegisteredCheck, RunOptions, Snapshot, Status,
};

#[cfg(doctest)]
include!(concat!(env!("OUT_DIR"), "/guides.rs"));

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("invalid configuration: {0}")]
    Invalid(String),
    #[error("{0}")]
    Framework(laravel::Error),
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[error(transparent)]
    Json(#[from] serde_json::Error),
    #[error(transparent)]
    Http(#[from] reqwest::Error),
    #[error("notification delivery: {0}")]
    Delivery(String),
}

impl From<laravel::Error> for Error {
    fn from(error: laravel::Error) -> Self {
        Self::Framework(error)
    }
}
