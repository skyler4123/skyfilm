//! Rails-style test factories for Skyfilm models.
//!
//! Each factory is a small builder: create it with the free function, override
//! fields with chainable methods, then `create(&db)` it. Required parents are
//! created automatically, so a test only names the relationships it cares
//! about:
//!
//! ```ignore
//! let project = project().name("Apollo").create(&db).await?;
//! let scene = scene().for_project(&project).create(&db).await?;
//! ```
#![allow(clippy::missing_errors_doc)]
#![allow(dead_code)]

use fake::faker::company::en::CompanyName;
use fake::faker::lorem::en::{Paragraph, Sentence};
use fake::faker::name::en::Name;
use fake::Fake;
use loco_rs::prelude::*;
use uuid::Uuid;

pub mod assets;
pub mod files;
pub mod integrations;
pub mod links;
pub mod organizations;
pub mod platform;
pub mod presets;
pub mod projects;
pub mod shots;
pub mod users;

/// A factory that persists one model.
#[async_trait::async_trait]
pub trait Factory: Sized {
    /// The persisted model this factory creates.
    type Model;

    /// Create and persist the model.
    async fn create(self, db: &DatabaseConnection) -> ModelResult<Self::Model>;
}

/// Create `count` models from the same factory.
pub async fn create_list<F>(
    factory: F,
    count: usize,
    db: &DatabaseConnection,
) -> ModelResult<Vec<F::Model>>
where
    F: Factory + Clone,
{
    let mut models = Vec::with_capacity(count);
    for _ in 0..count {
        models.push(factory.clone().create(db).await?);
    }
    Ok(models)
}

/// A realistic fake personal or entity name.
pub fn fake_name() -> String {
    Name().fake()
}

/// A realistic fake company name.
pub fn fake_company() -> String {
    CompanyName().fake()
}

/// A unique fake email address.
pub fn fake_email() -> String {
    format!("user-{}@example.com", unique_suffix())
}

/// A short fake sentence.
pub fn fake_sentence() -> String {
    Sentence(4..10).fake()
}

/// A short fake paragraph.
pub fn fake_paragraph() -> String {
    Paragraph(2..4).fake()
}

/// A short random suffix, safe for unique columns.
pub fn unique_suffix() -> String {
    Uuid::new_v4().simple().to_string()[..8].to_string()
}

/// A unique URL-safe slug with a human prefix.
pub fn unique_slug(prefix: &str) -> String {
    format!("{prefix}-{}", unique_suffix())
}

/// A small JSON object suitable for metadata columns.
pub fn fake_json() -> serde_json::Value {
    serde_json::json!({ "source": "factory" })
}

pub mod prelude {
    pub use super::assets::*;
    pub use super::files::*;
    pub use super::integrations::*;
    pub use super::links::*;
    pub use super::organizations::*;
    pub use super::platform::*;
    pub use super::presets::*;
    pub use super::projects::*;
    pub use super::shots::*;
    pub use super::users::*;
    pub use super::{create_list, Factory};
}
