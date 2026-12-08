//! Browser/system tests.
//!
//! These are feature-gated behind `e2e` so plain `cargo test` stays fast and
//! browser-free. Run them with `./bin/test-e2e`.

mod assets;
mod design;
mod harness;
mod home;
mod integrations;
mod library;
mod project_dashboard;
mod projects;
mod scene_version;
mod workflow;
