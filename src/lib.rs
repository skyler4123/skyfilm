// Loco's `Error` is larger than clippy's 128-byte threshold and appears in
// every handler return type. Boxing it everywhere would be invasive, so keep
// the framework's ergonomic `Result` alias.
#![allow(clippy::result_large_err)]

pub mod app;
pub mod controllers;
pub mod data;
pub mod dtos;
pub mod initializers;
pub mod integrations;
pub mod mailers;
pub mod models;
pub mod render;
pub mod tasks;
pub mod views;
pub mod workers;
